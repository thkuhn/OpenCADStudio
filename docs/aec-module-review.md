# AEC-Modul – Code-Qualitäts-Review

Stand: 2026-11-11, Branch `feature/aec-core-module`. Es wurde kein Quelltext geändert.

## Umsetzungsstand (2026-11-12)

Die Tabellen unten beschreiben den Ausgangszustand und bleiben als Historie stehen. Aktueller Stand (letzter Commit `385b70700` plus Test-Commit zu Befund 13, bis `385b70700` nach `origin` gepusht; volle Suite zuletzt grün am 2026-11-12: Lib 6435, Integration 140):

| Befund | Stand |
|---|---|
| 1 `update.rs` | erledigt: 48 Zeilen Dispatch, Handler in `update/*` |
| 2 Sims-Geometrie | teilweise: Aufkantung vereinheitlicht (`sill_upstand_interval`); Grundriss nutzt `exterior_sill_y_bounds`/`interior_board_y_bounds`, feste Überstände heißen `LEGACY_*_OVERHANG`; Profil-/Lückenrechtecke in Schnitt und Schnittvorschau sowie Grundriss-Fläche offen, ändert die Darstellung |
| 3 große Dateien | weitgehend erledigt: `opening_display`, `library`, `miter`, `forms/opening`, `modal_views`, `wall_regen`, `floorplan_engine` zerlegt, ebenso `properties.rs` (`properties/` mit zehn Themendateien) |
| 4 `wall_command_tests.rs` | erledigt: 14 Themendateien |
| 5–8, 21 Core-Berührung | Rückbau erledigt für `context_menu`, `viewport`, `properties`, `file` (teilweise, `on_aec_drop_*` bleiben wegen privater Core-Felder), `update/mod`, `plan_popup`, `ui/properties`; übrige Stellen sind dünne Hooks. Keine neuen Core-Traits |
| 9, 16 i18n | Dialogtitel auf Schlüssel, Locales repariert, 121 fehlende Schlüssel ergänzt; englische Platzhalter in 21 Locales bleiben, Paritätstest `every_catalog_covers_and_formats_the_source_catalog` deckt Struktur ab |
| 12, 19 Robustheit | `engine/openings.rs` ohne Produktions-`unwrap`; `engine/views` geprüft (gefahrlos) |
| 14 Geometrie-Hilfen | teilweise: `slab_opening.rs`, `junction_pick.rs` auf `geometry.rs`; `silhouette.rs` und `elevation_cut.rs` bewusst getrennt (anderes Randverhalten) |
| 15 `library.rs` | zerlegt; Mischlogik über `merge_layers` vereinheitlicht; `Combined*Entry`-Typen bleiben (API-Bruch) |
| 17 `forms/opening.rs` | erledigt |
| 18 Regen-Engines | weitgehend erledigt: Tests ausgelagert, `wall_regen` in Themen geteilt; lange Funktionen geteilt: `regenerate_opening_display`, `emit_3d_bodies`, `emit_accessories_3d`, `emit_wall_layers`, `slice_wall_horizontal` (jetzt Schichtschnitt, Brüstungs-Verdecker, Öffnungsdetails), Hilfen aus `regenerate_wall_representation_inner` |
| 20 Planmanager | teilweise: Labels/Parsing in `plan_labels.rs`; Zustand und Widgets bleiben in einem `impl` |

Befund 13 teilweise: Kamera-/Zoom-Mathematik der Öffnungsvorschau ist getestet (Roundtrip, Zoom-Untergrenze, Spiegelung, Cursor-Stabilität); Raster-Hit-Test und Dialoglayout nicht.

Offen: Profil-/Lückenrechtecke der Sims (Entscheidung nötig), Rest von `regenerate_wall_representation_inner` (rund 300 Zeilen Verbindungs-/Gehrungslogik mit Szenenzugriff), englische Platzhalter in den Locales, weitere UI-Logik-Tests.

## Abdeckung und Methode

- 162 Rust-Dateien, 149 787 Zeilen in `src/modules/aec/**` (`find … | xargs wc -l`).
- Stichproben statt Vollständigkeit: Dateigrößen, Grep nach `aec` außerhalb des Moduls, Lesen von `update.rs`, `app/update/context_menu.rs`, `app/properties.rs`, Sims-Regeln in `opening_display.rs`/`opening_style_manager.rs`.
- `cargo clippy` wurde nicht ausgewertet. Die Aussagen zur Fehlerbehandlung stammen aus Grep.
- Korrektur der Erstsichtung: Die hohen `unwrap`/`expect`-Zahlen (`properties.rs` 231, `views/mod.rs` 156) stehen fast vollständig in `#[cfg(test)]`. Außerhalb von Tests: `properties.rs` 0, `views/mod.rs` 0, `floorplan_engine.rs` 1. Das ist **kein** Problem.

## Befunde

| # | Befund | Schwere | Fundstelle | Empfehlung | Aufwand |
|---|--------|---------|-----------|-----------|---------|
| 1 | `update.rs` ist 4 256 Zeilen groß und enthält einen einzigen `impl`-Block mit ca. 113 `AecMessage`-Armen. Laut `AGENTS.md` darf es nur dispatchen. | Hoch | `src/modules/aec/update.rs` | Pro Nachrichtengruppe eine Datei (`update/openings.rs`, `update/walls.rs`, `update/slabs.rs`, …). `update.rs` behält nur das `match` mit Delegation. | M–L |
| 2 | Sims-Sitzregeln existieren dreifach: Vorschau, Produktions-3D und Bauschnitt. Die Rückseite am Festrahmen wurde in jeder Stelle einzeln angepasst. | Hoch | `styles/opening_style_manager.rs` (Schnitt/3D-Bake), `engine/opening_display.rs` (`exterior_sill_y_bounds`, `sill_x_span`, `accessory_bottom`), `engine/views/cut_engine.rs` | Eine gemeinsame reine Funktion (z. B. `engine/opening_sill_geometry.rs`) liefert Y-/Z-/X-Grenzen und Profilumriss. Vorschau und Produktion rufen nur diese auf. Tests dort bündeln. | M |
| 3 | Sehr große Dateien mit mehreren Verantwortlichkeiten: `opening_display.rs` 6 794, `properties.rs` 6 480, `miter.rs` 5 728, `library.rs` 5 116, `opening_style_manager.rs` ca. 4 700 (Stil-Modell, Nachrichten, Bake für 4 Ansichten, Tests), `forms/opening.rs` ca. 2 300. | Mittel | siehe Spalte links | Aufteilen nach Ansicht/Aufgabe: `opening_display/{plan,elevation,section,model3d,sills}.rs`, `opening_style_manager/{messages,preview_bake,tests}.rs`, `properties/{wall,slab,opening,room}.rs`. | L (mechanisch, gut testbar) |
| 4 | `engine/wall_command_tests.rs` hat 14 852 Zeilen (ca. 278 Tests) in `engine/`, nicht neben dem Feature. Widerspricht „Tests neben dem Feature“. | Mittel | `engine/wall_command_tests.rs` | Nach Thema in `walls/…/tests` oder `#[cfg(test)] mod tests` je Feature-Datei verschieben. Kompilierzeit sinkt, Fehlerlokalisierung steigt. | M |
| 5 | Kern-Berührung zu breit. 360 Treffer in `app/**`, `scene/**`, `ui/**`. Spitzen: `app/properties.rs` 49, `app/update/context_menu.rs` 48, `app/update/viewport.rs` 39, `app/update/mod.rs` 36, `app/mod.rs` 25, `app/update/file.rs` 24. | Hoch (Merge mit `main`) | siehe Spalte links | Einordnung in Abschnitt „Hook oder Logik“ und Vorschläge an Core unten. | M–L |
| 6 | Logik statt Hook in Core: `context_menu.rs` Z. 56–82 entscheidet selbst, ob eine Entität Öffnung, Platte oder abgeleitetes Primitiv ist (`opening_from_entity`, `slab_from_entity`) und wählt den `AecMenuExclusive`. | Hoch | `src/app/update/context_menu.rs:56` | Ein Aufruf `aec::ui::context_menu::resolve_exclusive(&mut AecState, &Scene, handle)`; Core kennt nur das Ergebnis. | S |
| 7 | `viewport.rs` greift direkt auf `self.aec.aec_layer_pair_draw` zu (Z. 3141, 5632, 5670). Eingabelogik eines AEC-Werkzeugs liegt im Viewport-Handler. | Mittel | `src/app/update/viewport.rs` | Viewport ruft `aec::update::viewport_event(...)`; Zustand bleibt in `AecState`. | S–M |
| 8 | `app/properties.rs`: Titel, Auswahl-Kollaps zu Wandpaket und Sektionen werden von Core-Code aus AEC-Funktionen zusammengesetzt (Z. 115, 1993, 2355, 2782). | Mittel | `src/app/properties.rs` | Generischer Hook `PropertyProvider` (Titel, Sektionen, Auswahlnormalisierung), registriert wie `modules/registry.rs`. Core iteriert nur. | M |
| 9 | i18n-Parität unklar: `en-US` hat 266, `ar-SA` 167 Zeilen mit `.opening-*`/`.aec-*`. Fremdsprachen enthalten viele englische Platzhalter (z. B. `Floor Plan (2D)`). | Niedrig–Mittel | `locales/*/opencadstudio.ftl` | Kleines Skript/Test: alle Schlüssel aus `en-US` in jeder Locale vorhanden (Fluent-Parität) und Liste der unübersetzten Werte. Zählung ist grob, genaue Prüfung steht aus. | S |
| 10 | Harte UI-Strings: ca. 0 Treffer mit `text("Großbuchstabe…")` im AEC-Modul – unauffällig. Die einfache Suche erkennt aber `t!(...)`-Umgehungen nicht. | Niedrig | `src/modules/aec/**` | Stichprobe bei neuen Dialogen; nichts zu tun. | – |
| 11 | `engine/` und `views/` doppelt: `engine/views/` (Schnitt-/Grundriss-Engines) und `views/` (Ansichts-UI/Blattplatzierung). Zwei Ebenen `views` erschweren Navigation. | Niedrig | `engine/views`, `views/` | `engine/views` → `engine/projection/` (Namensklarheit), kein Funktionswechsel. | S |
| 12 | Fehlerbehandlung außerhalb von Tests solide: 1 `unwrap`/`expect` in `floorplan_engine.rs`, sonst keine in den Stichproben. 25 `TODO`/`FIXME`/`allow(...)`. | Niedrig | `floorplan_engine.rs`, 25 Stellen | `allow(dead_code)`-Stellen einzeln prüfen und löschen, das eine `expect` durch `?`/Fallback ersetzen. | S |
| 13 | Datei-Test-Abdeckung: 50 von 162 Dateien haben kein `#[cfg(test)]`, darunter fast alle UI-Dateien (`ui/*`, `style_manager/forms/*`). Dialoglayout ist nicht testbar, UI-Logik (Zoom-Mathematik, Raster-Hit-Test) nur teilweise. | Mittel | `ui/**` | Reine Berechnungen (Zoom um Cursor, Zellen-Hit-Test, Isometrie-Azimute) in testbare Funktionen ziehen und dort testen. | M |

## Hook oder Logik in Core

| Ort | Einordnung |
|-----|-----------|
| `Message::Aec`, `aec::update`-Dispatch, `spawn_command`, `properties::extend` | Hook, erlaubt |
| `CadApp.aec: AecState` | Hook, erlaubt (keine weiteren Felder gefunden) |
| `app/view/modal.rs` (`ModalKind::Aec`), `ColorPickTarget::Aec` | Hook, eingehalten |
| `app/update/context_menu.rs:56–82` | Logik, verletzt (Befund 6) |
| `app/update/viewport.rs` (`aec_layer_pair_draw`) | Logik, verletzt (Befund 7) |
| `app/properties.rs` (49 Treffer) | gemischt (Befund 8) |
| `app/update/file.rs` (24), `app/update/mod.rs` (36) | nicht vollständig geprüft; Verdacht auf Lade-/Speicher-Hooks, die sich als Registry lösen ließen |
| `ui/popup/*`, `ui/statusbar/mod.rs` (16) | Stichprobe fehlt, Einordnung offen |
| `scene/*` (7 Treffer) | gering; `proxy_graphics.rs` und `selection.rs` prüfen |

## Vorschläge an Core

Ziel: Core kennt keine AEC-Typen mehr, nur generische Erweiterungspunkte, registriert über `modules/registry.rs`.

1. **`ContextMenuProvider`**: `fn menu_for(&mut self, scene, handle) -> Option<MenuModel>`. Ersetzt die Verzweigung in `context_menu.rs`.
2. **`PropertyProvider`**: Titel, Sektionen, Auswahlnormalisierung. Ersetzt die Aufrufe in `app/properties.rs`.
3. **`ViewportInteraction`**: `on_event(&mut self, tab, event) -> Handled`. Nimmt AEC-Zeichenwerkzeuge (Layer-Paar, Griffe) aus `viewport.rs`.
4. **`StatusBarContributor`**: liefert Segmente; ersetzt die 16 Treffer in `ui/statusbar`.
5. **`FileHooks`**: `on_open`, `on_save`, `on_close` für Stil-Bibliothek und Projekt-Explorer in `app/update/file.rs`.

Hinweis: Das Core-API muss dabei klein bleiben (`AGENTS.md`: Sichtbarkeit nicht für AEC lockern). Die Traits sollten im Core-Modul der Registry liegen, AEC implementiert sie nur.

## Roadmap

1. **Sims-Geometrie vereinheitlichen** (Befund 2). Höchster Nutzen gegen Regressionen, mittleres Risiko. Zuerst Tests je Ansicht festschreiben, dann die gemeinsame Funktion einführen.
2. **`update.rs` zerlegen** (Befund 1). Rein mechanisch, geringes Risiko, entspricht einer Regel in `AGENTS.md`.
3. **Core-Hooks für Kontextmenü und Viewport** (Befunde 6, 7; Vorschläge 1 und 3). Kleine Eingriffe, größter Merge-Gewinn.
4. **Große Dateien und Tests aufteilen** (Befunde 3, 4, 13). Pro Datei ein eigener Schritt, jeweils mit `cargo test --lib aec`.
5. **`PropertyProvider`, Statusleiste, Datei-Hooks und i18n-Paritätstest** (Befunde 8, 9; Vorschläge 2, 4, 5). Größter Core-Eingriff, deshalb zuletzt und mit Abstimmung.

Umsetzung nur nach Freigabe.

---

## Erweiterung: alle Fachbereiche

Zahlen aus `find … | xargs wc -l`, `grep -c '#\[test\]'` und einem Zähler für `unwrap`/`expect`/`panic!` vor dem ersten `#[cfg(test)]` je Datei. Zuordnung der Dateien per Namensmuster, daher können Dateien in zwei Bereichen auftauchen (z. B. Wand-Öffnungen).

### Bereichsmatrix

| Bereich | Dateien / Zeilen | Engine / Modell | Stil | GUI / Stilmanager | Tests | i18n | Hauptbefunde |
|---|---|---|---|---|---|---|---|
| Wände | 31 / 42 609 | `engine/miter.rs` 5 728, `wall_regen.rs` 3 920, `junction_solver.rs` 2 674, `join_ops.rs` 1 996 | `engine/wall_style.rs`, `styles/wall_style_manager.rs` | `forms/wall.rs` 914, `wall_preview.rs` 720, `ui/aec_junction_editor.rs` | 489 Tests, davon ca. 278 in der 14 852-Zeilen-Datei `wall_command_tests.rs` | uneinheitlich (Befund 16) | 3, 4, 14, 18 |
| Decken/Platten | 15 / 9 526 | `engine/slab.rs`, `slab_regen.rs` 1 499, `slabs/slab_opening.rs` | `styles/slab_style_manager.rs` 1 030, `slab_structural_style_manager.rs` | `forms/slab.rs` 733, `slab_structural.rs` | 48 Tests, 4 Dateien ohne | wie Wände | 14, 18 |
| Öffnungen/Simse | 12 / 20 964 | `opening_display.rs` 6 794, `openings.rs` 1 258 (7 Produktions-unwraps) | `opening_style_manager.rs` 4 692, `engine/opening_style.rs` 2 484 | `forms/opening.rs` 2 335 | 137 Tests | Schlüssel vorhanden | 2, 3, 17 |
| Räume | 8 / 3 403 | `engine/room.rs`, `room_regen.rs` 555 | über Bodenbelag/Material | `rooms/schedule.rs`, `room_grip.rs` | 21 Tests (niedrigste Dichte) | – | 14, 19 |
| Stile allgemein | 19 / 18 975 | `engine/library.rs` 5 116, `styles/session.rs` 1 000 | `styles/*` | `ui/style_manager/*` 17 Dateien / 8 522 | 140 bzw. 42 Tests, 8 bzw. 6 Dateien ohne Tests | Dialogtitel teils Literale | 15, 16, 17 |
| Planmanager / Blätter | 10 / 6 054 (`views/` + `ui/aec_plan_manager.rs` 1 080) | `views/sheet_placement.rs`, `title_block.rs`, `din1356.rs` 1 759 | `styles/plan_*` | `ui/aec_plan_manager.rs`, `modal_views.rs` 950 | 29 Tests | – | 20 |
| Abgeleitete Ansichten | 14 / 22 481 | `engine/views/*`: `floorplan_engine.rs` 3 744, `mod.rs` 3 720, `style_resolver.rs` 2 392, `cut_engine.rs` 2 297, `silhouette.rs` 2 254 | `style_resolver.rs` | `ui/modal_views.rs` | 149 Tests, alle Dateien mit Tests | – | 2, 14, 19 |
| Projekt-/Geschossmanager | 19 / 9 014 | `project/*`, `engine/project.rs`, `storey_z.rs` | – | `ui/aec_project_explorer.rs`, `aec_storey_settings.rs` | 115 Tests | Titel Literale | 20, 21 |
| Ebenenverwaltung | 13 Dateien (Layer-Paar-Zeichnen) | `walls/layer_pick.rs`, `engine/junction_pick.rs`, `state.rs` | – | Core-Layerpanel über `aec_layer_pair_draw` | in den Wandtests | – | 7, 21 |

### Weitere Befunde

| # | Befund | Schwere | Fundstelle | Empfehlung | Aufwand |
|---|--------|---------|-----------|-----------|---------|
| 14 | Geometrie-Hilfen mehrfach: `point_in_polygon` fünfmal (`engine/geometry.rs:92`, `slabs/slab_opening.rs:109`, `engine/views/silhouette.rs:885`, `engine/elevation_cut.rs:627`, dazu Tests), `polygon_area` zweimal (`silhouette.rs:382`, `junction_pick.rs:207`) neben `geometry::signed_area`. Verschiedene Parameterreihenfolge und Typen (`(f64,f64)`, `Point2`, `Polygon2D`). | Mittel | siehe links | Auf `engine/geometry.rs` zusammenführen, andere rufen nur diese auf. Rein mechanisch, durch bestehende Tests abgesichert. | S |
| 15 | `engine/library.rs`: zwei große `impl StyleLibrary`-Blöcke (ab Zeile 51 und 1388), 93 öffentliche Funktionen, sechs fast gleiche `Combined*Entry`-Typen (Material, Wand, Öffnung, Decke, Deckenaufbau, Bodenbelag, Schnittprofil). | Mittel | `engine/library.rs` | Nach Stilart in `library/{wall,opening,slab,material,…}.rs` teilen; die `Combined*Entry` über einen generischen `Combined<T>` ersetzen. | M |
| 16 | Dialogtitel: nur `Styles` nutzt `tr!`-Schlüssel, acht weitere Titel in `ui/modal_kind.rs` sind englische Literale in `t!(...)` (u. a. „Junction Editor“, „Style Picker“). Fehlt der Eintrag in einer Locale, erscheint Englisch. | Niedrig–Mittel | `ui/modal_kind.rs:19–27` | Auf `tr!("aec", …)`-Schlüssel umstellen. Die Locale-Paritätsprüfung aus Befund 9 gehört dazu. Eine genaue Parität je Locale habe ich nicht belegt (mein Zählskript traf die Schlüsselmuster nicht). | S |
| 17 | `ui/style_manager/forms/opening.rs` hat 2 335 Zeilen, alle anderen Formulare höchstens 914. Vorschau, Raster, Zoom, Eigenschaften und Ansichtsschalter liegen in einer Datei. | Mittel | `forms/opening.rs` | In `opening/{header,components,preview,grid}.rs` zerlegen; Vorschau-Canvas mit reiner Zoom-/Hit-Test-Mathematik separat testen (siehe 13). | M |
| 18 | Regen-Engines sehr ungleich: `wall_regen.rs` 3 920, `slab_regen.rs` 1 499, `room_regen.rs` 555 Zeilen; `engine/views/mod.rs` (3 720) und `floorplan_engine.rs` (3 744) mischen Modell, Pipeline und Hilfen. | Mittel | genannte Dateien | Pro Pipeline-Phase teilen (Sammeln, Lösen, Erzeugen, Schreiben). Zuerst Tests je Phase festschreiben. | L |
| 19 | Produktions-`unwrap`/`expect` in `engine/views` (13: `style_resolver.rs` 7, `silhouette.rs` 2, `cut_engine.rs` 2) und `sample_project.rs` (10). Gesamt außerhalb von Tests rund 60 in AEC, ohne `wall_command_tests.rs`. Ein Absturz im Regen kann eine ganze Sitzung treffen. | Niedrig–Mittel | siehe links | `?`/Fallback mit Meldung; bei `sample_project.rs` unkritisch. | S |
| 20 | Planmanager und Ansichten: Stale-Erkennung ist sauber gekapselt (`update_ops.rs`: `regenerate_or_mark_outdated`, `update_outdated_automatic_carriers`). Aber `ui/aec_plan_manager.rs` (1 080) und `ui/modal_views.rs` (950) mischen Zustand und Widgets; Projektionsregeln für Bauteile liegen zusätzlich in `opening_display.rs`/`cut_engine.rs` (Befund 2). | Mittel | `ui/aec_plan_manager.rs`, `ui/modal_views.rs` | Zustandsmodell von der Darstellung trennen, wie bei `ui/style_manager/ui_state.rs`. | M |
| 21 | Projekt- und Layerlogik hängt als `impl CadApp` in AEC-Dateien (`project/persist.rs`: `aec_require_project`, `with_storey`; `walls/layer_pick.rs`: `click_layer_pair_draw` u. a.). Das hält Core-Dateien sauber, koppelt AEC aber an den Typ `CadApp`. Zusätzlich setzt `app/update/file.rs` (Z. 4383–4415, 4862–4886) den Drop-Zustand `aec_drop_*` selbst. | Mittel | `project/persist.rs`, `walls/layer_pick.rs`, `app/update/file.rs` | Funktionen auf `&mut AecState` plus kleine Parameter umstellen; Drop-Logik von `file.rs` nach AEC verschieben und dort nur einen Aufruf lassen. | M |

### Korrektur der Core-Vorschläge

Die fünf „Vorschläge an Core“ oben führen neue Traits in Core ein. Das widerspricht der Leitregel „Core unverändert zu `main`“. Sie gelten nur noch als Option. Standard ist der Rückbau: AEC-Verzweigungen aus `context_menu.rs`, `viewport.rs`, `properties.rs` und `file.rs` nach AEC verschieben und in Core pro Stelle höchstens einen Aufruf über die bestehenden Hooks lassen. Das Maß dafür ist erst messbar, wenn die Basis für den Vergleich mit `main` festliegt (offen; der Diff `feature/aec-core-module` gegen `main` enthält Upstream-Drift).

### Überarbeitete Roadmap

1. **Geometrie vereinheitlichen** (Befunde 2, 14). Eine Sims-Funktion und eine `geometry.rs`-Basis. Nur AEC, hoher Nutzen, mittleres Risiko.
2. **`update.rs` und große Dateien zerlegen** (1, 3, 15, 17, 18). Mechanisch, pro Datei ein Schritt, `cargo test --lib aec` danach. Nur AEC.
3. **Tests und i18n** (4, 9, 13, 16). `wall_command_tests.rs` aufteilen, Zoom- und Raster-Mathematik testbar machen, Locale-Paritätstest, Dialogtitel auf Schlüssel.
4. **Core-Rückbau** (5, 6, 7, 8, 21). AEC-Logik aus `app/**` nach AEC, ohne neue Core-Traits. Zuerst Basis für die Messung klären.
5. **Robustheit und Planmanager** (19, 20). `unwrap` im Regen ersetzen, Planmanager-Zustand trennen.

Umsetzung nur nach Freigabe.

---

## Core-Vergleich gegen `main`

Basis: lokaler `main` (`74c615880`, Vorfahr von `HEAD`; `HEAD` ist 1 956 Commits voraus, 0 dahinter). Befehle: `git diff -U0 main HEAD -- src crates ':!src/modules/aec'`, hinzugefügte Zeilen mit `aec` (ohne Groß-/Kleinschreibung).

- Gesamtdiff: 3 261 Dateien, +1 006 354/−56 392. Ohne `src/modules/aec`: 3 098 Dateien, davon fast alles Nicht-AEC (z. B. `examples/beispiel_haus` +332 923, `src/app` +125 559/−15 082, `src/ui`, `src/scene`, `src/parametric.rs`). Der Rohdiff taugt nicht als AEC-Maß; Core wurde auch unabhängig von AEC stark weiterentwickelt (117 Nicht-AEC-Commits in `src`).
- AEC-bezogen in Core: 808 hinzugefügte Zeilen mit „aec“ in 40 Dateien. 475 davon sind `src/locale_catalog.rs` (Katalog, kein Logikeingriff). Rest rund 330 Zeilen.

| Datei | AEC-Zeilen | Einordnung |
|---|---|---|
| `app/properties.rs` | 49 | Logik/gemischt (Befund 8) |
| `app/update/context_menu.rs` | 48 | Logik (Befund 6) |
| `app/update/viewport.rs` | 39 | Logik (Befund 7) |
| `app/update/mod.rs` | 33 | zu prüfen, Dispatch plus Zustand |
| `app/update/file.rs` | 19 | Logik (Drop-Zustand, Befund 21) |
| `ui/statusbar/mod.rs` | 16 | zu prüfen |
| `ui/popup/context_menu.rs` | 16 | zu prüfen |
| `app/mod.rs` | 13 | Hook (`aec: AecState`, Modul) |
| `ui/popup/plan_popup.rs` | 12 | zu prüfen |
| `app/update/command.rs`, `app/commands/draw.rs` | je 8 | zu prüfen |
| `ui/properties.rs` | 7 | Hook-nah |
| `app/view/mod.rs` / `modal.rs` | 7 / 6 | Hook (`ModalKind::Aec`) |
| übrige ca. 25 Dateien | 1–5 | meist Einzeiler |

Folgerung: Rückbau-Kandidaten in dieser Reihenfolge: `properties.rs`, `context_menu.rs`, `viewport.rs`, `update/mod.rs`, `file.rs`. Zusammen ca. 190 Zeilen, rund 60 % des AEC-Fußabdrucks ohne Katalog. Grenze der Messung: Generische Hook-Zeilen ohne „aec“ im Text und Löschungen sind nicht erfasst.
