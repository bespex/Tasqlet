# Inhalt von Aufgaben und Ideen

Gemeinsames Konzept für Desktop und Android: Was steht in einer Aufgabe oder Idee, wie wird es gespeichert, wo wird es gezeigt und wie bearbeitet. Stand 2026-12-16, **in Arbeit**.

Dieses Dokument geht den Konzepten der beiden Apps vor, soweit es um den Inhalt eines Eintrags geht. Es löst die Richtung „Ein Eintrag ist ein Dokument aus Zeilen“ ab (D63, A49 in der ersten Fassung). Der Click-Dummy dazu liegt in `.scratch/click-dummy-arbeitsbereich/` (nur lokal); sein Teil zur Bedienung der Liste und des Arbeitsbereichs bleibt Anregung, sein Datenmodell gilt nicht mehr.

## 1. Vorgabe des Nutzers (2026-12-16)

- **Brainstorming in Markdown:** Für Beschreibungen von Ideen und Aufgaben soll das Schreiben in Markdown unterstützt werden: Freitext, Überschriften, Aufzählungen und mehr.
- **Die Checkliste ist getrennt davon** und auf zwei Wegen bearbeitbar:
  - über die Oberfläche: einzelne Schritte anlegen, abhaken, umbenennen, löschen, mit der Maus verschieben;
  - als Markdown: `-`, `*` oder `[]` als Aufzählungszeichen ergeben jeweils einen abhakbaren Schritt. **Keine Hierarchie.**
- **Beides bleibt getrennt:** Beschreibung (Markdown) und Checkliste (flache Liste).
- **Android ist rudimentärer:** Die Beschreibung erscheint nur als Markdown-Text. Die Checkliste wird gegebenenfalls nur über die Oberfläche bearbeitet, ohne Markdown.
- **Der Desktop ist flexibler:**
  - Die Checkliste erscheint als Oberfläche oder als bearbeitbare Markdown-Liste.
  - Die Beschreibung wird als Markdown bearbeitet und wahlweise gerendert gezeigt. Die gerenderte Ansicht kann auf Klick ein externes Werkzeug übernehmen, **Marq** (`../../../Qiew/apps/marq`).
- **Für alle:** benutzerfreundlich, und zugleich gut für Menschen, die in Markdown denken und schreiben.

## 2. Bestandsaufnahme

### 2.1 Datenformat (Core)

Ein Eintrag (`Item`, `crates/tasqlet-core/src/model.rs`) hat für den Inhalt:

| Feld | Art | Abgleich (`crates/tasqlet-core/src/sync.rs`) |
|---|---|---|
| `title` | Text, darf leer sein | Feld: das Spätere gewinnt |
| `note` | freier Text | Feld: der neueste Text wird gezeigt, jeder andere gleichzeitige Text hängt als **Konfliktkopie** darunter („--- Konflikt vom …“) |
| `checklist` | Liste von `{id, text, done}` | **je Element** mit Position: gleichzeitige Änderungen an verschiedenen Schritten verschmelzen |
| `resources` | Liste der Arbeitsmittel (Links, Dateien, Mails) | je Element |

Aktionen am Inhalt sind:
- `Rename` und `SetNote` (die ganze Notiz),
- `AddCheck`, `ToggleCheck`, `RenameCheck`, `RemoveCheck`, `MoveCheck` (je ein Schritt),
- `Brainstorm`: ein Link wird Arbeitsmittel, alles andere hängt als `- …` ans Ende der Notiz,
- `SplitRest`: offene Schritte werden eine neue Aufgabe (D56).

Eine Ebene oder Überschrift kennt die Checkliste nicht. Die Notiz wird nirgends als Markdown gedeutet.

### 2.2 Wo der Inhalt gezeigt und bearbeitet wird

| Ort | Desktop | Android |
|---|---|---|
| **Erfassen** | Schnelleingabe, mehrzeilig (D46). Erste Zeile ist der Titel, weitere Zeilen werden Beschreibung. `- ` oder `* ` wird bei Aufgaben ein **Schritt**, bei Ideen ein **Stichpunkt der Notiz**. Links werden Arbeitsmittel | Formular „+“ mit Titel und Notiz. Keine Schritte, keine Deutung von `- ` |
| **Liste** (Vorschau) | Zwei Zeilen: offene Schritte mit Punkt, sonst der Anfang der Notiz; Stichpunkte bekommen einen Punkt (`previewLines`, D62) | Zwei Zeilen: offene Schritte mit „○“, sonst die Notiz |
| **Karte im Fokus** | Arbeitsmittel, Checkliste (abhaken, anlegen, umbenennen), Notiz als Textfeld bis fünf Zeilen (`WorkCard`) | Kachel mit Titel und Vorschau, Bearbeiten in der Detailseite |
| **Bearbeiten** | Ausarbeitung (`ElabEditor`): Schritte anlegen, umbenennen, abhaken, löschen, **sortieren** mit Griff oder `Alt+↑/↓`; Notiz als Textfeld | Detailseite: Titel, Notiz als Textfeld (**oben**), Links, Checkliste (abhaken, umbenennen, löschen, anlegen; **nicht sortieren**) |
| **Suche** | Titel, Notiz, Schritte, Arbeitsmittel | dieselbe Suche des Core |
| **KI (MCP)** | Checkliste ergänzen, umbenennen, abhaken, löschen, sortieren; Notiz **ergänzen** (`append_note`), nie ersetzen; Titel schärfen (D50, D51) | – |
| **Kommandozeile** | `tasqlet add` mit Titel; Ausgabe zeigt Schritte | – |

### 2.3 Widersprüche und Lücken

1. **`- ` bedeutet je nach Liste etwas anderes.** Bei Aufgaben macht es einen Schritt, bei Ideen einen Stichpunkt der Notiz. Das gilt in der Schnelleingabe (D46), beim Brainstorm (D32) und bei der KI (D51). Umwandeln übersetzt nichts: Eine Idee mit Stichpunkten wird eine Aufgabe ohne Schritte, eine Aufgabe mit Schritten wird eine Idee mit Schritten.
2. **Die Notiz ist Text ohne Bedeutung.** Markdown wird geschrieben, aber nirgends gezeigt. Die Vorschau erkennt nur `- ` als Stichpunkt; `#`, `**` und Links stehen roh in der Liste.
3. **Die Reihenfolge der Abschnitte ist verschieden.** Am Desktop kommen Arbeitsmittel, Checkliste, Notiz; am Handy Notiz, Links, Checkliste.
4. **Sortieren geht nur am Desktop**, und nur in der Ausarbeitung. Am Handy gibt es keinen Weg.
5. **Die Notiz ist eine Einheit beim Abgleich.** Zwei Geräte, die gleichzeitig verschiedene Absätze ändern, erzeugen eine Konfliktkopie. Das ist heute so und tragbar, solange man selten an zwei Geräten zugleich schreibt.
6. **Der Titel fällt auf die Notiz zurück.** Eine Idee ohne Titel nimmt beim Wechsel in den Fokus die erste Zeile der Notiz. Mit Markdown kann das ein `# …` oder `- …` sein.
7. **`Brainstorm` hat keine Oberfläche mehr.** Die Zeile an den Ideen-Karten ist mit D62 entfallen, die Aktion steht noch im Core.

## 3. Zielbild (Entwurf nach der Vorgabe)

### 3.1 Zwei Teile, je mit klarer Bedeutung

| Teil | Bedeutung | Speicher | Abgleich |
|---|---|---|---|
| **Beschreibung** (heute `note`) | Markdown, frei: Text, Überschriften, Aufzählungen auf jeder Ebene, Hervorhebung, Links, Zitate, Code, Tabellen | unverändert ein Text | wie heute: Konfliktkopie bei gleichzeitigem Schreiben |
| **Liste**: **Checkliste** bei Aufgaben, **Stichpunkte** bei Ideen | flache Folge von Punkten, ohne Hierarchie; bei Aufgaben abhakbar | unverändert `checklist` mit `{id, text, done}` | wie heute: je Punkt |

**Das Datenformat bleibt, wie es ist.** Es braucht keine Umstellung alter Daten und kein gemeinsames Update der Geräte. Neu ist nur, wie beide Teile gelesen und bearbeitet werden. Das ist der große Vorteil gegenüber dem Dokument aus Zeilen.

**Ideen und Aufgaben sind gleich gebaut** (4.5): Beschreibung, Liste, Arbeitsmittel. Gespeichert wird beides gleich; nur die Liste erscheint verschieden:

| | Aufgabe | Idee |
|---|---|---|
| Name | Checkliste | Stichpunkte |
| Punkt | Kästchen, abhakbar | • ohne Kästchen, nicht abhakbar |
| Abgehakter Punkt (`done`) | Haken, durchgestrichen | durchgestrichen und grau, Haken bleibt gespeichert |
| Markdown im Editor | `[] Text`, `[x] Text` | `- Text` (abgehakt: `- [x] Text`) |

**Umwandeln ist damit verlustfrei**, in beide Richtungen: Die Daten bleiben, nur die Darstellung wechselt. Das löst Widerspruch 1.

**Wofür welcher Teil:**
- **Stichpunkte:** einzelne Gedanken, die man ordnet und die später Schritte werden können.
- **Beschreibung:** Fließtext, Überschriften und Gliederung.

Eine Aufzählung in der Beschreibung bleibt Markdown-Text (4.2).

### 3.2 Liste als Markdown (Desktop)

Checkliste und Stichpunkte lassen sich als Text bearbeiten. Das Lesen ist für beide gleich.

**Lesen**, Zeile für Zeile:

| Eingabe | Ergebnis |
|---|---|
| `- Text`, `* Text`, `+ Text`, `• Text` | offener Punkt |
| `[] Text`, `[ ] Text`, `- [ ] Text` | offener Punkt |
| `[x] Text`, `- [x] Text`, `- [X] Text` | abgehakter Punkt |
| `☐ Text`, `□ Text` / `☑ Text`, `☒ Text`, `✓ Text`, `✔ Text` (aus Mail oder Chat) | offener / abgehakter Punkt |
| `1. Text`, `1) Text` | offener Punkt (Nummern sind nur Aufzählung) |
| Einrückung | wird ignoriert, alles ist eine Ebene |
| Zeile ohne Zeichen | ebenfalls ein Punkt (eine Liste aus einfachen Zeilen ist auch eine Liste) |
| leere Zeile | wird übergangen |

**Schreiben:** Im Editor steht jede Zeile in der Form ihrer Art (Tabelle in 3.1): bei Aufgaben `[] Text` oder `[x] Text`, bei Ideen `- Text`. Beim Kopieren nach außen wird daraus gültiges GitHub-Markdown: `- [ ] Text` und `- [x] Text` bei Aufgaben, `- Text` bei Ideen.

**IDs und Haken bleiben erhalten:** Beim Speichern des Texts ordnet der Core jede Zeile einem bisherigen Schritt zu, damit ID, Haken und Abgleich je Schritt erhalten bleiben. Das gilt für Checkliste und Stichpunkte gleich. Die Zuordnung geht nach gleichem Text, dann nach gleicher Stelle mit ähnlichem Text, und erzeugt die passenden Aktionen: anlegen, umbenennen, verschieben, löschen, abhaken. Eine Funktion im Core, mit Tests, für Desktop und künftig das Handy. Ein Undo-Schritt je Speichern.

### 3.3 Desktop

- **Checkliste und Stichpunkte** mit Umschalter „Liste ↔ Markdown“ am Abschnittskopf:
  - Als Liste: anlegen, umbenennen, löschen, mit der Maus am Griff verschieben, `Alt+↑/↓`; bei Aufgaben abhaken.
  - Als Markdown: ein Textfeld nach 3.2. Enter beginnt die nächste Zeile in der Form der Art. Bei Aufgaben wird getipptes `- ` oder `* ` sofort zu `[] `. Eingefügte Listen aus Mail oder Chat werden Punkte.
- **Beschreibung**: Markdown-Editor mit leiser Hervorhebung:
  - `#` größer, `**fett**`, Listenzeichen gedämpft. Kein WYSIWYG, der Text bleibt Text.
  - Enter setzt Listen in Ebene und Art fort.
  - `Tab` und `⇧Tab` rücken ein und aus.
  - Eingefügter strukturierter Text wird zu Markdown-Listen.
- **Gerenderte Ansicht** gibt es in Tasqlet nicht (4.7). Stattdessen gibt es **„In Marq zeigen“** an der Beschreibung (2026-12-17, ersetzt „Öffnen mit …“):
  - Nur Marq wird unterstützt. Ist Marq nicht installiert oder kann es die Übergabe noch nicht, gibt es den Knopf nicht. Kein frei wählbarer Betrachter, keine Einstellung.
  - Tasqlet legt keine Datei an. Es startet Marq mit `--stdin` und schickt die Beschreibung über die Leitung, bei jeder Änderung neu; Marq zeichnet mit (Live-Vorschau).
  - Schließt der Eintrag, schließt Tasqlet die Leitung, und Marq schließt sein Fenster. Es bleibt nichts zurück, auch nicht nach einem Absturz.
  - Der Knopf schaltet die Vorschau ein und aus; es gibt höchstens eine. Schließt der Nutzer das Fenster von Marq, ist die Vorschau einfach zu, ohne Meldung.
  - Die Erweiterung von Marq ist beim Projekt Qiew beauftragt (`Qiew/.scratch/prompts/marq-stdin-live-vorschau.md`).
- **Wo:** In der Karte im Popover bleibt die Beschreibung ein Textfeld. Den vollen Editor gibt es im Arbeitsbereich.
- **Vorschau in der Liste:** in drei Dichten (4.11). Markdown wird für die Vorschau entfernt (Überschrift ohne `#`, Hervorhebung ohne `**`, Links nur als Text). Aufzählungspunkte bleiben als Punkt.

### 3.4 Android

- **Beschreibung:** ein Textfeld mit Markdown als einziger Ansicht, keine gerenderte Fassung. Leise Hervorhebung wäre möglich, ist aber kein Muss.
  - Hilfe für die Handytastatur (offen, ob nötig): Enter setzt eine Liste fort, eine schmale Leiste über der Tastatur bietet `#`, `-`, Einrücken und Ausrücken.
- **Checkliste und Stichpunkte:** nur über die Oberfläche: anlegen, umbenennen, löschen, bei Aufgaben abhaken und, neu, **verschieben** (langes Drücken und Ziehen), damit Widerspruch 4 entfällt. Stichpunkte stehen mit • statt Kästchen. Markdown für die Liste vorerst nicht.
- **Erfassen:** Titel und Beschreibung wie heute, ohne Schritte (4.4).

### 3.5 Gemeinsam

- **Reihenfolge der Abschnitte überall gleich:** Beschreibung, Checkliste, Arbeitsmittel (4.1).
- **Markdown-Fassung im Core:** eine Funktion für die Vorschau (Markdown entfernen) und eine für die Checkliste (3.2), beide mit Tests, damit Desktop, Android, Suche und Kommandozeile dasselbe tun.
- **Umfang des Markdown:** CommonMark mit den Erweiterungen von GitHub (Tabellen, Aufgabenlisten, Durchgestrichenes), so wie Marq es zeigt.

## 4. Geklärt (2026-12-16)

1. **Reihenfolge** der Abschnitte überall: Beschreibung, Checkliste, Arbeitsmittel.
2. **`- [ ]` in der Beschreibung** bleibt Markdown-Text. Tasqlet macht daraus keine Schritte und bietet keine Übernahme an.
3. **Keine Übernahme markierter Zeilen** der Beschreibung als Schritte. Kopieren und Einfügen genügt, weil Listen beim Einfügen in die Checkliste zu Schritten werden.
4. **Schnelleingabe:** Die erste Zeile ist der Titel, alle weiteren Zeilen sind Beschreibung als gewöhnliches Markdown, für Aufgaben und Ideen gleich. Die Schnelleingabe legt keine Schritte an. Das ändert D46 und gilt ebenso für das Formular „+“ am Handy.
5. **Ideen und Aufgaben haben dieselbe Liste:** bei Aufgaben „Checkliste“ mit Kästchen, bei Ideen „Stichpunkte“ mit • (Tabelle in 3.1). Gespeichert ist sie gleich, Umwandeln ändert nur die Darstellung.
   - Ein abgehakter Punkt erscheint in einer Idee durchgestrichen und grau. Abhaken geht dort nicht.
   - Markdown liest für beide gleich und schreibt je Art: `[] ` und `[x] ` bei Aufgaben, `- ` bei Ideen. Bei Aufgaben wird getipptes `- ` oder `* ` sofort zu `[] `.
   - Ersetzt zwei frühere Antworten vom selben Tag: dass beim Umwandeln aus der Aufzählung der Beschreibung Schritte werden, und dass Ideen keine Checkliste haben.
6. **Brainstorm (D32)** hängt einen Stichpunkt an die Liste an, nicht mehr `- …` an die Notiz; ein Link wird weiter Arbeitsmittel.
   - Die KI legt bei Ideen Stichpunkte als Punkte der Liste an, nicht in der Notiz (ändert D51).
   - Vorhandene Ideen mit `- …` in der Notiz bleiben, wie sie sind; das ist gültiges Markdown.
7. **Gerenderte Ansicht:** In der App gibt es nur Markdown, aus Gründen der Einheitlichkeit, also keine gerenderte Fassung in Tasqlet. Dazu kommt „In Marq zeigen“ (3.3):
   - Nur Marq, ohne Datei, über `marq --stdin` (2026-12-17; ersetzt den frei wählbaren Betrachter mit Datei im privaten Ordner).
   - Ohne passendes Marq gibt es den Knopf nicht.
8. **Gleichzeitiges Schreiben:** Die Konfliktkopie bleibt, ein Zusammenführen nach Absätzen kommt erst, wenn sie im Alltag stört. Erscheint zum ersten Mal eine Konfliktkopie, erklärt ein Hinweis, was sie ist und was zu tun ist. Der Nutzer bestätigt ihn, danach erscheint er nicht wieder.
9. **Eintrag ohne Titel:** Es gilt die erste nicht leere Zeile der Beschreibung ohne die Markdown-Zeichen am Anfang (`#`, `-`, `*`, `[ ]`, `>`) und ohne Hervorhebung (`**`, `_`), überall, wo ein Titel fehlt. Ist auch die Beschreibung leer, gilt der erste Punkt der Liste (2026-12-17), damit eine Idee aus reinen Stichpunkten einen Namen hat.
10. **KI:** Ihre Rolle beim neuen Inhalt wird später geklärt. Vorgemerkt ist: Darf sie die Beschreibung umschreiben oder gliedern, nicht nur ergänzen, und die Checkliste als Markdown setzen?
11. **Arbeitsbereich:** Aus dem Dummy kommt in den nächsten Entwurf, was in der Tabelle unter 5 steht, mit zwei Ergänzungen:
    - **Die Liste hat drei Dichten wie in Maillet**, umzuschalten im Kopf der Liste:
      - *Kompakt*: nur der Titel;
      - *Normal*: Titel und eine Zeile Vorschau (Vorgabe);
      - *Ausführlich*: Titel und zwei Zeilen Vorschau.

      In die Vorschau kommen zuerst die offenen Punkte der Liste (bei Aufgaben die offenen Schritte, bei Ideen die Stichpunkte mit •), danach die Beschreibung; leere Zeilen zählen nicht. Die Wahl gilt auch für die Listen im Popover.
    - **Die Gliederung rechts** aus den Überschriften der Beschreibung bleibt, in der Darstellung des Dummys.

## 5. Offene Fragen

Zurzeit keine.

**Übernahme aus dem Arbeitsbereich-Dummy** (geklärt in 4.11, zur Übersicht):

| Teil des Dummys | Entscheidung |
|---|---|
| Liste links (Plakette mit Ring, Vorschau, Filter, Ziehen, Rechtsklick) | **behalten**, mit drei Dichten wie in Maillet (4.11) |
| Liste wegklappen (`Strg+B`) | behalten |
| Gliederung rechts, hier aus den Überschriften der Beschreibung | behalten wie im Dummy, erscheint ab zwei Überschriften |
| Leise Hervorhebung, Enter setzt Listen fort, `Tab` rückt ein | behalten (steht schon in 3.3) |
| Einfügen strukturierter Texte | behalten: in der Beschreibung als Markdown-Liste, in der Checkliste als Schritte |
| `/`-Menü (Überschrift, Aufzählung, Link …) | behalten, aber kleiner: nur, was Markdown schreibt |
| Ausgliedern markierter Zeilen als neue Idee oder Aufgabe | **weglassen**, wie Frage 3: Kopieren und Einfügen genügt |
| Assistent auf Abruf | später (4.10) |
| Verben im Menü ⋯ statt als Knöpfe | behalten |

## 6. Nächste Schritte

1. Entscheidungen D63 und A49 bestätigen lassen.
2. Click-Dummy für den Desktop (Karte und Arbeitsbereich: Liste mit drei Dichten, Checkliste Liste ↔ Markdown, Beschreibung als Markdown-Editor mit Gliederung, „Öffnen mit …“) und einen schmalen für das Handy (Detailseite). Entwurf 2026-12-17 in `.scratch/click-dummy-inhalt/` (`index.html` Desktop, `handy.html` Handy, nur lokal), wartet auf Durchsicht.
3. ~~Core~~ erledigt 2026-12-17 (`crates/tasqlet-core/src/markdown.rs`, Aktion `SetChecklist`): Checkliste aus Markdown mit Zuordnung der Schritte (gleicher Text, dann ähnlicher an gleicher Stelle oder anderswo, auch umformuliert und verschoben), Markdown für Vorschau und Titel (ohne Titel auch aus dem ersten Punkt der Liste), Darstellung der Liste je Art (`ListKind`), Brainstorm und KI legen bei Ideen Stichpunkte in der Liste an, Schnelleingabe ohne Schritte (Desktop-Vorschau und Hinweis nachgezogen), Tests.
4. Desktop, dann Android.
