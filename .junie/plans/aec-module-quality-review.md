---
sessionId: session-261110-154956-150q
---

# Requirements

### Overview & Goals
Prüfung des AEC-Moduls (`src/modules/aec/**`, 162 Rust-Dateien, ca. 150k Zeilen) auf Code-Qualität. Ergebnis ist ein priorisierter Review-Bericht mit Verbesserungsvorschlägen (strukturell, konzeptionell, funktional) und Vorschlägen für Core-Anpassungen. **Es wird kein Code geändert.**

### Scope
- In (erweitert): **alle AEC-Fachbereiche je mit Engine, Stilen und zugehöriger GUI**: Wände, Decken/Platten, Öffnungen inkl. Simse, Räume, AEC-Stile (Vererbung, Stilbibliothek), Stilmanager (`ui/style_manager/**`, Modals, Formulare, Vorschau), Eigenschaften, Ribbon/Kontextmenü, Ansichten/Schnitte. Die bisherige Prüfung war auf Öffnungen/Simse verengt.
- Leitregel: Core möglichst unverändert zu `main`; Vorschläge bevorzugen Rückbau in AEC statt neuer Core-Hooks.
- In: Struktur und Dateigrößen, Einhaltung von `AGENTS.md` (AEC ≠ Core, Draw-Dateilayout, `update.rs` nur Dispatch, kein `include!`), Kopplung an Core, Testabdeckung und Teststruktur, Fehlerbehandlung, Duplikate, i18n, Performance-Hinweise.
- Out: Umsetzung der Vorschläge, Refactorings, Formatter-Läufe, Änderungen an Core.

### Deliverable
`docs/aec-module-review.md` mit: Befund, Schweregrad, Fundstelle, Empfehlung, Aufwand. Am Ende eine Roadmap mit 3 bis 5 Folgeaufgaben.

### Bereichsmatrix (Pflicht im Bericht)
Pro Bereich eine Zeile: Dateien/Größe, Engine, Stil, GUI/Stilmanager, Tests, i18n, Hauptbefunde.

| Bereich | Engine/Modell | Stil | GUI |
|---|---|---|---|
| Wände | `engine/miter.rs`, Wandbefehle, Join | Wandstil, Schichten | Wand-Formulare, Properties |
| Decken/Platten | Slab-Engine | Deckenstil | Slab-Formulare |
| Öffnungen/Simse | `opening_display.rs`, `cut_engine.rs` | `opening_style_manager.rs` | `forms/opening*.rs` |
| Räume | Raum-/Floorplan-Engine | Raumstil | Raum-UI, Beschriftung |
| Stile allgemein | `library.rs`, Vererbung | `styles/*` | `ui/style_manager/**` |
| Planmanager / Blätter | Blattplatzierung, Plan-Modell (`views/`) | – | Planmanager-Modal, Blattliste |
| Abgeleitete Grundrisse/Schnitte/Ansichten | `engine/views/*` (`cut_engine.rs`, Floorplan-/Projektions-Engines), Regen, Verknüpfung zum Quellmodell | Ansichts-/Schnittstile | Ansichts-Dialoge, Platzierung |
| Projekt-/Geschossmanager | Projekt-/Geschossmodell, Explorer, Höhen/Zuordnung | Geschossstil | Projekt-Explorer, Geschossdialoge |
| Ebenenverwaltung | AEC-Layer-Schlüssel/-Paare, Layer-Zuordnung je Bauteil/Ansicht | – | AEC-Layer-UI, Anbindung an Core-Layerpanel (`aec_layer_pair_draw`) |

### Vorbefunde aus der Erstsichtung
- Sehr große Dateien: `engine/wall_command_tests.rs` (14,8k Zeilen), `engine/opening_display.rs` (6,8k), `properties.rs` (6,5k), `engine/miter.rs` (5,7k), `engine/library.rs` (5,1k), `styles/opening_style_manager.rs` (4,7k), `update.rs` (4,3k), `ui/style_manager/forms/opening.rs` (2,3k).
- `update.rs` hat 4,3k Zeilen, obwohl es laut Regel nur dispatchen soll.
- Core-Berührung: ca. 360 AEC-Treffer in `src/app/**` (u. a. `app/mod.rs`, `app/update/*`, `app/commands/*`, `app/command_driver/*`, `app/view/modal.rs`), außerdem `src/scene/*`, `src/ui/popup/*`, `src/ui/statusbar`. `CadApp` hält das Feld `aec: AecState`.
- Unwrap/Expect-Häufung: `wall_command_tests.rs` (700, vor allem Tests), `properties.rs` (231), `engine/views/mod.rs` (156), `floorplan_engine.rs` (105).
- 25 TODO/FIXME/`allow(...)`-Stellen.

# Technical Design

### Vorgehen
Nur lesend: Statistik per `cargo`/Grep, gezieltes Lesen der größten Dateien und der Core-Hooks. Keine Änderung am Quelltext.

### Prüfachsen
1. **Struktur:** Dateigrößen und Verantwortlichkeiten. Kandidaten zum Aufteilen: `update.rs`, `properties.rs`, `opening_display.rs`, `library.rs`, `opening_style_manager.rs`. Passen `engine/` und `views/` (zwei Ebenen `views`) zusammen? Wie sauber ist die Trennung `ui/` und `styles/`?
2. **Regelkonformität:** Core-Berührungen in `src/app/**`, `src/scene/**`, `src/ui/**` in Hook (erlaubt) und Logik (verletzt) einteilen. Prüfen, ob `ModalKind::Aec` und `ColorPickTarget::Aec` eingehalten sind.
3. **Konzept:** Datenfluss XDATA, Regen, Join/Miter, Stil-Vererbung, Öffnungsstile. Doppelte Geometrie- und Sitzregeln zwischen Vorschau (`opening_style_manager.rs`) und Produktion (`opening_display.rs`, `cut_engine.rs`) suchen. Das ist ein bekanntes Risiko, weil die Sims-Regeln dreifach existieren.
4. **Funktional/Robustheit:** `unwrap`/`expect`/Indexzugriffe außerhalb von Tests, Toleranzen, Bulge-Behandlung, unnötige Heap-Allokationen (laut AEC-AGENTS: Data-Driven, `glam`).
5. **Tests:** Position und Größe von `wall_command_tests.rs`, fehlende Tests für UI-Logik, Laufzeit der Tests.
6. **i18n:** Schlüssel in allen 23 Locales (Fluent-Parität), harte Strings.
7. **Core-Vorschläge:** Erweiterungspunkte statt AEC-Verzweigungen in `app/update/*` (z. B. Trait oder Registry über `modules/registry.rs`), generische Hooks für Kontextmenü, Statusleiste, Properties, Modal-Rendering, Selektion.

### Werkzeuge
`cargo clippy --lib` (nur Bericht), `cargo test --lib aec --no-run` zur Kompilierzeit, Grep nach `aec` außerhalb des Moduls, Zeilen-/Funktionslängen-Statistik.

### Risiken
- 150k Zeilen: Stichproben statt Vollständigkeit; der Bericht nennt die Abdeckung.
- Clippy-Läufe sind langsam und erzeugen viele bestehende Warnungen. Nur AEC-Pfade filtern.

### Zusätzliche Prüfachsen (Erweiterung)
- **Bereichsvergleich:** Wände, Decken, Räume, Stile, Stilmanager mit demselben Raster wie Öffnungen: Dateigröße, Verantwortlichkeiten, Duplikate zwischen Engine und Stilvorschau, Tests je Bereich, i18n je Formular.
- **GUI-Konsistenz:** alle Formulare in `ui/style_manager/forms/*`, `ui/modal_kind.rs`, Dialoggrößen, Scroll-Verhalten, wiederkehrende Widget-Muster, Zustandsmodell in `state.rs`.

- **Neue Bereiche (Erweiterung 2):** Planmanager, Erzeugung abgeleiteter Grundrisse/Schnitte/Ansichten (Aktualisierung, Stale-Erkennung, Dopplung von Projektionsregeln mit Bauteil-Darstellung, Performance bei Regen), Projekt-/Geschossmanager (Datenmodell, Persistenz, Höhenkonsistenz) und Ebenenverwaltung (Layer-Konventionen, Core-Berührung in `app/**`). Gleiche Kriterien: Größe, Verantwortlichkeiten, Duplikate, Fehlerbehandlung, Tests, i18n, GUI-Konsistenz, Core-Fußabdruck.

# Testing

### Validation Approach
Kein Code-Eingriff, daher keine neuen Tests. Prüfen: Alle Zahlen im Bericht stammen aus reproduzierbaren Befehlen; `git status` zeigt nur `docs/aec-module-review.md` als neue Datei; `cargo check --lib` bleibt unverändert.

# Delivery Steps

### ✓ Step 1: Strukturelle Bestandsaufnahme und Regelcheck
Eine belegte Liste von Struktur- und Regelverstößen liegt vor.

- Dateigrößen, Funktionslängen und Modulabhängigkeiten in `src/modules/aec/**` messen.
- `update.rs`, `properties.rs`, `opening_display.rs`, `library.rs`, `opening_style_manager.rs` auf mehrere Verantwortlichkeiten prüfen.
- Treffer in `src/app/**`, `src/scene/**`, `src/ui/**` als Hook oder Logik einordnen und gegen `AGENTS.md` prüfen.

### ✓ Step 2: Konzept-, Funktions- und Testprüfung
Konzeptionelle und funktionale Befunde sind dokumentiert.

- Doppelte Geometrieregeln zwischen Vorschau, Produktions-3D und Bauschnitt identifizieren.
- `unwrap`/`expect`/Indexzugriffe außerhalb von Tests, Toleranzen, Allokationen in Hot Paths bewerten.
- Teststruktur (`wall_command_tests.rs`), Lücken und i18n-Parität prüfen.
- Optional `cargo clippy --lib` auf AEC-Pfade gefiltert auswerten.

### ✓ Step 3: Bereichsprüfung Wände, Decken, Räume
Befunde zu Engine und GUI der Wände, Decken und Räume liegen belegt vor.

- Dateigrößen, Verantwortlichkeiten, Duplikate, Fehlerbehandlung außerhalb von Tests (`miter.rs`, Wand-/Slab-/Raum-Engines, `properties.rs`-Abschnitte).
- Zugehörige GUI: Formulare, Ribbon, Kontextmenü, Properties; Testabdeckung und i18n je Bereich.

### ✓ Step 4: Prüfung AEC-Stile und Stilmanager
Befunde zu Stilmodell, Vererbung und allen Stilmanager-Formularen liegen vor.

- `library.rs`, `styles/*`, Vererbungslogik, Speicherung.
- `ui/style_manager/**` und `state.rs`: Widget-Wiederverwendung, Layout-Konsistenz, Dialoggrößen, Vorschauen je Stilart.
- Vergleich mit dem Öffnungsstil-Dialog als Referenz.

### ✓ Step 5b: Prüfung Planmanager, abgeleitete Ansichten, Projekt-/Geschossmanager, Ebenenverwaltung
Befunde zu Planmanager, View-Erzeugung, Projekt-/Geschossmanager und Layerverwaltung liegen belegt vor.

- Planmanager und Blattplatzierung (`views/`): Modell, Persistenz, GUI, Tests.
- Abgeleitete Grundrisse/Schnitte/Ansichten (`engine/views/*`): Erzeugungspipeline, Aktualisierung/Stale-Erkennung, Duplikate zur Bauteildarstellung, Laufzeit.
- Projekt-/Geschossmanager und Explorer: Datenmodell, Höhen, Zuordnung, Datei-Hooks in Core.
- Ebenenverwaltung: Layerkonventionen, Core-Berührung, UI-Anbindung.

### ✓ Step 5: Bericht erweitern und Roadmap überarbeiten
`docs/aec-module-review.md` deckt alle Bereiche ab.

- Bereichsmatrix und neue Befunde ergänzen; Befundnummern fortschreiben.
- Roadmap an die Leitregel „Core unverändert zu `main`“ anpassen.
- Zusammenfassung im Chat.

### ✓ Step 6: Bericht mit Core-Vorschlägen und Roadmap
`docs/aec-module-review.md` ist geschrieben und priorisiert.

- Befunde mit Schweregrad, Fundstelle, Empfehlung und Aufwand gliedern.
- Abschnitt „Vorschläge an Core“ mit konkreten Erweiterungspunkten statt AEC-Verzweigungen.
- Roadmap mit 3 bis 5 Folgeaufgaben, Reihenfolge nach Nutzen und Risiko.
- Zusammenfassung im Chat; Folgeaufgaben nur nach Freigabe umsetzen.