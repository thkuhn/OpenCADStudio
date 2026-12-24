//! AEC status-bar pills (project and plan kind / 2D-3D-Alle override).
//!
//! The core status bar knows nothing about AEC: this file registers two hooks
//! (`ocs_base::hooks`) that describe the pills as plain data and turn the
//! action ids of their menu rows back into messages.

use std::any::Any;

use ocs_base::hooks::{
    StatusActionHook, StatusPill, StatusPillsHook, StatusRow, StatusRowKind,
};

use crate::app::{AecMessage, Message, OpenCADStudio};
use crate::app::aec::engine::display_component::RepresentationMode;
use crate::t;

const ACT_PROJECT_OPEN: &str = "aec.project.open";
const ACT_PLAN_NONE: &str = "aec.plan.none";
const ACT_PLAN_PREFIX: &str = "aec.plan:";
const ACT_MODE_DEFAULT: &str = "aec.mode.default";
const ACT_MODE_PREFIX: &str = "aec.mode:";
const ACT_STYLES_PLAN_KINDS: &str = "aec.styles.plankinds";

fn row(kind: StatusRowKind, label: String, action: Option<String>) -> StatusRow {
    StatusRow {
        kind,
        label,
        action,
    }
}

fn mode_name(mode: RepresentationMode) -> &'static str {
    match mode {
        RepresentationMode::TwoD => "2D",
        RepresentationMode::ThreeD => "3D",
        RepresentationMode::All => "Alle",
    }
}

fn mode_from_name(name: &str) -> Option<RepresentationMode> {
    [
        RepresentationMode::TwoD,
        RepresentationMode::ThreeD,
        RepresentationMode::All,
    ]
    .into_iter()
    .find(|m| mode_name(*m) == name)
}

/// Project pill: heading, active project (read-only), manage entry.
pub fn project_pill(active_project: Option<&str>) -> StatusPill {
    let label = match active_project {
        Some(name) => t!("Projekt: %{name}", name = name).into_owned(),
        None => t!("Kein Projekt").into_owned(),
    };
    StatusPill {
        label,
        tooltip: t!("Active AEC project\nClick to change · Right-click opens the Project Explorer")
            .into_owned(),
        menu_width: 150.0,
        rows: vec![
            row(StatusRowKind::Heading, t!("Projekt").into_owned(), None),
            row(
                StatusRowKind::Info,
                active_project
                    .map(str::to_owned)
                    .unwrap_or_else(|| t!("Kein Projekt").into_owned()),
                None,
            ),
            row(
                StatusRowKind::Primary,
                t!("Verwalten...").into_owned(),
                Some(ACT_PROJECT_OPEN.into()),
            ),
        ],
        right_click: Some(ACT_PROJECT_OPEN.into()),
    }
}

/// Plan-kind pill: plan kinds plus the session 2D / 3D / Alle override.
///
/// - `current_name`: active `DisplayConfig` of the tab, if any.
/// - `plan_names`: all `DisplayConfig` names in library order.
/// - `representation_override`: session override, `None` = plan default.
/// - `representation_mode`: effective mode shown in the label.
pub fn plan_pill(
    current_name: Option<&str>,
    plan_names: Vec<String>,
    representation_override: Option<RepresentationMode>,
    representation_mode: RepresentationMode,
) -> StatusPill {
    let mode_short = mode_name(representation_mode);
    let plan_name_label = current_name
        .map(str::to_owned)
        .unwrap_or_else(|| t!("Kein Plan").into_owned());
    let star = if representation_override.is_some() { "*" } else { "" };
    let choice = |label: String, checked: bool, action: String| {
        row(StatusRowKind::Choice { checked }, label, Some(action))
    };

    let mut rows = vec![
        row(StatusRowKind::Heading, t!("Planarten").into_owned(), None),
        choice(
            t!("Kein Plan").into_owned(),
            current_name.is_none(),
            ACT_PLAN_NONE.into(),
        ),
    ];
    rows.extend(plan_names.into_iter().map(|name| {
        let active = current_name == Some(name.as_str());
        let action = format!("{ACT_PLAN_PREFIX}{name}");
        choice(name, active, action)
    }));
    rows.push(row(
        StatusRowKind::Heading,
        t!("Darstellung").into_owned(),
        None,
    ));
    rows.push(choice(
        t!("Planart-Standard").into_owned(),
        representation_override.is_none(),
        ACT_MODE_DEFAULT.into(),
    ));
    for mode in [
        RepresentationMode::TwoD,
        RepresentationMode::ThreeD,
        RepresentationMode::All,
    ] {
        rows.push(choice(
            mode_name(mode).to_string(),
            representation_override == Some(mode),
            format!("{ACT_MODE_PREFIX}{}", mode_name(mode)),
        ));
    }
    rows.push(row(
        StatusRowKind::Primary,
        t!("Manage...").into_owned(),
        Some(ACT_STYLES_PLAN_KINDS.into()),
    ));

    StatusPill {
        label: format!("Planart: {plan_name_label} · {mode_short}{star}"),
        tooltip: t!(
            "Planart und Darstellung 2D / 3D / Alle\nClick to change · Right-click opens the Styles manager"
        )
        .into_owned(),
        menu_width: 150.0,
        rows,
        right_click: Some(ACT_STYLES_PLAN_KINDS.into()),
    }
}

/// Open `AEC_STYLES` at the *Planarten* node.
pub fn styles_open_message() -> Message {
    crate::app::aec::msg(AecMessage::AecStylesOpen(
        crate::app::aec::ui::style_manager::StylesNode::PlanKinds,
    ))
}

fn pills(host: &dyn Any, tab: usize) -> Vec<StatusPill> {
    let Some(app) = host.downcast_ref::<OpenCADStudio>() else {
        return Vec::new();
    };
    let project = app.aec.aec_project_explorer_file.as_ref().map(|_| {
        app.aec
            .aec_project_explorer_path
            .as_ref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| t!("Unsaved Project").into_owned())
    });
    let (plan, plan_names, over, mode) = app.aec_status_bar_display_state(tab);
    vec![
        project_pill(project.as_deref()),
        plan_pill(plan.as_deref(), plan_names, over, mode),
    ]
}

fn resolve(id: &str) -> Option<Box<dyn Any>> {
    let msg = match id {
        ACT_PROJECT_OPEN => crate::app::aec::msg(AecMessage::AecProjectExplorerOpen),
        ACT_PLAN_NONE => crate::app::aec::msg(AecMessage::AecActiveDisplayConfigSelected(None)),
        ACT_MODE_DEFAULT => crate::app::aec::msg(AecMessage::AecRepresentationOverrideSelected(None)),
        ACT_STYLES_PLAN_KINDS => styles_open_message(),
        _ => {
            if let Some(name) = id.strip_prefix(ACT_PLAN_PREFIX) {
                crate::app::aec::msg(AecMessage::AecActiveDisplayConfigSelected(Some(
                    name.to_string(),
                )))
            } else if let Some(mode) = id.strip_prefix(ACT_MODE_PREFIX) {
                crate::app::aec::msg(AecMessage::AecRepresentationOverrideSelected(Some(
                    mode_from_name(mode)?,
                )))
            } else {
                return None;
            }
        }
    };
    Some(Box::new(msg))
}

inventory::submit! {
    StatusPillsHook { pills }
}

inventory::submit! {
    StatusActionHook { resolve }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_round_trip_to_messages() {
        for id in [
            ACT_PROJECT_OPEN,
            ACT_PLAN_NONE,
            ACT_MODE_DEFAULT,
            ACT_STYLES_PLAN_KINDS,
            "aec.plan:Entwurf",
            "aec.mode:3D",
        ] {
            let boxed = ocs_base::hooks::resolve_status_action(id).expect(id);
            assert!(boxed.downcast::<Message>().is_ok(), "{id}");
        }
        assert!(ocs_base::hooks::resolve_status_action("aec.mode:7D").is_none());
        assert!(ocs_base::hooks::resolve_status_action("other").is_none());
    }

    #[test]
    fn plan_pill_marks_override_and_checks_active_rows() {
        let pill = plan_pill(
            Some("A"),
            vec!["A".into(), "B".into()],
            Some(RepresentationMode::ThreeD),
            RepresentationMode::ThreeD,
        );
        assert!(pill.label.ends_with("3D*"));
        let checked: Vec<&str> = pill
            .rows
            .iter()
            .filter(|r| matches!(r.kind, StatusRowKind::Choice { checked: true }))
            .map(|r| r.label.as_str())
            .collect();
        assert_eq!(checked, vec!["A", "3D"]);
    }
}
