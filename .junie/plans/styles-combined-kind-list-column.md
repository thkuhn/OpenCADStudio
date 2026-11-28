---
sessionId: session-261115-162442-43x4
---

# Requirements

### Overview & Goals
`upstream/main` hat erneut Neuerungen. Sie sollen wie beim letzten Mal per Merge in `feature/aec-core-module` übernommen werden. Die Historie bleibt unverändert, der Merge ist ohne Push rückgängig zu machen.

### Ausgangslage (geprüft mit `git fetch upstream`)
- Letzter Upstream-Commit: `57aee7407` ("MCP: wblock lists its overwrite parameter").
- Abstand: HEAD ist 218 Commits vor, `upstream/main` 1455 Commits vor dem Vergleichsstand. Der letzte Merge (`3a564fe3f`) hat bereits einen Teil von Upstream enthalten, also kommen nur die neuen Commits dazu.
- Der Branch ist 1220 Commits vor `origin/feature/aec-core-module`, der erste Merge ist also noch nicht gepusht.
- Uncommittete Änderungen: `.idea/OpenCADStudio.iml` sowie `.dwg`/`.dxf`-Beispieldateien (`examples/beispiel_haus/`, `docs/examples/`).

### Functional Requirements
- Alle Upstream-Änderungen sind im Branch enthalten (`git merge upstream/main`).
- Konflikte sind gelöst. Die Regel "AEC ≠ Core" gilt weiter: In Core bleiben nur die dünnen Hooks.
- Zuvor gelöste Eingriffe bleiben erhalten (`axis_session.rs`, `display_apply.rs`, Stilmanager-Layout mit DropDown).
- `cargo check --lib` und `cargo test --lib` laufen grün.

### Out of Scope
Push nach `origin`, Terén-Plugin neu bauen, Integrationstests, Rebase.

# Technical Design

### Key Decisions
- **Merge statt Rebase**, wie beim letzten Mal: Konflikte werden einmal gelöst, nichts wird umgeschrieben.
- **Sicherung als Branch** `backup/aec-before-merge-2` auf dem aktuellen HEAD. Beim letzten Mal fehlte sie.
- **Beispieldateien** (`.dwg`/`.dxf`, `.idea`) werden vor dem Merge per `git stash` weggelegt und danach wieder zurückgeholt. So landen sie nicht im Merge-Commit.

### Proposed Changes
1. `git stash` der uncommitteten Änderungen, `git branch backup/aec-before-merge-2`.
2. `git merge upstream/main`. Konfliktliste mit `git diff --name-only --diff-filter=U` erfassen.
3. Locale-Dateien (`locales/*/opencadstudio.ftl`): meist beide Seiten behalten (neue Schlüssel am Dateiende). Doppelte Schlüssel prüfen.
4. Core-Dateien (`src/app/*`, `src/scene/*`, `src/lib.rs`, `src/command.rs`, Shader): Upstream übernehmen, nur die AEC-Hooks (`Message::Aec`, `aec::update`, `spawn_command`, `properties::extend`) erhalten.
5. Stilmanager (`src/modules/aec/ui/style_manager/*`): auf inhaltliche Kollision mit Upstream-Änderungen prüfen, auch ohne Git-Konflikt.
6. Typische Merge-Fehlstellen prüfen (beim letzten Mal: verlorene Zeilen in `history.rs`, doppeltes Feld `dirty` in `tab_document.rs`, zusammengezogene Zeilen in `commands/mod.rs`).
7. Merge-Commit anlegen, dann `git stash pop`.

### Risks
- Viele Konflikte in Core. Die Auflösung kostet Zeit und kann Hooks versehentlich entfernen.
- Undo-Tests (`undo_sweep_tests.rs`) und Dateien mit Xref/Layern können nach dem Merge Regressionen zeigen. Beim letzten Mal gab es Korrekturen in `axis_session.rs` und `display_apply.rs`.
- Der Merge liefert unter Umständen ein neues Wire-Schema für Plugins (`ocs_plugin_api`).

# Testing

### Validation Approach
- `cargo check --lib` ohne Fehler.
- `cargo test --lib` komplett (zuletzt 7404 grün).
- Danach `git status`: Beispieldateien wieder als uncommittete Änderungen, nicht im Merge-Commit.

### Edge Cases
- Merge-Abbruch bei zu vielen Problemen: `git merge --abort` und `git stash pop`.
- Rückgängig nach Abschluss: `git reset --hard backup/aec-before-merge-2`.

# Delivery Steps

### ✓ Step 1: Sicherung anlegen und Merge starten
Der Merge von `upstream/main` ist begonnen, die Konfliktliste liegt vor.

- Uncommittete Änderungen per `git stash` weglegen.
- Backup-Branch `backup/aec-before-merge-2` anlegen.
- `git merge upstream/main` ausführen und Konflikte auflisten.

### * Step 2: Konflikte lösen
Alle Konflikte sind gelöst und der Merge-Commit ist angelegt.

- Locale-Dateien: beide Seiten behalten, Duplikate entfernen.
- Core-Dateien: Upstream übernehmen, AEC-Hooks erhalten ("AEC ≠ Core").
- Stilmanager und frühere Korrekturen (`axis_session.rs`, `display_apply.rs`) auf Erhalt prüfen.
- Auf zusammengezogene oder verlorene Zeilen und doppelte Felder achten.
- Merge-Commit anlegen und `git stash pop` ausführen.

###   Step 3: Bauen und testen, Nachbesserungen
Der Branch baut und `cargo test --lib` ist grün.

- `cargo check --lib`, dann `cargo test --lib`.
- Fehler beheben und als eigenen Commit nach dem Merge einchecken, nicht im Merge-Commit.
- Ergebnis melden: Konfliktliste, Teststand, Hinweis auf Rückweg und fehlenden Push.