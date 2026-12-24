//! Viewport context-menu rows that belong to AEC (wall join/extend and
//! junction join-overrides). Core's `ui::popup::context_menu` stays generic;
//! this module is the only place those rows are assembled.

use acadrust::Handle;

use crate::app::aec::engine::join::JoinOverrideStyle;
use crate::t;
use ocs_base::hooks::{MenuHookAction, MenuHookItem, MenuHookRow, MenuHookRows};

/// Snapshot of AEC-only inputs for the idle (or exclusive) context menu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AecMenuSnapshot {
    pub only_walls: bool,
    pub junction: Option<(Handle, usize)>,
    pub exclusive: AecMenuExclusive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AecMenuExclusive {
    #[default]
    None,
    JunctionOnly,
    LayerPairStyle,
    OpeningGrip(Handle, usize),
    WallBaseGrip(Handle),
    SlabBottomGrip(Handle),
}

/// Small action set so Core's `MenuAction` can stay `PartialEq` without
/// deriving it on the whole `AecMessage` enum.
#[derive(Clone, Debug, PartialEq)]
pub enum AecMenuAction {
    JunctionStyle(JoinOverrideStyle),
    JunctionReset,
    LayerPairStyle(JoinOverrideStyle),
    LayerPairCancel,
    LayerPairPickStart(Handle, usize),
    LayerGapPickStart(Handle, usize),
    JunctionEditorOpen(Handle, usize),
    PropGeomChoice {
        field: &'static str,
        value: String,
    },
    OpeningMove(Handle, usize),
    OpeningResize(Handle, usize),
    OpeningFlipHinge(Handle),
    OpeningFlipSwing(Handle),
    OpeningSetStyle(Handle, String),
    OpeningSetSill(Handle, f64),
    WallBaseOffsetPrompt(Handle),
    WallTopMove(Handle),
    WallSetElevation(Handle, f64),
    WallSetStyle(Handle, String),
    SlabThicknessPrompt(Handle),
    SlabTopMove(Handle),
    SlabSetElevation(Handle, f64),
    SlabSetStyle(Handle, String),
}

impl AecMenuAction {
    pub fn to_message(self) -> crate::app::Message {
        use crate::app::{AecMessage, Message};
        match self {
            Self::JunctionStyle(style) => {
                crate::app::aec::msg(AecMessage::WallJunctionOverrideSetStyle(style))
            }
            Self::JunctionReset => crate::app::aec::msg(AecMessage::WallJunctionOverrideReset),
            Self::LayerPairStyle(style) => {
                crate::app::aec::msg(AecMessage::AecJunctionLayerPairSetStyle(style))
            }
            Self::LayerPairCancel => crate::app::aec::msg(AecMessage::AecJunctionLayerPairPickCancel),
            Self::LayerPairPickStart(h, i) => {
                crate::app::aec::msg(AecMessage::AecJunctionLayerPairPickStart(h, i))
            }
            Self::LayerGapPickStart(h, i) => {
                crate::app::aec::msg(AecMessage::AecJunctionLayerGapPickStart(h, i))
            }
            Self::JunctionEditorOpen(h, i) => {
                crate::app::aec::msg(AecMessage::AecJunctionEditorOpen(h, i))
            }
            Self::PropGeomChoice { field, value } => {
                Message::Prop(crate::ui::properties::PropMsg::GeomChoiceChanged { field, value })
            }
            Self::OpeningMove(h, gid) => crate::app::aec::msg(AecMessage::AecOpeningGripMove(h, gid)),
            Self::OpeningResize(h, gid) => crate::app::aec::msg(AecMessage::AecOpeningGripResize(h, gid)),
            Self::OpeningFlipHinge(h) => crate::app::aec::msg(AecMessage::AecOpeningGripFlipHinge(h)),
            Self::OpeningFlipSwing(h) => crate::app::aec::msg(AecMessage::AecOpeningGripFlipSwing(h)),
            Self::OpeningSetStyle(h, s) => crate::app::aec::msg(AecMessage::AecOpeningGripSetStyle(h, s)),
            Self::OpeningSetSill(h, v) => crate::app::aec::msg(AecMessage::AecOpeningGripSetSill(h, v)),
            Self::WallBaseOffsetPrompt(h) => crate::app::aec::msg(AecMessage::AecWallBaseOffsetPrompt(h)),
            Self::WallTopMove(h) => crate::app::aec::msg(AecMessage::AecWallTopMove(h)),
            Self::WallSetElevation(h, z) => crate::app::aec::msg(AecMessage::AecWallSetElevation(h, z)),
            Self::WallSetStyle(h, s) => crate::app::aec::msg(AecMessage::AecWallSetStyle(h, s)),
            Self::SlabThicknessPrompt(h) => crate::app::aec::msg(AecMessage::AecSlabThicknessPrompt(h)),
            Self::SlabTopMove(h) => crate::app::aec::msg(AecMessage::AecSlabTopMove(h)),
            Self::SlabSetElevation(h, z) => crate::app::aec::msg(AecMessage::AecSlabSetElevation(h, z)),
            Self::SlabSetStyle(h, s) => crate::app::aec::msg(AecMessage::AecSlabSetStyle(h, s)),
        }
    }
}

fn item(label: String, action: AecMenuAction) -> MenuHookItem {
    MenuHookItem {
        label,
        action: MenuHookAction::Hook(action.to_id()),
    }
}

fn command_item(label: String, command: &str) -> MenuHookRow {
    MenuHookRow::Item(MenuHookItem {
        label,
        action: MenuHookAction::Command(command.into()),
    })
}

fn join_style_items(layer_pair: bool) -> Vec<MenuHookItem> {
    let map = |style: JoinOverrideStyle| {
        if layer_pair {
            AecMenuAction::LayerPairStyle(style)
        } else {
            AecMenuAction::JunctionStyle(style)
        }
    };
    vec![
        item(t!("Miter").into_owned(), map(JoinOverrideStyle::Miter)),
        item(t!("Butt").into_owned(), map(JoinOverrideStyle::Butt)),
        item(
            t!("Nähere Kante").into_owned(),
            map(JoinOverrideStyle::NearFace),
        ),
        item(
            t!("Entferntere Kante").into_owned(),
            map(JoinOverrideStyle::FarFace),
        ),
    ]
}

/// Full-menu replacement (junction-only dropdown / layer-pair style pick).
pub fn exclusive_rows(snap: &AecMenuSnapshot) -> Option<Vec<MenuHookRow>> {
    match snap.exclusive {
        AecMenuExclusive::None => None,
        AecMenuExclusive::LayerPairStyle => {
            let mut rows: Vec<MenuHookRow> = join_style_items(true)
                .into_iter()
                .map(MenuHookRow::Item)
                .collect();
            rows.push(MenuHookRow::Item(item(
                t!("Abbrechen").into_owned(),
                AecMenuAction::LayerPairCancel,
            )));
            Some(rows)
        }
        AecMenuExclusive::JunctionOnly => {
            let mut rows: Vec<MenuHookRow> = join_style_items(false)
                .into_iter()
                .map(MenuHookRow::Item)
                .collect();
            rows.push(MenuHookRow::Item(item(
                t!("Automatisch (zurücksetzen)").into_owned(),
                AecMenuAction::JunctionReset,
            )));
            if let Some((axis_handle, end_index)) = snap.junction {
                rows.extend(junction_detail_items(axis_handle, end_index).into_iter().map(MenuHookRow::Item));
            }
            Some(rows)
        }
        AecMenuExclusive::OpeningGrip(derived_handle, grip_id) => {
            let mut rows = Vec::new();
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-opening-move"),
                AecMenuAction::OpeningMove(derived_handle, grip_id),
            )));
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-opening-resize"),
                AecMenuAction::OpeningResize(derived_handle, grip_id),
            )));
            rows.push(MenuHookRow::Separator);
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-opening-flip-hinge"),
                AecMenuAction::OpeningFlipHinge(derived_handle),
            )));
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-opening-flip-swing"),
                AecMenuAction::OpeningFlipSwing(derived_handle),
            )));
            rows.push(MenuHookRow::Separator);

            let style_lib = crate::app::aec::engine::project::resolve_style_library(None);
            let style_items: Vec<MenuHookItem> = style_lib
                .opening_styles
                .iter()
                .map(|st| {
                    item(
                        st.style.name.clone(),
                        AecMenuAction::OpeningSetStyle(derived_handle, st.style.id.clone()),
                    )
                })
                .collect();
            if !style_items.is_empty() {
                rows.push(MenuHookRow::Submenu {
                    id: "aec.opening.style".into(),
                    label: crate::tr!("aec", "menu-change-style"),
                    items: style_items,
                });
            }

            let sills = [0.0, 0.75, 0.80, 0.90, 1.00, 1.10];
            let sill_items: Vec<MenuHookItem> = sills
                .iter()
                .map(|&s| {
                    item(
                        format!("{:.2} m", s),
                        AecMenuAction::OpeningSetSill(derived_handle, s),
                    )
                })
                .collect();
            rows.push(MenuHookRow::Submenu {
                id: "aec.opening.sill".into(),
                label: crate::tr!("aec", "menu-opening-sill"),
                items: sill_items,
            });

            Some(rows)
        }
        AecMenuExclusive::WallBaseGrip(derived_handle) => {
            let mut rows = Vec::new();
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-wall-base-offset"),
                AecMenuAction::WallBaseOffsetPrompt(derived_handle),
            )));
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-wall-top-move"),
                AecMenuAction::WallTopMove(derived_handle),
            )));
            rows.push(MenuHookRow::Separator);

            let levels = [-2.80, 0.00, 2.80, 5.60];
            let level_items: Vec<MenuHookItem> = levels
                .iter()
                .map(|&z| {
                    item(
                        format!("{:.2} m", z),
                        AecMenuAction::WallSetElevation(derived_handle, z),
                    )
                })
                .collect();
            rows.push(MenuHookRow::Submenu {
                id: "aec.wall.plane".into(),
                label: crate::tr!("aec", "menu-assign-plane"),
                items: level_items,
            });

            let style_lib = crate::app::aec::engine::project::resolve_style_library(None);
            let style_items: Vec<MenuHookItem> = style_lib
                .wall_styles
                .iter()
                .map(|st| {
                    item(
                        st.style.name.clone(),
                        AecMenuAction::WallSetStyle(derived_handle, st.style.id.clone()),
                    )
                })
                .collect();
            if !style_items.is_empty() {
                rows.push(MenuHookRow::Submenu {
                    id: "aec.wall.style".into(),
                    label: crate::tr!("aec", "menu-wall-style"),
                    items: style_items,
                });
            }

            Some(rows)
        }
        AecMenuExclusive::SlabBottomGrip(derived_handle) => {
            let mut rows = Vec::new();
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-slab-thickness"),
                AecMenuAction::SlabThicknessPrompt(derived_handle),
            )));
            rows.push(MenuHookRow::Item(item(
                crate::tr!("aec", "menu-slab-top-move"),
                AecMenuAction::SlabTopMove(derived_handle),
            )));
            rows.push(MenuHookRow::Separator);

            let levels = [0.00, 2.80, 5.60];
            let level_items: Vec<MenuHookItem> = levels
                .iter()
                .map(|&z| {
                    item(
                        format!("{:.2} m", z),
                        AecMenuAction::SlabSetElevation(derived_handle, z),
                    )
                })
                .collect();
            rows.push(MenuHookRow::Submenu {
                id: "aec.slab.plane".into(),
                label: crate::tr!("aec", "menu-assign-plane"),
                items: level_items,
            });

            let style_lib = crate::app::aec::engine::project::resolve_style_library(None);
            let style_items: Vec<MenuHookItem> = style_lib
                .slab_styles
                .iter()
                .map(|st| {
                    item(
                        st.style.name.clone(),
                        AecMenuAction::SlabSetStyle(derived_handle, st.style.id.clone()),
                    )
                })
                .collect();
            if !style_items.is_empty() {
                rows.push(MenuHookRow::Submenu {
                    id: "aec.slab.style".into(),
                    label: crate::tr!("aec", "menu-slab-style"),
                    items: style_items,
                });
            }

            Some(rows)
        }
    }
}

pub fn derived_view_dropdown_menu(scene: &crate::scene::Scene, handle: Handle, _grip_id: usize) -> Option<AecMenuExclusive> {
    let ent = scene.session.document.get_entity(handle)?;
    let meta = crate::app::aec::engine::views::carrier::read_derived_primitive_metadata(ent)?;
    let feat = meta.feature?;
    match feat {
        crate::app::aec::engine::views::provenance::FeatureKey::OpeningLeftJamb
        | crate::app::aec::engine::views::provenance::FeatureKey::OpeningRightJamb => {
            Some(AecMenuExclusive::OpeningGrip(handle, crate::app::aec::properties::DERIVED_VIEW_GRIP_BASE))
        }
        crate::app::aec::engine::views::provenance::FeatureKey::WallBase => {
            None
        }
        crate::app::aec::engine::views::provenance::FeatureKey::SlabBottom => {
            Some(AecMenuExclusive::SlabBottomGrip(handle))
        }
        _ => None,
    }
}

pub fn derived_primitive_context_menu(scene: &crate::scene::Scene, handle: Handle) -> Option<AecMenuExclusive> {
    derived_view_dropdown_menu(scene, handle, crate::app::aec::properties::DERIVED_VIEW_DROPDOWN_GRIP_BASE)
}

/// Builds the AEC part of the idle/exclusive viewport context menu.
/// Core only passes its inputs and uses the result.
pub fn menu_snapshot(
    state: &crate::app::aec::state::AecState,
    scene: &crate::scene::Scene,
    junction: Option<(Handle, usize)>,
    junction_menu_only: bool,
) -> AecMenuSnapshot {
    use crate::app::aec::properties as props;
    let exclusive = if let Some(ex) = state.aec_active_grip_menu {
        ex
    } else if scene.session.selection_set.selected.len() == 1 {
        let h = *scene.session.selection_set.selected.iter().next().unwrap();
        let resolved = props::resolve_aec_package(scene, h);
        let ent = scene.session.document.get_entity(resolved);
        if ent
            .and_then(|e| crate::app::aec::engine::opening_xdata::opening_from_entity(e, resolved))
            .is_some()
        {
            AecMenuExclusive::OpeningGrip(resolved, 0)
        } else if let Some(ex) = derived_primitive_context_menu(scene, h) {
            ex
        } else if ent.is_some_and(props::slab_from_entity) {
            AecMenuExclusive::SlabBottomGrip(resolved)
        } else {
            AecMenuExclusive::None
        }
    } else if state
        .aec_layer_pair_draw
        .as_ref()
        .is_some_and(|p| p.awaiting_style)
    {
        AecMenuExclusive::LayerPairStyle
    } else if junction_menu_only {
        AecMenuExclusive::JunctionOnly
    } else {
        AecMenuExclusive::None
    };
    AecMenuSnapshot {
        only_walls: props::selection_is_all_walls(scene, scene.session.selection_set.selected.iter().copied()),
        junction,
        exclusive,
    }
}

/// Exclusive context menu opened by an AEC dropdown grip, if `grip_id`
/// belongs to AEC.
pub fn grip_dropdown_exclusive(
    scene: &crate::scene::Scene,
    handle: Handle,
    grip_id: usize,
) -> Option<AecMenuExclusive> {
    use crate::app::aec::engine::{opening_display, slab_package, wall_package};
    use crate::app::aec::properties as props;
    if (props::DERIVED_VIEW_DROPDOWN_GRIP_BASE..props::DERIVED_VIEW_DROPDOWN_GRIP_BASE + 100)
        .contains(&grip_id)
    {
        if let Some(ex) = derived_view_dropdown_menu(scene, handle, grip_id) {
            return Some(ex);
        }
    }
    if grip_id == props::OPENING_DROPDOWN_GRIP_ID {
        let owner = opening_display::opening_owner_if_any(scene, handle).unwrap_or(handle);
        return Some(AecMenuExclusive::OpeningGrip(owner, 0));
    }
    if grip_id == props::WALL_BASE_DROPDOWN_GRIP_ID {
        return Some(AecMenuExclusive::WallBaseGrip(
            wall_package::resolve_wall_package(scene, handle),
        ));
    }
    if grip_id == props::SLAB_BOTTOM_DROPDOWN_GRIP_ID {
        return Some(AecMenuExclusive::SlabBottomGrip(
            slab_package::resolve_slab_package(scene, handle),
        ));
    }
    None
}

/// Wall junction (axis handle, end index) anchored by the hovered grip.
pub fn junction_from_grip_hover(
    scene: &crate::scene::Scene,
    handle: Handle,
    grip_id: usize,
) -> Option<(Handle, usize)> {
    let axis = crate::app::aec::engine::wall_package::resolve_wall_package(scene, handle);
    let vertices = crate::app::aec::engine::xdata::get_wall_vertices(scene, axis);
    if vertices.len() < 2 {
        return None;
    }
    if let Some(end) =
        crate::app::aec::engine::junction_pick::wall_junction_end_from_dropdown_grip(grip_id)
    {
        Some((axis, end))
    } else if grip_id == 0 {
        Some((axis, 0usize))
    } else if grip_id == vertices.len() - 1 {
        Some((axis, 1usize))
    } else {
        None
    }
}

/// Exclusive menu to open for a right-click on the hovered grip.
pub fn hover_grip_exclusive(
    scene: &crate::scene::Scene,
    handle: Handle,
    grip_id: usize,
) -> Option<AecMenuExclusive> {
    use crate::app::aec::engine::opening_display;
    use crate::app::aec::properties as props;
    let opening_owner = opening_display::opening_owner_if_any(scene, handle);
    if grip_id == props::OPENING_DROPDOWN_GRIP_ID || (grip_id <= 4 && opening_owner.is_some()) {
        return Some(AecMenuExclusive::OpeningGrip(
            opening_owner.unwrap_or(handle),
            grip_id,
        ));
    }
    if (props::DERIVED_VIEW_DROPDOWN_GRIP_BASE..props::DERIVED_VIEW_DROPDOWN_GRIP_BASE + 100)
        .contains(&grip_id)
    {
        return derived_view_dropdown_menu(scene, handle, grip_id);
    }
    grip_dropdown_exclusive(scene, handle, grip_id)
}

fn junction_detail_items(axis_handle: Handle, end_index: usize) -> Vec<MenuHookItem> {
    vec![
        item(
            t!("Schichtverbindung in Zeichnung...").into_owned(),
            AecMenuAction::LayerPairPickStart(axis_handle, end_index),
        ),
        item(
            t!("Schichtunterbrechung in Zeichnung...").into_owned(),
            AecMenuAction::LayerGapPickStart(axis_handle, end_index),
        ),
        item(
            t!("Detailansicht...").into_owned(),
            AecMenuAction::JunctionEditorOpen(axis_handle, end_index),
        ),
    ]
}

/// Extra idle-menu rows: wall tools after Draw Order, junction submenu at end.
pub fn idle_hook_rows(snap: &AecMenuSnapshot) -> (Vec<MenuHookRow>, Vec<MenuHookRow>) {
    let mut before_isolate = Vec::new();
    let mut trailing = Vec::new();
    if snap.only_walls {
        let just = |label: String, value: &str| {
            item(
                label,
                AecMenuAction::PropGeomChoice {
                    field: "wall_justification",
                    value: value.into(),
                },
            )
        };
        before_isolate = vec![
            command_item(t!("Join Walls").into_owned(), "AEC_WALLJOIN"),
            command_item(t!("Extend Wall").into_owned(), "AEC_WALLEXTEND"),
            command_item(t!("Reverse Direction").into_owned(), "AEC_WALLREVERSE"),
            command_item(t!("Add Window").into_owned(), "AEC_WINDOW"),
            command_item(t!("Add Door").into_owned(), "AEC_DOOR"),
            command_item(t!("Add Opening").into_owned(), "AEC_OPENING"),
            MenuHookRow::Submenu {
                id: "aec.wall.justification".into(),
                label: t!("Change Justification").into_owned(),
                items: vec![
                    just(t!("Interior").into_owned(), "Interior"),
                    just(t!("Center").into_owned(), "Center"),
                    just(t!("Exterior").into_owned(), "Exterior"),
                ],
            },
            MenuHookRow::Separator,
        ];
    }
    if snap.junction.is_some() && snap.exclusive == AecMenuExclusive::None {
        let mut items = join_style_items(false);
        items.push(item(
            t!("Automatisch (zurücksetzen)").into_owned(),
            AecMenuAction::JunctionReset,
        ));
        if let Some((h, i)) = snap.junction {
            items.extend(junction_detail_items(h, i));
        }
        trailing.push(MenuHookRow::Separator);
        trailing.push(MenuHookRow::Submenu {
            id: "aec.wall.junction".into(),
            label: t!("Wandverbindung").into_owned(),
            items,
        });
    }
    (before_isolate, trailing)
}

/// Neutral menu rows for the core's context menu.
pub fn menu_hook_rows(
    state: &crate::app::aec::state::AecState,
    scene: &crate::scene::Scene,
    junction: Option<(Handle, usize)>,
    junction_menu_only: bool,
) -> MenuHookRows {
    let snap = menu_snapshot(state, scene, junction, junction_menu_only);
    let (before_isolate, trailing) = idle_hook_rows(&snap);
    MenuHookRows {
        exclusive: exclusive_rows(&snap),
        before_isolate,
        trailing,
    }
}

fn style_id(style: JoinOverrideStyle) -> &'static str {
    match style {
        JoinOverrideStyle::Miter => "miter",
        JoinOverrideStyle::Butt => "butt",
        JoinOverrideStyle::OuterFace => "outer",
        JoinOverrideStyle::NearFace => "near",
        JoinOverrideStyle::FarFace => "far",
        JoinOverrideStyle::NoExtend => "noextend",
    }
}

fn style_from_id(id: &str) -> Option<JoinOverrideStyle> {
    Some(match id {
        "miter" => JoinOverrideStyle::Miter,
        "butt" => JoinOverrideStyle::Butt,
        "outer" => JoinOverrideStyle::OuterFace,
        "near" => JoinOverrideStyle::NearFace,
        "far" => JoinOverrideStyle::FarFace,
        "noextend" => JoinOverrideStyle::NoExtend,
        _ => return None,
    })
}

impl AecMenuAction {
    /// Text id carried through the core menu (`aec.<name>:<args>`).
    pub fn to_id(&self) -> String {
        let h = |h: &Handle| h.value();
        match self {
            Self::JunctionStyle(s) => format!("aec.junction.style:{}", style_id(*s)),
            Self::JunctionReset => "aec.junction.reset".into(),
            Self::LayerPairStyle(s) => format!("aec.pair.style:{}", style_id(*s)),
            Self::LayerPairCancel => "aec.pair.cancel".into(),
            Self::LayerPairPickStart(a, i) => format!("aec.pair.pick:{}:{i}", h(a)),
            Self::LayerGapPickStart(a, i) => format!("aec.pair.gap:{}:{i}", h(a)),
            Self::JunctionEditorOpen(a, i) => format!("aec.junction.editor:{}:{i}", h(a)),
            Self::PropGeomChoice { field, value } => format!("aec.prop:{field}:{value}"),
            Self::OpeningMove(a, g) => format!("aec.opening.move:{}:{g}", h(a)),
            Self::OpeningResize(a, g) => format!("aec.opening.resize:{}:{g}", h(a)),
            Self::OpeningFlipHinge(a) => format!("aec.opening.hinge:{}", h(a)),
            Self::OpeningFlipSwing(a) => format!("aec.opening.swing:{}", h(a)),
            Self::OpeningSetStyle(a, s) => format!("aec.opening.setstyle:{}:{s}", h(a)),
            Self::OpeningSetSill(a, v) => format!("aec.opening.setsill:{}:{v}", h(a)),
            Self::WallBaseOffsetPrompt(a) => format!("aec.wall.baseoffset:{}", h(a)),
            Self::WallTopMove(a) => format!("aec.wall.topmove:{}", h(a)),
            Self::WallSetElevation(a, v) => format!("aec.wall.setelev:{}:{v}", h(a)),
            Self::WallSetStyle(a, s) => format!("aec.wall.setstyle:{}:{s}", h(a)),
            Self::SlabThicknessPrompt(a) => format!("aec.slab.thickness:{}", h(a)),
            Self::SlabTopMove(a) => format!("aec.slab.topmove:{}", h(a)),
            Self::SlabSetElevation(a, v) => format!("aec.slab.setelev:{}:{v}", h(a)),
            Self::SlabSetStyle(a, s) => format!("aec.slab.setstyle:{}:{s}", h(a)),
        }
    }

    /// Inverse of [`Self::to_id`]; `None` for ids that are not AEC's.
    pub fn from_id(id: &str) -> Option<Self> {
        let (name, args) = id.split_once(':').unwrap_or((id, ""));
        let handle = |s: &str| s.parse::<u64>().ok().map(Handle::new);
        // `<handle>:<rest>` where rest keeps any further colons.
        let hr = || {
            let (a, r) = args.split_once(':')?;
            Some((handle(a)?, r))
        };
        let hi = || {
            let (a, r) = hr()?;
            Some((a, r.parse::<usize>().ok()?))
        };
        let hf = || {
            let (a, r) = hr()?;
            Some((a, r.parse::<f64>().ok()?))
        };
        Some(match name {
            "aec.junction.style" => Self::JunctionStyle(style_from_id(args)?),
            "aec.junction.reset" => Self::JunctionReset,
            "aec.pair.style" => Self::LayerPairStyle(style_from_id(args)?),
            "aec.pair.cancel" => Self::LayerPairCancel,
            "aec.pair.pick" => {
                let (a, i) = hi()?;
                Self::LayerPairPickStart(a, i)
            }
            "aec.pair.gap" => {
                let (a, i) = hi()?;
                Self::LayerGapPickStart(a, i)
            }
            "aec.junction.editor" => {
                let (a, i) = hi()?;
                Self::JunctionEditorOpen(a, i)
            }
            "aec.prop" => {
                let (field, value) = args.split_once(':')?;
                let field = match field {
                    "wall_justification" => "wall_justification",
                    _ => return None,
                };
                Self::PropGeomChoice {
                    field,
                    value: value.into(),
                }
            }
            "aec.opening.move" => {
                let (a, g) = hi()?;
                Self::OpeningMove(a, g)
            }
            "aec.opening.resize" => {
                let (a, g) = hi()?;
                Self::OpeningResize(a, g)
            }
            "aec.opening.hinge" => Self::OpeningFlipHinge(handle(args)?),
            "aec.opening.swing" => Self::OpeningFlipSwing(handle(args)?),
            "aec.opening.setstyle" => {
                let (a, r) = hr()?;
                Self::OpeningSetStyle(a, r.into())
            }
            "aec.opening.setsill" => {
                let (a, v) = hf()?;
                Self::OpeningSetSill(a, v)
            }
            "aec.wall.baseoffset" => Self::WallBaseOffsetPrompt(handle(args)?),
            "aec.wall.topmove" => Self::WallTopMove(handle(args)?),
            "aec.wall.setelev" => {
                let (a, v) = hf()?;
                Self::WallSetElevation(a, v)
            }
            "aec.wall.setstyle" => {
                let (a, r) = hr()?;
                Self::WallSetStyle(a, r.into())
            }
            "aec.slab.thickness" => Self::SlabThicknessPrompt(handle(args)?),
            "aec.slab.topmove" => Self::SlabTopMove(handle(args)?),
            "aec.slab.setelev" => {
                let (a, v) = hf()?;
                Self::SlabSetElevation(a, v)
            }
            "aec.slab.setstyle" => {
                let (a, r) = hr()?;
                Self::SlabSetStyle(a, r.into())
            }
            _ => return None,
        })
    }
}

fn resolve_menu_action(id: &str) -> Option<Box<dyn std::any::Any>> {
    let msg = AecMenuAction::from_id(id)?.to_message();
    Some(Box::new(msg))
}

inventory::submit! {
    ocs_base::hooks::MenuActionHook { resolve: resolve_menu_action }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn act(a: &MenuHookAction) -> Option<AecMenuAction> {
        match a {
            MenuHookAction::Hook(id) => AecMenuAction::from_id(id),
            _ => None,
        }
    }

    #[test]
    fn exclusive_layer_pair_is_style_only() {
        let snap = AecMenuSnapshot {
            exclusive: AecMenuExclusive::LayerPairStyle,
            ..AecMenuSnapshot::default()
        };
        let rows = exclusive_rows(&snap).expect("rows");
        assert!(rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::LayerPairCancel))
        )));
        assert!(!rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::JunctionReset))
        )));
    }

    #[test]
    fn exclusive_opening_grip_menu_rows() {
        let snap = AecMenuSnapshot {
            exclusive: AecMenuExclusive::OpeningGrip(Handle::new(100), 50_000),
            ..AecMenuSnapshot::default()
        };
        let rows = exclusive_rows(&snap).expect("rows");
        assert!(rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::OpeningMove(..)))
        )));
        assert!(rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::OpeningResize(..)))
        )));
        assert!(rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::OpeningFlipHinge(..)))
        )));
        assert!(rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::OpeningFlipSwing(..)))
        )));
        assert!(rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Submenu { id, .. } if id == "aec.opening.sill"
        )));
    }

    #[test]
    fn exclusive_wall_base_and_slab_bottom_rows() {
        let wall_snap = AecMenuSnapshot {
            exclusive: AecMenuExclusive::WallBaseGrip(Handle::new(200)),
            ..AecMenuSnapshot::default()
        };
        let wall_rows = exclusive_rows(&wall_snap).expect("wall rows");
        assert!(wall_rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::WallBaseOffsetPrompt(..)))
        )));
        assert!(wall_rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::WallTopMove(..)))
        )));
        assert!(wall_rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Submenu { id, .. } if id == "aec.wall.plane"
        )));

        let slab_snap = AecMenuSnapshot {
            exclusive: AecMenuExclusive::SlabBottomGrip(Handle::new(300)),
            ..AecMenuSnapshot::default()
        };
        let slab_rows = exclusive_rows(&slab_snap).expect("slab rows");
        assert!(slab_rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::SlabThicknessPrompt(..)))
        )));
        assert!(slab_rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Item(i) if matches!(act(&i.action), Some(AecMenuAction::SlabTopMove(..)))
        )));
        assert!(slab_rows.iter().any(|r| matches!(
            r,
            MenuHookRow::Submenu { id, .. } if id == "aec.slab.plane"
        )));
    }

    #[test]
    fn wall_tools_are_offered_before_isolate() {
        let (before, trailing) = idle_hook_rows(&AecMenuSnapshot {
            only_walls: true,
            ..AecMenuSnapshot::default()
        });
        assert!(trailing.is_empty());
        let cmds: Vec<_> = before
            .iter()
            .filter_map(|r| match r {
                MenuHookRow::Item(i) => match &i.action {
                    MenuHookAction::Command(c) => Some(c.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for c in [
            "AEC_WALLJOIN",
            "AEC_WALLEXTEND",
            "AEC_WALLREVERSE",
            "AEC_WINDOW",
            "AEC_DOOR",
            "AEC_OPENING",
        ] {
            assert!(cmds.contains(&c), "{c}");
        }
        assert!(before.iter().any(|r| matches!(
            r,
            MenuHookRow::Submenu { id, .. } if id == "aec.wall.justification"
        )));
        let (none, _) = idle_hook_rows(&AecMenuSnapshot::default());
        assert!(none.is_empty());
    }

    #[test]
    fn action_ids_round_trip() {
        let h = Handle::new(77);
        for a in [
            AecMenuAction::JunctionStyle(JoinOverrideStyle::NoExtend),
            AecMenuAction::JunctionReset,
            AecMenuAction::LayerPairStyle(JoinOverrideStyle::FarFace),
            AecMenuAction::LayerPairCancel,
            AecMenuAction::LayerPairPickStart(h, 1),
            AecMenuAction::LayerGapPickStart(h, 0),
            AecMenuAction::JunctionEditorOpen(h, 1),
            AecMenuAction::PropGeomChoice {
                field: "wall_justification",
                value: "Center".into(),
            },
            AecMenuAction::OpeningMove(h, 50_000),
            AecMenuAction::OpeningResize(h, 3),
            AecMenuAction::OpeningFlipHinge(h),
            AecMenuAction::OpeningFlipSwing(h),
            AecMenuAction::OpeningSetStyle(h, "style:with:colons".into()),
            AecMenuAction::OpeningSetSill(h, 0.9),
            AecMenuAction::WallBaseOffsetPrompt(h),
            AecMenuAction::WallTopMove(h),
            AecMenuAction::WallSetElevation(h, -1.25),
            AecMenuAction::WallSetStyle(h, "w".into()),
            AecMenuAction::SlabThicknessPrompt(h),
            AecMenuAction::SlabTopMove(h),
            AecMenuAction::SlabSetElevation(h, 2.5),
            AecMenuAction::SlabSetStyle(h, "s".into()),
        ] {
            assert_eq!(AecMenuAction::from_id(&a.to_id()), Some(a.clone()), "{a:?}");
        }
        assert_eq!(AecMenuAction::from_id("other:1"), None);
        assert!(ocs_base::hooks::resolve_menu_action("aec.junction.reset").is_some());
    }

    #[test]
    fn derived_primitive_context_menu_resolution() {
        use crate::app::aec::engine::views::provenance::{DerivedPrimitive, ElementRef, FeatureKey, Geometry2d, PrimitiveRole, ResolvedStyle, SourceReference, SourceSet};
        use crate::app::aec::engine::views::carrier::{create_view_carrier, sync_carrier_primitives};
        use crate::app::aec::engine::views::model_view::UpdatePolicy;
        use crate::app::aec::engine::views::{DepthInterval, ModelId, ModelViewId, PaperMm, Point2, ViewpointId};
        use crate::scene::Scene;

        let mut scene = Scene::new();
        let vp_id = ViewpointId::new();
        let mv_id = ModelViewId::new();
        let mut carrier = create_view_carrier(
            &mut scene.session.document,
            vp_id,
            mv_id,
            Point2::new(0.0, 0.0),
            1.0,
            0.0,
            UpdatePolicy::Automatic,
        ).expect("carrier");

        let elem_ref = ElementRef::new(ModelId::new(), crate::app::aec::engine::views::scene_collector::handle_to_element_id(Handle::new(50)));
        let test_cases = [
            (FeatureKey::OpeningLeftJamb, true),
            (FeatureKey::WallBase, false),
            (FeatureKey::SlabBottom, false),
        ];

        for (feat, is_opening) in test_cases {
            let src = SourceReference {
                element: elem_ref,
                xref_source: None,
                component_id: None,
                feature: Some(feat.clone()),
                display_component_id: None,
            };
            let prim = DerivedPrimitive {
                id: crate::app::aec::engine::views::provenance::PrimitiveId::new(mv_id, 1, 1),
                role: PrimitiveRole::CutBoundary,
                geometry: Geometry2d::Line { start: Point2::new(0.0, 0.0), end: Point2::new(1.0, 0.0) },
                sources: SourceSet::new(vec![src]).unwrap(),
                depth: DepthInterval::new(0.0, 0.0).unwrap(),
                style: ResolvedStyle::solid_stroke(PaperMm::new(0.35).unwrap()),
                edit_handles: vec![],
            };
            sync_carrier_primitives(&mut scene.session.document, &mut carrier, &[prim]).expect("sync");
            let child = carrier.derived_handles[0];

            let menu = derived_primitive_context_menu(&scene, child);
            if feat == FeatureKey::WallBase {
                assert!(menu.is_none(), "WallBase derived primitive context menu must be deactivated");
            } else if is_opening {
                assert!(matches!(menu.expect("must have context menu"), AecMenuExclusive::OpeningGrip(h, _) if h == child));
            } else {
                assert!(matches!(menu.expect("must have context menu"), AecMenuExclusive::SlabBottomGrip(h) if h == child));
            }
        }
    }

    #[test]
    fn derived_primitive_menu_actions_execution() {
        use crate::app::OpenCADStudio;
        use crate::app::aec::engine::views::provenance::{DerivedPrimitive, ElementRef, FeatureKey, Geometry2d, PrimitiveRole, ResolvedStyle, SourceReference, SourceSet};
        use crate::app::aec::engine::views::carrier::{create_view_carrier, sync_carrier_primitives};
        use crate::app::aec::engine::views::model_view::UpdatePolicy;
        use crate::app::aec::engine::views::{DepthInterval, ModelId, ModelViewId, PaperMm, Point2, ViewpointId};
        use crate::app::aec::engine::wall::Wall;
        use crate::app::aec::engine::openings::Opening;
        use crate::app::aec::engine::opening_xdata::write_opening_instance;
        use crate::app::aec::engine::slab::Slab;
        use crate::app::aec::engine::slab_xdata::write_slab_record;
        use acadrust::entities::{LwPolyline, LwVertex};
        use acadrust::types::Vector2;
        use codec::EntityType;

        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let tab = app.active_tab;

        // 1. Setup 3D Wall
        let wall = Wall::new("W1", 2.8, 0);
        let mut pl = LwPolyline::new();
        pl.add_vertex(LwVertex::new(Vector2::new(0.0, 0.0)));
        pl.add_vertex(LwVertex::new(Vector2::new(10.0, 0.0)));
        let mut wall_entity = EntityType::LwPolyline(pl);
        let mut rec = acadrust::xdata::ExtendedDataRecord::new(crate::app::aec::engine::xdata::AEC_APPID);
        rec.values = crate::app::aec::engine::xdata::wall_record_for_wall(&wall);
        wall_entity.common_mut().extended_data.add_record(rec);
        let wall_handle = app.tabs[tab].scene.session.document.add_entity(wall_entity).unwrap();

        // 2. Setup 3D Opening
        let op_h = app.tabs[tab].scene.session.document.allocate_handle();
        let mut op_ent = EntityType::Point(codec::Point::default());
        op_ent.common_mut().handle = op_h;
        app.tabs[tab].scene.session.document.add_entity(op_ent).unwrap();
        let opening = Opening::door(op_h, wall_handle, 2.0);
        write_opening_instance(&mut app.tabs[tab].scene, &opening);

        // 3. Setup 3D Slab
        let slab_h = app.tabs[tab].scene.session.document.allocate_handle();
        let mut slab_pl = LwPolyline::new();
        slab_pl.common.handle = slab_h;
        slab_pl.add_vertex(LwVertex::new(Vector2::new(0.0, 0.0)));
        slab_pl.add_vertex(LwVertex::new(Vector2::new(5.0, 0.0)));
        slab_pl.add_vertex(LwVertex::new(Vector2::new(5.0, 5.0)));
        let slab_ent = EntityType::LwPolyline(slab_pl);
        app.tabs[tab].scene.session.document.add_entity(slab_ent).unwrap();
        let slab = Slab::new("default", 0);
        write_slab_record(&mut app.tabs[tab].scene.session.document, slab_h, &slab);

        // 4. Setup View Carrier
        let vp_id = ViewpointId::new();
        let mv_id = ModelViewId::new();
        let mut carrier = create_view_carrier(
            &mut app.tabs[tab].scene.session.document,
            vp_id,
            mv_id,
            Point2::new(0.0, 0.0),
            1.0,
            0.0,
            UpdatePolicy::Automatic,
        ).expect("carrier");

        // 5. Test Opening derived primitive actions
        let op_ref = ElementRef::new(ModelId::new(), crate::app::aec::engine::views::scene_collector::handle_to_element_id(op_h));
        let src_op = SourceReference {
            element: op_ref,
            xref_source: None,
            component_id: None,
            feature: Some(FeatureKey::OpeningLeftJamb),
            display_component_id: None,
        };
        let prim_op = DerivedPrimitive {
            id: crate::app::aec::engine::views::provenance::PrimitiveId::new(mv_id, 1, 1),
            role: PrimitiveRole::CutBoundary,
            geometry: Geometry2d::Line { start: Point2::new(0.0, 0.0), end: Point2::new(1.0, 0.0) },
            sources: SourceSet::new(vec![src_op]).unwrap(),
            depth: DepthInterval::new(0.0, 0.0).unwrap(),
            style: ResolvedStyle::solid_stroke(PaperMm::new(0.35).unwrap()),
            edit_handles: vec![],
        };
        sync_carrier_primitives(&mut app.tabs[tab].scene.session.document, &mut carrier, &[prim_op]).expect("sync");
        let op_child = carrier.derived_handles[0];

        let menu_op = derived_primitive_context_menu(&app.tabs[tab].scene, op_child).expect("opening menu");
        let snap_op = AecMenuSnapshot {
            only_walls: false,
            junction: None,
            exclusive: menu_op,
        };
        let rows_op = exclusive_rows(&snap_op).expect("rows");
        for row in rows_op {
            match row {
                MenuHookRow::Item(item) => {
                    if let Some(aec_action) = act(&item.action) {
                        let msg = aec_action.to_message();
                        let _ = app.update(msg);
                    }
                }
                MenuHookRow::Submenu { items, .. } => {
                    for item in items {
                        if let Some(aec_action) = act(&item.action) {
                            let msg = aec_action.to_message();
                            let _ = app.update(msg);
                        }
                    }
                }
                _ => {}
            }
        }

        // 6. Test WallBase derived primitive actions
        let wall_ref = ElementRef::new(ModelId::new(), crate::app::aec::engine::views::scene_collector::handle_to_element_id(wall_handle));
        let src_wall = SourceReference {
            element: wall_ref,
            xref_source: None,
            component_id: None,
            feature: Some(FeatureKey::WallBase),
            display_component_id: None,
        };
        let prim_wall = DerivedPrimitive {
            id: crate::app::aec::engine::views::provenance::PrimitiveId::new(mv_id, 1, 2),
            role: PrimitiveRole::CutBoundary,
            geometry: Geometry2d::Line { start: Point2::new(0.0, 0.0), end: Point2::new(1.0, 0.0) },
            sources: SourceSet::new(vec![src_wall]).unwrap(),
            depth: DepthInterval::new(0.0, 0.0).unwrap(),
            style: ResolvedStyle::solid_stroke(PaperMm::new(0.35).unwrap()),
            edit_handles: vec![],
        };
        sync_carrier_primitives(&mut app.tabs[tab].scene.session.document, &mut carrier, &[prim_wall]).expect("sync");
        let wall_child = carrier.derived_handles[0];

        let menu_wall = derived_primitive_context_menu(&app.tabs[tab].scene, wall_child);
        assert!(menu_wall.is_none(), "WallBase derived primitive context menu must be deactivated");

        // Verify that WallBaseGrip exclusive menu still works when explicitly invoked
        let snap_wall = AecMenuSnapshot {
            only_walls: false,
            junction: None,
            exclusive: AecMenuExclusive::WallBaseGrip(wall_handle),
        };
        let rows_wall = exclusive_rows(&snap_wall).expect("rows");
        for row in rows_wall {
            match row {
                MenuHookRow::Item(item) => {
                    if let Some(aec_action) = act(&item.action) {
                        let msg = aec_action.to_message();
                        let _ = app.update(msg);
                    }
                }
                MenuHookRow::Submenu { items, .. } => {
                    for item in items {
                        if let Some(aec_action) = act(&item.action) {
                            let msg = aec_action.to_message();
                            let _ = app.update(msg);
                        }
                    }
                }
                _ => {}
            }
        }

        // 7. Test SlabBottom derived primitive actions
        let slab_ref = ElementRef::new(ModelId::new(), crate::app::aec::engine::views::scene_collector::handle_to_element_id(slab_h));
        let src_slab = SourceReference {
            element: slab_ref,
            xref_source: None,
            component_id: None,
            feature: Some(FeatureKey::SlabBottom),
            display_component_id: None,
        };
        let prim_slab = DerivedPrimitive {
            id: crate::app::aec::engine::views::provenance::PrimitiveId::new(mv_id, 1, 3),
            role: PrimitiveRole::CutBoundary,
            geometry: Geometry2d::Line { start: Point2::new(0.0, 0.0), end: Point2::new(1.0, 0.0) },
            sources: SourceSet::new(vec![src_slab]).unwrap(),
            depth: DepthInterval::new(0.0, 0.0).unwrap(),
            style: ResolvedStyle::solid_stroke(PaperMm::new(0.35).unwrap()),
            edit_handles: vec![],
        };
        sync_carrier_primitives(&mut app.tabs[tab].scene.session.document, &mut carrier, &[prim_slab]).expect("sync");
        let slab_child = carrier.derived_handles[0];

        let menu_slab = derived_primitive_context_menu(&app.tabs[tab].scene, slab_child).expect("slab menu");
        let snap_slab = AecMenuSnapshot {
            only_walls: false,
            junction: None,
            exclusive: menu_slab,
        };
        let rows_slab = exclusive_rows(&snap_slab).expect("rows");
        for row in rows_slab {
            match row {
                MenuHookRow::Item(item) => {
                    if let Some(aec_action) = act(&item.action) {
                        let msg = aec_action.to_message();
                        let _ = app.update(msg);
                    }
                }
                MenuHookRow::Submenu { items, .. } => {
                    for item in items {
                        if let Some(aec_action) = act(&item.action) {
                            let msg = aec_action.to_message();
                            let _ = app.update(msg);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
