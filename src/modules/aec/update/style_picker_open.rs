//! AEC update handlers: Style picker: open, filter, select, cancel.

use iced::Task;

use crate::app::{AecModalKind, Message, OpenCADStudio};
use crate::modules::aec::message::AecMessage;

/// Picker target for the style button of the live command panel: slab
/// drawing lists slab styles, every other command lists wall styles.
pub(crate) fn active_command_picker_target(is_slab_command: bool) -> crate::app::StylePickerTarget {
    if is_slab_command {
        crate::app::StylePickerTarget::SlabPropertiesStyle
    } else {
        crate::app::StylePickerTarget::ActiveCommand
    }
}

impl OpenCADStudio {
    pub(crate) fn update_aec_style_picker_open(&mut self, msg: AecMessage) -> Task<Message> {
        match msg {
            AecMessage::AecStylePickerOpen(target) => {
                self.aec_refresh_combined_style_library();
                self.aec.aec_style_picker_filter.clear();
                // Pre-select/highlight whatever is already assigned for this
                // target so the picker doesn't reopen with nothing
                // highlighted even though a value is already in use.
                self.aec.aec_style_picker_selection = match target {
                    crate::app::StylePickerTarget::WallStyleParent => {
                        self.aec.styles.wall_style_parent.clone()
                    }
                    crate::app::StylePickerTarget::LayerMaterial(index) => self
                        .aec.styles.wall_style_layers
                        .get(index)
                        .map(|l| l.material_id.clone()),
                    crate::app::StylePickerTarget::LayerOverride(index) => self
                        .aec.styles.wall_style_layers
                        .get(index)
                        .map(|l| l.layer_override.clone()),
                    crate::app::StylePickerTarget::WallPropertiesStyle
                    | crate::app::StylePickerTarget::ActiveCommand
                    | crate::app::StylePickerTarget::OpeningPropertiesStyle
                    | crate::app::StylePickerTarget::SlabPropertiesStyle => None,
                    crate::app::StylePickerTarget::OpeningStyleParent => {
                        self.aec.styles.opening_parent.clone()
                    }
                    crate::app::StylePickerTarget::OpeningComponentMaterial(role) => self
                        .aec
                        .styles
                        .opening_look_buffers
                        .get(&role)
                        .map(|buffer| buffer.material_id.clone()),
                    crate::app::StylePickerTarget::SlabStyleParent => {
                        self.aec.styles.slab_parent.clone()
                    }
                    crate::app::StylePickerTarget::SlabStructuralStyleParent => {
                        self.aec.styles.slab_structural_parent.clone()
                    }
                    crate::app::StylePickerTarget::SlabLayerMaterial(index) => self
                        .aec
                        .styles.slab_layers
                        .get(index)
                        .map(|l| l.material_id.clone()),
                    crate::app::StylePickerTarget::SlabStructuralLayerMaterial(index) => self
                        .aec
                        .styles.slab_structural_layers
                        .get(index)
                        .map(|l| l.material_id.clone()),
                    crate::app::StylePickerTarget::SlabLayerOverride(index) => self
                        .aec
                        .styles.slab_layers
                        .get(index)
                        .map(|l| l.layer_override.clone()),
                    crate::app::StylePickerTarget::SlabStructuralLayerOverride(index) => self
                        .aec
                        .styles.slab_structural_layers
                        .get(index)
                        .map(|l| l.layer_override.clone()),
                    crate::app::StylePickerTarget::FloorFinishLayerOverride(index) => self
                        .aec
                        .styles.floor_finish_layers
                        .get(index)
                        .map(|l| l.layer_override.clone()),
                    crate::app::StylePickerTarget::FloorFinishStyleParent => {
                        self.aec.styles.floor_finish_parent.clone()
                    }
                    crate::app::StylePickerTarget::FloorFinishLayerMaterial(index) => self
                        .aec
                        .styles.floor_finish_layers
                        .get(index)
                        .map(|l| l.material_id.clone()),
                };
                self.active_modal = Some(crate::app::ModalKind::Aec(AecModalKind::StylePicker { target }));
                Task::none()
            }
            AecMessage::AecStylePickerOpenForWallProperties(handles) => {
                self.aec_refresh_combined_style_library();
                self.aec.aec_style_picker_filter.clear();
                // Pre-select/highlight the style already assigned to the
                // (first) wall being edited, so the picker doesn't reopen
                // with nothing highlighted even though a style is in use.
                self.aec.aec_style_picker_selection = handles.first().and_then(|h| {
                    self.tabs[self.active_tab]
                        .scene
                        .document
                        .get_entity(*h)
                        .and_then(crate::modules::aec::engine::xdata::wall_from_entity)
                        .map(|v2| v2.style_id)
                });
                self.aec.aec_style_picker_wall_handles = handles;
                self.active_modal = Some(crate::app::ModalKind::Aec(AecModalKind::StylePicker {
                    target: crate::app::StylePickerTarget::WallPropertiesStyle,
                }));
                Task::none()
            }
            AecMessage::AecStylePickerOpenForOpeningProperties(handles) => {
                self.aec_refresh_combined_style_library();
                self.aec.aec_style_picker_filter.clear();
                self.aec.aec_style_picker_selection = handles.first().and_then(|h| {
                    let owner = crate::modules::aec::engine::opening_display::resolve_opening_package(
                        &self.tabs[self.active_tab].scene,
                        *h,
                    );
                    self.tabs[self.active_tab]
                        .scene
                        .document
                        .get_entity(owner)
                        .and_then(|e| {
                            crate::modules::aec::engine::opening_xdata::opening_from_entity(e, owner)
                        })
                        .and_then(|o| o.style_id)
                });
                self.aec.aec_style_picker_wall_handles = handles;
                self.active_modal = Some(crate::app::ModalKind::Aec(AecModalKind::StylePicker {
                    target: crate::app::StylePickerTarget::OpeningPropertiesStyle,
                }));
                Task::none()
            }
            AecMessage::AecStylePickerOpenForSlabProperties(handles) => {
                self.aec_refresh_combined_style_library();
                self.aec.aec_style_picker_filter.clear();
                self.aec.aec_style_picker_selection = handles.first().and_then(|h| {
                    let owner = crate::modules::aec::engine::slab_package::resolve_slab_package(
                        &self.tabs[self.active_tab].scene,
                        *h,
                    );
                    self.tabs[self.active_tab]
                        .scene
                        .document
                        .get_entity(owner)
                        .and_then(crate::modules::aec::engine::slab_xdata::slab_from_entity)
                        .map(|s| s.style_id)
                });
                self.aec.aec_style_picker_wall_handles = handles;
                self.active_modal = Some(crate::app::ModalKind::Aec(AecModalKind::StylePicker {
                    target: crate::app::StylePickerTarget::SlabPropertiesStyle,
                }));
                Task::none()
            }
            AecMessage::AecStylePickerOpenForActiveCommand => {
                self.aec_refresh_combined_style_library();
                self.aec.aec_style_picker_filter.clear();
                // Pre-select/highlight the style currently set on the
                // in-progress wall (if any) instead of always starting with
                // nothing highlighted.
                let opening_id = self.tabs[self.active_tab]
                    .active_cmd
                    .as_ref()
                    .and_then(|c| c.live_property_id("opening_style"));
                if opening_id.is_some() {
                    self.aec.aec_style_picker_selection = opening_id;
                    self.aec.aec_style_picker_wall_handles.clear();
                    self.active_modal =
                        Some(crate::app::ModalKind::Aec(AecModalKind::StylePicker {
                            target: crate::app::StylePickerTarget::OpeningPropertiesStyle,
                        }));
                    return Task::none();
                }
                let slab_id = self.tabs[self.active_tab]
                    .active_cmd
                    .as_ref()
                    .and_then(|c| c.live_property_id("slab_style"));
                let target = active_command_picker_target(slab_id.is_some());
                self.aec.aec_style_picker_selection = if slab_id.is_some() {
                    slab_id
                } else {
                    self.tabs[self.active_tab]
                        .active_cmd
                        .as_ref()
                        .and_then(|c| c.live_property_id("wall_style"))
                };
                // Slab drawing has no selected entities: the confirm step
                // applies the choice to the running command instead.
                self.aec.aec_style_picker_wall_handles.clear();
                self.active_modal = Some(crate::app::ModalKind::Aec(AecModalKind::StylePicker {
                    target,
                }));
                Task::none()
            }
            AecMessage::AecStylePickerFilterChanged(v) => {
                self.aec.aec_style_picker_filter = v;
                Task::none()
            }
            AecMessage::AecStylePickerSelect(id) => {
                self.aec.aec_style_picker_selection = Some(id);
                Task::none()
            }
            AecMessage::AecStylePickerCancel => {
                // Targets opened from within the Wall Style Manager return
                // there on cancel, instead of closing the modal entirely.
                if let Some(crate::app::ModalKind::Aec(AecModalKind::StylePicker { target })) = self.active_modal
                {
                    if matches!(
                        target,
                        crate::app::StylePickerTarget::WallStyleParent
                            | crate::app::StylePickerTarget::LayerMaterial(_)
                            | crate::app::StylePickerTarget::LayerOverride(_)
                    ) {
                        self.active_modal = Some(crate::app::ModalKind::Aec(AecModalKind::Styles));
                        return Task::none();
                    }
                    if matches!(
                        target,
                        crate::app::StylePickerTarget::OpeningStyleParent
                    ) {
                        self.active_modal =
                            Some(crate::app::ModalKind::Aec(AecModalKind::Styles));
                        return Task::none();
                    }
                    if matches!(
                        target,
                        crate::app::StylePickerTarget::SlabStyleParent
                            | crate::app::StylePickerTarget::SlabLayerMaterial(_)
                            | crate::app::StylePickerTarget::SlabLayerOverride(_)
                    ) {
                        self.active_modal =
                            Some(crate::app::ModalKind::Aec(AecModalKind::Styles));
                        return Task::none();
                    }
                    if matches!(
                        target,
                        crate::app::StylePickerTarget::FloorFinishStyleParent
                            | crate::app::StylePickerTarget::FloorFinishLayerMaterial(_)
                            | crate::app::StylePickerTarget::FloorFinishLayerOverride(_)
                    ) {
                        self.active_modal = Some(crate::app::ModalKind::Aec(AecModalKind::Styles));
                        return Task::none();
                    }
                    if matches!(
                        target,
                        crate::app::StylePickerTarget::SlabStructuralStyleParent
                            | crate::app::StylePickerTarget::SlabStructuralLayerMaterial(_)
                            | crate::app::StylePickerTarget::SlabStructuralLayerOverride(_)
                    ) {
                        self.active_modal =
                            Some(crate::app::ModalKind::Aec(AecModalKind::Styles));
                        return Task::none();
                    }
                }
                self.close_active_modal();
                Task::none()
            }
            _ => Task::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::CadCommand;

    #[test]
    fn slab_drawing_uses_slab_style_picker_target() {
        assert!(matches!(
            active_command_picker_target(true),
            crate::app::StylePickerTarget::SlabPropertiesStyle
        ));
        assert!(matches!(
            active_command_picker_target(false),
            crate::app::StylePickerTarget::ActiveCommand
        ));
    }

    #[test]
    fn slab_command_exposes_slab_style_id_not_wall_style() {
        let cmd = crate::modules::aec::slabs::slab::SlabCommand::new_with_library(Some(
            crate::modules::aec::engine::library::seed_default_library(),
        ));
        assert!(cmd.live_property_id("wall_style").is_none());
        assert!(cmd.live_property_id("slab_style").is_some());
    }
}
