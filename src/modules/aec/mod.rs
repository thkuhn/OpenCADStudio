// AEC (Architecture / basic BIM) core module.
//
//   Walls group   : parametric wall polyline + OPENCAD_AEC WALL XDATA
//   Rooms group   : closed-loop room detection + room schedule TABLE
//   Storeys group : in-memory storey list (scaffold)
//   IFC group     : minimal IFC4 SPF export

pub mod engine;
pub mod ifc;
pub mod message;
pub mod project;
pub mod properties;
pub mod rooms;
pub mod slabs;
pub mod spawn;
pub mod state;
pub mod styles;
pub mod ui;
pub mod update;
pub mod views;
pub mod walls;

pub use message::AecMessage;

/// Wraps an AEC message for the app's message type.
pub fn msg(m: AecMessage) -> crate::app::Message {
    crate::app::Message::Ext(ocs_ui::ui::message::ExtMsg::new(m))
}
pub(crate) use update::update;
pub use spawn::spawn_command;
pub(crate) use spawn::try_dispatch;
pub use state::{
    AecLayerBuffer, AecLayerGapDrawPick, AecLayerPairDrawPick, AecPendingCopy,
    AecProjectExplorerDeleteTarget, AecState, AecWallStyleSort, StylePickerTarget,
};
pub use ui::{AecColorPickTarget, AecModalKind};


use crate::modules::{CadModule, RibbonGroup, RibbonItem};

pub struct AecModule;

impl CadModule for AecModule {
    fn id(&self) -> &'static str {
        "aec"
    }
    fn title(&self) -> &'static str {
        "Architecture"
    }

    fn ribbon_groups(&self) -> &[RibbonGroup] {
        use ifc::export as ifc_export;
        use project::{control_planes, explorer, plane_3point, plane_assign, plane_facet, storeys};
        use rooms::{room, schedule};
        use slabs::{slab_opening_tool, slab_tool};
        use styles::{
            floor_finish_style_manager, material_manager, opening_style_manager, plan_manager,
            section_profile_manager, slab_structural_style_manager, slab_style_manager,
            styles_manager, wall_style_manager,
        };
        use views::{
            elevation_tool, floorplan_tool, place_view_tool, rcp_tool, section_tool,
            title_block_tool, viewupdate_tool,
        };
        use walls::{door, extend, join, opening, wall, window};

        static GROUPS: std::sync::OnceLock<Vec<RibbonGroup>> = std::sync::OnceLock::new();
        GROUPS.get_or_init(|| {
            vec![
                RibbonGroup {
                    title: "Project",
                    tools: vec![
                        RibbonItem::LargeTool(explorer::tool()),
                        RibbonItem::LargeTool(storeys::tool()),
                    ],
                },
                RibbonGroup {
                    title: "Control planes",
                    tools: vec![
                        RibbonItem::LargeTool(control_planes::tool()),
                        RibbonItem::LargeDropdown {
                            id: "AEC_PLANES_DROPDOWN",
                            label: "Planes",
                            icon: plane_3point::tool().icon,
                            items: [
                                plane_3point::tool(),
                                plane_facet::tool(),
                                plane_assign::tool(),
                            ]
                            .into_iter()
                            .map(|t| (t.id, t.label, t.icon))
                            .collect(),
                            default: "AEC_PLANE_3POINT",
                        },
                    ],
                },
                RibbonGroup {
                    title: "Views",
                    tools: vec![
                        RibbonItem::LargeDropdown {
                            id: "AEC_PLAN_DROPDOWN",
                            label: "Plan",
                            icon: floorplan_tool().icon,
                            items: [floorplan_tool(), rcp_tool()]
                                .into_iter()
                                .map(|t| (t.id, t.label, t.icon))
                                .collect(),
                            default: "AEC_FLOORPLAN",
                        },
                        RibbonItem::LargeDropdown {
                            id: "AEC_SECTION_DROPDOWN",
                            label: "Section/Elevation",
                            icon: section_tool().icon,
                            items: [section_tool(), elevation_tool()]
                                .into_iter()
                                .map(|t| (t.id, t.label, t.icon))
                                .collect(),
                            default: "AEC_SECTION",
                        },
                        RibbonItem::LargeTool(viewupdate_tool()),
                        RibbonItem::LargeTool(place_view_tool()),
                        RibbonItem::LargeTool(title_block_tool()),
                    ],
                },
                RibbonGroup {
                    title: "Walls",
                    tools: vec![
                        RibbonItem::LargeTool(wall::tool()),
                        RibbonItem::LargeTool(join::tool()),
                        RibbonItem::LargeTool(extend::tool()),
                    ],
                },
                RibbonGroup {
                    title: "Openings",
                    tools: vec![
                        RibbonItem::LargeTool(window::tool()),
                        RibbonItem::LargeTool(door::tool()),
                        RibbonItem::LargeTool(opening::tool()),
                    ],
                },
                RibbonGroup {
                    title: "Slabs",
                    tools: vec![
                        RibbonItem::LargeTool(slab_tool()),
                        RibbonItem::LargeTool(slab_opening_tool()),
                    ],
                },
                RibbonGroup {
                    title: "Rooms",
                    tools: vec![
                        RibbonItem::LargeDropdown {
                            id: "AEC_ROOM_DROPDOWN",
                            label: "Room",
                            icon: room::ICON_AUTO,
                            items: vec![
                                ("AEC_ROOM", "Room (Auto)", room::ICON_AUTO),
                                ("AEC_ROOM_RECT", "Room (Rectangle)", room::ICON_RECT),
                                ("AEC_ROOM_POLY", "Room (Polygon)", room::ICON_POLY),
                                ("AEC_ROOM_OBJECT", "Room (Object)", room::ICON_OBJECT),
                            ],
                            default: "AEC_ROOM",
                        },
                        RibbonItem::LargeTool(schedule::tool()),
                    ],
                },
                RibbonGroup {
                    title: "Styles",
                    tools: vec![
                        RibbonItem::LargeDropdown {
                            id: "AEC_STYLES_DROPDOWN",
                            label: styles_manager::tool().label,
                            icon: styles_manager::tool().icon,
                            items: [
                                styles_manager::tool(),
                                wall_style_manager::tool(),
                                opening_style_manager::tool(),
                                slab_style_manager::tool(),
                                slab_structural_style_manager::tool(),
                                floor_finish_style_manager::tool(),
                                material_manager::tool(),
                                plan_manager::tool(),
                                section_profile_manager::tool(),
                            ]
                            .into_iter()
                            .map(|t| (t.id, t.label, t.icon))
                            .collect(),
                            default: "AEC_STYLES",
                        },
                    ],
                },
                RibbonGroup {
                    title: "IFC",
                    tools: vec![RibbonItem::LargeTool(ifc_export::tool())],
                },
            ]
        })
    }
}

#[cfg(test)]
mod icon_style_tests {
    #[test]
    fn aec_icons_match_core_style() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons/aec");
        let mut count = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("svg") {
                continue;
            }
            let s = std::fs::read_to_string(&path).unwrap();
            let name = path.display();
            assert!(s.contains("viewBox=\"0 0 16 16\""), "{name}: viewBox");
            assert!(s.contains("width=\"16\"") && s.contains("height=\"16\""), "{name}: size");
            assert!(!s.contains("#e0e0e0") && !s.contains("#4cc9f0"), "{name}: old palette");
            count += 1;
        }
        assert!(count >= 14);
    }
}
