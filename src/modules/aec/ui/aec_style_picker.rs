use iced::widget::{
    button, column, container, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Background, Border, Element, Fill, Theme};

use crate::app::{AecMessage, Message};
use crate::app::aec::engine::library::{
    combined_material_entries_with_session, combined_opening_style_entries_with_session,
    combined_floor_finish_style_entries_with_session, combined_slab_style_entries_with_session,
    combined_wall_style_entries_with_session, LibrarySource, StyleLibrary,
};
use crate::app::aec::engine::project::ProjectFile;
use crate::t;

fn source_badge<'a>(source: LibrarySource) -> Element<'a, Message> {
    let label = match source {
        LibrarySource::Standard => t!("Standard"),
        LibrarySource::Project => t!("Projekt"),
        LibrarySource::Session => t!("Sitzung"),
    };
    container(text(label).size(9))
        .padding([1, 5])
        .style(|theme: &Theme| container::Style {
            background: Some(Background::Color(
                theme.palette().background.strong.color.scale_alpha(0.55),
            )),
            text_color: Some(theme.palette().background.base.text.scale_alpha(0.85)),
            border: Border {
                radius: 3.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}

fn list_style(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        if selected {
            button::primary(theme, status)
        } else {
            button::subtle(theme, status)
        }
    }
}

/// Message opening the style picker for the properties-panel picker `field`.
pub fn open_for_properties_message(field: &str, handles: Vec<acadrust::Handle>) -> Message {
    crate::app::aec::msg(match field {
        "opening_style" => AecMessage::AecStylePickerOpenForOpeningProperties(handles),
        "slab_style" => AecMessage::AecStylePickerOpenForSlabProperties(handles),
        _ => AecMessage::AecStylePickerOpenForWallProperties(handles),
    })
}

fn picker_open_hook(field: &str, handles: &[u64]) -> Option<Box<dyn std::any::Any>> {
    if field.is_empty() {
        return Some(Box::new(crate::app::aec::msg(
            AecMessage::AecStylePickerOpenForActiveCommand,
        )));
    }
    let handles = handles.iter().map(|v| acadrust::Handle::new(*v)).collect();
    Some(Box::new(open_for_properties_message(field, handles)))
}

inventory::submit! {
    ocs_base::hooks::PickerOpenHook { open: picker_open_hook }
}

pub fn view_window<'a>(
    library: Option<&'a StyleLibrary>,
    project: Option<&'a ProjectFile>,
    session: Option<&'a StyleLibrary>,
    target: crate::app::StylePickerTarget,
    filter: &'a str,
    selection: Option<&'a str>,
    all_layer_names: Vec<String>,
    sizing: crate::ui::modal::ModalSizing,
) -> Element<'a, Message> {
    let Some(library) = library else {
        return container(text(t!("No style library loaded.")).size(12))
            .padding(16)
            .width(Fill)
            .into();
    };
    let material_sources: std::collections::HashMap<String, LibrarySource> =
        combined_material_entries_with_session(project, session)
            .into_iter()
            .map(|e| (e.material.style.id, e.source))
            .collect();
    let wall_style_sources: std::collections::HashMap<String, LibrarySource> =
        combined_wall_style_entries_with_session(project, session)
            .into_iter()
            .map(|e| (e.wall_style.style.id, e.source))
            .collect();

    let title = match target {
        crate::app::StylePickerTarget::WallStyleParent => t!("Select Parent Style"),
        crate::app::StylePickerTarget::LayerMaterial(_) => t!("Select Material"),
        crate::app::StylePickerTarget::OpeningComponentMaterial(_) => t!("Select Material"),
        crate::app::StylePickerTarget::LayerOverride(_) => t!("Select Layer Override"),
        crate::app::StylePickerTarget::WallPropertiesStyle => t!("Select Wall Style"),
        crate::app::StylePickerTarget::ActiveCommand => t!("Select Wall Style"),
        crate::app::StylePickerTarget::OpeningStyleParent => t!("Select Parent Style"),
        crate::app::StylePickerTarget::OpeningPropertiesStyle => t!("Select Opening Style"),
        crate::app::StylePickerTarget::SlabStyleParent => t!("Select Parent Style"),
        crate::app::StylePickerTarget::SlabStructuralStyleParent => t!("Select Parent Style"),
        crate::app::StylePickerTarget::SlabLayerMaterial(_) => t!("Select Material"),
        crate::app::StylePickerTarget::SlabStructuralLayerMaterial(_) => t!("Select Material"),
        crate::app::StylePickerTarget::SlabLayerOverride(_)
        | crate::app::StylePickerTarget::SlabStructuralLayerOverride(_)
        | crate::app::StylePickerTarget::FloorFinishLayerOverride(_) => t!("Select Layer Override"),
        crate::app::StylePickerTarget::SlabPropertiesStyle => t!("Select Slab Style"),
        crate::app::StylePickerTarget::FloorFinishStyleParent => t!("Select Parent Style"),
        crate::app::StylePickerTarget::FloorFinishLayerMaterial(_) => t!("Select Material"),
    };

    let query = filter.trim().to_lowercase();

    let content: Element<'_, Message> = match target {
        crate::app::StylePickerTarget::WallStyleParent
        | crate::app::StylePickerTarget::WallPropertiesStyle
        | crate::app::StylePickerTarget::ActiveCommand => {
            let tree = library.wall_style_tree();
            
            // If filtering, identify which nodes must remain visible (matches + their parents).
            let mut visible_ids = std::collections::HashSet::new();
            if !query.is_empty() {
                let styles_map: std::collections::HashMap<_, _> = library
                    .wall_styles
                    .iter()
                    .map(|ws| (ws.style.id.clone(), ws.style.clone()))
                    .collect();

                for node in &tree {
                    if node.style.style.name.to_lowercase().contains(&query) {
                        if let Ok(chain) = crate::app::aec::engine::style::resolve_chain(&styles_map, &node.style.style.id) {
                            for id in chain {
                                visible_ids.insert(id);
                            }
                        }
                    }
                }
            }

            let rows: Vec<Element<'_, Message>> = tree
                .into_iter()
                .filter(|node| {
                    query.is_empty() || visible_ids.contains(&node.style.style.id)
                })
                .map(|node| {
                    let is_selected = selection == Some(node.style.style.id.as_str());
                    let source = wall_style_sources
                        .get(&node.style.style.id)
                        .copied()
                        .unwrap_or(LibrarySource::Standard);
                    button(
                        row![
                            Space::new().width(node.depth as f32 * 20.0),
                            text(node.style.style.name.clone()).size(12),
                            Space::new().width(6),
                            source_badge(source),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(node.style.style.id.clone())))
                    .style(list_style(is_selected))
                    .padding([4, 8])
                    .width(Fill)
                    .into()
                })
                .collect();
            scrollable(column(rows).spacing(2)).into()
        }
        crate::app::StylePickerTarget::OpeningStyleParent
        | crate::app::StylePickerTarget::OpeningPropertiesStyle => {
            let opening_style_sources: std::collections::HashMap<String, LibrarySource> =
                combined_opening_style_entries_with_session(project, session)
                    .into_iter()
                    .map(|e| (e.opening_style.style.id, e.source))
                    .collect();
            let tree = library.opening_style_tree();
            let mut visible_ids = std::collections::HashSet::new();
            if !query.is_empty() {
                let styles_map: std::collections::HashMap<_, _> = library
                    .opening_styles
                    .iter()
                    .map(|os| (os.style.id.clone(), os.style.clone()))
                    .collect();
                for node in &tree {
                    if node.style.style.name.to_lowercase().contains(&query) {
                        if let Ok(chain) = crate::app::aec::engine::style::resolve_chain(
                            &styles_map,
                            &node.style.style.id,
                        ) {
                            for id in chain {
                                visible_ids.insert(id);
                            }
                        }
                    }
                }
            }
            let mut rows: Vec<Element<'_, Message>> = Vec::new();
            if matches!(
                target,
                crate::app::StylePickerTarget::OpeningStyleParent
            ) {
                let none_label = t!("(None)").into_owned();
                let is_selected = selection.is_none() || selection == Some("");
                rows.push(
                    button(text(none_label).size(12))
                        .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(
                            String::new(),
                        )))
                        .style(list_style(is_selected))
                        .padding([4, 8])
                        .width(Fill)
                        .into(),
                );
            }
            rows.extend(tree.into_iter().filter(|node| {
                query.is_empty() || visible_ids.contains(&node.style.style.id)
            }).map(|node| {
                let is_selected = selection == Some(node.style.style.id.as_str());
                let source = opening_style_sources
                    .get(&node.style.style.id)
                    .copied()
                    .unwrap_or(LibrarySource::Standard);
                button(
                    row![
                        Space::new().width(node.depth as f32 * 20.0),
                        text(format!(
                            "{} [{}]",
                            node.style.style.name,
                            node.style.kind.as_str()
                        ))
                        .size(12),
                        Space::new().width(6),
                        source_badge(source),
                    ]
                    .align_y(Alignment::Center),
                )
                .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(
                    node.style.style.id.clone(),
                )))
                .style(list_style(is_selected))
                .padding([4, 8])
                .width(Fill)
                .into()
            }));
            scrollable(column(rows).spacing(2)).into()
        }
        crate::app::StylePickerTarget::SlabStyleParent
        | crate::app::StylePickerTarget::SlabStructuralStyleParent
        | crate::app::StylePickerTarget::SlabPropertiesStyle => {
            let slab_style_sources: std::collections::HashMap<String, LibrarySource> =
                combined_slab_style_entries_with_session(project, session)
                    .into_iter()
                    .map(|e| (e.slab_style.style.id, e.source))
                    .collect();
            let tree = library.slab_style_tree();
            let mut visible_ids = std::collections::HashSet::new();
            if !query.is_empty() {
                let styles_map: std::collections::HashMap<_, _> = library
                    .slab_styles
                    .iter()
                    .map(|ss| (ss.style.id.clone(), ss.style.clone()))
                    .collect();
                for node in &tree {
                    if node.style.style.name.to_lowercase().contains(&query) {
                        if let Ok(chain) = crate::app::aec::engine::style::resolve_chain(
                            &styles_map,
                            &node.style.style.id,
                        ) {
                            for id in chain {
                                visible_ids.insert(id);
                            }
                        }
                    }
                }
            }
            let rows: Vec<Element<'_, Message>> = tree
                .into_iter()
                .filter(|node| query.is_empty() || visible_ids.contains(&node.style.style.id))
                .map(|node| {
                    let is_selected = selection == Some(node.style.style.id.as_str());
                    let source = slab_style_sources
                        .get(&node.style.style.id)
                        .copied()
                        .unwrap_or(LibrarySource::Standard);
                    button(
                        row![
                            Space::new().width(node.depth as f32 * 20.0),
                            text(node.style.style.name.clone()).size(12),
                            Space::new().width(6),
                            source_badge(source),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(
                        node.style.style.id.clone(),
                    )))
                    .style(list_style(is_selected))
                    .padding([4, 8])
                    .width(Fill)
                    .into()
                })
                .collect();
            scrollable(column(rows).spacing(2)).into()
        }

        crate::app::StylePickerTarget::FloorFinishStyleParent => {
            let sources: std::collections::HashMap<String, LibrarySource> =
                combined_floor_finish_style_entries_with_session(project, session)
                    .into_iter()
                    .map(|e| (e.finish_style.style.id, e.source))
                    .collect();
            let mut rows: Vec<Element<'_, Message>> = Vec::new();
            let none_label = t!("(None)").into_owned();
            let none_selected = selection.is_none() || selection == Some("");
            rows.push(
                button(text(none_label).size(12))
                    .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(
                        String::new(),
                    )))
                    .style(list_style(none_selected))
                    .padding([4, 8])
                    .width(Fill)
                    .into(),
            );
            rows.extend(
                library
                    .floor_finish_styles
                    .iter()
                    .filter(|s| query.is_empty() || s.style.name.to_lowercase().contains(&query))
                    .map(|s| {
                        let is_selected = selection == Some(s.style.id.as_str());
                        let source = sources
                            .get(&s.style.id)
                            .copied()
                            .unwrap_or(LibrarySource::Standard);
                        button(
                            row![
                                text(s.style.name.clone()).size(12),
                                Space::new().width(6),
                                source_badge(source),
                            ]
                            .align_y(Alignment::Center),
                        )
                        .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(
                            s.style.id.clone(),
                        )))
                        .style(list_style(is_selected))
                        .padding([4, 8])
                        .width(Fill)
                        .into()
                    }),
            );
            scrollable(column(rows).spacing(2)).into()
        }
        crate::app::StylePickerTarget::LayerMaterial(_)
        | crate::app::StylePickerTarget::OpeningComponentMaterial(_)
        | crate::app::StylePickerTarget::FloorFinishLayerMaterial(_)
        | crate::app::StylePickerTarget::SlabLayerMaterial(_)
        | crate::app::StylePickerTarget::SlabStructuralLayerMaterial(_) => {
            let rows: Vec<Element<'_, Message>> = library.materials
                .iter()
                .filter(|m| query.is_empty() || m.name.to_lowercase().contains(&query))
                .map(|m| {
                    let is_selected = selection == Some(m.id.as_str());
                    let source = material_sources
                        .get(&m.id)
                        .copied()
                        .unwrap_or(LibrarySource::Standard);
                    button(
                        row![
                            text(m.name.clone()).size(12),
                            Space::new().width(6),
                            source_badge(source),
                        ]
                        .align_y(Alignment::Center),
                    )
                        .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(m.id.clone())))
                        .style(list_style(is_selected))
                        .padding([4, 8])
                        .width(Fill)
                        .into()
                })
                .collect();
            scrollable(column(rows).spacing(2)).into()
        }
        crate::app::StylePickerTarget::LayerOverride(_)
        | crate::app::StylePickerTarget::SlabLayerOverride(_)
        | crate::app::StylePickerTarget::SlabStructuralLayerOverride(_)
        | crate::app::StylePickerTarget::FloorFinishLayerOverride(_) => {
            let default_label = t!("(Default)").into_owned();
            let rows: Vec<Element<'_, Message>> = std::iter::once(default_label.clone())
                .chain(all_layer_names.into_iter())
                .filter(|name| query.is_empty() || name.to_lowercase().contains(&query))
                .map(|name| {
                    let value = if name == default_label { String::new() } else { name.clone() };
                    let is_selected = selection == Some(value.as_str())
                        || (selection.is_none() && name == default_label);
                    button(text(name).size(12))
                        .on_press(crate::app::aec::msg(AecMessage::AecStylePickerSelect(value)))
                        .style(list_style(is_selected))
                        .padding([4, 8])
                        .width(Fill)
                        .into()
                })
                .collect();
            scrollable(column(rows).spacing(2)).into()
        }
    };

    column![
        row![
            text(title).size(14),
            Space::new().width(Fill),
            button(text("✕").size(12))
                .style(button::subtle)
                .on_press(crate::app::aec::msg(AecMessage::AecStylePickerCancel)),
        ]
        .align_y(Alignment::Center),
        text_input(t!("Search...").as_ref(), filter)
            .on_input(|v| crate::app::aec::msg(AecMessage::AecStylePickerFilterChanged(v)))
            .size(12)
            .padding([4, 8]),
        {
            let mut main_content = row![container(content)
                .height(Fill)
                .width(Fill)
                .style(|theme: &Theme| container::Style {
                    border: Border {
                        color: theme.palette().background.neutral.color,
                        width: 1.0,
                        radius: 3.0.into(),
                    },
                    ..Default::default()
                })]
            .spacing(10);

            if matches!(
                target,
                crate::app::StylePickerTarget::WallStyleParent
                    | crate::app::StylePickerTarget::WallPropertiesStyle
                    | crate::app::StylePickerTarget::ActiveCommand
            ) {
                if let Some(selected_id) = selection {
                    let styles_map: std::collections::HashMap<_, _> = library
                        .wall_styles
                        .iter()
                        .map(|ws| (ws.style.id.clone(), ws.clone()))
                        .collect();

                    if let Ok(effective) = crate::app::aec::engine::wall_style::effective_layers(
                        &styles_map,
                        &selected_id.to_string(),
                    ) {
                        if !effective.is_empty() {
                            let preview_rows: Vec<Element<'_, Message>> = effective
                                .into_iter()
                                .map(|l| {
                                    let mat_name = library
                                        .materials
                                        .iter()
                                        .find(|m| m.id == l.material_id)
                                        .map(|m| m.name.clone())
                                        .unwrap_or_else(|| l.material_id.clone());
                                    row![
                                        text(mat_name).size(10).width(120),
                                        text(l.thickness.to_cm_display_string()).size(10).width(40),
                                        text(format!("{:?}", l.function)).size(10).width(70),
                                    ]
                                    .spacing(4)
                                    .into()
                                })
                                .collect();

                            let preview_pane = column![
                                text(t!("Effective Buildup (Preview)")).size(11).style(
                                    |theme: &Theme| iced::widget::text::Style {
                                        color: Some(
                                            theme.palette().background.base.text.scale_alpha(0.65)
                                        ),
                                    }
                                ),
                                row![
                                    text(t!("Material")).size(9).style(
                                        |theme: &Theme| iced::widget::text::Style {
                                            color: Some(
                                                theme.palette().background.base.text.scale_alpha(
                                                    0.65
                                                )
                                            ),
                                        }
                                    ).width(120),
                                    text(t!("Thick (cm)")).size(9).style(
                                        |theme: &Theme| iced::widget::text::Style {
                                            color: Some(
                                                theme.palette().background.base.text.scale_alpha(
                                                    0.65
                                                )
                                            ),
                                        }
                                    ).width(40),
                                    text(t!("Function")).size(9).style(
                                        |theme: &Theme| iced::widget::text::Style {
                                            color: Some(
                                                theme.palette().background.base.text.scale_alpha(
                                                    0.65
                                                )
                                            ),
                                        }
                                    ).width(70),
                                ]
                                .spacing(4),
                                scrollable(column(preview_rows).spacing(2)).height(Fill),
                            ]
                            .spacing(5)
                            .width(250);

                            main_content = main_content.push(preview_pane);
                        }
                    }
                }
            }
            main_content
        },
        row![
            Space::new().width(Fill),
            button(text(t!("Cancel")).size(12))
                .style(button::subtle)
                .padding([6, 12])
                .on_press(crate::app::aec::msg(AecMessage::AecStylePickerCancel)),
            button(text(t!("Select")).size(12))
                .style(button::primary)
                .padding([6, 12])
                .on_press(crate::app::aec::msg(AecMessage::AecStylePickerConfirm)),
        ]
        .spacing(10)
    ]
    .spacing(10)
    .padding(15)
    .width(sizing.width)
    .height(sizing.height)
    .into()
}
