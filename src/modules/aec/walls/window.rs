//! `AEC_WINDOW` / shared wall opening command.

use acadrust::Handle;
use glam::DVec3;
use std::cell::RefCell;
use std::collections::HashMap;

use crate::command::{CadCommand, CmdResult};
use crate::app::aec::engine::construction_grid::{LeafOperation, TrackEnd};
use crate::app::aec::engine::opening_display::preview_opening_hatches;
use crate::app::aec::engine::opening_style::{apply_style_defaults, OpeningStyle};
use crate::app::aec::engine::opening_xdata::{place_wall_opening_sized, OpeningSizeOverrides};
use crate::app::aec::engine::openings::{distance_along_axis_from_point, Opening};
use crate::app::aec::engine::wall_package::{is_wall_pick_target, resolve_wall_package};
use crate::app::aec::engine::xdata::{get_wall_vertices, wall_from_entity};
use crate::app::aec::engine::{self, StyleLibrary};
use crate::modules::{IconKind, ModuleEvent, ToolDef};
use crate::scene::model::hatch_model::HatchModel;
use crate::scene::model::wire_model::WireModel;
use crate::scene::Scene;
use crate::ui::command_line::CommandLine;

pub fn tool() -> ToolDef {
    ToolDef {
        id: "AEC_WINDOW",
        label: "Window",
        icon: IconKind::Svg(include_bytes!("../../../../assets/icons/aec/opening_window.svg")),
        event: ModuleEvent::Command("AEC_WINDOW".to_string()),
    }
}

/// Which preview measure Tab edits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Measure {
    StartGap,
    Width,
    EndGap,
    CornerGap,
}

/// Which point of the opening follows the cursor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RefPoint {
    Center,
    Start,
    End,
}

struct CachedWall {
    axis: Vec<(f64, f64)>,
    thickness: f64,
    base_z: f64,
    /// Axis distances where other walls join this wall.
    junctions: Vec<f64>,
}

/// `AEC_WINDOW` / `AEC_DOOR` / `AEC_OPENING` — pick a wall, then a point
/// along it. Dimensions come from the kind's seed style (library on place).
pub struct WallOpeningCommand {
    kind: engine::openings::OpeningKind,
    wall: Option<Handle>,
    cached: RefCell<Option<CachedWall>>,
    preview_hatches: Vec<HatchModel>,
    flip_hinge: bool,
    flip_swing: bool,
    ctrl_was_down: bool,
    shift_was_down: bool,
    measure: Measure,
    ref_point: RefPoint,
    size: OpeningSizeOverrides,
    /// Typed gap from the wall start to the opening's near edge.
    start_gap: Option<f64>,
    /// Typed gap from the opening's far edge to the wall end.
    end_gap: Option<f64>,
    library: Option<StyleLibrary>,
    style_id: Option<String>,
}

impl WallOpeningCommand {
    fn new(kind: engine::openings::OpeningKind) -> Self {
        Self {
            kind,
            wall: None,
            cached: RefCell::new(None),
            preview_hatches: Vec::new(),
            flip_hinge: false,
            flip_swing: false,
            ctrl_was_down: false,
            shift_was_down: false,
            measure: Measure::StartGap,
            ref_point: RefPoint::Center,
            size: OpeningSizeOverrides::default(),
            start_gap: None,
            end_gap: None,
            library: None,
            style_id: None,
        }
    }

    pub fn with_library(mut self, library: StyleLibrary) -> Self {
        self.library = Some(library);
        self
    }

    #[allow(clippy::new_without_default)]
    pub fn new_window() -> Self {
        Self::new(engine::openings::OpeningKind::Window)
    }

    #[allow(clippy::new_without_default)]
    pub fn new_door() -> Self {
        Self::new(engine::openings::OpeningKind::Door)
    }

    #[allow(clippy::new_without_default)]
    pub fn new_opening() -> Self {
        Self::new(engine::openings::OpeningKind::Breakthrough)
    }

    fn seed_style(&self) -> OpeningStyle {
        if let Some(lib) = &self.library {
            let picked = self
                .style_id
                .as_deref()
                .and_then(|id| lib.find_opening_style(id))
                .or_else(|| lib.opening_style_for_kind(self.kind));
            if let Some(style) = picked {
                return style.clone();
            }
        }
        match self.kind {
            engine::openings::OpeningKind::Window => OpeningStyle::standard_window(),
            engine::openings::OpeningKind::Door => OpeningStyle::standard_door(),
            engine::openings::OpeningKind::Breakthrough => OpeningStyle::standard_breakthrough(),
        }
    }

    fn preview_instance(&self, distance: f64) -> Opening {
        let mut opening = Opening::from_kind(Handle::NULL, Handle::NULL, distance, self.kind);
        apply_style_defaults(&mut opening, &self.seed_style());
        if self.flip_hinge {
            opening.flip_hinge();
        }
        if self.flip_swing {
            opening.flip_swing();
        }
        if let Some(w) = self.size.width.filter(|v| *v > 1e-6) {
            opening.width = w;
        }
        if let Some(h) = self.size.height.filter(|v| *v > 1e-6) {
            opening.height = h;
        }
        if let Some(s) = self.size.sill.filter(|v| *v >= 0.0) {
            opening.sill_height = s;
        }
        let len = self
            .cached
            .borrow()
            .as_ref()
            .map(|c| engine::openings::axis_length(&c.axis));
        let half = opening.width / 2.0;
        if let Some(d) = self.start_gap {
            opening.distance_along_axis = d + half;
        } else if let (Some(e), Some(len)) = (self.end_gap, len) {
            opening.distance_along_axis = len - e - half;
        } else {
            opening.distance_along_axis = distance
                + match self.ref_point {
                    RefPoint::Center => 0.0,
                    RefPoint::Start => half,
                    RefPoint::End => -half,
                };
        }
        // Never beyond wall start or wall end.
        if let Some(len) = len {
            opening.distance_along_axis = if len >= opening.width {
                opening.distance_along_axis.clamp(half, len - half)
            } else {
                len / 2.0
            };
        }
        opening
    }

    fn has_corner(&self) -> bool {
        self.cached
            .borrow()
            .as_ref()
            .is_some_and(|c| !Self::corner_distances(&c.axis, &c.junctions).is_empty())
    }

    /// Sets the gap between the opening's near edge and the nearest corner.
    fn set_corner_gap(&mut self, v: f64) -> bool {
        let o = self.preview_instance(0.0);
        let corner = self
            .cached
            .borrow()
            .as_ref()
            .and_then(|c| Self::nearest_corner(&c.axis, &c.junctions, &o));
        let Some((s, _, before)) = corner else {
            return false;
        };
        if before {
            self.start_gap = Some(s + v);
            self.end_gap = None;
        } else {
            let len = self
                .cached
                .borrow()
                .as_ref()
                .map(|c| engine::openings::axis_length(&c.axis))
                .unwrap_or(0.0);
            self.end_gap = Some(len - s + v);
            self.start_gap = None;
        }
        true
    }

    /// The cursor point, moved onto the typed position when a gap is set.
    fn effective_point(&self, pt: DVec3) -> DVec3 {
        let cache = self.cached.borrow();
        let Some(cache) = cache.as_ref() else {
            return pt;
        };
        let d = distance_along_axis_from_point(&cache.axis, (pt.x, pt.y)).unwrap_or(0.0);
        let center = self.preview_instance(d).distance_along_axis;
        match engine::openings::point_and_tangent_at_distance(&cache.axis, center) {
            Some(((x, y), _)) => DVec3::new(x, y, pt.z),
            None => pt,
        }
    }

    fn dispatch_at(&self, pt: DVec3) -> CmdResult {
        let Some(wall) = self.wall else {
            return CmdResult::NeedPoint;
        };
        let pt = self.effective_point(pt);
        let kind_flag = match self.kind {
            engine::openings::OpeningKind::Window => "W",
            engine::openings::OpeningKind::Door => "D",
            engine::openings::OpeningKind::Breakthrough => "B",
        };
        let mut line = format!(
            "AEC_WALLOPENING_DO {}|{}|{},{},{}|{}{}",
            wall.value(),
            kind_flag,
            pt.x,
            pt.y,
            pt.z,
            u8::from(self.flip_hinge),
            u8::from(self.flip_swing),
        );
        // Always send the previewed width so typed gaps are exact.
        let preview_width = self.preview_instance(0.0).width;
        {
            let f = |v: Option<f64>| v.map(|v| v.to_string()).unwrap_or_default();
            line.push_str(&format!(
                "|{};{};{}",
                f(Some(preview_width)),
                f(self.size.height),
                f(self.size.sill)
            ));
        }
        if let Some(id) = &self.style_id {
            line.push('|');
            line.push_str(id);
        }
        CmdResult::Dispatch(line)
    }

    /// Wire box of the opening volume (sill to head) over its plan cut.
    fn preview_box_wires(
        axis: &[(f64, f64)],
        thickness: f64,
        opening: &Opening,
        base_z: f64,
    ) -> Vec<WireModel> {
        let Some(cut) = engine::openings::opening_footprint_2d(axis, thickness, opening) else {
            return Vec::new();
        };
        let z0 = (base_z + opening.sill_height) as f32;
        let z1 = (base_z + opening.sill_height + opening.height) as f32;
        let ring = |z: f32| -> Vec<[f32; 3]> {
            let mut pts: Vec<[f32; 3]> =
                cut.iter().map(|&(x, y)| [x as f32, y as f32, z]).collect();
            if let Some(first) = pts.first().copied() {
                pts.push(first);
            }
            pts
        };
        let mut wires = vec![
            WireModel::solid("opening_box_bottom".into(), ring(z0), WireModel::CYAN, false),
            WireModel::solid("opening_box_top".into(), ring(z1), WireModel::CYAN, false),
        ];
        for (i, &(x, y)) in cut.iter().enumerate() {
            wires.push(WireModel::solid(
                format!("opening_box_edge_{i}"),
                vec![[x as f32, y as f32, z0], [x as f32, y as f32, z1]],
                WireModel::CYAN,
                false,
            ));
        }
        wires
    }

    /// Filled direction symbols (swing arrow, hinge triangle) as plan rings.
    fn direction_rings(
        axis: &[(f64, f64)],
        thickness: f64,
        opening: &Opening,
    ) -> Vec<Vec<(f64, f64)>> {
        let half = opening.width / 2.0;
        let Some(((cx, cy), (tx, ty))) = engine::openings::point_and_tangent_at_distance(
            axis,
            opening.distance_along_axis,
        ) else {
            return Vec::new();
        };
        let (nx, ny) = (-ty, tx);
        // Matches the baked plan: the exterior swing is drawn toward +normal.
        let sign = if opening.swing_side == engine::openings::SwingSide::default() {
            1.0
        } else {
            -1.0
        };
        let pt = |t: f64, n: f64| (cx + tx * t + nx * n * sign, cy + ty * t + ny * n * sign);
        let mut rings = Vec::new();
        let (l, sw, hw, hl) = (thickness + 0.05, 0.025, 0.07, 0.08);
        rings.push(vec![
            pt(-sw, -l / 2.0),
            pt(-sw, l / 2.0 - hl),
            pt(-hw, l / 2.0 - hl),
            pt(0.0, l / 2.0),
            pt(hw, l / 2.0 - hl),
            pt(sw, l / 2.0 - hl),
            pt(sw, -l / 2.0),
        ]);
        let hinge_side = match opening.hinge {
            LeafOperation::Turn { side } | LeafOperation::TiltTurn { side } => Some(side),
            _ => None,
        };
        if let Some(side) = hinge_side {
            let start = matches!(side, TrackEnd::Start);
            let t0 = if start { -half } else { half };
            let dir = if start { 1.0 } else { -1.0 };
            rings.push(vec![
                pt(t0, -0.07),
                pt(t0, 0.07),
                pt(t0 + dir * 0.12, 0.0),
            ]);
        }
        rings
    }

    /// Dimension chain along the wall
    /// (wall start -> opening -> wall end).
    fn preview_direction_and_chain(
        axis: &[(f64, f64)],
        junctions: &[f64],
        thickness: f64,
        opening: &Opening,
        base_z: f64,
        active: Option<(f64, f64)>,
    ) -> Vec<WireModel> {
        let mut wires = Vec::new();
        let len = engine::openings::axis_length(axis);
        let half = opening.width / 2.0;
        let center = opening.distance_along_axis;
        let Some(((cx, cy), (tx, ty))) = engine::openings::point_and_tangent_at_distance(axis, center)
        else {
            return wires;
        };
        // Dimension chain, offset beside the wall.
        let off = thickness / 2.0 + 0.3;
        let zc = (base_z + opening.sill_height) as f32;
        let at_o = |s: f64, o: f64| -> Option<[f32; 3]> {
            engine::openings::point_and_tangent_at_distance(axis, s.clamp(0.0, len)).map(
                |((x, y), (ttx, tty))| [(x - tty * o) as f32, (y + ttx * o) as f32, zc],
            )
        };
        let at = |s: f64| at_o(s, off);
        let s0 = (center - half).max(0.0);
        let s1 = (center + half).min(len);
        let mut marks = vec![0.0, s0, s1, len];
        marks.extend(Self::corner_distances(axis, junctions));
        marks.sort_by(|a, b| a.total_cmp(b));
        for (i, pair) in marks.windows(2).enumerate() {
            if pair[1] - pair[0] < 1e-6 {
                continue;
            }
            if let (Some(a), Some(b)) = (at(pair[0]), at(pair[1])) {
                if active.is_some_and(|(lo, hi)| pair[0] >= lo - 1e-6 && pair[1] <= hi + 1e-6) {
                    if let (Some(a2), Some(b2)) = (at_o(pair[0], off + 0.05), at_o(pair[1], off + 0.05)) {
                        wires.push(WireModel::solid(
                            format!("opening_chain_active_{i}"),
                            vec![a2, b2],
                            WireModel::CYAN,
                            false,
                        ));
                    }
                }
                wires.push(WireModel::solid(
                    format!("opening_chain_{i}"),
                    vec![a, b],
                    WireModel::CYAN,
                    false,
                ));
                let mid = (pair[0] + pair[1]) / 2.0;
                if let (Some(m), Some((_, (ttx, tty)))) = (
                    at(mid),
                    engine::openings::point_and_tangent_at_distance(axis, mid),
                ) {
                    let origin = [m[0] + (-tty * 0.05) as f32, m[1] + (ttx * 0.05) as f32, m[2]];
                    wires.extend(Self::digit_wires(
                        &format!("{:.2}", pair[1] - pair[0]),
                        origin,
                        (ttx, tty),
                        (-tty, ttx),
                        &format!("opening_chain_text_{i}"),
                    ));
                }
            }
        }
        for (i, s) in marks.iter().enumerate() {
            if let Some(a) = at(*s) {
                let mut b = a;
                let (_, (ttx, tty)) =
                    engine::openings::point_and_tangent_at_distance(axis, s.clamp(0.0, len))
                        .unwrap_or(((0.0, 0.0), (1.0, 0.0)));
                b[0] += (tty * 0.1) as f32;
                b[1] -= (ttx * 0.1) as f32;
                wires.push(WireModel::solid(
                    format!("opening_chain_tick_{i}"),
                    vec![a, b],
                    WireModel::CYAN,
                    false,
                ));
            }
        }
        wires
    }

    /// Seven-segment digits as wires, centred on `origin`, running along
    /// `tangent` and rising along `normal`.
    fn digit_wires(
        text: &str,
        origin: [f32; 3],
        tangent: (f64, f64),
        normal: (f64, f64),
        id: &str,
    ) -> Vec<WireModel> {
        const H: f64 = 0.08;
        const W: f64 = 0.045;
        const STEP: f64 = 0.066;
        // Segments a..g as ((u0, v0), (u1, v1)).
        let seg = |k: usize| -> ((f64, f64), (f64, f64)) {
            match k {
                0 => ((0.0, H), (W, H)),
                1 => ((W, H), (W, H / 2.0)),
                2 => ((W, H / 2.0), (W, 0.0)),
                3 => ((0.0, 0.0), (W, 0.0)),
                4 => ((0.0, H / 2.0), (0.0, 0.0)),
                5 => ((0.0, H), (0.0, H / 2.0)),
                _ => ((0.0, H / 2.0), (W, H / 2.0)),
            }
        };
        let mask = |c: char| -> &'static [usize] {
            match c {
                '0' => &[0, 1, 2, 3, 4, 5],
                '1' => &[1, 2],
                '2' => &[0, 1, 3, 4, 6],
                '3' => &[0, 1, 2, 3, 6],
                '4' => &[1, 2, 5, 6],
                '5' => &[0, 2, 3, 5, 6],
                '6' => &[0, 2, 3, 4, 5, 6],
                '7' => &[0, 1, 2],
                '8' => &[0, 1, 2, 3, 4, 5, 6],
                '9' => &[0, 1, 2, 3, 5, 6],
                _ => &[],
            }
        };
        let total = text.chars().count() as f64 * STEP;
        let mut wires = Vec::new();
        for (n, c) in text.chars().enumerate() {
            let u0 = -total / 2.0 + n as f64 * STEP;
            let map = |(u, v): (f64, f64)| -> [f32; 3] {
                let uu = u0 + u;
                [
                    origin[0] + (tangent.0 * uu + normal.0 * v) as f32,
                    origin[1] + (tangent.1 * uu + normal.1 * v) as f32,
                    origin[2],
                ]
            };
            if c == '.' {
                wires.push(WireModel::solid(
                    format!("{id}_{n}"),
                    vec![map((0.0, 0.0)), map((0.0, 0.015))],
                    WireModel::CYAN,
                    false,
                ));
                continue;
            }
            for &k in mask(c) {
                let (a, b) = seg(k);
                wires.push(WireModel::solid(
                    format!("{id}_{n}_{k}"),
                    vec![map(a), map(b)],
                    WireModel::CYAN,
                    false,
                ));
            }
        }
        wires
    }

    /// Axis distances of the interior vertices (corners) of the wall plus
    /// the points where other walls join it.
    fn corner_distances(axis: &[(f64, f64)], junctions: &[f64]) -> Vec<f64> {
        let mut out = Vec::new();
        let mut acc = 0.0;
        for (i, w) in axis.windows(2).enumerate() {
            acc += ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
            if i + 2 < axis.len() {
                out.push(acc);
            }
        }
        for &j in junctions {
            if out.iter().all(|&o| (o - j).abs() > 1e-6) {
                out.push(j);
            }
        }
        out.sort_by(|a, b| a.total_cmp(b));
        out
    }

    /// Distances along `axis` where vertices of other walls touch it.
    fn junction_distances(axis: &[(f64, f64)], others: &[Vec<(f64, f64)>]) -> Vec<f64> {
        let len = engine::openings::axis_length(axis);
        let mut out: Vec<f64> = Vec::new();
        for other in others {
            for &p in other {
                let Some(s) = engine::openings::distance_along_axis_from_point(axis, p) else {
                    continue;
                };
                let Some(((x, y), _)) =
                    engine::openings::point_and_tangent_at_distance(axis, s.clamp(0.0, len))
                else {
                    continue;
                };
                let d = ((x - p.0).powi(2) + (y - p.1).powi(2)).sqrt();
                if d < 0.05 && s > 1e-6 && s < len - 1e-6 && out.iter().all(|&o| (o - s).abs() > 1e-6)
                {
                    out.push(s);
                }
            }
        }
        out
    }

    /// Nearest interior corner to the opening: (corner distance, gap from the
    /// opening's near edge to the corner, corner lies before the opening).
    fn nearest_corner(
        axis: &[(f64, f64)],
        junctions: &[f64],
        opening: &Opening,
    ) -> Option<(f64, f64, bool)> {
        let c = opening.distance_along_axis;
        let half = opening.width / 2.0;
        Self::corner_distances(axis, junctions)
            .into_iter()
            .map(|s| {
                let before = s <= c;
                let gap = if before { (c - half) - s } else { s - (c + half) };
                (s, gap, before)
            })
            .min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
    }

    fn cache_from_scene(&self, scene: &Scene, handle: Handle) {
        let axis_h = resolve_wall_package(scene, handle);
        let verts = get_wall_vertices(scene, axis_h);
        if verts.len() < 2 {
            return;
        }
        let wall = scene
            .session.document
            .get_entity(axis_h)
            .and_then(wall_from_entity);
        let thickness = wall.as_ref().map(|w| w.total_thickness()).unwrap_or(0.3);
        let base_z = wall.as_ref().map(|w| w.base_origin[2]).unwrap_or(0.0);
        let axis: Vec<(f64, f64)> = verts.iter().map(|v| (v.x, v.y)).collect();
        let others: Vec<Vec<(f64, f64)>> = engine::wall_package::all_wall_axis_handles(scene)
            .into_iter()
            .filter(|h| *h != axis_h)
            .map(|h| {
                get_wall_vertices(scene, h)
                    .iter()
                    .map(|v| (v.x, v.y))
                    .collect()
            })
            .collect();
        let junctions = Self::junction_distances(&axis, &others);
        *self.cached.borrow_mut() = Some(CachedWall {
            axis,
            thickness,
            base_z,
            junctions,
        });
    }
}

impl CadCommand for WallOpeningCommand {
    fn name(&self) -> &'static str {
        match self.kind {
            engine::openings::OpeningKind::Window => "AEC_WINDOW",
            engine::openings::OpeningKind::Door => "AEC_DOOR",
            engine::openings::OpeningKind::Breakthrough => "AEC_OPENING",
        }
    }

    fn prompt(&self) -> String {
        let tag = self.name();
        if self.wall.is_none() {
            crate::tr!("aec", "opening-select-wall", cmd = tag)
        } else {
            crate::tr!("aec", "opening-specify-point", cmd = tag)
        }
    }

    fn needs_entity_pick(&self) -> bool {
        self.wall.is_none()
    }


    fn entity_pick_hover_highlights_handle(&self, scene: &Scene, handle: Handle) -> bool {
        let ok = is_wall_pick_target(scene, handle);
        if ok {
            self.cache_from_scene(scene, handle);
        }
        ok
    }

    fn on_entity_pick(&mut self, handle: Handle, _pt: DVec3) -> CmdResult {
        if handle.is_null() {
            return CmdResult::NeedPoint;
        }
        self.wall = Some(handle);
        *self.cached.borrow_mut() = None;
        CmdResult::NeedPoint
    }

    fn on_preview_wires(&mut self, pt: DVec3) -> Vec<WireModel> {
        if self.wall.is_none() {
            self.preview_hatches.clear();
            return Vec::new();
        }
        let (axis, thickness, base_z, junctions) = {
            let cache = self.cached.borrow();
            let Some(cache) = cache.as_ref() else {
                return Vec::new();
            };
            (
                cache.axis.clone(),
                cache.thickness,
                cache.base_z,
                cache.junctions.clone(),
            )
        };
        let Some(distance) = distance_along_axis_from_point(&axis, (pt.x, pt.y)) else {
            return Vec::new();
        };
        let opening = self.preview_instance(distance);
        self.preview_hatches = preview_opening_hatches(&axis, thickness, &opening, None, None);
        let mut wires = Self::preview_box_wires(&axis, thickness, &opening, base_z);
        let symbol_z = (base_z + opening.sill_height) as f32;
        for (i, ring) in Self::direction_rings(&axis, thickness, &opening)
            .into_iter()
            .enumerate()
        {
            // Outline always visible; the fill is an extra.
            let mut pts: Vec<[f32; 3]> = ring
                .iter()
                .map(|&(x, y)| [x as f32, y as f32, symbol_z])
                .collect();
            if let Some(first) = pts.first().copied() {
                pts.push(first);
            }
            wires.push(WireModel::solid(
                format!("opening_dir_symbol_{i}"),
                pts,
                WireModel::CYAN,
                false,
            ));
        }
        let half = opening.width / 2.0;
        let (s0, s1) = (
            opening.distance_along_axis - half,
            opening.distance_along_axis + half,
        );
        let active = match self.measure {
            Measure::StartGap => (0.0, s0),
            Measure::Width => (s0, s1),
            Measure::EndGap => (s1, engine::openings::axis_length(&axis)),
            Measure::CornerGap => match Self::nearest_corner(&axis, &junctions, &opening) {
                Some((s, _, true)) => (s, s0),
                Some((s, _, false)) => (s1, s),
                None => (0.0, s0),
            },
        };
        wires.extend(Self::preview_direction_and_chain(
            &axis,
            &junctions,
            thickness,
            &opening,
            base_z,
            Some(active),
        ));
        wires
    }





    fn on_dyn_tab(&mut self) -> bool {
        if self.wall.is_none() {
            return false;
        }
        let has_corner = self.has_corner();
        self.measure = match self.measure {
            Measure::StartGap => Measure::Width,
            Measure::Width => Measure::EndGap,
            Measure::EndGap if has_corner => Measure::CornerGap,
            Measure::EndGap | Measure::CornerGap => Measure::StartGap,
        };
        true
    }


    fn on_point(&mut self, pt: DVec3) -> CmdResult {
        self.dispatch_at(pt)
    }




    fn on_text_input(&mut self, text: &str) -> Option<CmdResult> {
        self.wall?;
        let v: f64 = text.trim().replace(',', ".").parse().ok()?;
        if v < 0.0 {
            return None;
        }
        match self.measure {
            Measure::StartGap => {
                self.start_gap = Some(v);
                self.end_gap = None;
                Some(self.dispatch_at(DVec3::ZERO))
            }
            Measure::EndGap => {
                self.end_gap = Some(v);
                self.start_gap = None;
                Some(self.dispatch_at(DVec3::ZERO))
            }
            Measure::Width => {
                if v > 1e-6 {
                    self.size.width = Some(v);
                }
                Some(CmdResult::NeedPoint)
            }
            Measure::CornerGap => {
                if self.set_corner_gap(v) {
                    Some(self.dispatch_at(DVec3::ZERO))
                } else {
                    Some(CmdResult::NeedPoint)
                }
            }
        }
    }

    fn live_properties(&self) -> Option<crate::command::LiveCommandProperties> {
        use crate::command::{LiveCommandField, LiveCommandProperties, LiveFieldValue};
        let o = self.preview_instance(0.0);
        let len = self
            .cached
            .borrow()
            .as_ref()
            .map(|c| engine::openings::axis_length(&c.axis));
        let start = o.distance_along_axis - o.width / 2.0;
        let end = len.map(|l| l - o.distance_along_axis - o.width / 2.0);
        let field = |label: String, id: &'static str, v: f64| LiveCommandField {
            label,
            field_id: id,
            value: LiveFieldValue::Number(v),
        };
        let style_name = o
            .style_id
            .as_deref()
            .and_then(|id| {
                self.library
                    .as_ref()
                    .and_then(|lib| lib.find_opening_style(id))
                    .map(|s| s.style.name.clone())
            })
            .unwrap_or_default();
        let mut fields = vec![
            LiveCommandField {
                label: crate::t!("Style").into_owned(),
                field_id: "opening_style",
                value: LiveFieldValue::Picker(style_name),
            },
            field(crate::t!("Width").into_owned(), "opening_width", o.width),
            field(crate::t!("Height").into_owned(), "opening_height", o.height),
            field(
                crate::tr!("aec", "opening-field-sill"),
                "opening_sill",
                o.sill_height,
            ),
        ];
        if self.wall.is_some() {
            let corner = self
                .cached
                .borrow()
                .as_ref()
                .and_then(|c| Self::nearest_corner(&c.axis, &c.junctions, &o));
            if let Some((_, gap, _)) = corner {
                fields.push(field(
                    crate::tr!("aec", "opening-field-corner-gap"),
                    "opening_corner_gap",
                    gap.max(0.0),
                ));
            }
            if self.start_gap.is_some() || self.end_gap.is_some() {
                let start_label = crate::tr!("aec", "opening-field-start-gap");
                let end_label = crate::tr!("aec", "opening-field-end-gap");
                fields.push(field(start_label, "opening_start_gap", start));
                if let Some(e) = end {
                    fields.push(field(end_label, "opening_end_gap", e));
                }
            } else {
                let start_label = crate::tr!("aec", "opening-field-start-gap");
                let end_label = crate::tr!("aec", "opening-field-end-gap");
                fields.push(field(start_label, "opening_start_gap", 0.0));
                fields.push(field(end_label, "opening_end_gap", 0.0));
            }
        }
        Some(LiveCommandProperties {
            title: crate::t!(self.kind.as_str()).into_owned(),
            fields,
        })
    }

    fn live_property_id(&self, field_id: &str) -> Option<String> {
        match field_id {
            "opening_style" => self
                .style_id
                .clone()
                .or_else(|| self.preview_instance(0.0).style_id),
            _ => None,
        }
    }

    fn apply_live_property(
        &mut self,
        field_id: &str,
        value: crate::command::LiveFieldValue,
    ) -> CmdResult {
        use crate::command::LiveFieldValue;
        if let ("opening_style", LiveFieldValue::Picker(id)) = (field_id, &value) {
            if self
                .library
                .as_ref()
                .is_some_and(|lib| lib.find_opening_style(id).is_some())
            {
                self.style_id = Some(id.clone());
                self.size = OpeningSizeOverrides::default();
            }
            return CmdResult::NeedPoint;
        }
        let LiveFieldValue::Number(v) = value else {
            return CmdResult::NeedPoint;
        };
        match field_id {
            "opening_width" if v > 1e-6 => self.size.width = Some(v),
            "opening_height" if v > 1e-6 => self.size.height = Some(v),
            "opening_sill" if v >= 0.0 => self.size.sill = Some(v),
            "opening_start_gap" if v >= 0.0 => {
                self.start_gap = Some(v);
                self.end_gap = None;
            }
            "opening_end_gap" if v >= 0.0 => {
                self.end_gap = Some(v);
                self.start_gap = None;
            }
            "opening_corner_gap" if v >= 0.0 => {
                self.set_corner_gap(v);
            }
            _ => {}
        }
        CmdResult::NeedPoint
    }

    fn on_enter(&mut self) -> CmdResult {
        CmdResult::Cancel
    }
    fn entity_pick_options(&self) -> Option<&dyn crate::command::EntityPickOptions> {
        Some(self)
    }
    fn entity_pick_options_mut(&mut self) -> Option<&mut dyn crate::command::EntityPickOptions> {
        Some(self)
    }
    fn scene_placement(&self) -> Option<&dyn crate::command::ScenePlacement> {
        Some(self)
    }
    fn scene_placement_mut(&mut self) -> Option<&mut dyn crate::command::ScenePlacement> {
        Some(self)
    }
    fn insert_placement_mut(&mut self) -> Option<&mut dyn crate::command::InsertPlacement> {
        Some(self)
    }
    fn modifier_keys_mut(&mut self) -> Option<&mut dyn crate::command::ModifierKeys> {
        Some(self)
    }
    fn hatch_panel(&self) -> Option<&dyn crate::command::HatchPanel> {
        Some(self)
    }
    fn hatch_panel_mut(&mut self) -> Option<&mut dyn crate::command::HatchPanel> {
        Some(self)
    }
    fn dynamic_input(&self) -> Option<&dyn crate::command::DynamicInput> {
        Some(self)
    }
}

impl crate::command::EntityPickOptions for WallOpeningCommand {
    fn entity_pick_highlights_hover(&self) -> bool {
        self.wall.is_none()
    }
}

impl crate::command::ScenePlacement for WallOpeningCommand {
    fn wants_point_pick_context(&self) -> bool {
        self.wall.is_some()
    }
}

impl crate::command::InsertPlacement for WallOpeningCommand {
    fn refresh_point_pick_scene(&mut self, scene: &Scene) {
        if let Some(wall) = self.wall {
            if self.cached.borrow().is_none() {
                self.cache_from_scene(scene, wall);
            }
        }
    }
}

impl crate::command::ModifierKeys for WallOpeningCommand {
    fn set_ctrl(&mut self, ctrl: bool) {
        if ctrl && !self.ctrl_was_down {
            // Cycle: (hinge, swing) 00 -> 10 -> 11 -> 01 -> 00.
            match (self.flip_hinge, self.flip_swing) {
                (false, false) => self.flip_hinge = true,
                (true, false) => self.flip_swing = true,
                (true, true) => self.flip_hinge = false,
                (false, true) => self.flip_swing = false,
            }
        }
        self.ctrl_was_down = ctrl;
    }
    fn set_shift(&mut self, shift: bool) {
        if shift && !self.shift_was_down {
            self.ref_point = match self.ref_point {
                RefPoint::Center => RefPoint::Start,
                RefPoint::Start => RefPoint::End,
                RefPoint::End => RefPoint::Center,
            };
        }
        self.shift_was_down = shift;
    }
}

impl crate::command::HatchPanel for WallOpeningCommand {
    fn hatch_preview_models(&self) -> Option<Vec<HatchModel>> {
        if self.preview_hatches.is_empty() {
            None
        } else {
            Some(self.preview_hatches.clone())
        }
    }
}

impl crate::command::DynamicInput for WallOpeningCommand {
    fn dyn_commit_as_text(&self) -> bool {
        self.wall.is_some()
    }
    fn dyn_spec(&self) -> Option<crate::command::DynSpec> {
        use crate::command::{DynAnchor, DynFieldSpec, DynGuide, DynRole, DynSpec};
        self.wall?;
        let cache = self.cached.borrow();
        let start = *cache.as_ref()?.axis.first()?;
        Some(DynSpec {
            anchor: DynAnchor::Point(DVec3::new(start.0, start.1, 0.0)),
            fields: vec![DynFieldSpec::new(DynRole::Distance)],
            guide: DynGuide::Radius,
            ref_point: None,
        })
    }
    fn dyn_live_value(&self, cursor: DVec3) -> Option<f64> {
        let cache = self.cached.borrow();
        let cache = cache.as_ref()?;
        let d = distance_along_axis_from_point(&cache.axis, (cursor.x, cursor.y))?;
        let o = self.preview_instance(d);
        let len = engine::openings::axis_length(&cache.axis);
        Some(match self.measure {
            Measure::StartGap => (o.distance_along_axis - o.width / 2.0).max(0.0),
            Measure::Width => o.width,
            Measure::EndGap => (len - o.distance_along_axis - o.width / 2.0).max(0.0),
            Measure::CornerGap => Self::nearest_corner(&cache.axis, &cache.junctions, &o)
                .map(|(_, gap, _)| gap.max(0.0))
                .unwrap_or(0.0),
        })
    }
}

/// `AEC_WALLOPENING_DO handle|W|x,y,z` or `...|D|x,y,z` — non-interactive
/// handler dispatched by [`WallOpeningCommand`].
pub fn aec_wallopening_do(
    scene: &mut Scene,
    command_line: &mut CommandLine,
    args: &str,
    library_override: Option<&StyleLibrary>,
    display_rules: Option<&engine::display_component::ComponentRuleSet>,
    style_substitutions: Option<&HashMap<engine::plan_view::WallStyleRef, engine::plan_view::WallStyleRef>>,
) {
    let parts: Vec<&str> = args.split('|').collect();
    if !(3..=6).contains(&parts.len()) {
        command_line.push_error(&crate::tr!("aec", "opening-malformed-args"));
        return;
    }
    let Ok(wall_val) = parts[0].parse::<u64>() else {
        command_line.push_error(&crate::tr!("aec", "opening-malformed-handle"));
        return;
    };
    let kind = match parts[1] {
        "D" | "d" | "Door" | "door" => engine::openings::OpeningKind::Door,
        "B" | "b" | "Breakthrough" | "breakthrough" => engine::openings::OpeningKind::Breakthrough,
        _ => engine::openings::OpeningKind::Window,
    };
    let xyz: Vec<&str> = parts[2].split(',').collect();
    if xyz.len() < 2 {
        command_line.push_error(&crate::tr!("aec", "opening-malformed-point"));
        return;
    }
    let Ok(x) = xyz[0].parse::<f64>() else {
        command_line.push_error(&crate::tr!("aec", "opening-malformed-point"));
        return;
    };
    let Ok(y) = xyz[1].parse::<f64>() else {
        command_line.push_error(&crate::tr!("aec", "opening-malformed-point"));
        return;
    };
    let z = xyz.get(2).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
    let flags = parts.get(3).copied().unwrap_or("00");
    let flip_hinge = flags.starts_with('1');
    let flip_swing = flags.ends_with('1');
    let mut sizes = OpeningSizeOverrides::default();
    if let Some(s) = parts.get(4) {
        let v: Vec<Option<f64>> = s.split(';').map(|x| x.parse::<f64>().ok()).collect();
        sizes.width = v.first().copied().flatten();
        sizes.height = v.get(1).copied().flatten();
        sizes.sill = v.get(2).copied().flatten();
    }
    if let Some(id) = parts.get(5).filter(|s| !s.is_empty()) {
        sizes.style_id = Some((*id).to_string());
    }

    match place_wall_opening_sized(
        scene,
        Handle::new(wall_val),
        DVec3::new(x, y, z),
        kind,
        library_override,
        display_rules,
        style_substitutions,
        flip_hinge,
        flip_swing,
        sizes,
    ) {
        Ok((_opening, touched)) => {
            let changes: Vec<_> = touched
                .into_iter()
                .map(|h| (h, crate::scene::ChangeKind::Modified))
                .collect();
            if !changes.is_empty() {
                scene.bump_entities(&changes);
            }
            let label = kind.as_str();
            command_line.push_info(&crate::tr!("aec", "opening-placed", kind = label));
        }
        Err(e) => {
            command_line.push_error(&crate::tr!("aec", "opening-error", error = e.to_string()));
        }
    }
}


inventory::submit!(crate::command::CommandRegistration { names: &["AEC_WINDOW"] });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{DynamicInput, EntityPickOptions, ModifierKeys};

    #[test]
    fn chain_shows_segment_lengths_as_digits() {
        let axis = [(0.0, 0.0), (6.0, 0.0)];
        let mut opening = Opening::from_kind(
            Handle::NULL,
            Handle::NULL,
            3.0,
            engine::openings::OpeningKind::Window,
        );
        opening.width = 1.0;
        let wires =
            WallOpeningCommand::preview_direction_and_chain(&axis, &[], 0.3, &opening, 0.0, None);
        let texts = wires
            .iter()
            .filter(|w| w.name.starts_with("opening_chain_text_"))
            .count();
        assert!(texts > 10, "digit wires missing: {texts}");
        let one = WallOpeningCommand::digit_wires(
            "1",
            [0.0; 3],
            (1.0, 0.0),
            (0.0, 1.0),
            "t",
        );
        assert_eq!(one.len(), 2);
    }

    #[test]
    fn corner_gap_field_reads_and_sets_position() {
        use crate::command::LiveFieldValue;
        let mut cmd = WallOpeningCommand::new_window();
        cmd.wall = Some(Handle::new(5));
        // L-shaped axis: corner at distance 4.0, total length 8.0.
        *cmd.cached.borrow_mut() = Some(CachedWall {
            axis: vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)],
            thickness: 0.3,
            base_z: 0.0,
            junctions: Vec::new(),
        });
        cmd.size.width = Some(1.0);
        cmd.start_gap = Some(1.0); // opening spans 1.0..2.0, corner after it
        let gap = |c: &WallOpeningCommand| {
            let props = c.live_properties().unwrap();
            props
                .fields
                .iter()
                .find(|f| f.field_id == "opening_corner_gap")
                .map(|f| match f.value {
                    LiveFieldValue::Number(v) => v,
                    _ => f64::NAN,
                })
        };
        assert!((gap(&cmd).unwrap() - 2.0).abs() < 1e-9);
        cmd.apply_live_property("opening_corner_gap", LiveFieldValue::Number(0.5));
        let o = cmd.preview_instance(0.0);
        assert!((o.distance_along_axis - 3.0).abs() < 1e-9);
        assert!((gap(&cmd).unwrap() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn joining_walls_are_corner_references() {
        let axis = vec![(0.0, 0.0), (10.0, 0.0)];
        let others = vec![
            vec![(4.0, 0.0), (4.0, 5.0)],
            vec![(20.0, 0.0), (20.0, 5.0)],
            vec![(0.0, 0.0), (0.0, 5.0)],
        ];
        let j = WallOpeningCommand::junction_distances(&axis, &others);
        assert_eq!(j.len(), 1);
        assert!((j[0] - 4.0).abs() < 1e-9);

        let mut cmd = WallOpeningCommand::new_window();
        cmd.wall = Some(Handle::new(5));
        *cmd.cached.borrow_mut() = Some(CachedWall {
            axis,
            thickness: 0.3,
            base_z: 0.0,
            junctions: j,
        });
        assert!(cmd.has_corner());
        cmd.size.width = Some(1.0);
        cmd.start_gap = Some(6.0);
        // Opening spans 6..7; the joint at 4.0 is 2.0 away.
        assert!(cmd.set_corner_gap(0.5));
        assert!((cmd.preview_instance(0.0).distance_along_axis - 4.5 - 0.5).abs() < 1e-9);
    }

    #[test]
    fn tab_reaches_corner_gap_only_with_corners() {
        let mut cmd = WallOpeningCommand::new_window();
        cmd.wall = Some(Handle::new(5));
        *cmd.cached.borrow_mut() = Some(CachedWall {
            axis: vec![(0.0, 0.0), (10.0, 0.0)],
            thickness: 0.3,
            base_z: 0.0,
            junctions: Vec::new(),
        });
        for _ in 0..3 {
            cmd.on_dyn_tab();
        }
        assert_eq!(cmd.measure, Measure::StartGap);

        *cmd.cached.borrow_mut() = Some(CachedWall {
            axis: vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)],
            thickness: 0.3,
            base_z: 0.0,
            junctions: Vec::new(),
        });
        cmd.size.width = Some(1.0);
        cmd.start_gap = Some(1.0);
        for _ in 0..3 {
            cmd.on_dyn_tab();
        }
        assert_eq!(cmd.measure, Measure::CornerGap);
        // Typed corner gap 0.5 -> opening spans 2.5..3.5, centre 3.0.
        cmd.on_text_input("0.5");
        assert!((cmd.preview_instance(0.0).distance_along_axis - 3.0).abs() < 1e-9);
        cmd.on_dyn_tab();
        assert_eq!(cmd.measure, Measure::StartGap);
    }

    #[test]
    fn ctrl_cycles_hinge_and_swing_and_reaches_dispatch() {
        let mut cmd = WallOpeningCommand::new_window();
        cmd.wall = Some(Handle::new(5));
        let mut seen = Vec::new();
        for _ in 0..5 {
            cmd.set_ctrl(true);
            cmd.set_ctrl(false);
            seen.push((cmd.flip_hinge, cmd.flip_swing));
        }
        assert_eq!(
            seen,
            vec![(true, false), (true, true), (false, true), (false, false), (true, false)]
        );
        let CmdResult::Dispatch(cmd_line) = cmd.on_point(DVec3::new(1.0, 2.0, 0.0)) else {
            panic!("expected dispatch");
        };
        assert!(cmd_line.contains("|10|"), "{cmd_line}");
    }

    #[test]
    fn held_ctrl_toggles_only_once() {
        let mut cmd = WallOpeningCommand::new_door();
        cmd.set_ctrl(true);
        cmd.set_ctrl(true);
        assert!(cmd.flip_hinge && !cmd.flip_swing);
    }

    #[test]
    fn flipped_preview_instance_mirrors_hinge_and_swing() {
        let plain = WallOpeningCommand::new_door().preview_instance(1.0);
        let mut cmd = WallOpeningCommand::new_door();
        cmd.flip_hinge = true;
        cmd.flip_swing = true;
        let flipped = cmd.preview_instance(1.0);
        assert_ne!(plain.hinge, flipped.hinge);
        assert_ne!(plain.swing_side, flipped.swing_side);
    }
}

#[cfg(test)]
mod dimension_tests {
    use super::*;
    use crate::command::{DynamicInput, EntityPickOptions, ModifierKeys};
    use crate::command::LiveFieldValue;

    fn cmd_with_wall() -> WallOpeningCommand {
        let mut cmd = WallOpeningCommand::new_window();
        cmd.wall = Some(Handle::new(5));
        *cmd.cached.borrow_mut() = Some(CachedWall {
            axis: vec![(0.0, 0.0), (10.0, 0.0)],
            thickness: 0.3,
            base_z: 0.0,
            junctions: Vec::new(),
        });
        cmd
    }

    #[test]
    fn typed_sizes_reach_preview_and_dispatch() {
        let mut cmd = cmd_with_wall();
        cmd.apply_live_property("opening_width", LiveFieldValue::Number(2.0));
        cmd.apply_live_property("opening_height", LiveFieldValue::Number(1.5));
        cmd.apply_live_property("opening_sill", LiveFieldValue::Number(0.4));
        let o = cmd.preview_instance(5.0);
        assert_eq!((o.width, o.height, o.sill_height), (2.0, 1.5, 0.4));
        let CmdResult::Dispatch(line) = cmd.on_point(DVec3::new(5.0, 0.0, 0.0)) else {
            panic!("expected dispatch");
        };
        assert!(line.ends_with("|2;1.5;0.4"), "{line}");
    }

    #[test]
    fn start_and_end_gap_position_the_opening() {
        let mut cmd = cmd_with_wall();
        cmd.apply_live_property("opening_width", LiveFieldValue::Number(2.0));
        cmd.apply_live_property("opening_start_gap", LiveFieldValue::Number(1.0));
        assert_eq!(cmd.preview_instance(7.0).distance_along_axis, 2.0);
        cmd.apply_live_property("opening_end_gap", LiveFieldValue::Number(1.0));
        assert_eq!(cmd.preview_instance(7.0).distance_along_axis, 8.0);
        let p = cmd.effective_point(DVec3::new(3.0, 0.0, 0.0));
        assert!((p.x - 8.0).abs() < 1e-9);
    }

    #[test]
    fn opening_is_clamped_to_wall_ends() {
        let mut cmd = cmd_with_wall();
        cmd.apply_live_property("opening_width", LiveFieldValue::Number(2.0));
        assert_eq!(cmd.preview_instance(-5.0).distance_along_axis, 1.0);
        assert_eq!(cmd.preview_instance(50.0).distance_along_axis, 9.0);
        let p = cmd.effective_point(DVec3::new(99.0, 0.0, 0.0));
        assert!((p.x - 9.0).abs() < 1e-9);
    }

    #[test]
    fn shift_cycles_reference_point() {
        let mut cmd = cmd_with_wall();
        cmd.apply_live_property("opening_width", LiveFieldValue::Number(2.0));
        assert_eq!(cmd.preview_instance(5.0).distance_along_axis, 5.0);
        cmd.set_shift(true);
        cmd.set_shift(false);
        assert_eq!(cmd.preview_instance(5.0).distance_along_axis, 6.0);
        cmd.set_shift(true);
        cmd.set_shift(false);
        assert_eq!(cmd.preview_instance(5.0).distance_along_axis, 4.0);
    }

    #[test]
    fn tab_switches_measure_and_enter_applies_width() {
        let mut cmd = cmd_with_wall();
        assert!(cmd.on_dyn_tab());
        assert_eq!(cmd.measure, Measure::Width);
        let r = cmd.on_text_input("1,5");
        assert!(matches!(r, Some(CmdResult::NeedPoint)));
        assert_eq!(cmd.preview_instance(5.0).width, 1.5);
        assert!(cmd.on_dyn_tab());
        let Some(CmdResult::Dispatch(_)) = cmd.on_text_input("0,5") else {
            panic!("expected dispatch");
        };
        assert!((cmd.preview_instance(0.0).distance_along_axis - (10.0 - 0.5 - 0.75)).abs() < 1e-9);
    }

    #[test]
    fn typed_cursor_distance_dispatches_at_gap() {
        let mut cmd = cmd_with_wall();
        let Some(CmdResult::Dispatch(line)) = cmd.on_text_input("1,5") else {
            panic!("expected dispatch");
        };
        let w = cmd.preview_instance(0.0).width;
        let x: f64 = line.split('|').nth(2).unwrap().split(',').next().unwrap().parse().unwrap();
        assert!((x - (1.5 + w / 2.0)).abs() < 1e-9, "{line}");
        assert!(cmd.dyn_spec().is_some());
    }
}
