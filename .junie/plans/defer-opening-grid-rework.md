---
sessionId: session-261109-125642-1q74
---

# Requirements

### Overview & Goals

Korrektur der Stilvorschau, der Basisangaben und des Rastereditors. Die freigegebene Skizze ersetzt die Knöpfe im Raster. Kein neuer Rastertyp und kein Katalog aus ein- und zweiflügeligen Typen.

Die 3D-Vorschau backt nicht mehr bei jedem Mauszug. Vier feste Isometrien ersetzen den freien Orbit. Art und Form stehen nebeneinander, darunter Breite, Höhe, Brüstung und der Vorgabe-Öffnungswinkel. Der Anschlag wandert vom Stil auf den Flügel und ist je Zelle setzbar. Elemente und Raster sind zwei getrennte Bereiche. Rahmen und Simse im Schnitt beziehen sich auf die Rohbaukante. Beide Flügelversätze gelten umlaufend, das Glas eines Flügels öffnet mit ihm.


### Scope

#### In Scope

- Vier Isometrien und Zoom in der 3D-Stilvorschau, ohne Neuturn der Drahtgeometrie beim Ziehen.
- Basiszeilen in `forms/opening.rs`: Art neben Form, darunter Breite, Höhe, Brüstung und Öffnungswinkel. Anschlag aus den Basisdaten.
- Elemente und Raster als getrennte Bereiche, kein Raster-Tab zwischen den Bauteil-Tabs.
- Graues Innenrechteck in der Grundrissführung entfernen. Schnitt: Rahmen in der Öffnung, Simse nur außerhalb der Wandfläche.
- Beide Flügelversätze umlaufend, Drehpunkt an der Bandseite des gerenderten Stabs, Glas im Flügel. Winkel, Anschlag und Aufschlag je Zelle, in Vorschau und Bake.
- Rastereditor nach der freigegebenen Skizze: Kante ziehen setzt das Maß, Kante oder Zelle wählen, Doppelklick öffnet das Kindraster. Maßfeld akzeptiert Meter, Prozent und Anteile.

#### Out of Scope

- Kein freier 3D-Orbit und kein Orbit in der Zeichnung.
- Kein Katalog „1-flügelig“ oder „2-flügelig“. Stulp entsteht aus der Kante zwischen zwei Flügeln.
- Kein zweites Raster, keine Rückkehr zu `DivisionGrid` als gespeichertem Modell.
- Pfosten-Riegel-Fassade, echter 3D-Sweep, Zeichnungsmigration. `examples/beispiel_haus/` wird nicht neu generiert.
- Keine neuen Felder auf `CadApp`. Keine AEC-Logik außerhalb von `src/modules/aec/**`.
- Tests nur nach Rückfrage je Schritt.

### User Stories

- Als Planer will ich eine von vier Isometrien wählen und zoomen, ohne dass die Vorschau beim Ziehen stockt.
- Als Planer will ich Art, Form und die vier Maße auf zwei Zeilen sehen und den Anschlag am einzelnen Flügel setzen.
- Als Planer will ich im Schnitt Rahmen in der Öffnung und Simse nur außerhalb der Wand sehen.
- Als Planer will ich, dass jeder Flügel mit seinem Winkel und seiner Aufschlagrichtung aufgeht und das Glas mitnimmt.
- Als Planer will ich eine Kante zum Pfosten, zum Stulp oder zu keinem Stab machen und das Maß als Meter, Prozent oder Anteil schreiben.

### Functional Requirements

- Die 3D-Vorschau startet in der bisherigen Isometrie. Vier Schalter setzen vorne links, vorne rechts, hinten links und hinten rechts. Das Mausrad ändert nur Zoom und Pan. Ein Klick ohne Zug wählt weiter die Rolle. Ein Ziehen dreht nicht.
- Art und Form stehen in einer Zeile. Breite, Höhe, Brüstung und der Stil-Öffnungswinkel stehen in der nächsten. Der Anschlag-`pick_list` verschwindet aus den Basisdaten. Der Stilwinkel und der Stilanschlag bleiben die Vorgabe für einen neuen Flügel.
- Die Bauteil-Tabs enthalten kein Raster. Darunter oder daneben liegt der Rasterbereich mit Skizze und Eigenschaften der gewählten Zelle oder Kante.
- In der Grundriss-Canvas entfällt das innere Führungsrechteck, das um die Rahmenbreite eingerückt ist. Die Wandkanten bleiben.
- Im Schnitt beginnt der untere Rahmen an der Brüstung und wächst in die Öffnung. Der obere Rahmen endet an der Sturz-Rohbaukante und wächst nach unten. Außensims und Innenbank liegen mit der Oberkante auf der Rohbaukante, ihre Dicke zeigt nach unten, und sie ragen nur von der Wandfläche nach außen.
- `rebate_overlap` und `lateral_overlap` rücken die Flügelaußenkante auf jeder Seite mit gerendertem Stab in diesen Stab, auch in der Höhe. Eine Seite ohne Stab bleibt bündig. Der Drehpunkt ist die Bandseite dieses Stabs, in der Wandtiefe des Flügels. Glas eines Flügels liegt im Flügelring und dreht mit. Festverglasung bleibt in der Zelle. Eine Türzelle ohne Glas bekommt keines.
- Eine Zelle trägt Inhalt, Anschlag, Aufschlag und Winkel. Fehlt ein Wert, gilt die Stilvorgabe. Die Bake in der Zeichnung liest dieselben Zellwerte.
- Das Maßfeld einer Kante akzeptiert `0.60`, `50%` und `1*`. Daneben steht das aufgelöste Metermaß. `Fixed` wird zuerst abgezogen, `Fraction` teilt den Rest nach Gewicht. Ziehen einer Kante schreibt die neuen Breiten als Anteile, damit das Verhältnis beim Ändern der Öffnung bleibt.
- Eine gewählte Kante ist Pfosten, Stulp links, Stulp rechts oder ohne Stab. Ohne Stab ist das bisherige Verbinden. Ein Doppelklick öffnet das Kindraster, „hoch“ geht zurück. Die Knöpfe Doppelflügel, Falten, Schieben, Verbinden, Trennen, Kindraster, Öffnen und Zurück entfallen.

# Technical Design

### Current Implementation

`build_opening_leaf_ring` in `opening_display.rs` verbreitert den Ring nur um `lateral_overlap` und dreht um die schon verkleinerte Innenkante. Die Aufrufer ziehen beide Versätze vor dem Zeichnen von der Zelle ab und geben danach `0` weiter. Glas ist ein eigener Kasten in der Zelle und dreht nicht mit.

`section_preview_paths` setzt den unteren Rahmen auf `sill_z - frame_face` und den oberen auf `head_z`. Der Außensims geht von `sill_z - thickness` bis `sill_z` und mit der Dicke in die Wand. In `OpeningPreviewCanvas` zeichnet der Grundriss nach den Wandkanten ein zweites Rechteck, um `frame` nach innen versetzt.

`forms/opening.rs` stapelt Art, Form, Breite, Höhe, Brüstung und den Anschlag-`pick_list` untereinander. `opening-hinge` ist in `de-DE` „Anschlag“. `GridCell` hat `operation`, aber weder Aufschlag noch Winkel. Beides liegt am Stil (`OpeningStyle.hinge`, `opening_angle_deg`) und an der platzierten `Opening.swing_side`.

Die 3D-Vorschau projiziert bei jedem Kamerawert neu. Azimut und Höhe liegen in `AecStyleUiState` und werden beim Ziehen gesetzt. Das Raster ist weiter ein Tab in `OpeningEditorGroup`. Die Skizze schreibt schon `opening_authored_grid`, die Knöpfe darüber bilden das Modell aber nicht ab. `TrackMeasure` kennt `Fixed`, `Fraction` und Prozent, die Maske zeigt das nicht.

### Key Decisions

- Vier feste Isometrien. Die Drahtgeometrie wird einmal gebacken und nur projiziert. Zoom ändert die Kamera, nicht den Bake.
- Anschlag, Aufschlag und Winkel gehören zur Zelle. Der Stil behält sie als Vorgabe für einen neuen Flügel. Alte Raster ohne die neuen Felder lesen diese Vorgabe.
- Kein Fenstertypenkatalog. Zwei Flügel werden zum Stulp, indem die gemeinsame Kante von Pfosten auf Stulp wechselt.
- Das Maßfeld ist der einzige Weg, Meter oder Prozent festzuschreiben. Ziehen bleibt ein Anteil, wie `write_fraction_tracks` es heute tut.
- Dieselbe Zellregel gilt für die Stilvorschau und für `bake_opening_world`. Keine zweite Geometrie nur in der Maske.

### Proposed Changes

`GridCell` bekommt `swing: Option<SwingSide>` und `angle_deg: Option<f64>`, `serde` default leer. `operation` bleibt der Anschlag. Eine neue Flügelzelle kopiert Stilanschlag, Stilaufschlag und Stilwinkel. Die Bake nimmt den Zellwert, sonst den Stil.

`build_opening_leaf_ring` bekommt beide Versätze und die vier Seiten mit oder ohne Stab. Die Außenkante sitzt auf der Innenkante des gerenderten Stabs und rückt um die Summe beider Versätze hinein, geklemmt an der Rohbaukante. Der Drehpunkt ist die Bandseite dieses Stabs, die Wandtiefe bleibt `depth_offset`. Glas eines Flügels wird im Flügelring gebaut und mit derselben Drehung ausgegeben. Festverglasung bleibt `build_opening_glazing_3d` in der Zelle.

In `section_preview_paths` startet der untere Rahmen bei `sill_z`, der obere bei `head_z - frame_face`. Der Außensims läuft von der Außenwandfläche um `overhang` nach außen, Oberkante `sill_z`, Dicke nach unten. Die Innenbank spiegelt das. Dieselbe Z-Regel gilt für die 3D-Drahtkästen der Simse, die heute bei `sill_z - face` beginnen. In `OpeningPreviewCanvas` entfällt das innere Grundrissrechteck ab `iw = hw - ft`.

Die 3D-Canvas behält `PreviewCamera3d`, setzt Azimut und Höhe aber nur aus vier Presets. Das Mausrad ändert Zoom und Pan. Die Projektion läuft über die schon gebackenen Punkte, nicht über einen neuen Bake je Mausbewegung.

`form_view` setzt Art und Form in eine Zeile, Breite, Höhe, Brüstung und Winkel in die nächste. Der Anschlag-`pick_list` verlässt die Basisdaten. Die Tab-Leiste filtert `OpeningEditorGroup::Divisions` heraus. Der Rasterblock ruft die überarbeitete Skizze.

Die Skizze in `opening_division_sketch.rs` behält `grid_at_path` und `with_grid_at_path`. Ziehen ruft weiter `move_axis_division` und `insert_axis_division`. Ein Klick auf eine Kante wählt sie, ein Klick auf eine Zelle wählt die Zelle, ein Doppelklick sendet `AecOpeningStyleManagerGridEnter`. „hoch“ sendet `AecOpeningStyleManagerGridBack`. Die Eigenschaftsspalte schreibt Inhalt über `CellFill`, Anschlag über `LeafOperation`, Aufschlag und Winkel in die neuen Felder, und die Kantenart über `TrackMeeting` oder einen Span. Das Maßfeld parst `0.60` als `Fixed`, `50%` als Prozent und `1*` als `Fraction`, und zeigt daneben das Metermaß aus `resolve_grid`.

Neue Texte nur als Schlüssel in `locales/de-DE` und `locales/en-US`. Die übrigen Kataloge bekommen denselben englischen Schlüssel, damit keiner fehlt.

```mermaid
graph LR
  Maske[Basiszeilen] --> Stil[OpeningStyle]
  Skizze[Rasterskizze] --> Zelle[GridCell]
  Skizze --> Kante[TrackMeeting]
  Stil --> Vorgabe[Vorgabe fuer neuen Fluegel]
  Zelle --> Bake[opening_display]
  Vorgabe --> Bake
  Bake --> Schnitt[section_preview_paths]
  Bake --> DreiD[vier Isometrien]
```

### Risks

- Ein Glas, das nur in der Vorschau mitdreht und in `bake_opening_world` in der Zelle bleibt, zeigt in der Zeichnung die alte Lage. Beide Pfade lesen dieselbe Hilfsfunktion.
- Ein Versatz an der Türschwelle ohne Stab hebt den Flügel von der Schwelle. Die Seite ohne gerenderten Stab bleibt bündig.
- Schreibt das Ziehen weiter Meter als `Fixed`, ändert sich beim Vergrößern der Öffnung nicht das Verhältnis. Ziehen bleibt `Fraction`.
- Ein altes Raster ohne `swing` und `angle_deg` darf nicht auf einen stillen Innenanschlag fallen, wenn der Stil außen öffnet. Leere Felder lesen den Stil.
- Bleibt der freie Orbit-Handler aktiv, backt jeder Zug weiter neu. Der Handler setzt nur noch die vier Presets und den Zoom.

# Testing

### Validation Approach

`cargo check --lib` nach jedem Schritt. Neue Tests nur, wenn der Schritt danach ausdrücklich Tests will. Kein Core-`update`.

### Key Scenarios

- Unterer Schnitt-Rahmen beginnt bei `sill_z`, oberer endet bei `head_z`. Der Außensims kreuzt die Wanddicke nicht.
- Ein Flügel mit beiden Versätzen ist auf allen vier Seiten mit Stab eingerückt. Die Türunterkante ohne Stab ist bündig. Glas eines Flügels hat dieselbe Drehung wie der Ring.
- Ein Klick auf eine der vier Isometrien ändert Azimut und Höhe. Zoom ändert die Geometrie nicht.
- `0.60`, `50%` und `1*` landen als `Fixed`, Prozent und `Fraction`. Ein Stulp-Treffen verschiebt den Stab auf die genannte Seite.

### Edge Cases

- Rahmen aus: kein erfundener Versatz, Glas füllt die Zelle.
- Zelle ohne eigenen Winkel: der Stilwinkel gilt.
- Kindraster an der Tiefengrenze bleibt geschlossen.

### Test Changes

- Keine neuen Tests, bis der jeweilige Schritt sie anfordert.
- Bestehende Schnitttests, die den Rahmen unter der Brüstung erwarten, werden auf die Rohbaukante umgestellt, wenn dieser Schritt angefasst wird.

# Delivery Steps

### ✓ Step 1: Vorschau und Flügelgeometrie an die Rohbaukante binden
Rahmen und Simse liegen im Schnitt richtig, beide Flügelversätze gelten umlaufend, Glas öffnet mit dem Flügel.

- In `OpeningPreviewCanvas` das innere Grundrissrechteck entfernen. Die Wandkanten bleiben.
- In `section_preview_paths` den unteren Rahmen bei `sill_z` und den oberen bei `head_z - frame_face` setzen. Simse nur außerhalb der Wandfläche, Oberkante auf der Rohbaukante.
- Dieselbe Z-Regel für die 3D-Simskästen in `preview_baked_paths_for_mode_with_library`.
- `build_opening_leaf_ring` um beide Versätze und die vier Stabseiten erweitern. Drehpunkt an die Bandseite des Stabs legen.
- Glas eines Flügels im Ring bauen und mitdrehen. Festverglasung und Tür ohne Glas unverändert lassen. Dieselbe Hilfsfunktion in der Zeichnungs-Bake nutzen.
- `cargo check --lib`. Tests nur auf Rückfrage.

### ✓ Step 2: Vier Isometrien statt freiem Orbit
Die 3D-Vorschau wechselt die Blickrichtung ohne Neuturn der Geometrie.

- Vier Presets für Azimut und Höhe neben `AecOpeningPreviewMode`. Startlage bleibt die heutige Isometrie.
- Ziehen aus der Canvas nehmen. Mausrad ändert nur Zoom und Pan. Klick ohne Zug wählt die Rolle in der gewählten Projektion.
- Die Drahtpunkte einmal backen und in der Canvas projizieren.
- `cargo check --lib`. Tests nur auf Rückfrage.

### ✓ Step 3: Basisangaben umstellen und Raster vom Bauteil-Tab trennen
Art und Form stehen nebeneinander, der Anschlag ist keine Basisangabe, Raster ist ein eigener Bereich.

- In `form_view` die zwei Basiszeilen setzen. Den Anschlag-`pick_list` aus den Basisdaten nehmen. Den Stilwinkel in der zweiten Zeile lassen.
- `OpeningEditorGroup::Divisions` aus der Tab-Leiste filtern. Den Rasterblock darunter oder daneben einhängen, vorerst mit der bestehenden Skizze.
- Stilanschlag und Stilwinkel als Vorgabe behalten, nicht löschen.
- Schlüssel in `de-DE` und `en-US`, englische Kopie in den übrigen Katalogen.
- `cargo check --lib`. Tests nur auf Rückfrage.

### ✓ Step 4: Rastereditor nach der Skizze bedienbar machen
Kante, Zelle und Maß sind in der Skizze setzbar, einschließlich Anschlag je Flügel.

- `GridCell` um `swing` und `angle_deg` erweitern, `serde` default leer. Leere Felder lesen den Stil. Die Bake liest die Zellwerte.
- Knöpfe für Doppelflügel, Falten, Schieben, Verbinden, Trennen, Kindraster, Öffnen und Zurück entfernen.
- Kante ziehen schreibt weiter Anteile. Kante wählen setzt Pfosten, Stulp links, Stulp rechts oder ohne Stab. Zelle wählen setzt Inhalt, Anschlag, Aufschlag und Winkel.
- Maßfeld parst `0.60`, `50%` und `1*` und zeigt das aufgelöste Metermaß.
- Doppelklick öffnet das Kindraster, „hoch“ geht zurück. Tiefe bleibt bei 3.
- `cargo check --lib`. Tests nur auf Rückfrage.