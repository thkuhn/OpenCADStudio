//! AEC Wall Style Manager — browse and edit wall styles held in the AEC
//! style library (`AEC_STYLEMANAGER`).

use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_input,
    Space,
};
use iced::{Border, Element, Fill, Theme};

use crate::app::{AecColorPickTarget, AecMessage, Message};
use crate::app::aec::engine::display_component::WallComponentSlot;
use crate::app::aec::engine::join::LayerRef;
use crate::app::aec::engine::library::{LibrarySource, StyleLibrary};
use crate::app::aec::engine::project::ProjectFile;
use crate::t;
use crate::tr;
use crate::app::aec::ui::aec_ui_util::*;
use crate::app::aec::engine::style_common::StyleOrigin;
use crate::app::aec::ui::style_manager::actions::{self, ActionMessages};
use crate::app::aec::ui::style_manager::list::{self, filter_entries, ListEntry, ListSpec};
use crate::app::aec::ui::style_manager::StyleParts;

const LAYER_COL_REORDER_W: f32 = 74.0;
const LAYER_COL_MATERIAL_W: f32 = 180.0;
const LAYER_COL_THICKNESS_W: f32 = 60.0;
const LAYER_COL_GAP_W: f32 = 50.0;
const LAYER_COL_OFFSET_W: f32 = 50.0;
const LAYER_COL_FUNCTION_W: f32 = 120.0;
const LAYER_COL_OVERRIDE_W: f32 = 130.0;
const LAYER_COL_ROLE_W: f32 = 110.0;
const LAYER_COL_HATCH_W: f32 = 180.0;

pub struct WallStyleFormState<'a> {
    pub open: bool,
    pub is_new: bool,
    pub name: &'a str,
    pub parent_id: Option<&'a str>,
    pub layers: &'a [crate::app::AecLayerBuffer],
    pub drag_index: Option<usize>,
    pub all_wall_styles: Vec<(&'a str, &'a str)>,
    pub all_materials: Vec<(&'a str, &'a str)>,
    pub all_layer_names: Vec<String>,
    pub effective_layers: Vec<crate::app::aec::engine::wall_style::Layer>,
    /// Full ancestor chain (root-first) of display names for the style
    /// being edited, based on the currently selected parent. Empty when the
    /// style has no parent (or none is selected yet).
    pub inheritance_chain: Vec<String>,
    /// Step 4: "Darstellungs-Profile" (per-`DisplayConfig` overrides) edit
    /// state, `None` while composing a brand-new (unsaved) style, since
    /// `WallStyle::display_profiles` only makes sense for a style that
    /// already has a stable id.
    pub display_profiles: Option<DisplayProfileFormState<'a>>,
    /// Layers of the preview canvas (thickness + material colour).
    pub preview_layers: Vec<crate::app::aec::ui::style_manager::forms::wall_preview::WallPreviewLayer>,
    pub preview_mode: crate::app::aec::state::AecWallPreviewMode,
    /// Layer whose hatch picker is open.
    pub hatch_picker: Option<usize>,
    /// Layer selected by a preview click (row highlight + focused field).
    pub selected_layer: Option<usize>,
}

/// Edit-buffer state for the "Darstellungs-Profile" section of the wall
/// style form: a table of every known `DisplayConfig` (Standard/Override
/// status) plus, when one is selected, its `ComponentRuleSet` detail form
/// — two independent per-slot layer-filter checklists (`Contour2D`/
/// `Solid3D`, mirroring `layer_filter_to_ui_state`) and a hatch-angle
/// override ("Relativ zur Wand" + Winkel).
#[derive(Clone)]
pub struct DisplayProfileFormState<'a> {
    /// Every `DisplayConfig` name known to the resolved `DisplayConfigLibrary`.
    pub display_config_names: Vec<String>,
    /// Names of `DisplayConfig`s for which the style being edited already
    /// has an entry in `display_profiles` ("Override" vs "Standard").
    pub existing_overrides: std::collections::HashSet<String>,
    /// The `DisplayConfig` name currently selected in the table, if any.
    pub selected: Option<&'a str>,
    /// Layer-Filter-UI: `false` = "Alle Schichten", `true` = "Auswahl", for
    /// the `Contour2D` slot of the selected profile.
    pub contour_explicit: bool,
    /// Layer-Filter-UI: explicitly selected layers for `Contour2D`.
    pub contour_selected: &'a [LayerRef],
    /// Same as `contour_explicit`, but for the `Solid3D` slot.
    pub solid_explicit: bool,
    /// Same as `contour_selected`, but for the `Solid3D` slot.
    pub solid_selected: &'a [LayerRef],
    /// Hatch-angle override text field (degrees; empty = no override).
    pub hatch_angle: &'a str,
    /// Whether `hatch_angle` is relative to the wall's own run direction.
    pub hatch_relative: bool,
    /// Visibility per slot (Step 4).
    pub slot_visibility: std::collections::HashMap<WallComponentSlot, bool>,
    /// Slot currently open in the inline style-override editor.
    pub editing_slot: Option<WallComponentSlot>,
    /// Pending per-slot style overrides for the selected profile.
    pub slot_overrides: &'a std::collections::HashMap<
        WallComponentSlot,
        crate::app::aec::engine::display_component::ComponentStyleOverride,
    >,
    /// Shared style-editor buffer state for the open slot (if any).
    pub slot_style_editor: crate::app::aec::ui::aec_ui_util::StyleEditorFormState<'a>,
}


/// Standalone modal content for plan-type display-profile editing
/// (`crate::app::aec::ui::modal(AecModalKind::WallStyleDisplayProfiles)`).
pub fn view_display_profiles_window<'a>(
    profiles: DisplayProfileFormState<'a>,
    layers: &'a [crate::app::AecLayerBuffer],
) -> Element<'a, Message> {
    column![
        display_profiles_section(&profiles, layers),
        row![
            Space::new(),
            button(text(t!("Schließen")).size(11))
                .padding([5, 12])
                .on_press(crate::app::aec::msg(AecMessage::AecWallStyleManagerDisplayProfilesClose)),
        ]
        .spacing(8),
    ]
    .spacing(10)
    .padding(10)
    .into()
}

pub fn parts<'a>(
    library: &'a StyleLibrary,
    project: Option<&'a ProjectFile>,
    session: Option<&'a StyleLibrary>,
    selected_id: Option<&'a str>,
    filter: &'a str,
    wall_style_form: WallStyleFormState<'a>,
) -> StyleParts<'a> {
    let entries = crate::app::aec::engine::library::combined_wall_style_entries_with_session(
        project, session,
    );
    let standard_ids: std::collections::HashSet<String> =
        crate::app::aec::engine::library::load_or_seed()
            .wall_styles
            .into_iter()
            .map(|w| w.style.id)
            .collect();
    let source_by_id: std::collections::HashMap<String, LibrarySource> = entries
        .iter()
        .map(|e| (e.wall_style.style.id.clone(), e.source))
        .collect();

    // Merged library for the inheritance tree (project wins on id).
    let mut merged = StyleLibrary::empty();
    for e in &entries {
        merged.upsert_wall_style(e.wall_style.clone());
    }
    let _ = library;

    let all: Vec<ListEntry> = merged
        .wall_style_tree()
        .into_iter()
        .map(|node| ListEntry {
            id: node.style.style.id.clone(),
            label: format!("{}{}", "  ".repeat(node.depth), node.style.style.name),
            detail: Some(tr!("aec", "layer-count", count = node.style.layers.len())),
            origin: StyleOrigin::from(
                source_by_id
                    .get(&node.style.style.id)
                    .copied()
                    .unwrap_or(LibrarySource::Standard),
            ),
            group: None,
            swatch: None,
        })
        .collect();
    let rows = filter_entries(all, filter);

    let list = list::view(
        ListSpec {
            title: t!("Wall Styles").into_owned(),
            search_hint: t!("Search wall styles…").into_owned(),
            new_label: t!("+ Neuer Wandstil").into_owned(),
            filter,
            selected: selected_id,
            on_filter: |s| crate::app::aec::msg(AecMessage::AecStyleManagerFilter(s)),
            on_select: |id| crate::app::aec::msg(AecMessage::AecStyleManagerSelectWallStyle(id)),
            on_new: crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleNew),
        },
        &rows,
    );

    let selected_source = selected_id.and_then(|id| source_by_id.get(id).copied());
    let has_standard = selected_id.is_some_and(|id| standard_ids.contains(id));
    let open = wall_style_form.open;
    let is_new = wall_style_form.is_new;

    let detail: Element<'a, Message> = if wall_style_form.open {
        wall_style_form_view(wall_style_form)
    } else {
        container(text(t!("Select a wall style to edit or create a new one.")).style(muted))
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill)
            .into()
    };
    let actions = open.then(|| {
        actions::view(
            ActionMessages {
                save_apply: crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleSaveAndApply),
                save: crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleSave),
                duplicate: crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleDuplicate),
                delete: crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleDelete),
                to_standard: crate::app::aec::msg(AecMessage::AecStyleManagerCopyWallStyleToGlobal),
                to_project: crate::app::aec::msg(AecMessage::AecStyleManagerCopyWallStyleToProject),
            },
            is_new,
            selected_source.map(StyleOrigin::from),
            has_standard,
        )
    });
    StyleParts { list, form: detail, actions }
}

fn wall_style_form_view<'a>(wall_style_form: WallStyleFormState<'a>) -> Element<'a, Message> {
    let form_title = if wall_style_form.is_new {
        t!("New Wall Style")
    } else {
        t!("Wall Style")
    };

    let none_label = t!("(None)");
    let selected_parent = wall_style_form
        .parent_id
        .and_then(|pid| {
            wall_style_form
                .all_wall_styles
                .iter()
                .find(|(id, _)| id == &pid)
                .map(|(_, name)| name.to_string())
        })
        .unwrap_or_else(|| none_label.into_owned());

    let all_materials_ref = &wall_style_form.all_materials;
    let all_layer_names_ref = &wall_style_form.all_layer_names;
    let layer_count = wall_style_form.layers.len();
    let selected_layer = wall_style_form.selected_layer;
    let layer_rows: Vec<Element<'_, Message>> = wall_style_form
        .layers
        .iter()
        .enumerate()
        .map(|(i, lb)| {
            layer_row(
                i,
                layer_count,
                lb,
                all_materials_ref,
                all_layer_names_ref,
                wall_style_form.hatch_picker == Some(i),
                selected_layer == Some(i),
            )
        })
        .collect();

    let mut detail_col = column![
        text(form_title).size(13),
        row![
            text(t!("Name")).size(10).style(muted).width(100),
            text_input("", wall_style_form.name)
                .on_input(|v| crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleNameChanged(v)))
                .size(11)
                .padding([4, 6]),
        ]
        .spacing(8),
        row![
            text(t!("Based on")).size(10).style(muted).width(100),
            button(
                row![
                    text(selected_parent).size(11),
                    Space::new(),
                    text("▾").size(9),
                ]
                .align_y(iced::Center),
            )
            .on_press(crate::app::aec::msg(AecMessage::AecStylePickerOpen(
                crate::app::StylePickerTarget::WallStyleParent
            )))
            .style(button::subtle)
            .padding([4, 6])
            .width(Fill),
        ]
        .spacing(8),
    ]
    .spacing(7);

    if !wall_style_form.inheritance_chain.is_empty() {
        let mut chain_row = row![
            text(t!("Inheritance")).size(10).style(muted).width(100),
        ]
        .spacing(4)
        .align_y(iced::Center);
        for (i, name) in wall_style_form.inheritance_chain.iter().enumerate() {
            if i > 0 {
                chain_row = chain_row.push(text("→").size(10).style(muted));
            }
            chain_row = chain_row.push(text(name.clone()).size(11));
        }
        chain_row = chain_row.push(text("→").size(10).style(muted));
        chain_row = chain_row.push(
            text(if wall_style_form.name.is_empty() {
                t!("(this style)").into_owned()
            } else {
                wall_style_form.name.to_string()
            })
            .size(11),
        );
        detail_col = detail_col.push(chain_row);
    }

    detail_col = detail_col.push(
        crate::app::aec::ui::style_manager::forms::wall_preview::view(
            wall_style_form.preview_layers.clone(),
            wall_style_form.preview_mode,
            wall_style_form.selected_layer,
        ),
    );

    detail_col = detail_col.extend([
        row![
            text(t!("Layers")).size(10).style(muted),
            Space::new(),
            button(text(t!("Add Layer")).size(10))
                .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerAdd))
                .padding([2, 8]),
        ]
        .spacing(8)
        .into(),
        layer_header_row(),
        container(scrollable(column(layer_rows).spacing(4)).height(180))
            .style(|theme: &Theme| container::Style {
                border: Border {
                    color: theme.palette().background.neutral.color,
                    width: 1.0,
                    radius: 3.0.into(),
                },
                ..Default::default()
            })
            .padding(iced::Padding {
                top: 4.0,
                right: 14.0,
                bottom: 4.0,
                left: 4.0,
            })
            .into(),
    ]);

    if !wall_style_form.effective_layers.is_empty() {
        detail_col = detail_col.push(Space::new().height(8)).push(
            text(t!("Effective Buildup (Preview)"))
                .size(10)
                .style(muted),
        );
        let preview_rows: Vec<Element<'_, Message>> = wall_style_form
            .effective_layers
            .iter()
            .map(|l| {
                let mat_name = wall_style_form
                    .all_materials
                    .iter()
                    .find(|(id, _)| *id == l.material_id)
                    .map(|(_, name)| name.to_string())
                    .unwrap_or_else(|| l.material_id.clone());
                let thick_label = match &l.thickness {
                    crate::app::aec::engine::wall_style::LayerValue::Fixed(v) => {
                        format!("{:.1}", v * 100.0)
                    }
                    crate::app::aec::engine::wall_style::LayerValue::Formula(s) => s.clone(),
                };
                row![
                    Space::new().width(LAYER_COL_REORDER_W),
                    text(mat_name).size(11).width(LAYER_COL_MATERIAL_W),
                    text(thick_label)
                        .size(11)
                        .width(LAYER_COL_THICKNESS_W),
                    text(format!("{:.1}", l.axis_offset.as_fixed_or(0.0) * 100.0))
                        .size(11)
                        .width(LAYER_COL_GAP_W),
                    text(format!("{:.1}", l.bottom_offset * 100.0))
                        .size(11)
                        .width(LAYER_COL_OFFSET_W),
                    text(format!("{:.1}", l.top_offset * 100.0))
                        .size(11)
                        .width(LAYER_COL_OFFSET_W),
                    text(format!("{:?}", l.function))
                        .size(11)
                        .width(LAYER_COL_FUNCTION_W),
                ]
                .spacing(8)
                .into()
            })
            .collect();
        detail_col = detail_col.push(
            container(scrollable(column(preview_rows).spacing(4)).height(100))
                .padding(4)
                .style(|theme: &Theme| container::Style {
                    background: Some(theme.palette().background.neutral.color.scale_alpha(0.2).into()),
                    ..Default::default()
                }),
        );
    }

    detail_col = detail_col
        .push(Space::new().height(10))
        .push(
            text(tr!("aec", "display-on-plan-manager"))
            .size(10)
            .style(muted),
        )
        .push(
            button(text(t!("Plan-Manager öffnen…")).size(11))
                .style(button::secondary)
                .padding([5, 12])
                .on_press(crate::app::aec::msg(AecMessage::AecPlanManagerOpen)),
        );

    column![detail_col]
        .spacing(10)
        .height(Fill)
        .into()
}

fn layer_header_row<'a>() -> Element<'a, Message> {
    row![
        Space::new().width(LAYER_COL_REORDER_W),
        text(t!("Material")).size(10).style(muted).width(LAYER_COL_MATERIAL_W),
        text(t!("Thick (cm)")).size(10).style(muted).width(LAYER_COL_THICKNESS_W),
        text(t!("Achsversatz (cm)")).size(10).style(muted).width(LAYER_COL_GAP_W),
        text(t!("Bot. (cm)")).size(10).style(muted).width(LAYER_COL_OFFSET_W),
        text(t!("Top (cm)")).size(10).style(muted).width(LAYER_COL_OFFSET_W),
        text(t!("Function")).size(10).style(muted).width(LAYER_COL_FUNCTION_W),
        text(t!("Lyr. Over.")).size(10).style(muted).width(LAYER_COL_OVERRIDE_W),
        text(t!("Role")).size(10).style(muted).width(LAYER_COL_ROLE_W),
        text(t!("Hatch")).size(10).style(muted).width(LAYER_COL_HATCH_W),
        Space::new().width(24), // Delete button space
    ]
    .spacing(8)
    .into()
}

fn layer_row<'a>(
    index: usize,
    layer_count: usize,
    buffer: &'a crate::app::AecLayerBuffer,
    all_materials: &[(&'a str, &'a str)],
    _all_layer_names: &[String],
    hatch_picker_open: bool,
    selected: bool,
) -> Element<'a, Message> {
    let functions: Vec<String> = vec![
        "Structural".to_string(),
        "Insulation".to_string(),
        "Finish".to_string(),
        "Other".to_string(),
    ];

    let mut up_button = button(text("▲").size(10)).padding([2, 5]);
    if index > 0 {
        up_button = up_button.on_press(crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerMoveUp(index)));
    }
    let mut down_button = button(text("▼").size(10)).padding([2, 5]);
    if index + 1 < layer_count {
        down_button = down_button.on_press(crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerMoveDown(index)));
    }

    let row_widget = row![
        row![up_button, down_button].spacing(2).width(LAYER_COL_REORDER_W),
        {
            let none_label = t!("(None)").into_owned();
            let selected_label = if buffer.material_id.is_empty() {
                none_label.clone()
            } else {
                all_materials
                    .iter()
                    .find(|(id, _)| *id == buffer.material_id)
                    .map(|(_, name)| name.to_string())
                    .unwrap_or_else(|| buffer.material_id.clone())
            };
            let mut material_labels: Vec<String> = vec![none_label];
            material_labels.extend(all_materials.iter().map(|(_, name)| name.to_string()));
            let materials_for_select: Vec<(String, String)> = all_materials
                .iter()
                .map(|(id, name)| (id.to_string(), name.to_string()))
                .collect();
            pick_list(
                Some(selected_label),
                material_labels,
                |name: &String| name.clone(),
            )
            .on_select(move |name: String| {
                let id = materials_for_select
                    .iter()
                    .find(|(_, n)| n == &name)
                    .map(|(id, _)| id.clone())
                    .unwrap_or_default();
                crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerMaterialChanged(index, id))
            })
            .text_size(11)
            .width(LAYER_COL_MATERIAL_W)
        },
        {
            // Accept either a number or an arithmetic formula (e.g. "BB * 0.5").
            // Invalid formulas are flagged with a danger-styled field; they still
            // remain editable and are validated again on save.
            let thickness_invalid = {
                let parsed =
                    crate::app::aec::engine::wall_style::LayerValue::parse_cm_str(&buffer.thickness);
                match parsed {
                    crate::app::aec::engine::wall_style::LayerValue::Fixed(_) => false,
                    crate::app::aec::engine::wall_style::LayerValue::Formula(ref f) => {
                        let vars = crate::app::aec::engine::wall_style::wall_vars(1.0);
                        crate::app::aec::engine::expr::eval_formula(f, &vars).is_err()
                    }
                }
            };
            let input = text_input("", &buffer.thickness)
                .id(iced::widget::Id::from(layer_thickness_input_id(index)))
                .on_input(move |v| {
                    crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerThicknessChanged(index, v))
                })
                .size(11)
                .width(LAYER_COL_THICKNESS_W);
            if thickness_invalid {
                input.style(invalid_thickness_style)
            } else {
                input
            }
        },
        text_input(tr!("aec", "placeholder-axis-offset").as_str(), &buffer.axis_offset)
            .on_input(move |v| crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerAxisOffsetChanged(index, v)))
            .size(11)
            .width(LAYER_COL_GAP_W),
        text_input(tr!("aec", "placeholder-bottom-cm").as_str(), &buffer.bottom_offset)
            .on_input(move |v| crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerBottomOffsetChanged(index, v)))
            .size(11)
            .width(LAYER_COL_OFFSET_W),
        text_input(tr!("aec", "placeholder-top-cm").as_str(), &buffer.top_offset)
            .on_input(move |v| crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerTopOffsetChanged(index, v)))
            .size(11)
            .width(LAYER_COL_OFFSET_W),
        pick_list(Some(buffer.function.clone()), functions, |func: &String| {
            func.clone()
        })
        .on_select(move |func| crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerFunctionChanged(index, func)))
        .text_size(11)
        .width(LAYER_COL_FUNCTION_W),
        {
            let label = if buffer.layer_override.is_empty() {
                t!("(Default)").into_owned()
            } else {
                buffer.layer_override.clone()
            };
            button(
                row![
                    text(label).size(11),
                    Space::new(),
                    text("▾").size(9),
                ]
                .align_y(iced::Center),
            )
            .on_press(crate::app::aec::msg(AecMessage::AecStylePickerOpen(
                crate::app::StylePickerTarget::LayerOverride(index),
            )))
            .style(button::subtle)
            .padding([4, 6])
            .width(LAYER_COL_OVERRIDE_W)
        },
        text_input(tr!("aec", "placeholder-role").as_str(), &buffer.role_tag)
            .on_input(move |v| crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerRoleTagChanged(index, v)))
            .size(11)
            .width(LAYER_COL_ROLE_W),
        crate::app::aec::ui::aec_ui_util::hatch_pattern_field(
            &buffer.hatch_override,
            hatch_picker_open,
            Some(tr!("aec", "inherit")),
            crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerHatchPickerToggle(index)),
            move |v| crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerHatchSelected(index, v)),
        ),
        button(text("✕").size(10))
            .style(button::danger)
            .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerWallStyleLayerRemove(index)))
            .padding([4, 8]),
    ]
    .spacing(8)
    .align_y(iced::Center);
    container(row_widget)
        .padding([2, 4])
        .style(move |theme: &Theme| container::Style {
            background: selected.then(|| {
                iced::Background::Color(theme.palette().primary.base.color.scale_alpha(0.18))
            }),
            border: Border {
                radius: 3.0.into(),
                width: if selected { 1.0 } else { 0.0 },
                color: theme.palette().primary.base.color,
            },
            ..Default::default()
        })
        .into()
}

/// Widget id of the thickness field of wall layer row `index` (focus target
/// of preview clicks).
pub fn layer_thickness_input_id(index: usize) -> String {
    format!("aec-wall-layer-thickness-{index}")
}

/// Danger border for thickness fields whose formula fails validation.
fn invalid_thickness_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let danger = theme.palette().danger.base.color;
    let mut style = text_input::default(theme, status);
    style.border.color = danger;
    style
}

fn component_slot_table_view<'a>(
    slot_visibility: &std::collections::HashMap<WallComponentSlot, bool>,
    slot_overrides: &std::collections::HashMap<
        WallComponentSlot,
        crate::app::aec::engine::display_component::ComponentStyleOverride,
    >,
) -> Element<'a, Message> {
    let mut col = column![].spacing(8);

    let groups = [
        (
            t!("2D"),
            vec![
                (WallComponentSlot::AxisLine, t!("Achslinie")),
                (WallComponentSlot::Contour2D, t!("2D Gesamtkontur")),
                (
                    WallComponentSlot::ContourHatch2D,
                    t!("2D Schraffur der Gesamtkontur"),
                ),
                (WallComponentSlot::Layers2D, t!("2D Wandschichten")),
                (WallComponentSlot::LayerHatch2D, t!("2D Schraffuren der Schichten")),
            ],
        ),
        (
            t!("3D"),
            vec![
                (WallComponentSlot::Solid3D, t!("3D Gesamtkörper")),
                (
                    WallComponentSlot::SurfaceStyle3D,
                    t!("3D Oberflächenstil"),
                ),
            ],
        ),
        (
            t!("Schnitte / Ansichten"),
            vec![
                (
                    WallComponentSlot::SectionRepresentation,
                    t!("Schnittdarstellung"),
                ),
                (
                    WallComponentSlot::ElevationRepresentation,
                    t!("Ansichtsdarstellung"),
                ),
            ],
        ),
    ];

    for (group_title, slots) in groups {
        let mut group_col = column![text(group_title).size(11).style(muted)].spacing(3);
        for (slot, label) in slots {
            let visible = slot_visibility.get(&slot).copied().unwrap_or(true);
            let has_override = slot_overrides.contains_key(&slot);
            let badge_label = if has_override {
                t!("Override")
            } else {
                t!("Standard")
            };
            let badge_style = if has_override {
                button::primary
            } else {
                button::secondary
            };
            group_col = group_col.push(
                row![
                    iced::widget::checkbox(visible)
                        .on_toggle(move |v| {
                            crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotVisibilityToggle(slot, v))
                        })
                        .size(13),
                    text(label).size(11).width(220),
                    Space::new(),
                    button(text(badge_label).size(9))
                        .style(badge_style)
                        .padding([2, 6])
                        .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleOpen(slot))),
                ]
                .spacing(8)
                .align_y(iced::Center),
            );
        }
        col = col.push(group_col);
    }

    col.into()
}
pub fn display_profiles_section<'a>(
    profiles: &DisplayProfileFormState<'a>,
    layers: &'a [crate::app::AecLayerBuffer],
) -> Element<'a, Message> {
    let mut section = column![
        text(t!("Darstellungs-Profile (Stil-Standard und je Planart)")).size(12),
    ]
    .spacing(6);

    if profiles.display_config_names.len() <= 1 {
        section = section.push(
            text(t!("Keine Planarten in der Bibliothek — im Plan-Manager anlegen."))
                .size(10)
                .style(muted),
        );
    }

    let default_key = crate::app::aec::engine::library::STYLE_DEFAULT_PROFILE_KEY;
    let existing: Vec<String> = profiles.existing_overrides.iter().cloned().collect();
    section = section.push(
        crate::app::aec::ui::style_manager::forms::plan_overrides::plan_override_section(
            crate::app::aec::ui::style_manager::forms::plan_overrides::PlanOverrideProps {
                all_names: &profiles.display_config_names,
                existing: &existing,
                selected: profiles.selected,
                default_key,
            },
            |n| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSelect(n)),
            |n| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSelect(n)),
            |n| crate::app::aec::msg(AecMessage::AecStyleManagerProfileRemoveNamed(n)),
        ),
    );

    if profiles.selected.is_some() {
        section = section.push(Space::new().height(4));
        section = section.push(component_slot_table_view(
            &profiles.slot_visibility,
            profiles.slot_overrides,
        ));
        if let Some(slot) = profiles.editing_slot {
            section = section.push(Space::new().height(6));
            section = section.push(crate::app::aec::ui::aec_ui_util::style_editor_form(
                format!("{} — {}", t!("Stil-Override"), slot_label(slot)),
                profiles.slot_style_editor,
                |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleLineTypeChanged(v)),
                |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleLineColorChanged(v)),
                crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleLineColorPickerToggle),
                crate::app::aec::ui::color_target(AecColorPickTarget::WallStyleSlotLineColor),
                |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleHatchPatternChanged(v)),
                crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleHatchPickerToggle),
                |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleHatchColorChanged(v)),
                crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleHatchColorPickerToggle),
                crate::app::aec::ui::color_target(AecColorPickTarget::WallStyleSlotHatchColor),
                |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleFillColorChanged(v)),
                crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleFillColorPickerToggle),
                crate::app::aec::ui::color_target(AecColorPickTarget::WallStyleSlotFillColor),
            ));
            section = section.push(
                row![
                    Space::new(),
                    button(text(t!("Übernehmen")).size(11))
                        .style(button::primary)
                        .padding([4, 10])
                        .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleApply)),
                    button(text(t!("Entfernen")).size(11))
                        .style(button::danger)
                        .padding([4, 10])
                        .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleClear)),
                    button(text(t!("Schließen")).size(11))
                        .padding([4, 10])
                        .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerProfileSlotStyleClose)),
                ]
                .spacing(8),
            );
        }
        section = section.push(Space::new().height(4));

        section = section.push(layer_filter_slot_view(
            t!("Schichten für 2D-Gesamtkontur (Contour2D)").into_owned(),
            layers,
            profiles.contour_explicit,
            profiles.contour_selected,
            |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileContourModeToggle(v)),
            |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileContourLayerToggle(v)),
        ));
        section = section.push(layer_filter_slot_view(
            t!("Schichten für 3D-Gesamtkörper (Solid3D)").into_owned(),
            layers,
            profiles.solid_explicit,
            profiles.solid_selected,
            |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSolidModeToggle(v)),
            |v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileSolidLayerToggle(v)),
        ));

        section = section.push(
            row![
                text(t!("Hatch-Winkel")).size(10).style(muted).width(100),
                text_input(tr!("aec", "placeholder-hatch-angle").as_str(), profiles.hatch_angle)
                    .on_input(|v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileHatchAngleChanged(v)))
                    .size(11)
                    .padding([4, 6])
                    .width(80),
                iced::widget::checkbox(profiles.hatch_relative)
                    .label(t!("Relativ zur Wand").into_owned())
                    .on_toggle(|v| crate::app::aec::msg(AecMessage::AecStyleManagerProfileHatchRelativeToggle(v)))
                    .size(13)
                    .text_size(11),
            ]
            .spacing(8)
            .align_y(iced::Center),
        );

        section = section.push(
            row![
                Space::new(),
                button(text(t!("Entfernen")).size(11))
                    .style(button::danger)
                    .padding([4, 10])
                    .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerProfileRemove)),
                button(text(t!("Profil speichern")).size(11))
                    .style(button::primary)
                    .padding([4, 10])
                    .on_press(crate::app::aec::msg(AecMessage::AecStyleManagerProfileSave)),
            ]
            .spacing(8),
        );
    }

    section.into()
}

/// One slot's layer-filter checklist ("Alle Schichten" vs. "Auswahl" +
/// per-layer checkboxes), built from the style's own edit-buffer layers
/// (`AecLayerBuffer`), following the same `layer_filter_to_ui_state`
/// pattern already used by the Plan Manager, but scoped to a single slot
/// so `Contour2D` and `Solid3D` are fully independent.

fn slot_label(slot: WallComponentSlot) -> String {
    match slot {
        WallComponentSlot::AxisLine => t!("Achslinie").into_owned(),
        WallComponentSlot::Contour2D => t!("2D Gesamtkontur").into_owned(),
        WallComponentSlot::ContourHatch2D => t!("2D Schraffur der Gesamtkontur").into_owned(),
        WallComponentSlot::Layers2D => t!("2D Wandschichten").into_owned(),
        WallComponentSlot::LayerHatch2D => t!("2D Schraffuren der Schichten").into_owned(),
        WallComponentSlot::Solid3D => t!("3D Gesamtkörper").into_owned(),
        WallComponentSlot::SurfaceStyle3D => t!("3D Oberflächenstil").into_owned(),
        WallComponentSlot::SectionRepresentation => t!("Schnittdarstellung").into_owned(),
        WallComponentSlot::ElevationRepresentation => t!("Ansichtsdarstellung").into_owned(),
    }
}

fn layer_filter_slot_view<'a>(
    title: String,
    layers: &'a [crate::app::AecLayerBuffer],
    is_explicit: bool,
    selected: &'a [LayerRef],
    mode_toggle: fn(bool) -> Message,
    layer_toggle: fn(LayerRef) -> Message,
) -> Element<'a, Message> {
    let mode_row = row![
        button(text(t!("Alle Schichten")).size(10))
            .style(if !is_explicit { button::primary } else { button::secondary })
            .padding([3, 8])
            .on_press(mode_toggle(false)),
        button(text(t!("Auswahl")).size(10))
            .style(if is_explicit { button::primary } else { button::secondary })
            .padding([3, 8])
            .on_press(mode_toggle(true)),
    ]
    .spacing(6);

    let mut section = column![text(title).size(10).style(muted), mode_row].spacing(4);

    if is_explicit {
        let mut items: Vec<Element<'a, Message>> = Vec::new();
        for (idx, lb) in layers.iter().enumerate() {
            let layer_ref = LayerRef {
                material_id: lb.material_id.clone(),
                role_tag: None,
                index: idx,
                // The UI edit buffer doesn't track stable layer identity;
                // matching here falls back to the material/role/index triple.
                layer_id: None,
            };
            let checked = selected.contains(&layer_ref);
            let label = if lb.material_id.is_empty() {
                format!("#{}", idx + 1)
            } else {
                format!("#{} {}", idx + 1, lb.material_id)
            };
            let lr = layer_ref.clone();
            items.push(
                iced::widget::checkbox(checked)
                    .label(label)
                    .on_toggle(move |_| layer_toggle(lr.clone()))
                    .size(12)
                    .text_size(10)
                    .into(),
            );
        }
        let checklist = iced::widget::Row::with_children(items)
            .spacing(10)
            .wrap()
            .vertical_spacing(4.0);
        section = section.push(container(checklist).padding(4));
    }

    section.into()
}
