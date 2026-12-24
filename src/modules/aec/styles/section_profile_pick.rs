//! `AEC_SECTIONPROFILE_PICK` — create a section profile from a drawing
//! object: pick a closed polyline, circle or ellipse, then click the origin.

use acadrust::{EntityType, Handle};
use glam::DVec3;
use iced::Task;

use crate::app::{Message, OpenCADStudio};
use crate::command::{CadCommand, CmdResult};

const ELLIPSE_SEGMENTS: usize = 96;

/// Vertex of a profile contour: `(x, y, bulge)` relative to the origin.
pub type ContourVertex = (f64, f64, f64);

#[derive(Debug, Clone, PartialEq)]
pub enum PickError {
    Unsupported,
    Open,
    Degenerate,
}

/// Converts a drawing object into a contour relative to `origin`.
pub fn contour_from_entity(
    entity: &EntityType,
    origin: (f64, f64),
) -> Result<Vec<ContourVertex>, PickError> {
    let rel = |x: f64, y: f64| (x - origin.0, y - origin.1);
    let vertices: Vec<ContourVertex> = match entity {
        EntityType::LwPolyline(pl) => {
            if !pl.is_closed {
                return Err(PickError::Open);
            }
            let mut v: Vec<ContourVertex> = pl
                .vertices
                .iter()
                .map(|p| {
                    let (x, y) = rel(p.location.x, p.location.y);
                    (x, y, p.bulge)
                })
                .collect();
            if v.len() > 1 {
                let (a, b) = (v[0], v[v.len() - 1]);
                if (a.0 - b.0).hypot(a.1 - b.1) < 1e-9 {
                    v.pop();
                }
            }
            v
        }
        EntityType::Circle(c) => {
            let r = c.radius;
            if !(r.is_finite() && r > 0.0) {
                return Err(PickError::Degenerate);
            }
            let (cx, cy) = rel(c.center.x, c.center.y);
            vec![(cx - r, cy, 1.0), (cx + r, cy, 1.0)]
        }
        EntityType::Ellipse(e) => {
            let full = (e.end_parameter - e.start_parameter - std::f64::consts::TAU).abs() < 1e-6;
            if !full {
                return Err(PickError::Open);
            }
            let (cx, cy) = rel(e.center.x, e.center.y);
            let (ax, ay) = (e.major_axis.x, e.major_axis.y);
            let major = ax.hypot(ay);
            if !(major.is_finite() && major > 0.0) || !(e.minor_axis_ratio > 0.0) {
                return Err(PickError::Degenerate);
            }
            let (ux, uy) = (ax / major, ay / major);
            let minor = major * e.minor_axis_ratio;
            (0..ELLIPSE_SEGMENTS)
                .map(|i| {
                    let t = std::f64::consts::TAU * i as f64 / ELLIPSE_SEGMENTS as f64;
                    let (a, b) = (major * t.cos(), minor * t.sin());
                    (cx + a * ux - b * uy, cy + a * uy + b * ux, 0.0)
                })
                .collect()
        }
        _ => return Err(PickError::Unsupported),
    };
    let profile = crate::app::aec::engine::section_profile::SectionProfile::new(
        "pick",
        "pick",
        crate::app::aec::engine::section_profile::SectionShape::Contour {
            vertices: vertices.clone(),
        },
    );
    if profile.is_valid() {
        Ok(vertices)
    } else {
        Err(PickError::Degenerate)
    }
}

pub struct SectionProfilePickCommand {
    picked: Option<Handle>,
}

impl SectionProfilePickCommand {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self { picked: None }
    }
}

impl CadCommand for SectionProfilePickCommand {
    fn name(&self) -> &'static str {
        "AEC_SECTIONPROFILE_PICK"
    }

    fn prompt(&self) -> String {
        if self.picked.is_none() {
            crate::tr!("aec", "section-profile-pick-object")
        } else {
            crate::tr!("aec", "section-profile-pick-origin")
        }
    }

    fn needs_entity_pick(&self) -> bool {
        self.picked.is_none()
    }

    fn on_entity_pick(&mut self, handle: Handle, _pt: DVec3) -> CmdResult {
        if handle.is_null() {
            return CmdResult::NeedPoint;
        }
        self.picked = Some(handle);
        CmdResult::NeedPoint
    }

    fn on_point(&mut self, pt: DVec3) -> CmdResult {
        match self.picked {
            Some(h) => CmdResult::Dispatch(format!(
                "AEC_SECTIONPROFILE_PICK_DO {}|{}|{}",
                h.value(),
                pt.x,
                pt.y
            )),
            None => CmdResult::NeedPoint,
        }
    }

    fn on_enter(&mut self) -> CmdResult {
        CmdResult::Cancel
    }
}

inventory::submit!(crate::command::CommandRegistration {
    names: &["AEC_SECTIONPROFILE_PICK"]
});

impl OpenCADStudio {
    /// `AEC_SECTIONPROFILE_PICK_DO handle|x|y` — stores the contour as the
    /// profile in edit and reopens the profile manager.
    pub(crate) fn aec_section_profile_pick_do(&mut self, tab: usize, args: &str) -> Task<Message> {
        let parts: Vec<&str> = args.split('|').collect();
        let parsed = (parts.len() == 3)
            .then(|| {
                Some((
                    parts[0].parse::<u64>().ok()?,
                    parts[1].parse::<f64>().ok()?,
                    parts[2].parse::<f64>().ok()?,
                ))
            })
            .flatten();
        let Some((raw, x, y)) = parsed else {
            self.command_line
                .push_error(crate::t!("AEC_SECTIONPROFILE_PICK: malformed arguments.").as_ref());
            return Task::none();
        };
        let result = match self.tabs[tab].scene.session.document.get_entity(Handle::new(raw)) {
            Some(entity) => contour_from_entity(entity, (x, y)),
            None => Err(PickError::Unsupported),
        };
        match result {
            Ok(vertices) => {
                self.aec_refresh_combined_style_library();
                let styles = &mut self.aec.styles;
                styles.node = crate::app::aec::ui::style_manager::StylesNode::Profiles;
                styles.section_profile_selected = None;
                styles.section_profile_editing_id = None;
                styles.section_profile_form_open = true;
                styles.section_profile_contour = Some(vertices);
                if styles.section_profile_name.trim().is_empty() {
                    styles.section_profile_name = "Contour".into();
                }
                self.active_modal =
                    Some(crate::app::aec::ui::modal(crate::app::AecModalKind::Styles));
                self.command_line
                    .push_info(crate::t!("Profile taken from drawing object.").as_ref());
            }
            Err(PickError::Open) => self.command_line.push_error(
                crate::t!("Select a closed polyline, circle or full ellipse.").as_ref(),
            ),
            Err(PickError::Degenerate) => self
                .command_line
                .push_error(crate::t!("The selected contour is degenerate.").as_ref()),
            Err(PickError::Unsupported) => self.command_line.push_error(
                crate::t!("Select a closed polyline, circle or full ellipse.").as_ref(),
            ),
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acadrust::entities::{Circle, Ellipse, LwPolyline, LwVertex};
    use acadrust::types::{Vector2, Vector3};

    fn poly(closed: bool, pts: &[(f64, f64, f64)]) -> EntityType {
        let mut pl = LwPolyline::new();
        pl.is_closed = closed;
        for &(x, y, b) in pts {
            let mut v = LwVertex::new(Vector2::new(x, y));
            v.bulge = b;
            pl.add_vertex(v);
        }
        EntityType::LwPolyline(pl)
    }

    #[test]
    fn polyline_keeps_bulges_and_is_relative_to_origin() {
        let e = poly(true, &[(10.0, 5.0, 0.0), (10.07, 5.0, 0.5), (10.07, 5.04, 0.0)]);
        let c = contour_from_entity(&e, (10.0, 5.0)).unwrap();
        assert_eq!(c.len(), 3);
        assert!((c[1].0 - 0.07).abs() < 1e-9 && c[1].2 == 0.5);
        assert!(c[0].0.abs() < 1e-12 && c[0].1.abs() < 1e-12);
    }

    #[test]
    fn open_polyline_is_rejected() {
        let e = poly(false, &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0)]);
        assert_eq!(contour_from_entity(&e, (0.0, 0.0)), Err(PickError::Open));
    }

    #[test]
    fn circle_becomes_two_exact_arcs() {
        let mut c = Circle::new();
        c.center = Vector3::new(1.0, 1.0, 0.0);
        c.radius = 0.02;
        let v = contour_from_entity(&EntityType::Circle(c), (1.0, 1.0)).unwrap();
        assert_eq!(v, vec![(-0.02, 0.0, 1.0), (0.02, 0.0, 1.0)]);
    }

    #[test]
    fn pick_do_reopens_manager_with_contour_and_saves_it() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let mut c = Circle::new();
        c.center = Vector3::new(5.0, 5.0, 0.0);
        c.radius = 0.02;
        let h = app.tabs[0].scene.add_entity(EntityType::Circle(c));
        let _ = app.aec_section_profile_pick_do(0, &format!("{}|5|5", h.value()));
        assert!(matches!(
            crate::app::aec::ui::open_modal(app.active_modal.clone()),
            Some(crate::app::AecModalKind::Styles)
        ));
        assert!(app.aec.styles.section_profile_form_open);
        assert_eq!(
            app.aec.styles.section_profile_contour,
            Some(vec![(-0.02, 0.0, 1.0), (0.02, 0.0, 1.0)])
        );
        let _ = app.aec_section_profile_save();
        let id = app
            .aec
            .styles
            .section_profile_selected
            .clone()
            .expect("saved");
        assert!(app
            .aec
            .aec_style_library
            .as_ref()
            .and_then(|l| l.find_section_profile(&id))
            .is_some());
    }

    #[test]
    fn full_ellipse_is_taken_partial_is_rejected() {
        let mut e = Ellipse::default();
        e.major_axis = Vector3::new(0.04, 0.0, 0.0);
        e.minor_axis_ratio = 0.5;
        e.start_parameter = 0.0;
        e.end_parameter = std::f64::consts::TAU;
        assert!(contour_from_entity(&EntityType::Ellipse(e.clone()), (0.0, 0.0)).is_ok());
        e.end_parameter = std::f64::consts::PI;
        assert_eq!(
            contour_from_entity(&EntityType::Ellipse(e), (0.0, 0.0)),
            Err(PickError::Open)
        );
    }
}
