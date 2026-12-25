//! Renders a status-bar pill that a module described as plain data
//! (`ocs_base::hooks::StatusPill`). Clicks carry action ids, which the
//! registered action hooks turn into messages.

use iced::widget::{button, container, mouse_area, row, text};
use iced::{Element, Fill};
use ocs_base::hooks::{StatusPill, StatusRow, StatusRowKind};

use super::{menu_tip, popup_pill, status_menu};
use crate::ui::message::Message;

/// The message an action id stands for, if a hook knows it.
fn message_for(id: &str) -> Option<Message> {
    ocs_base::hooks::resolve_status_action(id)?
        .downcast::<Message>()
        .ok()
        .map(|m| *m)
}

pub(super) fn view(pill: StatusPill, tooltip_hidden: bool) -> Element<'static, Message> {
    let StatusPill {
        label,
        tooltip,
        menu_width,
        rows,
        right_click,
    } = pill;
    let entries = rows
        .into_iter()
        .map(|r| status_menu::Entry::close(row_view(r)))
        .collect();
    let menu = status_menu::menu_bar(
        menu_tip(popup_pill(label), tooltip.into(), tooltip_hidden),
        entries,
        menu_width,
    );
    let area = mouse_area(menu);
    match right_click.as_deref().and_then(message_for) {
        Some(msg) => area.on_right_press(msg).into(),
        None => area.into(),
    }
}

fn row_view(r: StatusRow) -> Element<'static, Message> {
    let msg = r.action.as_deref().and_then(message_for);
    match r.kind {
        StatusRowKind::Heading => heading(r.label),
        StatusRowKind::Info => container(text(r.label).size(11)).padding([4, 10]).into(),
        StatusRowKind::Choice { checked } => {
            let content = row![
                crate::ui::icons::themed_check_cell(checked),
                text(r.label).size(11)
            ]
            .spacing(6)
            .align_y(iced::Center);
            clickable(button(content).style(button::subtle).padding([4, 10]), msg)
        }
        StatusRowKind::Primary => clickable(
            button(text(r.label).size(11))
                .style(button::primary)
                .padding([5, 10]),
            msg,
        ),
    }
}

fn clickable<'a>(
    b: iced::widget::Button<'a, Message>,
    msg: Option<Message>,
) -> Element<'a, Message> {
    let b = b.width(Fill);
    match msg {
        Some(m) => b.on_press(m).into(),
        None => b.into(),
    }
}

/// Left-aligned, bold section heading with a subtle background band.
fn heading(label: String) -> Element<'static, Message> {
    container(
        text(label)
            .size(11)
            .font(iced::Font {
                weight: iced::font::Weight::Bold,
                ..iced::Font::DEFAULT
            })
            .align_x(iced::alignment::Horizontal::Left)
            .width(Fill),
    )
    .width(Fill)
    .padding([4, 10])
    .style(|theme: &iced::Theme| {
        let palette = theme.palette();
        container::Style {
            background: Some(palette.background.neutral.color.into()),
            text_color: Some(palette.background.neutral.text),
            ..Default::default()
        }
    })
    .into()
}
