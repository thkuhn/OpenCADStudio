use super::*;
use iced::widget::{column, row};

pub(super) fn divisions_tab<'a>(form: &OpeningStyleFormState<'a>) -> Element<'a, Message> {
    let style = form_preview_style(form);
    let width = crate::app::aec::styles::opening_style_manager::parse_dim(form.width)
        .unwrap_or(style.default_width);
    let height = crate::app::aec::styles::opening_style_manager::parse_dim(form.height)
        .unwrap_or(style.default_height);
    let selected_index = form.selected_cell.unwrap_or(0);
    let root = form.authored_grid.cloned().unwrap_or_else(|| style.grid.clone());
    let (level, level_width, level_height) =
        crate::app::aec::engine::construction_grid::grid_at_path(
            &root,
            width,
            height,
            form.grid_path,
        )
        .unwrap_or((&root, width, height));
    let level = level.clone();
    let resolved = crate::app::aec::engine::construction_grid::resolve_grid(
        &level,
        level_width,
        level_height,
    );
    let selected_resolved = resolved.cells.get(selected_index);
    let selected_kind = selected_resolved
        .map(|cell| fill_to_kind(&cell.cell.fill))
        .unwrap_or(OpeningCellKind::Glass);
    let selected_hinge = selected_resolved.and_then(|cell| cell.cell.operation);
    let kind_options: Vec<String> = OpeningCellKind::catalogue()
        .iter()
        .map(|kind| kind.as_str().to_string())
        .collect();
    let kind_selector = pick_list(
        Some(selected_kind.as_str().to_string()),
        kind_options,
        |value: &String| value.clone(),
    )
    .on_select(move |value| {
        crate::app::aec::msg(AecMessage::AecOpeningStyleManagerCellKindChanged(
            selected_index,
            value,
        ))
    })
    .text_size(11)
    .width(130);
    let edge_properties: Element<'a, Message> = if let Some((vertical, index)) = form.selected_grid_edge {
        use crate::app::aec::engine::construction_grid::{
            format_track_measure, TrackEnd, TrackMeeting,
        };
        let axis = if vertical { "vertical" } else { "horizontal" };
        let tracks = if vertical { &level.columns } else { &level.rows };
        let resolved_tracks = if vertical { &resolved.columns } else { &resolved.rows };
        if let (Some(track), Some(resolved_track)) =
            (tracks.get(index), resolved_tracks.get(index))
        {
            let edge_label = tr!("aec", "opening-grid-edge");
            let selected_meeting = match track.meeting {
                TrackMeeting::Mullion => "mullion",
                TrackMeeting::Stulp {
                    bearer: TrackEnd::Start,
                } => "stulp-left",
                TrackMeeting::Stulp {
                    bearer: TrackEnd::End,
                } => "stulp-right",
                TrackMeeting::Flush => "flush",
            };
            let meeting_options = vec![
                ("mullion".to_string(), tr!("aec", "opening-grid-mullion")),
                ("stulp-left".to_string(), tr!("aec", "opening-grid-stulp-left")),
                ("stulp-right".to_string(), tr!("aec", "opening-grid-stulp-right")),
                ("flush".to_string(), tr!("aec", "opening-grid-no-bar")),
            ];
            let meeting_value = meeting_options
                .iter()
                .find(|(value, _)| value == selected_meeting)
                .cloned();
            let measure = form
                .grid_measure
                .map(str::to_string)
                .unwrap_or_else(|| format_track_measure(track.measure));
            column![
                text(edge_label).size(10).style(muted),
                row![
                    text(tr!("aec", "opening-grid-edge-kind")).size(10).width(78),
                    pick_list(meeting_value, meeting_options, |item: &(String, String)| item.1.clone())
                        .on_select(move |(value, _)| {
                            crate::app::aec::msg(AecMessage::AecOpeningStyleManagerGridMeeting(
                                axis.to_string(), index, value,
                            ))
                        })
                        .text_size(11)
                        .width(150),
                ]
                .spacing(4)
                .align_y(iced::Center),
                row![
                    text(tr!("aec", "opening-grid-measure")).size(10).width(78),
                    text_input("", &measure)
                        .on_input(move |value| {
                            crate::app::aec::msg(AecMessage::AecOpeningStyleManagerGridMeasure(
                                axis.to_string(), index, value,
                            ))
                        })
                        .size(11)
                        .padding([3, 5])
                        .width(100),
                    text(tr!("aec", "opening-grid-measure-example")).size(9),
                    text(format!(
                        "{} m",
                        crate::app::aec::styles::opening_style_manager::format_dim(
                            resolved_track.end - resolved_track.start
                        )
                    ))
                    .size(10),
                ]
                .spacing(4)
                .align_y(iced::Center),
                button(text("\u{00d7}").size(12))
                    .padding([2, 8])
                    .on_press(crate::app::aec::msg(
                        AecMessage::AecOpeningStyleManagerDivisionRemove(axis.to_string(), index),
                    )),
            ]
            .spacing(5)
            .into()
        } else {
            text(tr!("aec", "opening-grid-select-edge")).size(10).style(muted).into()
        }
    } else if let Some(cell) = selected_resolved {
        let hinge_options = vec![
            ("".to_string(), tr!("aec", "opening-cell-style-default")),
            ("TurnStart".to_string(), tr!("aec", "opening-op-turn-left")),
            ("TurnEnd".to_string(), tr!("aec", "opening-op-turn-right")),
            ("TiltTurnStart".to_string(), tr!("aec", "opening-op-tiltturn-left")),
            ("TiltTurnEnd".to_string(), tr!("aec", "opening-op-tiltturn-right")),
            ("Tilt".to_string(), tr!("aec", "opening-op-tilt")),
            ("PivotStart".to_string(), tr!("aec", "opening-op-pivot-vertical")),
            ("PivotHStart".to_string(), tr!("aec", "opening-op-pivot-horizontal")),
            ("SlideStart".to_string(), tr!("aec", "opening-op-slide-left")),
            ("SlideEnd".to_string(), tr!("aec", "opening-op-slide-right")),
            ("SlideVEnd".to_string(), tr!("aec", "opening-op-slide-up")),
            ("SlideVStart".to_string(), tr!("aec", "opening-op-slide-down")),
            ("FoldStart".to_string(), tr!("aec", "opening-op-fold-left")),
            ("FoldEnd".to_string(), tr!("aec", "opening-op-fold-right")),
        ];
        let hinge_value = hinge_options
            .iter()
            .find(|(value, _)| value == selected_hinge.map_or("", LeafOperation::as_str))
            .cloned();
        let hinge_selector: Element<'a, Message> = if selected_kind.permits_hinge() {
            pick_list(hinge_value, hinge_options, |item: &(String, String)| item.1.clone())
                .on_select(move |(value, _)| {
                    crate::app::aec::msg(AecMessage::AecOpeningStyleManagerCellHingeChanged(
                        selected_index,
                        value,
                    ))
                })
                .text_size(11)
                .width(200)
                .into()
        } else {
            text(tr!("aec", "opening-cell-hinge-not-applicable"))
                .size(11)
                .style(muted)
                .into()
        };
        let swing_options = vec![
            ("".to_string(), tr!("aec", "opening-cell-style-default")),
            (
                SwingSide::Exterior.as_str().to_string(),
                tr!("aec", "opening-swing-exterior"),
            ),
            (
                SwingSide::Interior.as_str().to_string(),
                tr!("aec", "opening-swing-interior"),
            ),
        ];
        let swing_value = swing_options
            .iter()
            .find(|(value, _)| {
                value == cell.cell.swing.map_or("", SwingSide::as_str)
            })
            .cloned();
        let swing_selector = pick_list(swing_value, swing_options, |item: &(String, String)| item.1.clone())
            .on_select(move |(value, _)| {
                crate::app::aec::msg(AecMessage::AecOpeningStyleManagerCellSwingChanged(
                    selected_index,
                    value,
                ))
            })
            .text_size(11)
            .width(200);
        let angle_default = tr!("aec", "opening-cell-style-default");
        let angle_value = cell.cell.angle_deg.map(format_dim).unwrap_or_default();
        column![
            text(tr!("aec", "opening-selected-cell")).size(10).style(muted),
            row![text(opening_label("opening-cell-kind")).size(10).width(55), kind_selector]
                .spacing(4)
                .align_y(iced::Center),
            row![text(opening_label("opening-cell-hinge")).size(10).width(55), hinge_selector]
                .spacing(4)
                .align_y(iced::Center),
            row![text(tr!("aec", "opening-cell-swing")).size(10).width(55), swing_selector]
                .spacing(4)
                .align_y(iced::Center),
            row![
                text(tr!("aec", "opening-cell-angle")).size(10).width(100),
                text_input(&angle_default, &angle_value)
                .on_input(move |value| {
                    crate::app::aec::msg(AecMessage::AecOpeningStyleManagerCellAngleChanged(
                        selected_index,
                        value,
                    ))
                })
                .size(11)
                .padding([3, 5])
                .width(130),
            ]
            .spacing(4)
            .align_y(iced::Center),
            {
                let span = |label: &'static str, action: &'static str, tip: String| {
                    let message = if action == "nest" {
                        AecMessage::AecOpeningStyleManagerGridEnter(selected_index)
                    } else {
                        AecMessage::AecOpeningStyleManagerCellSpan(action.to_string())
                    };
                    let btn = button(text(label).size(12))
                        .padding([2, 8])
                        .on_press(crate::app::aec::msg(message));
                    iced::widget::tooltip(
                        btn,
                        container(text(tip).size(11))
                            .padding([4, 8])
                            .style(|theme: &Theme| container::Style {
                                background: Some(theme.palette().background.base.color.into()),
                                border: iced::Border {
                                    color: theme.palette().background.base.text.scale_alpha(0.4),
                                    width: 1.0,
                                    radius: 4.0.into(),
                                },
                                text_color: Some(theme.palette().background.base.text),
                                ..Default::default()
                            }),
                        iced::widget::tooltip::Position::Top,
                    )
                };
                row![
                    span("\u{25c0}", "join-left", tr!("aec", "opening-grid-join-left")),
                    span("\u{25b6}", "join-right", tr!("aec", "opening-grid-join-right")),
                    span("\u{25b2}", "join-down", tr!("aec", "opening-grid-join-up")),
                    span("\u{25bc}", "join-up", tr!("aec", "opening-grid-join-down")),
                    span("\u{229f}", "split", tr!("aec", "opening-grid-split")),
                    span("\u{229e}", "nest", tr!("aec", "opening-grid-nest")),
                ]
                .spacing(4)
            },
        ]
        .spacing(5)
        .width(FillLen)
        .into()
    } else {
        text(tr!("aec", "opening-grid-select-cell")).size(10).style(muted).into()
    };
    let mut grid_heading = row![text(opening_label("opening-grid")).size(11).style(muted), Space::new()];
    let path_label = form
        .grid_path
        .iter()
        .map(|(column, row)| {
            let column = char::from(b'A' + (*column as u8).min(25));
            format!("{column}{}", row + 1)
        })
        .collect::<Vec<_>>()
        .join(" > ");
    if !path_label.is_empty() {
        grid_heading = grid_heading.push(text(path_label).size(10).style(muted));
    }
    if !form.grid_path.is_empty() {
        grid_heading = grid_heading.push(
            button(text(tr!("aec", "opening-grid-up")).size(10))
                .padding([3, 8])
                .on_press(crate::app::aec::msg(AecMessage::AecOpeningStyleManagerGridBack)),
        );
    }
    let raster_content = column![
        grid_heading,
        row![
            container(
                crate::app::aec::ui::style_manager::forms::opening_division_sketch::view(
                    &level,
                    level_width,
                    level_height,
                    style.kind,
                    form.selected_cell,
                    form.selected_grid_edge,
                    form.hinge,
                ),
            )
            .width(iced::Length::FillPortion(3))
            .height(FillLen),
            iced::widget::scrollable(
                column![
                    edge_properties,
                    text(tr!("aec", "opening-division-sketch-hint")).size(10).style(muted),
                ]
                .spacing(8)
                .padding(iced::Padding { top: 0.0, right: 12.0, bottom: 0.0, left: 0.0 })
                .width(FillLen),
            )
            .width(iced::Length::FillPortion(2))
            .height(FillLen),
        ]
        .spacing(12)
        .height(FillLen),
    ]
    .spacing(6)
    .height(FillLen);
    container(raster_content)
        .padding(8)
        .width(FillLen)
        .height(380)
        .style(|theme: &Theme| container::Style {
            background: Some(
                theme
                    .palette()
                    .background
                    .neutral
                    .color
                    .scale_alpha(0.08)
                    .into(),
            ),
            border: Border {
                color: theme.palette().background.neutral.color,
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        })
        .into()
}

pub(super) fn leaf_defaults_view<'a>(form: &OpeningStyleFormState<'a>) -> Element<'a, Message> {
    let style_hinge = pick_list(
        Some(form.hinge.as_str().to_string()),
        vec!["Left".to_string(), "Right".to_string()],
        |value: &String| value.clone(),
    )
    .on_select(|value| {
        crate::app::aec::msg(AecMessage::AecOpeningStyleManagerHingeChanged(value))
    })
    .text_size(10)
    .width(100);
    let style_swing = pick_list(
        Some(form.swing_side.as_str().to_string()),
        vec![
            SwingSide::Exterior.as_str().to_string(),
            SwingSide::Interior.as_str().to_string(),
        ],
        |value: &String| match value.as_str() {
            "Interior" => tr!("aec", "opening-swing-interior"),
            _ => tr!("aec", "opening-swing-exterior"),
        },
    )
    .on_select(|value| crate::app::aec::msg(AecMessage::AecOpeningStyleManagerSwingChanged(value)))
    .text_size(10)
    .width(120);
    column![
        text(t!("Default")).size(10).style(muted),
        row![
            text(opening_label("opening-cell-hinge")).size(10).width(70),
            style_hinge,
        ]
        .spacing(8)
        .align_y(iced::Center),
        row![
            text(tr!("aec", "opening-cell-swing")).size(10).width(70),
            style_swing,
        ]
        .spacing(8)
        .align_y(iced::Center),
    ]
    .spacing(7)
    .into()
}

pub(super) fn fill_to_kind(
    fill: &crate::app::aec::engine::construction_grid::CellFill,
) -> OpeningCellKind {
    use crate::app::aec::engine::construction_grid::CellFill;
    match fill {
        CellFill::Glass | CellFill::Nested(_) => OpeningCellKind::Glass,
        CellFill::Opaque => OpeningCellKind::Opaque,
        CellFill::Door => OpeningCellKind::DoorLeaf,
        CellFill::Fixed => OpeningCellKind::Fixed,
    }
}

pub(super) fn meter_list_editor<'a>(
    label: &'static str,
    axis: &'static str,
    field_prefix: &'static str,
    values: &'a [String],
) -> Element<'a, Message> {
    let mut list = column![text(opening_label(label)).size(10).style(muted)].spacing(2);
    for (index, value) in values.iter().enumerate() {
        let field = format!("{field_prefix}:{index}");
        let remove_axis = axis.to_string();
        list = list.push(
            row![
                text_input("", value)
                    .on_input(move |value| {
                        crate::app::aec::msg(AecMessage::AecOpeningStyleManagerDimChanged(
                            field.clone(),
                            value,
                        ))
                    })
                    .size(11)
                    .padding([2, 5]),
                text("m").size(10),
                iced::widget::tooltip(
                    button(text("×").size(11))
                        .padding([2, 5])
                        .on_press(crate::app::aec::msg(
                            AecMessage::AecOpeningStyleManagerDivisionRemove(
                                remove_axis.clone(),
                                index,
                            ),
                        )),
                    container(text(tr!("aec", "opening-grid-line-remove")).size(11))
                        .padding([4, 8])
                        .style(|theme: &Theme| container::Style {
                            background: Some(theme.palette().background.base.color.into()),
                            border: iced::Border {
                                color: theme.palette().background.base.text.scale_alpha(0.4),
                                width: 1.0,
                                radius: 4.0.into(),
                            },
                            text_color: Some(theme.palette().background.base.text),
                            ..Default::default()
                        }),
                    iced::widget::tooltip::Position::Top,
                ),
            ]
            .spacing(4)
            .align_y(iced::Center),
        );
    }
    list.push(
        button(text("+").size(11))
            .padding([3, 7])
            .on_press(crate::app::aec::msg(AecMessage::AecOpeningStyleManagerDivisionAdd(
                axis.to_string(),
            ))),
    )
    .into()
}

pub(super) fn symbol_tab<'a>(form: &OpeningStyleFormState<'a>) -> Element<'a, Message> {
    column![
        text(opening_label("opening-family-blocks")).size(11).style(muted),
        family_row("plan", "opening-family-plan", form.plan_block, form.plan_placement),
        family_row(
            "section",
            "opening-family-section",
            form.section_block,
            form.section_placement,
        ),
        family_row(
            "elevation",
            "opening-family-elevation",
            form.elevation_block,
            form.elevation_placement,
        ),
    ]
    .spacing(4)
    .into()
}

