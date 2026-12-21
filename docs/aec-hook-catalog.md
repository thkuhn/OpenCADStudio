# AEC-Hook-Katalog (Analyse, kein Code)

Stand: HEAD von `feature/aec-core-module` (Zählung per `git grep "modules::aec\|aec::"` außerhalb von `src/modules/aec`) und Lage der Dateien in `v2026.51`. Es wurde kein Code geändert.

## 1. Fundstellen

91 Trefferzeilen in 23 Dateien. Ein Treffer ist eine Zeile mit Pfad `modules::aec`/`aec::`; Treffer in Tests oder `use`-Blöcken sind mitgezählt. Indirekte Aufrufe (Makros, Trait-Objekte) kann die Stichwortsuche übersehen.

Spalte „Lage in v2026.51“: **Root** = bleibt im Root-Crate `src/` (direkter Aufruf möglich). **Crate** = liegt in einem Core-Crate und kann das Root-Crate nicht aufrufen (Zyklus), dort ist ein Hook zwingend.

| Datei (HEAD) | Treffer | Aufgerufene AEC-Funktion (Auswahl) | Lage in v2026.51 |
|---|---|---|---|
| `src/scene/selection.rs` (139, 286) | 2 | `properties::expand_handles_for_aec_packages` | **Crate** `ocs_render/src/scene/selection.rs` |
| `src/scene/modify.rs` (445) | 1 | `properties::expand_handles_for_aec_packages` | **Crate** `ocs_render` |
| `src/scene/mod.rs` (4310, 4999, 11456) | 3 | `wall_package::is_derived_display_solid`, `expand_handles_for_aec_packages`, `wall_regen::AEC_WALL_AXIS_LAYER` | **Crate** `ocs_render/src/scene/mod.rs` |
| `src/ui/popup/context_menu.rs` (109, 435, 445, 1179, 1505) | 5 | `ui::context_menu::{AecMenuAction, AecMenuSnapshot}` | **Crate** `ocs_ui/src/ui/popup/context_menu.rs` |
| `src/ui/statusbar/mod.rs` (62–65, 363–398) | 8 | `display_component::RepresentationMode`, `ui::plan_popup::{project_menu_entries, menu_entries, styles_open_message}` | **Crate** `ocs_ui/src/ui/statusbar/mod.rs` |
| `src/ui/properties.rs` (2146) | 1 | `ui::aec_style_picker::open_for_properties_message` | **Crate** `ocs_ui/src/ui/properties.rs` |
| `src/app/properties.rs` | 21 | `properties::{extend_entity_sections, aec_entity_title, collapse_selection_to_wall_package, single_selected_package, is_aec_derived_non_carrier, append_aec_grips, extend_sections_opt}` | Root `src/app/properties.rs` |
| `src/app/update/context_menu.rs` (56, 62, 2027–2166) | 17 | `ui::context_menu::{menu_snapshot, AecMenuExclusive}`; Rest sind Tests | Root |
| `src/app/commands/draw.rs` (1016, 1414–1426, 3955) | 6 | `expand_*_derived_handles`, `unregister_walls_from_storeys`, `rooms::schedule::update_all_room_schedules` | Root |
| `src/app/commands/mod.rs` (904) | 1 | `try_dispatch` (Befehlsstart) | Root |
| `src/app/update/dispatch.rs` (4268, 5619, 5631, 8331) | 4 | `update` (Message::Aec), `junction_from_grip_hover`, `hover_grip_exclusive`, `prepare_erase_handles` | Root |
| `src/app/update/viewport/buttons.rs` (420–438, 2376) | 4 | `junction_pick::…`, `wall_package::resolve_wall_package`, `grip_dropdown_exclusive`, `resolve_aec_package` | Root |
| `src/app/command_driver/transform.rs` (422–449) | 4 | `resolve_wall_package`, `wall_thickness_and_height`, `resolve_style_library`, `stretch_wall_axis_in_window` | Root |
| `src/app/command_driver/entity_commit.rs` (150) | 1 | `display_apply::take_pending_override_warnings` | Root |
| `src/app/update/viewport/layout.rs` (628, 636) | 2 | `resolve_wall_package`, `xdata::wall_from_entity` | Root |
| `src/app/update/viewport/navigation.rs` (189) | 1 | `wall_package::wall_axis_snap_wires` | Root |
| `src/app/update/file/open.rs` (879) | 1 | `properties::on_document_loaded` | Root |
| `src/app/update/style.rs` (1060) | 1 | `ui::color_pick::message_for` | Root |
| `src/app/view/mod.rs` (1468) | 1 | `junction_pick::grip_has_join_override` | Root |
| `src/app/message.rs` (2916) | 1 | `Message::Aec(AecMessage)` | Root |
| `src/app/mod.rs` (588, 2234, 3627) | 3 | `pub use`, Feld `aec: AecState` | Root |
| `src/modules/registry.rs` (21) | 1 | `AecModule` | Root |
| `src/bin/generate_sample_project.rs` | 2 | `sample_project::generate_sample_project` | Root (Binary) |

### Zwischenergebnis

- **Zwingend Hooks (Crate-Stellen):** 20 Treffer in 6 Dateien: `ocs_render` (Auswahl/Paket-Erweiterung, abgeleitete Körper, Achsen-Layer), `ocs_ui` (Kontextmenü, Statusleiste, Stil-Picker).
- **Root-Stellen:** 71 Treffer in 17 Dateien; bleiben direkte Aufrufe. Sie erzeugen Merge-Konflikte, aber keine Build-Barriere.
- **Ohne Gegenstück upstream:** In `v2026.51` gibt es zu `expand_handles_for_aec_packages`, `AecMenuSnapshot`, `plan_popup` und `open_for_properties_message` keine Treffer außerhalb von `src/modules/aec`, also auch keinen Hook. Befehle registrieren sich dort per `inventory::submit!`.
## 2. Hook-Typen und Signaturvorschläge

Alle Signaturen sind Vorschläge. Sie nutzen nur Basis-Typen (`u64`-Handles, `String`, `Vec`), keine AEC-Namen und keine AEC-Logik. Standardimplementierung: leer bzw. Identität. Registrierung per `inventory::submit!`, wie bei Befehlen.

| # | Hook-Typ | Signaturvorschlag | Ersetzt (Crate-Stelle) | Lage |
|---|---|---|---|---|
| H1 | Auswahl erweitern | `fn expand_selection(scene: &dyn SelectionHost, handles: &[Handle]) -> Vec<Handle>` (Standard: Eingabe zurück) | `expand_handles_for_aec_packages` in `scene/selection.rs`, `modify.rs`, `mod.rs` | Crate (`ocs_render`) |
| H2 | Abgeleitete Objekte kennzeichnen | `fn is_derived_display(scene: &dyn SelectionHost, h: Handle) -> bool`, `fn reserved_layers() -> &'static [&'static str]` | `is_derived_display_solid`, `AEC_WALL_AXIS_LAYER` in `scene/mod.rs` | Crate (`ocs_render`) |
| H3 | Kontextmenü erweitern | `fn context_menu_items(ctx: &MenuCtx) -> Vec<MenuItem>`, `fn context_menu_action(id: &str, …)` mit Id-Strings statt AEC-Enum | `AecMenuSnapshot`, `AecMenuAction` in `ui/popup/context_menu.rs` | Crate (`ocs_ui`); Aufrufer in `src/app` Root |
| H4 | Statusleiste erweitern | `fn statusbar_items(ctx: &StatusCtx) -> Vec<StatusItem>` mit Text, Popup-Einträgen, Klick-Nachricht als Id | `RepresentationMode`, `plan_popup::*` in `ui/statusbar/mod.rs` | Crate (`ocs_ui`) |
| H5 | Properties erweitern | `fn extend_sections(ctx, sections: &mut Vec<Section>)`, `fn entity_title(…) -> Option<String>`, `fn append_grips(…)` | `app/properties.rs` (21), `ui/properties.rs` Stil-Picker | Root (außer `ui/properties.rs`: Crate) |
| H6 | Zeichen-/Transform-Befehle | `fn on_entities_committed/erased/stretched(…)`, `fn pre_erase(handles) -> Vec<Handle>` | `draw.rs`, `transform.rs`, `entity_commit.rs`, `dispatch.rs` (Erase) | Root |
| H7 | Viewport/Griffe/Fang | `fn grip_dropdown(…)`, `fn snap_wires(scene) -> Vec<Wire>`, `fn grip_hover(…)` | `viewport/buttons.rs`, `navigation.rs`, `layout.rs`, `view/mod.rs` | Root |
| H8 | Datei öffnen/speichern | `fn on_document_loaded(doc, path)`, `fn on_document_saved(…)` | `file/open.rs` | Root |

Nicht hook-pflichtig bleiben `Message::Aec`, `aec::update`, `AecState`, `AecModule` und `try_dispatch`. Das sind die in AGENTS.md erlaubten dünnen Hooks.

## 3. Platzierung und Bewertung

| Hook | Platzierung | Aufwand | Merge-Konfliktrisiko | Upstream-Gegenstück |
|---|---|---|---|---|
| H1 | `ocs_base` (Register), Aufruf in `ocs_render` | klein (4 Aufrufe) | gering | keines gefunden |
| H2 | `ocs_base` | klein | gering | keines |
| H3 | `ocs_base` (Typen), Aufruf in `ocs_ui` | mittel (Menü-Typen) | mittel | keines |
| H4 | `ocs_base`, Aufruf in `ocs_ui` | mittel | mittel | keines |
| H5 | `ocs_base`, Aufrufe Root + `ocs_ui` | mittel bis groß (21 Stellen) | hoch (`app/properties.rs` ändert sich oft) | keines |
| H6–H8 | direkte Aufrufe, später optional Register | klein je Stelle | hoch (viel `src/app`) | keines |

Alternative zu `ocs_base`: ein neues kleines Crate `ocs_hooks`. Vorteil: keine Änderung an `ocs_base`. Nachteil: eine weitere Abhängigkeit in jedem Crate.

## 4. Reihenfolge für einen Spike

1. **H1 (Paketauswahl)**: kleinster Hook, genau der Fall, an dem der Probe-Merge scheiterte. Register in `ocs_base`, Aufruf in `ocs_render`, AEC trägt sich ein.
2. **H2** (zwei Stellen in `scene/mod.rs`).
3. **H3 und H4** (Kontextmenü, Statusleiste).
4. **H5** zuletzt, weil am größten.
5. Erst danach den Merge von `v2026.51` wiederholen. Root-Stellen (H5–H8) bleiben direkte Aufrufe und werden beim Merge einzeln neu angebracht.

## 5. Offene Entscheidungen

1. Darf das Register in `ocs_base` liegen, oder soll ein neues Crate `ocs_hooks` entstehen? (Freigabe für `ocs_base` fehlt, siehe AGENTS.md.)
2. Soll der Spike auf dem jetzigen Stand (vor dem Merge) oder auf einem frischen Zweig von `v2026.51` laufen?
3. Sollen H3/H4 Id-Strings statt typisierter AEC-Enums nutzen? Das macht die Hooks neutral, kostet aber Typsicherheit.
4. Root-Stellen (H5–H8): dauerhaft direkt lassen oder später ebenfalls über das Register führen?

## 6. Grenzen

- Zählung per Stichwort; Makros und Trait-Objekte können Aufrufe verdecken. Gegenprobe wäre die Fehlerliste eines Probe-Builds.
- Stand `v2026.51`; Upstream ändert die Crate-Grenzen weiter.
- Signaturen sind nicht kompiliert und nicht gegen die echten Typen geprüft.

## Spike H1 (Paketauswahl) — umgesetzt

- Register: `crates/ocs_base/src/hooks.rs` (`SelectionExpandHook`, `expand_selection`), Handles als `u64`, Scene als `&dyn Any`. Ohne Hook ein No-op.
- AEC trägt sich in `src/modules/aec/properties/resolve.rs` per `inventory::submit!` ein.
- `src/scene/{selection,modify,mod}.rs` rufen nur noch `Scene::expand_selection_via_hooks`, kein `modules::aec` mehr (4 Stellen).
- Offen: Der Aufruf in `src/app/commands/draw.rs` (Root) bleibt direkt. Die Methode liegt im Root-Crate; beim Merge nach `ocs_render` muss `expand_selection_via_hooks` mit der Scene umziehen.
- Geprüft: `cargo test --lib modules::aec` (1329 Tests), `cargo test -p ocs_base hooks`. Nicht in der App geprüft.

## Hook Statusleiste (im Katalog H4) — umgesetzt

- Register: `crates/ocs_base/src/hooks.rs` (`StatusPillsHook`, `StatusActionHook`, `status_pills`, `resolve_status_action`). Pills und Menüzeilen sind reine Daten (`StatusPill`, `StatusRow`), Klicks tragen Id-Strings.
- AEC: `src/modules/aec/ui/plan_popup.rs` beschreibt Projekt- und Planart-Pill und setzt Aktions-Ids in `Message` um (`inventory::submit!`).
- Core: `src/ui/statusbar/hook_pill.rs` zeichnet beliebige Pills; `statusbar/mod.rs` und `app/view/mod.rs` enthalten kein `modules::aec` mehr (8 Stellen entfallen). `StatusMenuData` trägt nur noch `hook_pills`.
- Geändert: Die Pills stehen jetzt beide hinter dem Maßstab-Pill (vorher Projekt davor, Planart danach).
- Offen: Die Aktions-Id wird im Root-Crate zu `Message` umgewandelt (`Box<dyn Any>`); beim Merge nach `ocs_ui` braucht die Crate eine eigene neutrale Nachricht. Nicht in der App geprüft.
- Geprüft: `cargo test --lib modules::aec` (1331 Tests), `cargo test -p ocs_base hooks`.

## Hook Kontextmenü (im Katalog H2) — umgesetzt

- Register: `crates/ocs_base/src/hooks.rs` (`MenuHookRows`, `MenuHookRow`, `MenuHookItem`, `MenuHookAction`, `MenuActionHook`, `resolve_menu_action`, `submenu_key`). Zeilen sind reine Daten, Aktionen tragen Id-Strings oder Befehlsnamen.
- AEC: `src/modules/aec/ui/context_menu.rs` liefert `menu_hook_rows`, `AecMenuAction::to_id`/`from_id` und registriert den Resolver per `inventory::submit!`.
- Core: `SubmenuId::Hook(u32)` und `MenuAction::Hook(String)` ersetzen alle AEC-Varianten; `ui/popup/context_menu.rs` und `app/update/context_menu.rs` enthalten kein `modules::aec` im Menüpfad mehr (`MenuContext::Idle` trägt `hook`).
- Offen: Die Id wird im Root-Crate zu `Message` umgewandelt (`Box<dyn Any>`); in `ocs_ui` braucht es eine neutrale Nachricht. Nicht in der App geprüft.
- Geprüft: `cargo test --lib` (8821 Tests), `cargo test -p ocs_base hooks`.

## Hook Stil-Picker (Properties-Panel) — umgesetzt

- `ocs_base::hooks::PickerOpenHook` und `picker_open_message(field, handles: &[u64])` liefern die Nachricht (boxed) zum Öffnen des Stil-Pickers. Leeres `field` = laufender Befehl. Ohne Hook: keine Nachricht, der Button ist inaktiv.
- AEC trägt sich in `src/modules/aec/ui/aec_style_picker.rs` per `inventory::submit!` ein.
- `src/ui/properties.rs` enthält kein `modules::aec` mehr im Picker-Pfad (`render_picker_row`, `render_picker_row_for_active_command`).
- Offen für den Merge: Beim Umzug nach `ocs_ui` braucht die Crate eine neutrale Nachricht statt `Message`.
- Test: `cargo test --lib -j1 modules::aec` 1332 bestanden, `cargo test -p ocs_base hooks` 4 bestanden. Nicht in der App geprüft.

## Hooks für `ocs_render` (H2 Abgeleitete Objekte)

Umgesetzt in `crates/ocs_base/src/hooks.rs`:
- `DerivedDisplayHook` / `is_derived_display(&dyn Any)`: ersetzt `is_derived_display_solid` in `scene/mod.rs` (Masseberechnung für abgeleitete Körper überspringen).
- `LayerOffRevealHook` / `reveal_on_off_layer(layer, highlighted)`: ersetzt `AEC_WALL_AXIS_LAYER` in `scene/mod.rs` (Achse bleibt sichtbar, wenn gewählt oder gehovert).
- AEC trägt beide in `engine/wall_package.rs` per `inventory::submit!` ein.

Stand: `src/scene/**` enthält keine direkten AEC-Aufrufe mehr. `cargo test --lib -j1 modules::aec` (1332) und `cargo test -p ocs_base hooks` (5) bestehen. In der App nicht geprüft. Beim Merge muss die `&dyn Any`-Entität in `ocs_render` auf den dortigen `EntityType` zeigen.
