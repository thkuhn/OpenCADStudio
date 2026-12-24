//! Nested AEC colour-pick targets. Core keeps a single `ColorPickTarget::Aec` arm.

use crate::app::Message;
use crate::app::aec::message::AecMessage;
use crate::app::aec::ui::aec_ui_util::acad_color_to_editor_string;

/// AEC palette destinations. New colour fields add variants here, not on Core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AecColorPickTarget {
    Material,
    MaterialHatch,
    PlanDemolitionLineColor,
    PlanDemolitionHatchColor,
    PlanDemolitionFillColor,
    PlanExistingLineColor,
    PlanExistingHatchColor,
    PlanExistingFillColor,
    WallStyleSlotLineColor,
    WallStyleSlotHatchColor,
    WallStyleSlotFillColor,
    OpeningComponent(crate::app::aec::engine::opening_style::OpeningLookRole),
    PlanOverlayLineColor,
    PlanOverlayHatchColor,
    PlanOverlayFillColor,
    PlanContourHatchColor,
}

/// The core colour target that stands for `target`.
pub fn color_target(target: AecColorPickTarget) -> crate::app::ColorPickTarget {
    crate::app::ColorPickTarget::Module(ocs_ui::ui::message::ExtMsg::new(target))
}

/// The AEC target behind a core colour target, if it is one of ours.
pub fn from_color_target(target: &crate::app::ColorPickTarget) -> Option<AecColorPickTarget> {
    match target {
        crate::app::ColorPickTarget::Module(m) => m.downcast_ref::<AecColorPickTarget>().copied(),
        _ => None,
    }
}

pub fn message_for(
    target: AecColorPickTarget,
    color: acadrust::types::Color,
) -> Option<Message> {
    match target {
        AecColorPickTarget::Material => {
            Some(crate::app::aec::msg(AecMessage::AecStyleManagerMaterialColorPicked(color)))
        }
        AecColorPickTarget::MaterialHatch => {
            // Material hatch colour is still stored as a u32 buffer for the
            // form, resolved from the picked AcadColor's RGB (Index → ACI table).
            let value = match color {
                acadrust::types::Color::Rgb { r, g, b } => {
                    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
                }
                acadrust::types::Color::Index(i) => {
                    let (r, g, b) = acadrust::types::aci_table::aci_to_rgb(i)
                        .unwrap_or((255, 255, 255));
                    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
                }
                _ => 0xFFFFFF,
            };
            Some(crate::app::aec::msg(AecMessage::AecStyleManagerMaterialHatchColorChanged(
                value,
            )))
        }
        AecColorPickTarget::PlanDemolitionLineColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerDemolitionStyleLineColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::PlanDemolitionHatchColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerDemolitionStyleHatchColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::PlanDemolitionFillColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerDemolitionStyleFillColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::PlanExistingLineColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerExistingStyleLineColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::PlanExistingHatchColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerExistingStyleHatchColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::PlanExistingFillColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerExistingStyleFillColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::WallStyleSlotLineColor => Some(crate::app::aec::msg(
            AecMessage::AecStyleManagerProfileSlotStyleLineColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::WallStyleSlotHatchColor => Some(crate::app::aec::msg(
            AecMessage::AecStyleManagerProfileSlotStyleHatchColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::WallStyleSlotFillColor => Some(crate::app::aec::msg(
            AecMessage::AecStyleManagerProfileSlotStyleFillColorChanged(
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::OpeningComponent(role) => Some(crate::app::aec::msg(
            AecMessage::AecOpeningStyleManagerLookLineColorChanged(
                role,
                acad_color_to_editor_string(color),
            ),
        )),
        AecColorPickTarget::PlanOverlayLineColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerOverlayLineColorChanged(acad_color_to_editor_string(color)),
        )),
        AecColorPickTarget::PlanOverlayHatchColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerOverlayHatchColorChanged(acad_color_to_editor_string(color)),
        )),
        AecColorPickTarget::PlanOverlayFillColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerOverlayFillColorChanged(acad_color_to_editor_string(color)),
        )),
        AecColorPickTarget::PlanContourHatchColor => Some(crate::app::aec::msg(
            AecMessage::AecPlanManagerContourHatchColorChanged(acad_color_to_editor_string(color)),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_maps_to_style_manager_color() {
        let color = acadrust::types::Color::Rgb {
            r: 10,
            g: 20,
            b: 30,
        };
        let m = message_for(AecColorPickTarget::Material, color);
        match m {
            Some(crate::app::Message::Ext(ext)) => match ext.downcast_ref::<AecMessage>() {
                Some(AecMessage::AecStyleManagerMaterialColorPicked(c)) => assert_eq!(*c, color),
                _ => panic!("unexpected ext message"),
            },
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn unknown_is_exhaustive_over_aec_targets() {
        let _ = message_for(
            AecColorPickTarget::PlanContourHatchColor,
            acadrust::types::Color::Rgb {
                r: 1,
                g: 2,
                b: 3,
            },
        );
    }
}
