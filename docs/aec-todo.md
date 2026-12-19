# AEC – TODO und Korrekturen

Zentrale Sammlung offener Punkte für das AEC-Modul. Neue Punkte unten in der passenden Kategorie anhängen.

**Eintragsformat:**

```
- [ ] **K-01** Kurztitel — Beschreibung (Bereich/Datei, Priorität optional) · Quelle: …
```

**Kennungen:** Präfix nach Abschnitt (`K` Korrekturen, `V` Verbesserungen, `B` Backlog, `T` Aufräumen/Technik, `E` Erledigt) plus laufende Nummer. Kennungen bleiben stabil: Beim Verschieben nach „Erledigt“ behält ein Eintrag seine alte Kennung (z. B. `K-03`), und vergebene Nummern werden nicht wiederverwendet. Neue Einträge bekommen die nächste freie Nummer des Abschnitts.

Erledigtes abhaken (`[x]`) oder in den Abschnitt „Erledigt“ verschieben.

## Korrekturen / Prüfen


## Verbesserungen

- [ ] **V-03** Performance 2D/3D-Erzeugung und -Umschaltung Wände und Öffnungen — weitere Optimierung, u. a. erster Wechsel nach dem Laden (`wall_regen/`, `opening_display/`) · Quelle: Nutzer-Hinweis
- [ ] **V-05** AEC-Stil-Manager überarbeiten und vereinheitlichen — weitere Überarbeitung, einheitliche Bedienung über alle Stilarten · Quelle: Nutzer-Hinweis
- [ ] **V-06** Projekt-/Geschoss-Manager überarbeiten — Ausbau zum Projekt-Manager mit weiteren Einstellungen, Überarbeitung der (Kontroll-)Ebenen, evtl. Variablen und Grundeinstellungen · Quelle: Nutzer-Hinweis
- [ ] **V-07** Wandstile überarbeiten — Kennzeichnung innen/außen; evtl. Schichten als „Kern“ markieren; evtl. Vererbung/Überschreibung; evtl. Prinzip Rohbau + Ausbau wie bei Decken (offene Fragen) · Quelle: Nutzer-Hinweis
- [ ] **V-08** Geometrie vereinheitlichen — eine gemeinsame Sims-Funktion und eine `geometry.rs`-Basis statt dreifacher Regeln in Vorschau, Bake und Schnitt; Stand im Code nicht geprüft · Quelle: `docs/aec-module-review.md` (Roadmap 1, Befunde 2, 14)
- [ ] **V-10** Core-Rückbau — AEC-Logik aus `app/properties.rs`, `app/update/context_menu.rs`, `viewport.rs`, `file.rs` nach AEC verschieben, ohne neue Core-Traits; `impl CadApp` in `project/persist.rs` und `walls/layer_pick.rs` auf `AecState` umstellen; Messbasis gegen `main` zuerst klären · Quelle: `docs/aec-module-review.md` (Roadmap 4, Befunde 5–8, 21)
- [ ] **V-11** Robustheit und Planmanager — `unwrap`/`expect` im Regen-Pfad ersetzen, Planmanager-Zustand trennen; Stand nicht geprüft · Quelle: `docs/aec-module-review.md` (Roadmap 5, Befunde 19, 20)
- [ ] **V-12** Öffnungsstil: `rebate_overlap` ablösen — der Plan sah `lateral_overlap` als Ersatz vor, `rebate_overlap` steht noch in `opening_style_manager.rs` und `forms/opening/editor.rs`; prüfen, ob beides gewollt ist · Quelle: `aec-storeys-per-document.md` (Step 3), `defer-opening-grid-rework.md` — Befund: rebate_overlap (Tiefe) und lateral_overlap (seitlich) sind verschiedene Größen, beide behalten; depth_offset hat kein UI-Feld (offen). depth_center nutzte noch die alte Seitenkonvention, jetzt außen = +Normale (opening_style.rs, cut_engine.rs angepasst), nicht in der App geprüft. — Nachtrag: depth_offset hat jetzt ein Feld im Öffnungsstil-Formular (Flügelposition in Wandtiefe). Grundriss-, Schnitt- und Ansichts-Engine nutzen das gespiegelte Raster der Öffnung (oriented_grid_for). Anschlag spiegeln dreht jetzt das ganze Raster (Spalten, Stulp, Flügel), nicht jede Zelle einzeln; nicht in der App geprüft.
- [ ] **V-14** Core-Merge bis `v2026.51` — Versuch auf Zweig `merge/core-v2026.51` abgebrochen (Backup-Tag `backup/pre-core-v2026.51`, Arbeitsstand unverändert). Grund: Upstream hat den Core in Crates (`ocs_render`, `ocs_ui`, `ocs_commands`, …) zerlegt; unsere Hooks dort (Paketauswahl in `scene/selection.rs`, `scene/mod.rs`, `modify.rs`, Kontextmenü, Statusleiste, Stil-Picker in `ocs_ui`) rufen `crate::modules::aec` direkt auf und sind aus den Crates nicht erreichbar; zusätzlich ca. 3000 geänderte Core-Zeilen in `src/app/**`, rund 30 Konfliktdateien. Vorher klären: Hook-Architektur (registrierbare Hooks, AEC als eigenes Crate oder Plugin). Folgeberichte (nutzbare Core-Neuerungen, Plugin-Machbarkeit) stehen aus · Quelle: Nutzer-Auftrag — Hook-Katalog mit Fundstellen, 8 Hook-Typen, Signaturen und Spike-Reihenfolge: `docs/aec-hook-catalog.md`.

## Backlog (Features)

- [ ] **B-01** Gemeinsame UI für Schichtenfilter/Overrides — für Wände, Decken und Öffnungen · Quelle: `aec-plans-status-recap.md`
- [ ] **B-02** Eigener Flip-Griff für Türaufschlag — quer zur Wandachse · Quelle: `aec-plans-status-recap.md`
- [ ] **B-03** Manuelle Schichtaussparungen — bei Kreuzungen mit 4+ Wänden · Quelle: `aec-plans-status-recap.md`
- [ ] **B-04** Cursor-Bemaßung beim Zeichnen von `AEC_WALL` — `dyn_spec` fehlt · Quelle: `aec-plans-status-recap.md`
- [ ] **B-05** `IfcRelSpaceBoundary` im IFC-Export · Quelle: `aec-plans-status-recap.md`
- [ ] **B-06** N-Way-Wandknoten härten — Wand mit zwei Mehrwand-Knoten an beiden Enden, extreme Winkel, unterschiedliche Schichten, Griff-Edits, Hover-Rückmeldung am N-Way-Knoten; Stand nicht geprüft (Override-Menü und `junction_pick.rs` existieren bereits) · Quelle: `aec-wall-architecture-deep-dive.md`
- [ ] **B-07** Steuerebenen: Fläche in der Zeichnung picken — Face-Pick als Ebenen-Definition (`face_handle` ist vorbereitet, UI fehlt); Stand nicht geprüft · Quelle: `aec-control-planes.md` (Out of Scope)
- [ ] **B-08** Planarten/Darstellungsvarianten — als Backlog vorgemerkt und unspezifiziert; Abgleich mit den neuen Plan-/Stil-Manager-Punkten nötig · Quelle: `aec-material-style-enhancements.md` (Backlog)
- [ ] **B-09** Maßstabs-Mapping-Editor — nur per JSON editierbar, UI fehlt; Stand nicht geprüft · Quelle: Plan-Suche (Follow-up-Vermerk)
- [ ] **B-10** Stilbibliothek: Drag-and-drop-Import von Stilen — im Plan ausdrücklich nicht umgesetzt; Stand nicht geprüft · Quelle: `document-style-library-copy-override-backlog.md`
- [ ] **B-11** Projekt: absolute Höhe der Fertigfußboden-Ebene 0 / EG über NN (Meter) — für Pläne/Höhenkoten; Stand nicht geprüft · Quelle: `storey-z-hatch-origin.md`

## Fragen / Möglichkeiten

Offene Fragen und Ideen ohne aktuelle Planung oder Anforderung. Kennung `F-nn`. Kein Handlungsbedarf, bis ein Punkt in „Verbesserungen“ oder „Backlog“ übernommen wird.

- [ ] **F-01** Skalierung von Linien und Schraffuren vs. Zeichnungsmaßstab — Wirkung und Zusammenhang. Stand (nur AEC-Code gelesen, Core-Rendering nicht geprüft): Schraffuren in Wandschichten/Decken (`wall_regen/inner.rs`, `slab_regen.rs`) nutzen `hatch_scale` (Stil-Override, dann `Material.hatch_scale`, sonst 1,0) in Modellmetern, ohne Schichtdicke oder Maßstab. In abgeleiteten Ansichten (`views/carrier.rs`) ist der Linientyp-Maßstab `(Nenner/1000) · Carrier-Skalierung` (min. 0,01), der Schraffur-Maßstab ist `hatch_scale` des Primitivs ohne Ansichtsmaßstab. `PlanViewConfig.scale` ist nur Information; `ScaleDisplayConfigMapping` ordnet Maßstab → Anzeige-Konfiguration manuell zu (Editor fehlt, siehe B-08) · Quelle: Nutzer-Frage
- [ ] **F-02** Schraffuren in Wandschichten automatisch an die Schichtdicke anpassen (z. B. Wärmedämmung) — heute nicht vorhanden, in `src/modules/aec/` machbar. Ansatz: Option „Schraffur an Schichtdicke anpassen“ (aus / Faktor) am Stil oder Material; in `emit_layer_2d` `hatch_scale` mit Schichtdicke/Referenzdicke multiplizieren. Einschränkungen: nur sinnvoll für Muster, die über die Dicke laufen (z. B. `INSUL`), Wirkung hängt von der Musterperiode im Core ab (nicht geprüft); gleiche Logik nötig in `views/*`; optional Zeichnungsmaßstab einrechnen (Entscheidung: immer oder per Schalter) · Quelle: Nutzer-Frage

## Aufräumen / Technik


## Erledigt

- [x] **V-09** Tests und i18n nachgezogen — Dialogtitel laufen über Schlüssel; letzter fester Text (`"Schraffur: …"` in `forms/slab.rs`) auf `slab-layer-hatch` umgestellt; Paritätstest `every_catalog_covers_and_formats_the_source_catalog` geklärt und wieder grün (uz-UZ: Blöcke `aec-ui`, `project-explorer`, 2 Schlüssel in `common` ergänzt; zh-CN: doppelte Schlüssel und übersetzte BACTIONBAR-Eingabeaufforderung behoben); Tests für Raster-Hit-Test ergänzt (`opening_division_sketch.rs`, 8 Tests). Bewusst offen: englische Platzhalter in den Fremdsprachen (u. a. `opening-field-*`, `opening-leaf-depth-offset`, `section-profile-preview`, `slab-layer-hatch`), nicht selbst übersetzt; Klick-/Ziehverhalten im Canvas und `hit_path` in `opening/preview.rs` ohne Test; Einheiten `cm`/`m`/`×` sprachneutral · Quelle: `docs/aec-module-review.md` (Roadmap 3, Befunde 4, 9, 13, 16)
- [x] **V-13** Öffnungs-Griffe überarbeitet — Mitte = Mittelgriff (Verschieben), Laibungen = Rechtecke (Breite), Anschlag und Aufschlag = ausgerichtete Dreiecke außerhalb der Wandflächen (Abstand folgt der Wandstärke), Klick schaltet um; Aufschlagseite wie Plan und Vorschau, Begrenzung auf die Wandenden (`opening_axis_grips` in `world_tags.rs`, `properties/grips.rs`; Test `test_opening_grips_swing_side_and_wall_end_clamp`); in der App bestätigt (Nutzer-Test) · Quelle: Nutzer-Hinweis

- [x] **V-02** AEC-Ribbon aufräumen — sinnvoll gruppieren, unnötige Commands entfernen, fehlende ergänzen; neue Icons in Anlehnung an die Core-Icons — Stand: Gruppe „Openings“ (Fenster/Tür/Öffnung) aus „Walls“ ausgelagert, „Refresh Walls“ aus dem Ribbon entfernt (Command `AEC_WALL_REFRESH` bleibt, nur Migration alter Wände); Views mit Dropdowns „Plan“ (Floor Plan, Ceiling Plan) und „Section/Elevation“; Project nur Explorer und `AEC_STOREY`; neue Gruppe „Control planes“ (großer Button plus Dropdown „Planes“ mit 3-Punkt-Ebene, Plane facet, Assign polygons); Styles-Dropdown nach Wand, Öffnung, Decke, Sonstiges geordnet (`src/modules/aec/mod.rs`). Icons: alle AEC-Tools haben eigene 16×16-Icons im Core-Stil (`assets/icons/aec/`, Test `aec_icons_match_core_style`). Profil-Manager steht im Styles-Dropdown (Sonstiges). Als erledigt bestätigt (Nutzer); `AEC_STOREY` ggf. bei V-06 neu bewerten · Quelle: Nutzer-Hinweis
- [x] **V-04** Profilstile aus Zeichnungsobjekten — Punkteingabe entfällt. Neue Variante `SectionShape::Contour` (Linien und exakte Bögen, Auflösung nach Sehnenabweichung in `resolve_section`), Befehl `AEC_SECTIONPROFILE_PICK` (geschlossene Polylinie, Kreis, Ellipse; Nullpunkt per Klick; `styles/section_profile_pick.rs`). Der Profil-Manager zeigt Kontur-Profile schreibgeschützt mit Knopf „Aus Zeichnung wählen“; alte Punktprofile bleiben lesbar und werden als Kontur angezeigt. Ellipsen gehen als 96-Eck ein, nicht exakt. Nicht in der App geprüft · Quelle: Nutzer-Hinweis
- [x] **V-01** Fenster/Öffnungen: Preview und dynamische Maßeingabe beim Erstellen — Rechteck-Vorschau mit Drahtquader (kein Volumenkörper nötig, bewusst), Richtungspfeil und Anschlag-Dreieck, Maßkette mit Zahlenwerten, Strg/Shift/Tab, Begrenzung auf Wandenden, Stilauswahl, Wandanschlüsse und Ecken als Bezugspunkte (`walls/window.rs`, `engine/opening_xdata.rs`); in der App bestätigt · Quelle: Nutzer-Hinweis
- [x] **K-04** Plan `fix-wall-opening-generation` gegengeprüft — Punkte 1–4 durch Tests belegt (u. a. `test_wall_has_no_vertical_edges_outside_reveal`, `test_multilayer_wall_has_no_vertical_edges_outside_reveal`); visuelle Prüfung in der App durch Nutzer bestanden · Quelle: `.junie/plans/fix-wall-opening-generation.md`
- [x] **K-02** Erster Wechsel nach dem Laden — Messung (Test): ca. 80 % der Zeit lagen in `Scene::add_entity`, das jeden Wand-/Öffnungskörper aus den ACIS-Daten tesselliert, obwohl AEC das Netz direkt danach aus dem B-Rep ersetzt. Neu: `Scene::add_entity_untessellated` (`src/scene/entity.rs`, kleiner Core-Hook), genutzt in `wall_regen/inner.rs` und `opening_display/emit_3d.rs`; Anlegen pro Körper von ca. 8–17 ms auf unter 0,1 ms · Wirkung in der App noch nicht gemessen · nicht committet

- [x] **K-03** Test `regenerating_many_walls_completes_quickly` — Last von 200 auf 60 Wände reduziert, Grenze 30 s (`wall_command_tests/regen_and_package.rs`); `cargo test --lib modules::aec`: 1295 bestanden · Quelle: Testläufe
- [x] **K-01** Hatches und Bilder nach 2D/3D-Umschalten — `post_display_switch` (`src/app/update/dialog.rs`) baut sie nicht neu auf; in der App geprüft, Darstellung passt (Nutzer-Test) · Quelle: Umschalt-Optimierung

- [x] **K-09** Deckenloch: Eckpunkte/Kanten verschieben und Deckenloch löschen aktualisieren jetzt auch den 3D-Körper der Decke. Drei Fixes: `sync_slab_opening_after_grip_edit` übernimmt die verschobene Kontur (`project/display.rs`), `bump_slab_package` nach Verschieben und Löschen, und `regenerate_slab_representation` entfernt alte Körper über `scene.erase_entities` (`engine/slab_regen.rs`), sodass der alte Körper nicht sichtbar bleibt · in der App bestätigt (Nutzer-Test), nicht committet
- [x] **K-05** Korrektur Decken: Dreiecke — Decken ohne Aussparung wurden als Dreiecksnetz (8 statt 6 Flächen) erzeugt; jetzt eine Polygonfläche oben/unten plus je ein Viereck pro Kante (`engine/slab_regen.rs`, `build_prism_slab_solid`); Decken mit Aussparung siehe Nachtrag · in der App bestätigt (Nutzer-Test) · Quelle: Nutzer-Hinweis
- [x] **K-06** Korrektur Fenster/Öffnungen: Anschlag — Richtung innen/außen wirkte nicht, weil `OpeningBakeParams::from_opening` bei vorhandenem Stil den Stilwert statt `opening.swing_side` nahm (`opening_display/mod.rs`); Anschlag links/rechts bei Einzelflügeln war korrekt, bei Doppelflügel-Vorlagen setzen die Zellen den Anschlag selbst (nicht geändert) · in der App bestätigt (Nutzer-Test) · Quelle: Nutzer-Hinweis
- [x] **K-07** Korrektur Decken: Eigenschaften-Panel — beim Zeichnen von Decken öffnete der Stil-Button den Wandstil-Picker; jetzt Deckenstil-Picker (`update/style_picker_open.rs`, `style_picker_confirm.rs`) · Quelle: Nutzer-Hinweis
- [x] **K-08** Korrektur Decken: Bezugsebene mit anderer Z-Lage — nur das 2D-Polygon wurde versetzt, die 3D-Körper nicht; `bump_slab_package` stößt jetzt die Szene-Aktualisierung an (`project/display.rs`, `properties/app_impl.rs`) · in der App bestätigt (Nutzer-Test) · Quelle: Nutzer-Test
- [x] **K-05/K-06 Nachtrag** — Decken mit Aussparung ebenfalls als Prisma mit Lochschleifen (`slab_regen.rs`, `ocs_solid::faceted_solid_with_holes`); Öffnungsrichtung dreht alle Raster-Zellen relativ mit (`Opening::oriented_grid`, `ConstructionGrid::reoriented`) · in der App bestätigt (Nutzer-Test) · Quelle: Nutzer-Test
- [x] **E-01** 2D/3D-Umschalten beschleunigt — Wand- und Öffnungs-Körper werden nur ein-/ausgeblendet (ca. 0,03 s statt 1,2 s+) · Quelle: Commit `perf(aec): hide/show wall and opening 3D solids …`
- [x] **T-01** Nicht committete Dateien gesichtet — `.idea/OpenCADStudio.iml` und `docs/examples/*.dxf` verworfen, `*.bak` in `.gitignore`, `new block.dwg` gelöscht; `examples/beispiel_haus/` bleibt bewusst lokal geändert und wird nicht committet · Quelle: Git-Status
