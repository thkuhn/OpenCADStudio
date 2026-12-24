# Eigene Core-Erweiterungen für AEC (Stand 24.12.)

Zweck: Liste der Stellen, an denen unser Core von `v2026.51` abweicht und die AEC braucht.
Grundlage für (a) eine Anfrage bei Upstream oder (b) dünne Hooks beim nächsten Merge (V-14).
Geprüft per `git grep` auf HEAD und `v2026.51`. Nichts davon wurde gebaut oder in der App neu getestet.

## Bereits upstream vorhanden (kein Handlungsbedarf)

- `CmdResult::CommitEntity`, `CmdResult::ReplaceEntity` (jetzt in `ocs_commands/src/command/result.rs`). Nur die Importpfade anpassen.

## Fehlt upstream

| # | Erweiterung | Ort heute | Signatur | Wer nutzt es | Begründung |
|---|---|---|---|---|---|
| E1 | Live-Eigenschaften | `src/command/mod.rs` | `fn live_properties(&self) -> Option<LiveCommandProperties>`; `fn apply_live_property(&mut self, field_id: &str, value: LiveFieldValue) -> CmdResult`; `enum LiveFieldValue { Text, Number, Picker, Choice }` | Fenster/Tür/Öffnung, Wand, Decke (Stil- und Maßfelder im Eigenschaften-Panel während des Befehls) | Maße und Stil vor dem Platzieren einstellen. Allgemein nützlich (jeder Zeichenbefehl). Größter Posten: braucht Typen in `ocs_commands`, Panel in `ocs_ui`. |
| E2 | Tab im Befehl | `src/command/mod.rs`, `app/update/dispatch.rs` | `fn on_dyn_tab(&mut self) -> bool` (Default `false`) | Öffnungsvorschau (Tab wechselt Maß) | Befehl bekommt Tab vor dem Fangpunkt-Wechsel. Klein, allgemein. |
| E3 | Hover-Filter | `src/command/mod.rs` | `fn entity_pick_hover_highlights_handle(&self, scene: &Scene, handle: Handle) -> bool` (Default `true`) | Wandbefehle (nur Wände leuchten) | Befehle mit Teilmenge wählbarer Objekte. Klein, allgemein. |
| E4 | Nach Commit | `src/command/mod.rs` | `fn on_entities_committed_in_scene(&mut self, scene: &mut Scene, handles: &[Handle])` (Default leer) | AEC-Zeichenbefehle (Pakete/Regeneration nach dem Schreiben) | Befehl kann Folgearbeiten mit den neuen Handles erledigen. Klein. |
| E5 | Live-Handles | `src/command/mod.rs` | `fn set_live_handles(&mut self, handles: Vec<Handle>)` (Default leer) | Mehrteilige Live-Vorschau | Gegenstück zu `set_live_handle`. Klein; hängt am Live-Entity-Pfad (`CommitLiveEntities`), den Upstream nicht hat. |
| E6 | Solid ohne Erst-Tessellierung | `src/scene/entity.rs` | `fn add_entity_untessellated(&mut self, entity: EntityType) -> Handle` | Wand-/Öffnungskörper | Spart die doppelte Tessellierung (ca. 80 % der Anlegezeit, K-02). Klein, allgemein. |
| E7 | Facettenkörper mit Löchern | `crates/ocs_solid/src/model.rs` | `fn faceted_solid_with_holes(vertices: &[[f64;3]], faces: &[Vec<Vec<usize>>]) -> Option<Brep>` | Decken mit Aussparung | Erweitert `faceted_solid` um Lochschleifen; bestehende API unverändert. Rein additiv. |
| E8 | Leichtes Ende nach Anzeigewechsel | `src/app/update/dialog.rs` | `fn post_display_switch(&mut self, i: usize)` | 2D/3D-Umschalten | Ohne vollen Mesh-Neuaufbau wie `post_ref_op`. Kandidat für einen AEC-eigenen Pfad statt Core. |

## Bereits über `ocs_base`-Hooks gelöst (nicht Teil dieser Liste)

Paketauswahl (H1), Kontextmenü (H2), Statusleiste (H3), Stil-Picker, abgeleitete Anzeige und Layer-aus-Ausnahme. Siehe `aec-hook-catalog.md`.

## Einschätzung

- **Upstream-tauglich (klein, allgemein, ohne AEC-Bezug):** E2, E3, E4, E6, E7. Je ein Vorschlag mit Default-Implementierung.
- **Größer, aber allgemein:** E1 mit E5 (Live-Eigenschaften). Eigener Vorschlag mit Beispiel (Linie/Kreis) nötig, sonst wirkt er AEC-spezifisch.
- **Eher lokal lösen:** E8. Prüfen, ob AEC den Aufruf mit bestehenden Core-Methoden ersetzen kann.
- **Reihenfolge für den nächsten Merge:** E6, E7, E2, E3, E4 als dünne Defaults, danach E1/E5.

## Offen

- Ob Upstream E1 annehmen würde, ist unbekannt (keine Anfrage gestellt).
- Die Signaturen sind aus unserem Code abgelesen; die Typen `LiveCommandProperties` und `LiveCommandField` sind hier nicht vollständig aufgeführt.
- Beim Merge liegen die Stellen in `ocs_commands` (Trait, `CmdResult`), `ocs_render` (Scene) und `ocs_ui` (Panel).
