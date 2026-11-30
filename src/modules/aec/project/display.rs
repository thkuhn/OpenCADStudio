//! Active DisplayConfig resolve/apply/regenerate for wall packages.
//!
//! Bodies live here (still `impl OpenCADStudio`) so Core `update/mod.rs`
//! does not grow AEC display-config logic.

use crate::app::OpenCADStudio;
use crate::modules::aec::engine::wall_package;
use crate::modules::aec::engine::xdata;

impl OpenCADStudio {
    pub(crate) fn regenerate_derived_view_carrier(
        &mut self,
        tab_index: usize,
        carrier_handle: acadrust::Handle,
        viewpoint: &crate::modules::aec::engine::views::Viewpoint,
        model_view: &crate::modules::aec::engine::views::ModelView,
    ) -> bool {
        let display_config_library = crate::modules::aec::engine::project::resolve_display_config_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let style_library = crate::modules::aec::engine::project::resolve_style_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let (active_name, _) = self.aec_tab_display_state(tab_index);
        crate::modules::aec::engine::views::update_ops::regenerate_or_mark_outdated_with_libraries(
            &mut self.tabs[tab_index].scene.document,
            carrier_handle,
            viewpoint,
            model_view,
            &display_config_library,
            &style_library,
            active_name.as_deref(),
        )
    }
    /// Persists `lib` as the effective `DisplayConfig` library, analogous
    /// to [`Self::aec_save_style_library_preferring_project`].
    pub(crate) fn aec_save_display_config_library_preferring_project(
        &mut self,
        lib: &crate::modules::aec::engine::library::DisplayConfigLibrary,
    ) -> Result<(), String> {
        if let (Some(project), Some(path)) = (
            self.aec.aec_project_explorer_file.as_mut(),
            self.aec.aec_project_explorer_path.clone(),
        ) {
            crate::modules::aec::engine::project::save_display_config_library_to_project(
                project,
                &path,
                lib.clone(),
            )
            .map_err(|e| e.to_string())
        } else {
            crate::modules::aec::engine::library::save_display_config_library_to_default_path(lib)
        }
    }

    /// Resolves `tabs[tab_index]`'s active `DisplayConfig` (`active_display_config`
    /// + `aec_plan_library`), if any, into the wall `ComponentRuleSet` and
    /// `style_substitutions` map that must be threaded through wall-mutating
    /// regenerations (join/extend/reverse/opening as well as style
    /// assignment) so they honor the currently active plan type. Returns owned
    /// data (rather than borrowing `self.tabs`/`self.aec.aec_plan_library`) so
    /// callers can resolve this once and still freely borrow `self.tabs[i]`
    /// mutably afterwards.
    pub(crate) fn resolve_active_display_config_wall_rules(
        &self,
        tab_index: usize,
        wall_handle: Option<acadrust::Handle>,
    ) -> (
        Option<crate::modules::aec::engine::display_component::ComponentRuleSet>,
        Option<std::collections::HashMap<
            crate::modules::aec::engine::plan_view::WallStyleRef,
            crate::modules::aec::engine::plan_view::WallStyleRef,
        >>,
    ) {
        // `DisplayConfig::component_rules`/`style_substitutions` were
        // removed in Step 2 (moved to `WallStyle::display_profiles`, keyed
        // per wall style rather than per `DisplayConfig`). Since overrides
        // now live on the *wall style* rather than on the `DisplayConfig`,
        // resolving them requires knowing which style this particular wall
        // uses; `style_substitutions` has no successor concept (removed
        // without migration), so it's always `None` from here on.
        let (config_name, session) = self.aec_tab_display_state(tab_index);
        let Some(wall_handle) = wall_handle else {
            return (None, None);
        };
        let Some(entity) = self.tabs[tab_index].scene.document.get_entity(wall_handle) else {
            return (None, None);
        };
        let Some(wall) = crate::modules::aec::engine::xdata::wall_from_entity(entity) else {
            return (None, None);
        };
        let style_library = crate::modules::aec::engine::project::resolve_style_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let style = style_library
            .wall_styles
            .iter()
            .find(|ws| ws.style.id == wall.style_id);
        let config = config_name.as_deref().and_then(|name| {
            self.aec.aec_plan_library
                .as_ref()
                .and_then(|lib| lib.find(name))
                .cloned()
                .or_else(|| {
                    crate::modules::aec::engine::project::resolve_display_config_library(
                        self.aec.aec_project_explorer_file.as_ref(),
                    )
                    .find(name)
                    .cloned()
                })
        });
        // A named plan that cannot be resolved must not fall back to an empty
        // `DisplayConfig` (`RepresentationMode::All`): that would redraw a
        // newly created wall fully visible and ignore the active plan type.
        let config = match config {
            Some(config) => config,
            None if session.is_some() => {
                crate::modules::aec::engine::plan_view::DisplayConfig::new(
                    String::new(),
                    String::new(),
                    crate::modules::aec::engine::plan_view::PlanningStage::Design,
                    crate::modules::aec::engine::plan_view::ViewType::FloorPlan,
                )
            }
            None if config_name.is_none() => {
                crate::modules::aec::engine::plan_view::DisplayConfig::new(
                    String::new(),
                    String::new(),
                    crate::modules::aec::engine::plan_view::PlanningStage::Design,
                    crate::modules::aec::engine::plan_view::ViewType::FloorPlan,
                )
            }
            None => return (None, None),
        };
        let mut rules = crate::modules::aec::engine::library::build_effective_rule_set(
            &config,
            style,
            session,
        );
        let filter_result = crate::modules::aec::engine::display_apply::apply_phase_filter(
            wall.phase,
            config.phase_filter.as_ref(),
        );
        if !filter_result.visible {
            for slot in [
                crate::modules::aec::engine::display_component::WallComponentSlot::Contour2D,
                crate::modules::aec::engine::display_component::WallComponentSlot::Layers2D,
                crate::modules::aec::engine::display_component::WallComponentSlot::ContourHatch2D,
                crate::modules::aec::engine::display_component::WallComponentSlot::LayerHatch2D,
                crate::modules::aec::engine::display_component::WallComponentSlot::Solid3D,
            ] {
                rules.visibility.insert(slot.key().to_string(), false);
            }
        } else if let Some(ov) = filter_result.extra_style {
            let slot = crate::modules::aec::engine::display_component::WallComponentSlot::Contour2D
                .key()
                .to_string();
            rules
                .style_override
                .entry(slot)
                .or_default()
                .overlay_from(&ov);
        }
        (Some(rules), None)
    }

    /// Room visibility under the tab's active plan kind and session
    /// override; same semantics as [`Self::apply_active_display_config_to_tab`]
    /// (no plan / unknown plan: default detail, session override still wins).
    pub(crate) fn resolve_active_display_config_room_display(
        &mut self,
        tab_index: usize,
    ) -> crate::modules::aec::engine::room_regen::RoomDisplay {
        use crate::modules::aec::engine::room_regen::RoomDisplay;
        let (active_name, session) = self.aec_tab_display_state(tab_index);
        let config = active_name.and_then(|name| {
                self.aec
                    .aec_plan_library
                    .get_or_insert_with(|| {
                        crate::modules::aec::engine::project::resolve_display_config_library(
                            self.aec.aec_project_explorer_file.as_ref(),
                        )
                    })
                    .find(&name)
                    .cloned()
            });
        match config {
            Some(config) => RoomDisplay::from_config(&config, session),
            None => RoomDisplay::from_detail(&Default::default(), session),
        }
    }

    /// Regenerates one room carrier honoring the active plan kind.
    pub(crate) fn regenerate_room_respecting_active_display_config(
        &mut self,
        tab_index: usize,
        room_handle: acadrust::Handle,
    ) -> Option<()> {
        let display = self.resolve_active_display_config_room_display(tab_index);
        crate::modules::aec::engine::room_regen::regenerate_room_representation_with_display(
            &mut self.tabs[tab_index].scene,
            room_handle,
            None,
            display,
        )
    }

    pub(crate) fn apply_active_display_config_to_tab(&mut self, tab_index: usize) {
        if self.tabs[tab_index].is_start {
            return;
        }
        let (name, session) = self.aec_tab_display_state(tab_index);
        let style_library = crate::modules::aec::engine::project::resolve_style_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let config = name.as_deref().and_then(|n| {
            self.aec.aec_plan_library
                .get_or_insert_with(|| {
                    crate::modules::aec::engine::project::resolve_display_config_library(
                        self.aec.aec_project_explorer_file.as_ref(),
                    )
                })
                .find(n)
                .cloned()
        });
        let Some(config) = config.or_else(|| {
            session.map(|_| {
                crate::modules::aec::engine::plan_view::DisplayConfig::new(
                    String::new(),
                    String::new(),
                    crate::modules::aec::engine::plan_view::PlanningStage::Design,
                    crate::modules::aec::engine::plan_view::ViewType::FloorPlan,
                )
            })
        }) else {
            return;
        };
        crate::modules::aec::engine::display_apply::apply_display_config_to_scene_with_representation(
            &mut self.tabs[tab_index].scene,
            &config,
            Some(&style_library),
            session,
        );
        self.tabs[tab_index].scene.bump_geometry();
        self.post_display_switch(tab_index);
    }

    /// Regenerates a single wall's representation the same way
    /// [`crate::modules::aec::engine::wall_regen::regenerate_wall_representation`]
    /// does, but additionally honors `tabs[tab_index]`'s active
    /// `DisplayConfig` (`active_display_config` + `aec_plan_library`), if
    /// any — mirroring what [`crate::modules::aec::engine::display_apply::apply_display_config_to_scene`]
    /// does when a `DisplayConfig` is (re-)applied to the whole document.
    /// Without this, per-wall regenerations triggered from the AEC Style
    /// Manager (assigning/saving a wall style) would silently ignore the
    /// currently active plan and fall back to the default, fully-visible
    /// representation.
    pub(crate) fn regenerate_wall_respecting_active_display_config(
        &mut self,
        tab_index: usize,
        wall_handle: acadrust::Handle,
    ) -> Result<Vec<acadrust::Handle>, crate::modules::aec::engine::wall_regen::WallRegenError> {
        let style_library = crate::modules::aec::engine::project::resolve_style_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let (rules, substitutions) =
            self.resolve_active_display_config_wall_rules(tab_index, Some(wall_handle));
        crate::modules::aec::engine::wall_regen::regenerate_wall_representation_with_rules_and_substitutions(
            &mut self.tabs[tab_index].scene,
            wall_handle,
            rules.as_ref(),
            substitutions.as_ref(),
            Some(&style_library),
        )
    }

    /// Resolves the active DisplayConfig into a slab [`ComponentRuleSet`].
    pub(crate) fn resolve_active_display_config_slab_rules(
        &self,
        tab_index: usize,
        slab_handle: Option<acadrust::Handle>,
    ) -> Option<crate::modules::aec::engine::display_component::ComponentRuleSet> {
        let (config_name, session) = self.aec_tab_display_state(tab_index);
        let Some(slab_handle) = slab_handle else {
            return None;
        };
        let Some(entity) = self.tabs[tab_index].scene.document.get_entity(slab_handle) else {
            return None;
        };
        let Some(slab) = crate::modules::aec::engine::slab_xdata::slab_from_entity(entity) else {
            return None;
        };
        let style_library = crate::modules::aec::engine::project::resolve_style_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let style = style_library
            .slab_styles
            .iter()
            .find(|ss| ss.style.id == slab.style_id);
        let config = config_name.as_deref().and_then(|name| {
            self.aec
                .aec_plan_library
                .as_ref()
                .and_then(|lib| lib.find(name))
                .cloned()
                .or_else(|| {
                    crate::modules::aec::engine::project::resolve_display_config_library(
                        self.aec.aec_project_explorer_file.as_ref(),
                    )
                    .find(name)
                    .cloned()
                })
        });
        let config = match config {
            Some(config) => config,
            None if session.is_some() || config_name.is_none() => {
                crate::modules::aec::engine::plan_view::DisplayConfig::new(
                    String::new(),
                    String::new(),
                    crate::modules::aec::engine::plan_view::PlanningStage::Design,
                    crate::modules::aec::engine::plan_view::ViewType::FloorPlan,
                )
            }
            None => return None,
        };

        let mut rules = crate::modules::aec::engine::library::build_effective_slab_rule_set(
            &config,
            style,
            session,
        );
        let filter_result = crate::modules::aec::engine::display_apply::apply_phase_filter(
            slab.phase,
            config.phase_filter.as_ref(),
        );
        if !filter_result.visible {
            crate::modules::aec::engine::display_apply::hide_all_slab_display_slots(&mut rules);
        } else if let Some(ov) = filter_result.extra_style {
            crate::modules::aec::engine::display_apply::merge_phase_extra_into_slab_rules(
                &mut rules, ov,
            );
        }
        Some(rules)
    }

    /// Regenerates a single slab while honoring the tab's active DisplayConfig.
    pub(crate) fn regenerate_slab_respecting_active_display_config(
        &mut self,
        tab_index: usize,
        slab_handle: acadrust::Handle,
    ) -> bool {
        let style_library = crate::modules::aec::engine::project::resolve_style_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let slab_owner = crate::modules::aec::engine::slab_package::resolve_slab_package(
            &self.tabs[tab_index].scene,
            slab_handle,
        );
        let rules = self.resolve_active_display_config_slab_rules(tab_index, Some(slab_owner));
        let ok = crate::modules::aec::engine::slab_regen::regenerate_slab_representation(
            &mut self.tabs[tab_index].scene,
            slab_owner,
            Some(&style_library),
            rules.as_ref(),
        );
        if ok {
            self.bump_slab_package(tab_index, slab_owner);
        }
        ok
    }

    /// Tells the scene that every entity of a regenerated slab package changed, so the
    /// 3D bodies and hatches follow the new geometry.
    pub(crate) fn bump_slab_package(&mut self, tab_index: usize, slab_owner: acadrust::Handle) {
        let package = crate::modules::aec::engine::slab_package::slab_package_handles(
            &self.tabs[tab_index].scene,
            slab_owner,
        );
        let changes: Vec<_> = package
            .into_iter()
            .filter(|h| {
                self.tabs[tab_index]
                    .scene
                    .document
                    .get_entity(*h)
                    .is_some()
            })
            .map(|handle| (handle, crate::scene::ChangeKind::Modified))
            .collect();
        if !changes.is_empty() {
            self.tabs[tab_index].scene.bump_entities(&changes);
        }
    }

    /// Regenerates all AEC packages (Slabs, Slab Openings, Rooms, Walls) associated with the given handles.
    pub(crate) fn aec_regenerate_entity_packages(
        &mut self,
        tab_index: usize,
        handles: &[acadrust::Handle],
    ) {
        let mut reselected = Vec::new();
        let mut marker_regenerated = false;
        for &handle in handles {
            let slab_owner = crate::modules::aec::engine::slab_package::resolve_slab_package(
                &self.tabs[tab_index].scene,
                handle,
            );
            if self.tabs[tab_index]
                .scene
                .document
                .get_entity(slab_owner)
                .and_then(crate::modules::aec::engine::slab_xdata::slab_from_entity)
                .is_some()
            {
                let _ = self.regenerate_slab_respecting_active_display_config(tab_index, slab_owner);
                reselected.push(slab_owner);
            }

            if let Some(op_owner) = crate::modules::aec::engine::slab_package::slab_opening_owner_if_any(
                &self.tabs[tab_index].scene,
                handle,
            ) {
                if self.tabs[tab_index]
                    .scene
                    .document
                    .get_entity(op_owner)
                    .and_then(crate::modules::aec::engine::slab_xdata::slab_opening_from_entity)
                    .is_some()
                {
                    let style_library = crate::modules::aec::engine::project::resolve_style_library(
                        self.aec.aec_project_explorer_file.as_ref(),
                    );
                    let rules = self.resolve_active_display_config_slab_rules(tab_index, None);
                    crate::modules::aec::slabs::slab_grip::sync_slab_opening_after_grip_edit(
                        &mut self.tabs[tab_index].scene,
                        op_owner,
                        Some(&style_library),
                        rules.as_ref(),
                    );
                    let host = self.tabs[tab_index]
                        .scene
                        .document
                        .get_entity(op_owner)
                        .and_then(crate::modules::aec::engine::slab_xdata::slab_opening_from_entity)
                        .map(|op| op.host_slab);
                    if let Some(host) = host {
                        self.bump_slab_package(tab_index, host);
                    }
                    reselected.push(op_owner);
                }
            }

            let room_owner = crate::modules::aec::engine::room_package::resolve_room_package_handle(
                &self.tabs[tab_index].scene,
                handle,
            );
            if self.tabs[tab_index]
                .scene
                .document
                .get_entity(room_owner)
                .and_then(crate::modules::aec::engine::room_xdata::room_from_entity)
                .is_some()
            {
                self.regenerate_room_respecting_active_display_config(tab_index, room_owner);
                reselected.push(room_owner);
            }

            let marker_owner = crate::modules::aec::properties::resolve_section_marker_package(
                &self.tabs[tab_index].scene,
                handle,
            );
            if let Some(marker_h) = marker_owner {
                if !reselected.contains(&marker_h) {
                    if let Some(entity) = self.tabs[tab_index].scene.document.get_entity(marker_h) {
                        if let Some(marker) = crate::modules::aec::views::din1356::read_section_marker(
                            &self.tabs[tab_index].scene.document,
                            entity,
                        ) {
                            crate::modules::aec::views::din1356::sync_section_marker_cad_entities(
                                &mut self.tabs[tab_index].scene.document,
                                marker_h,
                                &marker,
                            );
                            let display_config_library = crate::modules::aec::engine::project::resolve_display_config_library(
                                self.aec.aec_project_explorer_file.as_ref(),
                            );
                            let style_library = crate::modules::aec::engine::project::resolve_style_library(
                                self.aec.aec_project_explorer_file.as_ref(),
                            );
                            let (active_name, _) = self.aec_tab_display_state(tab_index);
                            crate::modules::aec::views::din1356::sync_marker_to_carrier_with_libraries(
                                &mut self.tabs[tab_index].scene.document,
                                &marker,
                                &display_config_library,
                                &style_library,
                                active_name.as_deref(),
                            );
                            self.tabs[tab_index].scene.clear_preview_wire();
                            reselected.push(marker_h);
                            marker_regenerated = true;
                        }
                    }
                }
            }
        }
        for h in reselected {
            self.tabs[tab_index].scene.select_entity(h, false);
        }

        if let Some((carrier_handle, mutation)) = self.aec.aec_pending_derived_view_grip.take() {
            if let Ok(_) = crate::modules::aec::engine::views::apply_semantic_mutation(
                &mut self.tabs[tab_index].scene.document,
                &mutation,
            ) {
                if let Some((vp, mv)) = crate::modules::aec::engine::views::carrier::read_view_carrier_definitions(
                    &self.tabs[tab_index].scene.document,
                    carrier_handle,
                ) {
                    self.regenerate_derived_view_carrier(tab_index, carrier_handle, &vp, &mv);
                }
                let mutated_handle = mutation.handle();
                let is_wall = self.tabs[tab_index]
                    .scene
                    .document
                    .get_entity(mutated_handle)
                    .and_then(crate::modules::aec::engine::xdata::wall_from_entity)
                    .is_some();
                if is_wall {
                    let _ = self.regenerate_wall_respecting_active_display_config(tab_index, mutated_handle);
                }
                let host_wall = self.tabs[tab_index]
                    .scene
                    .document
                    .get_entity(mutated_handle)
                    .and_then(|e| crate::modules::aec::engine::opening_xdata::opening_from_entity(e, mutated_handle))
                    .map(|o| o.host_wall);
                if let Some(wall_h) = host_wall {
                    let _ = self.regenerate_wall_respecting_active_display_config(tab_index, wall_h);
                }
                let is_slab = self.tabs[tab_index]
                    .scene
                    .document
                    .get_entity(mutated_handle)
                    .and_then(crate::modules::aec::engine::slab_xdata::slab_from_entity)
                    .is_some();
                if is_slab {
                    let _ = self.regenerate_slab_respecting_active_display_config(tab_index, mutated_handle);
                }
                self.tabs[tab_index].scene.clear_preview_wire();
                marker_regenerated = true;
            }
        }

        if let Some((carrier_handle, new_cut_h)) = self.aec.aec_pending_carrier_cut_height.take() {
            if let Some((mut vp, mv)) = crate::modules::aec::engine::views::carrier::read_view_carrier_definitions(
                &self.tabs[tab_index].scene.document,
                carrier_handle,
            ) {
                let z_min = vp.z_range.z_min.get();
                let z_max = vp.z_range.z_max.get();
                let clamped_h = new_cut_h.clamp(z_min, z_max);
                match &mut vp.kind {
                    crate::modules::aec::engine::views::viewpoint::ViewKind::FloorPlan { range } => {
                        let offset = (clamped_h - z_min).max(0.0);
                        if let Ok(m) = crate::modules::aec::engine::views::NonNegativeMetres::new(offset) {
                            range.below_cut = m;
                        }
                        if let crate::modules::aec::engine::views::viewpoint::ViewOrigin::World(ref mut p) = vp.origin {
                            p.z_m = clamped_h;
                        }
                    }
                    crate::modules::aec::engine::views::viewpoint::ViewKind::ReflectedCeilingPlan { range } => {
                        let offset = (z_max - clamped_h).max(0.0);
                        if let Ok(m) = crate::modules::aec::engine::views::NonNegativeMetres::new(offset) {
                            range.above_cut = m;
                        }
                        if let crate::modules::aec::engine::views::viewpoint::ViewOrigin::World(ref mut p) = vp.origin {
                            p.z_m = clamped_h;
                        }
                    }
                    _ => {}
                }
                crate::modules::aec::engine::views::carrier::write_view_carrier_definitions(
                    &mut self.tabs[tab_index].scene.document,
                    carrier_handle,
                    &vp,
                    &mv,
                );
                self.regenerate_derived_view_carrier(tab_index, carrier_handle, &vp, &mv);
                self.tabs[tab_index].scene.clear_preview_wire();
                marker_regenerated = true;
            }
        }

        if let Some((carrier_handle, new_ins_pt)) = self.aec.aec_pending_carrier_insertion.take() {
            if let Some(mut carrier) = crate::modules::aec::engine::views::carrier::find_view_carrier_by_handle(
                &self.tabs[tab_index].scene.document,
                carrier_handle,
            ) {
                carrier.insertion_point = new_ins_pt;
                crate::modules::aec::engine::views::carrier::write_view_carrier(
                    &mut self.tabs[tab_index].scene.document,
                    &carrier,
                );
                if let Some((vp, mv)) = crate::modules::aec::engine::views::carrier::read_view_carrier_definitions(
                    &self.tabs[tab_index].scene.document,
                    carrier_handle,
                ) {
                    self.regenerate_derived_view_carrier(tab_index, carrier_handle, &vp, &mv);
                }
                self.tabs[tab_index].scene.clear_preview_wire();
                marker_regenerated = true;
            }
        }

        if marker_regenerated {
            self.tabs[tab_index].scene.bump_geometry();
        }
    }

    /// Removes a wall opening while honoring `tabs[tab_index]`'s active
    /// `DisplayConfig` for the host wall's regeneration.
    pub(crate) fn remove_wall_opening_respecting_active_display_config(
        &mut self,
        tab_index: usize,
        opening_handle: acadrust::Handle,
    ) -> Result<Vec<acadrust::Handle>, String> {
        let style_library = crate::modules::aec::engine::project::resolve_style_library(
            self.aec.aec_project_explorer_file.as_ref(),
        );
        let host_wall = self.tabs[tab_index]
            .scene
            .document
            .get_entity(opening_handle)
            .and_then(|entity| {
                crate::modules::aec::engine::opening_xdata::opening_from_entity(entity, opening_handle)
            })
            .map(|op| wall_package::resolve_wall_package(&self.tabs[tab_index].scene, op.host_wall));
        let (rules, substitutions) =
            self.resolve_active_display_config_wall_rules(tab_index, host_wall);
        crate::modules::aec::engine::opening_xdata::remove_wall_opening_with_rules_and_substitutions(
            &mut self.tabs[tab_index].scene,
            opening_handle,
            Some(&style_library),
            rules.as_ref(),
            substitutions.as_ref(),
        )
    }

    /// Interactively erase openings in `handles` whose host walls are not being
    /// deleted, unlinking them from host walls and regenerating those host walls
    /// according to the tab's active display configuration.
    pub(crate) fn aec_erase_openings_respecting_active_display_config(
        &mut self,
        tab_index: usize,
        handles: &[acadrust::Handle],
    ) {
        let mut openings_to_remove = Vec::new();
        let scene = &self.tabs[tab_index].scene;
        for &h in handles {
            let Some(opening_owner) =
                crate::modules::aec::engine::opening_display::opening_owner_if_any(scene, h)
            else {
                continue;
            };
            if openings_to_remove.contains(&opening_owner) {
                continue;
            }
            let Some(entity) = scene.document.get_entity(opening_owner) else {
                continue;
            };
            let Some(opening) =
                crate::modules::aec::engine::opening_xdata::opening_from_entity(entity, opening_owner)
            else {
                continue;
            };
            let host_wall =
                wall_package::resolve_wall_package(scene, opening.host_wall);
            // If the host wall is itself being deleted in `handles`, skip individual removal
            // as the entire wall and all its children will be erased together.
            if !handles.contains(&host_wall) {
                openings_to_remove.push(opening_owner);
            }
        }
        for opening_handle in openings_to_remove {
            let _ = self.remove_wall_opening_respecting_active_display_config(tab_index, opening_handle);
        }

        let mut slab_openings_to_remove = Vec::new();
        let scene = &self.tabs[tab_index].scene;
        for &h in handles {
            let Some(op_owner) =
                crate::modules::aec::engine::slab_package::slab_opening_owner_if_any(scene, h)
            else {
                continue;
            };
            if slab_openings_to_remove.iter().any(|&(_, o)| o == op_owner) {
                continue;
            }
            let Some(entity) = scene.document.get_entity(op_owner) else {
                continue;
            };
            let Some(opening) =
                crate::modules::aec::engine::slab_xdata::slab_opening_from_entity(entity)
            else {
                continue;
            };
            let host_slab = opening.host_slab;
            if !handles.contains(&host_slab) {
                slab_openings_to_remove.push((host_slab, op_owner));
            }
        }
        for (host_slab, op_h) in slab_openings_to_remove {
            crate::modules::aec::engine::slab_xdata::remove_slab_opening_handle(
                &mut self.tabs[tab_index].scene.document,
                host_slab,
                op_h,
            );
            let _ = crate::modules::aec::engine::slab_regen::regenerate_slab_representation(
                &mut self.tabs[tab_index].scene,
                host_slab,
                None,
                None,
            );
            self.bump_slab_package(tab_index, host_slab);
        }
    }

    /// When Face3D preview entities for control planes or facets are deleted in the drawing,
    /// remove the corresponding facet assignments from the control plane in the project manager
    /// while strictly keeping at least 1 facet per plane (no dangling empty control plane).
    pub(crate) fn aec_erase_control_planes_or_facets(
        &mut self,
        tab_index: usize,
        handles: &[acadrust::Handle],
    ) {
        let scene = &self.tabs[tab_index].scene;
        if let Some(project) = self.aec.aec_project_explorer_file.as_mut() {
            let mut modified = false;
            for building in &mut project.buildings {
                for storey in &mut building.storeys {
                    if crate::modules::aec::project::preview::erase_control_plane_facets_for_storey(
                        scene,
                        storey,
                        handles,
                    ) {
                        modified = true;
                    }
                }
            }
            if modified {
                self.aec_project_explorer_persist_if_pathed();
            }
        }
    }

    /// AEC cleanup when a nested AEC modal is dismissed.
    pub(crate) fn aec_on_modal_closed(&mut self, kind: crate::modules::aec::ui::modal_kind::AecModalKind) {
        if kind.clears_project_resume_on_close() {
            self.aec.aec_project_required_resume = None;
        }
        self.aec_reset_control_plane_highlights();
    }

    /// Resets any temporary orange highlight on control plane or facet preview entities
    /// across all storeys in the active project back to their default colors (cyan / yellow).
    pub(crate) fn aec_reset_control_plane_highlights(&mut self) {
        if self.active_tab >= self.tabs.len() {
            return;
        }
        let tab = self.active_tab;
        let mut all_touched = Vec::new();
        if let Some(project) = self.aec.aec_project_explorer_file.as_ref() {
            for b in &project.buildings {
                for s in &b.storeys {
                    let touched = crate::modules::aec::project::preview::reset_control_plane_preview_colors(
                        &mut self.tabs[tab].scene,
                        s,
                    );
                    all_touched.extend(touched);
                }
            }
        }
        let changes: Vec<_> = all_touched
            .into_iter()
            .map(|h| (h, crate::scene::ChangeKind::Modified))
            .collect();
        if !changes.is_empty() {
            self.tabs[tab].scene.bump_entities(&changes);
        }
    }

    /// After a join (or a new wall segment that auto-joins), rebuild each
    /// participating wall with *its* plan-type/style profile. Shared join
    /// regenerations often pass `None` or the first wall's rules, which
    /// would otherwise drop the active display configuration.
    pub(crate) fn reapply_active_display_config_to_wall_packages(
        &mut self,
        tab_index: usize,
        seeds: &[acadrust::Handle],
    ) {
                let mut walls: Vec<acadrust::Handle> = Vec::new();
        for &seed in seeds {
            let axis = wall_package::resolve_wall_package(&self.tabs[tab_index].scene, seed);
            if axis.is_null() {
                continue;
            }
            if self.tabs[tab_index]
                .scene
                .document
                .get_entity(axis)
                .and_then(xdata::wall_from_entity)
                .is_none()
            {
                continue;
            }
            if !walls.contains(&axis) {
                walls.push(axis);
            }
            for peer in crate::modules::aec::engine::owner_index::peers_of(
                &self.tabs[tab_index].scene.document,
                axis,
            ) {
                if !walls.contains(&peer) {
                    walls.push(peer);
                }
            }
        }
        if walls.is_empty() {
            return;
        }
        let mut touched = Vec::new();
        for wall in walls {
            if let Ok(handles) =
                self.regenerate_wall_respecting_active_display_config(tab_index, wall)
            {
                touched.extend(handles);
            }
        }
        touched.sort_by_key(|h| h.value());
        touched.dedup();
        let changes: Vec<_> = touched
            .into_iter()
            .filter(|h| self.tabs[tab_index].scene.document.get_entity(*h).is_some())
            .map(|handle| (handle, crate::scene::ChangeKind::Modified))
            .collect();
        if !changes.is_empty() {
            self.tabs[tab_index].scene.bump_entities(&changes);
        }
    }
}
