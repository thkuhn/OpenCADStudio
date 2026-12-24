//! AEC modal windows (formerly `src/ui/window/aec_*.rs`).

pub mod aec_junction_editor;
pub mod context_menu;
pub mod aec_plan_manager;
mod plan_labels;
pub mod aec_project_explorer;
pub mod aec_storey_settings;
pub mod aec_style_picker;
pub(crate) mod aec_ui_util;
pub mod color_pick;
pub mod modal_kind;
pub mod modal_parts;
pub mod modal_views;
pub mod modal_windows;
pub mod plan_popup;
pub mod save_drop;
pub mod style_manager;

pub use aec_ui_util::{acad_color_to_editor_string, editor_string_to_acad_color};
pub use color_pick::{color_target, from_color_target, AecColorPickTarget};
pub use modal_kind::{from_modal, modal, open_modal, AecModalKind};
