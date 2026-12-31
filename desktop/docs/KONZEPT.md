# Tasqlet: Konzept

Verbindliche Vorgabe für die Umsetzung, Stand 2026-12-13. Begriffe, Zustände und Wege teilt Tasqlet mit
Maillet und den Apps für Android; sie stehen im gemeinsamen Bedienkonzept
(`../../../kit/docs/bedienkonzept/KONZEPT.md`, D53) und gehen dem Click-Dummy vor. Das Zielbild zeigt der Click-Dummy in
`docs/click-dummy/` (Abschnitt 11). Wie es umgesetzt wird, steht in `../ROADMAP.md`. Entwurf und Review,
aus denen dieses Konzept entstanden ist, liegen in `docs/archiv/` (nur zur Nachvollziehbarkeit).

## 1. Was Tasqlet ist

Tasqlet ist ein persönliches Fokus- und Notiz-Werkzeug im System-Tray des Linux-Desktops, Teil der
`bespex`-Familie: klein, sofort da, lokal, löst genau ein Problem.

**Das Problem:** Im Arbeitsalltag laufen zwei Geschwindigkeiten nebeneinander. Es gibt Aufgaben in
wechselnder Reihenfolge und rohe Ideen, die über Tage wachsen. Zur
aktuellen Aufgabe gehört außerdem ihr Arbeitskontext (Ticket, Mail, Dateien, Links), dazu ein Ort zum
Strukturieren (Checkliste) und zum Merken (Notiz).

**Schwerpunkt** sind drei Dinge, alles andere ordnet sich ihnen unter:

1. **Einfach erfassen**: ein Gedanke, ein Link, eine Aufgabe in Sekunden, ohne Maus.
2. **Schnell überblicken**: Was ist dran, was kommt danach? Möglichst schon ohne das Popover zu öffnen.
3. **Kurze Wege zu den Arbeitsmitteln**: ein Klick oder eine Taste bis zum Ticket, zur Mail, zur Datei.

### 1.1 Leitlinien

- **Ein Objekt statt künstlicher Trennung.** Notiz und Aufgabe sind dasselbe `Item` in unterschiedlichen
  Reifegraden. Beim Befördern geht nichts verloren.
- **Genau ein Fokus.** Höchstens eine Aufgabe ist „in Arbeit“. Nur sie ist aufgeklappt, alles andere
  bleibt ruhig.
- **Organisieren, nicht überwachen.** Tasqlet misst keine Zeit und überwacht keine Termine. „In Arbeit“
  heißt nur: Das ist gerade mein Fokus. Zwischendurch etwas anderes zu tun, weil man warten muss oder
  eine andere Aufgabe den nächsten Schritt braucht, ist normaler Alltag. Das Tool zeigt das ruhig an,
  ohne es als Unterbrechung zu werten.
- **Instant und leicht.** Das Popover öffnet in unter 100 ms. Der Prozess läuft im Tray, das Fenster ist
  vorbereitet.
- **Lokal und transparent.** Die Daten liegen in einer lesbaren JSON-Datei. Es gibt keine Cloud und
  keine Datenbank.
- **Tastatur zuerst, Maus gleichwertig.** Jede häufige Aktion hat eine Taste.

### 1.2 Nicht-Ziele

- Keine Zeiterfassung, keine Laufzeit-Anzeige, keine Auswertung.
- Keine Fristen: kein Einfärben fälliger Termine, keine Erinnerungen, keine Sortierung nach Datum.
- Kein Kalender, keine Synchronisation (CalDAV, ICS).
- Kein Team-Werkzeug: keine Sprints, Boards, Story Points, Mehrbenutzer.
- Kein Wiki: keine Ordnerbäume, kein Rich-Text, keine Backlinks.
- Keine Antreiber: Belohnt wird nur das Abschließen (D55). „Heute erledigt: n“ am Fuß von „Im Blick“ ist Bestätigung, keine Auswertung (D57): kein Ziel, kein Vergleich, keine Serie, nichts im Tray, bei null nicht da. Eine Aufgabe ist ein Moment (Haken, Gleiten,
  kurze Ruhe, dann erst die nächste Karte), ein Schritt ein kleiner, der Leerzustand der große. Keine Punkte,
  Serien, Ranglisten oder Ziele, kein Ton, kein Konfetti; nichts davon blockiert die Bedienung.

## 2. Datenmodell

### 2.1 Zustände

| `state` | Bedeutung | Ort in der Oberfläche |
|---|---|---|
| `idea` | roher Gedanke, wachsende Notiz | Reiter **Ideen** |
| `focus` | dringend, in fester Reihenfolge (#1, #2, …) | Reiter **Im Blick**: #1 „Im Fokus“, ab #2 „Danach“ |
| `done` | erledigt, bleibt durchsuchbar | nur in der Suche |

Ältere Dateien und Geräte können noch `intermezzo` und `delegated` enthalten. Beim Laden und beim
Zusammenführen werden sie zu `focus` am Ende der Liste, ein Name bleibt als Notizzeile („Delegiert an
Jonas“, D53). Einen Zustand, den Tasqlet nicht kennt, verwirft es nie still: Das Synchronisieren bricht ab.

Innerhalb von `focus`:

- **`active`**: höchstens ein Eintrag, steht auf #1 und ist als **Arbeitskarte** aufgeklappt.
- **„Bereit“**: #1 ist nicht `active`, etwa nach „Erledigt“. Die Karte ist aufgeklappt und zeigt `▶`.
  Was als Nächstes dran ist, entscheidet man selbst. Es gibt keinen Auto-Start.
- **`last_active`**: Wer eine andere Aufgabe übernimmt, findet die verlassene auf #2 mit
  **„↩ zuletzt dran“**. Es gibt höchstens einen solchen Eintrag. Die Markierung verschwindet, sobald
  man die Aufgabe wieder aufnimmt oder eine andere verlässt.
- **`waiting_since`** („wartet“, D58): ein Kennzeichen, kein Zustand. „Diese Aufgabe hängt an jemand
  anderem.“ Die Zeile tritt zurück (leisere Schrift, bernsteinfarbener Punkt, das Wort „wartet“, dahinter
  leise „seit 3 Tagen“). Wartendes zählt nicht in der Zahl am Tray und am Reiter und nicht für den Hinweis
  ab acht Aufgaben; der Tooltip nennt es am Ende („· 2 warten“). Anders als die Pause gilt es für eine Aufgabe.
- **`parked_at`** („Zurückgestellt“, D58): wer eine Aufgabe aus dem Fokus „Zu Ideen“ legt, findet sie
  oben im Reiter Ideen unter **Zurückgestellt**, als Zeile mit Alter, das Längste zuerst; der Reiter zeigt
  dafür eine leise Zahl. Eine als Idee erfasste Idee hat es nie.
- **`started_at`** („angefangen“, D58): gesetzt beim ersten In-den-Fokus-Nehmen, ein halb gefüllter
  Kreis in der Plakette der Zeile. Nur eine Marke, kein Hinweis.
- **Pause (Kaffeetasse)**: ein globaler Zustand `on_break`. Die Arbeitskarte tritt zurück, das Popover
  zeigt „Pause. Danach weiter mit …“, das Tray-Symbol eine Tasse. „Weiter“ nimmt dieselbe Aufgabe
  wieder auf. Wer eine andere Aufgabe startet, beendet die Pause.

### 2.2 Datei

```jsonc
// ~/.local/share/tasqlet/items.json      (Erledigtes in archive/<Jahr>.json)
{
  "schema": 1,
  "on_break": false,
  "items": [{
    "id": "01JD…",                   // ULID
    "title": "CORE-418: Webhook-Authentifizierung umstellen",
    "state": "focus",                // idea | focus | done
    "active": true,                  // nur bei focus, höchstens einer
    "last_active": false,            // nur bei focus, höchstens einer
    "order": 0,                      // lückenlos im Fokus (Ideen: neueste oben)
    "note": "Staging nutzt noch X-Legacy …",
    "checklist": [{ "id": "…", "text": "Alten Token-Flow prüfen", "done": true }],
    "resources": [{ "id": "…", "type": "url", "target": "https://jira…/browse/CORE-418",
                    "label": null,   // null = Smart-Label
                    "used_at": null }],
    "date": "2026-11-27",            // nur notiert, keine Auswertung
    "tags": [],                      // später: Kontext für HatRack
    "created_at": "…", "updated_at": "…", "done_at": null
    // optional, nur wenn gesetzt: "waiting_since", "parked_at", "started_at" (D58)
  }]
}
```

- `resources[].type`: `url`, `file` (Datei oder Ordner), `mail` (`.eml`, `mailto:`, `mid:`).
- Die Reihenfolge von `checklist` und `resources` ist die Reihenfolge im Array, also die des
  Hinzufügens.
- Ein Titel ist nicht Pflicht. Wird ein Eintrag ohne Titel befördert, wird die erste Notizzeile zum
  Titel.

### 2.3 Invarianten (im Core, mit Tests)

- Höchstens ein `active` und höchstens ein `last_active`. Beide gibt es nur bei `state = focus`.
- `order` ist im Fokus lückenlos ab 0. Ein `active` Eintrag hat `order = 0`.
- Ein Wechsel aus `focus` heraus setzt `active` und `last_active` zurück.
- `on_break = true` nur, wenn es ein `active` gibt.
- `waiting_since` nur bei `focus` und nie zusammen mit `active`; `parked_at` nur bei `idea`; `started_at`
  nie bei `idea` (D58). Beim Laden und Zusammenführen werden Widersprüche bereinigt (`Store::repaired`).
- Felder, die diese Version nicht kennt, bleiben am Eintrag erhalten und werden zurückgeschrieben: Ein Gerät
  löscht nie, was es nicht lesen kann, denn der Abgleich gäbe den Verlust an alle weiter.

### 2.4 Übergänge

| Aktion | Wirkung |
|---|---|
| **In den Fokus nehmen** (Ring mit Punkt, Enter auf Zeile; `▶` an der Karte „Bereit“) | Eintrag wird `active` auf #1. Die bisherige #1 rückt auf #2, war sie `active`, bekommt sie `last_active`. Aus `idea` wird `focus`. |
| **Als Nächstes** (`⤒`, `Alt+Pos1`) | Eintrag auf #2, die aktuelle Arbeit bleibt. |
| **Verschieben** (Griff, `Alt+↑/↓`) | nur innerhalb von #2 … n. |
| **Erledigt** (`✓`, nur an der Fokus-Karte und in der Ausarbeitung) | `done`, `done_at`. Steht er auf #1, rückt #2 als „Bereit“ nach. |
| **Rest als neue Aufgabe** (Meldung nach `✓` oder Treffer unter „Zuletzt erledigt“, nur wenn Schritte offen waren) | Eine neue Aufgabe „‹Titel› (Rest)“ am Ende von „Danach“: die offenen Schritte (kopiert, nicht verschoben), alle Arbeitsmittel als Kopie, in der Notiz „Rest von ‹Titel›“. Der erledigte Eintrag bleibt unverändert (D56). |
| **Danach** / „Ans Ende von „Danach““ | ans Ende der Fokus-Liste. |
| **Zu Ideen** (Karte, Zeile, Suche, Ausarbeitung) | `idea`, `active`, `last_active`, `waiting_since` und `started_at` fallen weg; kam der Eintrag aus `focus`, gilt er als zurückgestellt (`parked_at`). Meldung „Zurückgestellt: ‹Titel›“. |
| **Wartet** (Sanduhr an Karte und Zeile) | `waiting_since`; der Eintrag geht ans Ende von „Danach“, ist nicht mehr `active`, die nächste Aufgabe steht „Bereit“. Nochmal klicken oder „In den Fokus nehmen“ hebt die Marke auf. |
| **Ist noch eine Idee** (Zeile unter „Zurückgestellt“) | `parked_at` fällt weg, der Eintrag ist eine gewöhnliche Idee. |
| **Pause / Weiter** | `on_break` an oder aus. |

**Jeder Zustandswechsel ist rückgängig zu machen**: Die Rückmeldung (Toast) bietet „Rückgängig“, dazu
gibt es `Strg+Z`. Der Verlauf liegt im Speicher und umfasst etwa 50 Schritte.

### 2.5 Speichern

Atomar schreiben (temporäre Datei, `fsync`, `rename`), 300 ms gebündelt, die vorige Fassung bleibt als
`items.json.bak`, dazu je Tag eine Kopie in `backups/` für die letzten 14 Tage (D69). Bevor eine Archivdatei Einträge verliert, kommt eine Kopie nach `archive/backups/` (D78). Wird die Datei von außen geändert (CLI, Editor), lädt Tasqlet sie neu. `schema`
erlaubt spätere Migrationen. Für Menschen gibt es `tasqlet export --markdown`.

## 3. Erfassen

### 3.1 Schnelleingabe

Das Eingabefeld oben ist beim Öffnen fokussiert. Sobald Text im Feld steht, stehen darunter die Ziele,
**sortiert nach Dringlichkeit** (D47):

| Taste | Ziel | Wirkung |
|---|---|---|
| `Strg ⇧ ⏎` | **Fokus** | sofort `active` auf #1, die bisherige rückt auf #2 |
| `Strg ⏎` | **Danach** | ans Ende der Fokus-Liste, die aktuelle Arbeit bleibt |
| `Alt ⏎` | **Idee** | in die Ideen, ohne Dringlichkeit |

`Strg` steht für Aufgaben, mit `⇧` sofort in den Fokus, `Alt` für Ideen. `Alt ⇧ ⏎` (früher
„Zwischendurch“) speichert nichts. `⏎` allein fügt
eine neue Zeile ein; gespeichert wird nur bewusst mit `Strg` oder `Alt` (D48).

Jedes Speichern meldet sich kurz zurück, mit „Rückgängig“ (z. B. „Als Idee gespeichert“).

**Kürzel beim Tippen** werden live erkannt und unter dem Feld angezeigt:

- `!heute`, `!morgen`, `!fr`, `!28.11.`: notiert ein Datum.
- Eine URL oder ein Pfad wird Arbeitsmittel und verschwindet aus dem Titel.
- Ein Link allein ergibt einen Eintrag mit Smart-Label als Titel (`PR #42`).

**Mehrzeilig (D46, D48):** `⏎` fügt eine neue Zeile ein, das Feld wächst bis 250 px und scrollt dann. Die
erste Zeile ist der Titel, die weiteren die Beschreibung (Notiz). Zeilen mit `- ` oder `* ` am Anfang
werden bei Aufgaben (Fokus, Danach) Checklistenpunkte, bei einer Idee
Stichpunkte der Notiz. `@Name` ist gewöhnlicher Text. `!Datum` zählt nur in der Titelzeile; Links und Pfade werden in jeder
Zeile Arbeitsmittel.

### 3.2 Weitere Wege

| Weg | Wie | Stufe |
|---|---|---|
| `Strg+V` ins offene Popover | Über einer Aufgabe (überfahren oder ausgewählt): Link oder Pfad wird angehängt. Ohne Ziel kommt der Inhalt in die Schnelleingabe. Hat ein Textfeld den Fokus, wird normal eingefügt. | MVP 1 |
| Globaler Hotkey | Öffnet das Popover mit fokussierter Eingabe (`tasqlet --toggle`) | MVP 1 |
| Ablegen | Dateien und Links aus Dateimanager oder Browser auf eine Aufgabe im Popover ziehen; das 📌 in der Kopfzeile hält das Popover dafür offen. Auf eine freie Stelle: in die Schnelleingabe (D37) | MVP 2 |
| CLI | `tasqlet add "…" [--now|--focus|--idea] [--link URL [--name NAME]] [--plain]` (ohne Option ans Ende des Fokus; `--plain` nimmt den Text wörtlich als Titel, D76), `open [n]`, `current`, `list` (D37) | MVP 2 |
| Markierung übernehmen | `tasqlet capture`: markierter Text kommt in die Schnelleingabe (Enter bestätigt), eine markierte URL oder ein Pfad an die aktuelle Aufgabe | MVP 3 |

### 3.3 KI-Assistenten über MCP

Aufgaben werden zunehmend mit KI erledigt. Ein MCP-Server (`tasqlet mcp`, Transport stdio) gibt einem
KI-Assistenten (Claude Code, Claude Desktop, …) Zugriff auf Tasqlet: Er kann eine Aufgabe **prüfen**,
den Menschen dabei **unterstützen** und Ergebnisse zurückschreiben. Der Server ist ein Unterbefehl der
App, spricht über den Socket mit der laufenden App (ohne App direkt mit der Datei, wie die CLI) und
bleibt rein lokal.

Lesen darf die KI **alle Einträge**, auch erledigte (D72). Ändern darf sie nur die **Aufgabe im Fokus**
(#1, D50): Wer will, dass sie an einer Aufgabe mitarbeitet, nimmt diese zuerst in den Fokus.

| Art | Werkzeuge | Wirkung |
|---|---|---|
| Lesen | `current_task` | #1 mit Notiz, Checkliste (mit IDs) und Arbeitsmitteln; ob sie läuft oder Pause ist |
| Überblick | `list_tasks`, `read_tasks` | Aufgaben, Ideen und Erledigtes als Zeilen (nach Ort, Wörtern, Tag des Erledigens), einzelne Einträge ganz; ohne Uhrzeiten und ohne Beginn (D1) |
| Checkliste | `add_checklist_items`, `remove_checklist_items`, `move_checklist_item`, `reorder_checklist`, `check_item`, `rename_checklist_item` | Schritte ergänzen (auch an einer Stelle), löschen, umsortieren, abhaken, umformulieren (Stelle und Haken bleiben) |
| Ergänzen | `rename_task`, `append_note`, `add_resource`, `add_task` | Titel schärfen, Befund an die Notiz, Link oder Datei anhängen, neuer Eintrag: Aufgabe ans Ende des Fokus oder Idee (Checkliste wird dort zu Stichpunkten) |
| Vorlage | Prompt `review_task` | „Prüfe diese Aufgabe: Ist sie klar, fehlen Schritte oder Arbeitsmittel?“ |

- **Nur auf Wunsch und nur an #1:** Jedes Schreibwerkzeug nennt die ID der Aufgabe aus `current_task`.
  Ist inzwischen eine andere Aufgabe #1, lehnt Tasqlet ab. Die Werkzeuge beschreiben sich als „nur,
  wenn der Nutzer darum bittet“.
- **Was die KI nicht darf:** Aufgaben übernehmen, erledigen, umsortieren oder löschen. Was
  als Nächstes dran ist und was fertig ist, entscheidet der Mensch (D4). Neue Aufgaben landen am Ende
  der Fokus-Liste, nie auf #1.
- **Spex, nach einem Klick** (D73): `tasqlet mcp --spex` kennt zusätzlich `add_steps` (Schritte an jedem offenen
  Eintrag) und `delete_entry`. Spex ruft sie erst, wenn der Mensch den Vorschlag bestätigt hat; Assistenten sehen sie nicht.
- **Die Brille** (D74): An der Karte und im Arbeitsbereich öffnet sie Spex mit diesem Eintrag als Ausgangspunkt.
- **Sichtbar und umkehrbar:** Jeder Aufruf ist ein Undo-Schritt und erscheint im Popover als
  Rückmeldung mit Kennzeichen „KI“ und „Rückgängig“.
- Ohne Zeitbezug wie überall (D1, D2): Die KI bekommt keine Laufzeiten, Fristen werden nicht ausgewertet.

## 4. Überblick

- **Ohne Öffnen.** Das Tray-Symbol zeigt die Zahl der Einträge im Fokus. Ein Punkt bedeutet „in
  Arbeit“, eine Tasse „Pause“. Der Tooltip zeigt: `▶ CORE-418: Webhook-Auth (1/3) · Danach:
  Release-Notes`. Wo der Desktop keine Tooltips zeigt (GNOME), steht dasselbe als erste Zeile im
  Tray-Menü.
- **Im Popover.** Oben die eine Arbeitskarte, darunter die einzeiligen Einträge von
  „Danach“. Eine Zahl steht nur am Reiter „Im Blick“: Ideen dürfen ruhen.
- **Leise Hinweise statt Druck.** Ab 8 Einträgen im Fokus erscheint der Hinweis „Ist das alles
  dringend?“, es gibt keine Sperre.

## 5. Kurze Wege zu den Arbeitsmitteln

- An der Arbeitskarte stehen **die drei obersten** Arbeitsmittel als Chips. Die Reihenfolge ist die
  eigene: wie hinzugefügt, in der Ausarbeitung umsortierbar (D43). Öffnen sortiert nicht um.
- Der Chip **`…`** öffnet ein Menü mit allen Arbeitsmitteln, dazu „Alle öffnen“ und „Link oder Datei
  hinzufügen“.
- `Alt+1` … `Alt+9` öffnet das n-te Arbeitsmittel der aktuellen Aufgabe; die Ziffer steht klein am
  Chip und folgt der Reihenfolge.
- Ein Rechtsklick aufs Tray-Symbol zeigt die Arbeitsmittel der aktuellen Aufgabe direkt im Menü, ohne
  das Popover.
- Das `🔗` an einer Zeile der Queue klappt deren Arbeitsmittel aus.
- Geöffnet wird über `xdg-open`. Jedes Öffnen setzt `used_at`.
- **Smart-Labels**: Jira `…/browse/CORE-418` → `CORE-418`, GitHub-PR → `PR #42`, GitHub-Issue →
  `repo#12`, Datei → Dateiname, `.eml` → `Mail: …`, sonst der Host. Beim Überfahren erscheint das
  volle Ziel.
- **Jira-Keys lernen (D26)**: Taucht ein Link wie `https://jira.firma.de/browse/NMS-19465` auf
  (Schnelleingabe, `Strg+V`, Ablegen), merkt sich Tasqlet das **Projekt**: `NMS` gehört zu
  `https://jira.firma.de`. Danach wird ein nackter Key `NMS-19470` in der Schnelleingabe zum
  Arbeitsmittel und bleibt im Titel stehen. In Titeln und Notizen, die als Text angezeigt werden
  (Queue, Ideen, Suche), sind bekannte Keys klickbar. Unbekannte Projekte bleiben Text, so
  werden `UTF-8` oder `SHA-256` nie zu Links. Die gelernten Projekte liegen in
  `~/.config/tasqlet/jira.json`; der Einstellungsdialog zeigt sie und kann jedes wieder vergessen.

## 6. Oberfläche

Das Popover ist rahmenlos, 700 px breit wie Maillets Fenster (D39), und in der Ausarbeitung breiter. Im Kopf
steht links das Logo mit der Lupe, dasselbe wie am Handy: Es öffnet die Suche (`Strg+F`). In der Mitte wechselt ein
Umschalter zwischen den zwei Ansichten (Im Blick, Ideen, je mit dem Symbol ihres Orts), rechts stehen Einstellungen und
Anheften (D45, D53, D54).

### 6.1 Im Blick (früher „Aufgaben“)

**Arbeitskarte (#1)**

- Oben eine kleine Marke: **„Im Fokus“** oder „Bereit“ (D53), darunter der **Titel**. Ein Klick darauf öffnet die Ausarbeitung,
  ein Doppelklick benennt um.
- Rechts oben ein **runder Knopf**: `✓` Erledigt, bei „Bereit“ ein ausgefülltes `▶`. Beim Überfahren
  der Karte oder bei Tastaturfokus darin erscheinen darunter kleine runde Knöpfe: Tasse (Pause; bei
  „Bereit“ stattdessen `✓`), „Zu Ideen“ und „Ans Ende von „Danach““.
- Drei Abschnitte, getrennt durch Abstand und eine feine Linie. Das Label steht links:
  - **Arbeitsmittel**: drei Chips und `…` (Abschnitt 5).
  - **Checkliste**: Schritte zum Abhaken.
  - **Notiz**: wächst mit ihrem Inhalt, von zwei Zeilen bis etwa zwölf, danach scrollt sie. Sie
    speichert automatisch.
- **Ergänzen über ein `+` unter dem Label** von Arbeitsmittel und Checkliste. Ein Klick öffnet die
  Eingabe, `⏎` speichert und lässt sie für den nächsten Eintrag offen, `Esc` schließt sie. Es gibt keine
  dauerhaften „+ hinzufügen“-Zeilen.
- **Fußleiste** der Karte: abgehakte Schritte, notiertes Datum, „Ausarbeiten“. Sie
  nimmt später weitere Funktionen auf.

**Danach (Queue, #2 …)**

- Einzeilig: Nummer, Titel, Indikatoren (`↩ zuletzt dran`, Checklisten-Fortschritt `2/4`, `🔗` mit
  Anzahl, Datum).
- Die Werkzeuge erscheinen erst beim Überfahren oder bei Tastaturfokus: Griff zum Sortieren, `⤢`, `⤒`,
  „Zu Ideen“ und „In den Fokus nehmen“. Erledigt gibt es hier nicht.
- Ist nichts da, steht dort „Heute ist Luft.“

### 6.2 Ideen

Karten, die neueste oben, mit dezentem Alter. Jede Karte zeigt höchstens 3 Stichpunkte der Notiz, dann
„+n weitere“, außerdem Arbeitsmittel und den Checklisten-Fortschritt. Eine Einzeile „+ Brainstorm-
Gedanke anfügen …“ hängt mit `⏎` einen Stichpunkt an (ist es ein Link, wird er Arbeitsmittel). Dazu
kommen „In den Fokus nehmen“ (Hauptaktion), „Danach“ und `⤢`.
Ein Papierkorb an der Karte löscht die Idee, „Rückgängig“ holt sie zurück (D44).

### 6.3 (entfallen)

„Delegiert“ gibt es seit D53 nicht mehr. Wer etwas im Blick behalten will, notiert es an der Aufgabe.

### 6.4 Suche

Volltext über Titel, Notizen, Checklisten, Arbeitsmittel (Label und Ziel), auch über
Erledigtes. Treffer werden markiert, jeder zeigt seinen Ort mit Symbol. Ein Filter beschränkt auf
Alle, Offen oder Erledigt. Ohne Suchbegriff erscheint „Zuletzt erledigt“. Ein Klick klappt den Treffer
auf; von dort lässt er sich in den Fokus nehmen, ans Ende von „Danach“ oder zu den Ideen legen (D45).

### 6.5 Ausarbeitung (Split-View, `Strg+E`, `⤢`)

Links alle offenen Einträge nach Liste gruppiert, rechts der Editor: Titel, Status, Datum,
dann Arbeitsmittel, Checkliste und Notiz mit `+` an den Überschriften. Arbeitsmittel und Schritte
lassen sich am Griff ziehen oder mit `Alt+↑/↓` verschieben (D43). `Esc` oder `Strg+E` schließt.

### 6.6 Tastatur

| Wo | Taste | Wirkung |
|---|---|---|
| überall | `Strg+F` / `Strg+E` / `Strg+Z` | Suche / Ausarbeitung / Rückgängig |
| überall | `Alt+1` … `Alt+9` | Arbeitsmittel der aktuellen Aufgabe öffnen |
| überall | `Strg+1` / `Strg+2`, `Strg+Tab` | Reiter Im Blick / Ideen, nächster Reiter (`⇧` zurück) |
| überall | `Strg+P` / `Strg+O` / `Strg+L` | Pause und weiter / alle Arbeitsmittel öffnen / in die Schnelleingabe |
| global (X11) | anfangs `Strg+Alt+Q`, in den Einstellungen änderbar | Popover ein- und ausblenden (D36, D80); sonst `tasqlet --toggle` |
| überall | `Esc` | schließt stufenweise: Menü oder Eingabe, Ausarbeitung, Suche, Popover |
| Schnelleingabe | `Strg ⇧ ⏎`, `Strg ⏎`, `Alt ⏎`; `⏎` neue Zeile | siehe 3.1 |
| Schnelleingabe (leer) | `↓` | in die Queue |
| Queue | `↑` / `↓` | Auswahl (`↑` auf der ersten Zeile zurück in die Eingabe) |
| Queue | `⏎` | in den Fokus nehmen |
| Queue | `Alt+↑/↓`, `Alt+Pos1` | verschieben, als Nächstes |
| Queue | `Strg+V` | Link an die ausgewählte Zeile |

## 7. Farbthemen

> Stand 2026-11-25 (D38): Umgesetzt über das gemeinsame be spex kit (`../../../kit`, `ROADMAP.md` K1–K4).
> Paletten sind dort Farbthemen, die beiden Achsen sind die Stilachsen `emphasis` und `chrome`, die
> Rollen heißen `--sx-*`. Dieser Abschnitt bleibt als Herkunft der Achsen und der Kontrasttabelle.

Die Oberfläche kennt keine festen Farben, nur Rollen. Ein Thema besteht aus drei Teilen: einer
**Palette** und zwei **Achsen**.

### 7.1 Palette (Rollen)

| Rolle | Wofür | Mindestkontrast |
|---|---|---|
| `bg`, `card`, `field`, `hover` | Grund, Karten, Eingabefelder, Überfahren/Auswahl | – |
| `line` | feine Trennlinien | – |
| `line-strong` | Rahmen von Eingaben und Kontrollen | 3:1 zu `card` und `bg` |
| `ink` | Text | 7:1 |
| `ink-2` | Labels, Metadaten, Zahlen | 4,5:1 zu `bg`, `card`, `field` |
| `ink-3` | Platzhalter, Nebensächliches | 3:1 |
| `accent`, `on-accent`, `accent-soft` | „In Arbeit“, Tastaturfokus, „Jetzt“, `+` beim Überfahren | 4,5:1 |
| `accent-inv` | Akzent auf invertierten Flächen | 4,5:1 zu `ink` |
| `mark` | Treffer in der Suche | `ink` darauf 7:1 |

Der Akzent wird sparsam eingesetzt. Rückmeldungen (Toast) sind invertiert (`ink` als Fläche) und passen
zu jedem Thema.

### 7.2 Achsen

| Achse | Stufen | Wirkung |
|---|---|---|
| Aktuelle Aufgabe (`focus`) | ruhig · betont · Bühne | ruhig: feiner Akzentrand. betont: getönte Fläche, Akzentrand 2 px, Schatten, Queue-Text tritt zurück. Bühne: invertierte Karte |
| Bedienelemente (`chrome`) | eins mit Inhalt · abgesetzt · kontrastiert | Tabs, Schnelleingabe, Fußleiste, linke Spalte der Ausarbeitung: gleiche Fläche, leicht getönt mit kräftiger Trennlinie, oder invertiert |

Dafür gibt es zwei weitere Rollengruppen, `focus-*` und `chrome-*`, mit denselben Rollen wie die
Palette, dazu Randstärke, Schatten und Trennlinie. Ohne Angabe folgen sie der Palette. Die Stufen leiten
sie ab. Ein Thema darf jede Rolle direkt setzen. Auf invertierten Flächen erhalten native Kontrollen
(Checkbox, Datum) das umgekehrte Farbschema.

### 7.3 Lieferumfang und Prüfung

- Paletten: Automatisch (folgt hell/dunkel des Systems), Papier, Graphit, Fjord, Salbei, Kontrast. Die
  Werte stehen im Click-Dummy.
- Vorschläge: Bühne, Scheinwerfer, Werkbank, Leitstand, Atelier, Klar.
- Eigene Themen liegen als Datei in `~/.config/tasqlet/themes/`:

  ```jsonc
  { "name": "Bühne", "palette": "papier", "focus": "stage", "chrome": "flat",
    "override": { "focus-accent": "#ffb38a" } }
  ```

- Der Core prüft beim Laden alle Kontraste der Tabelle. Ein Thema, das sie verfehlt, wird mit Hinweis
  abgelehnt. Ein Testlauf prüft alle mitgelieferten Kombinationen aus Palette und beiden Achsen.

## 8. Linux-Integration

| Funktion | X11 (Cinnamon, KDE, XFCE) | KDE Wayland | GNOME Wayland | Umsetzung |
|---|---|---|---|---|
| Tray-Symbol | ✓ | ✓ | nur mit Erweiterung *AppIndicator* | `ksni`. Findet Tasqlet kein Tray, zeigt es beim ersten Start einen Hinweis (wie Maillet) |
| Popover am Tray-Symbol | ✓ (Koordinaten aus SNI `Activate`) | Position wird ignoriert | Position wird ignoriert | X11 am Symbol, Wayland Ecke oder Mitte (einstellbar), Logik aus Maillet `windows.rs` |
| Tooltip | ✓ | ✓ | ✗ | Stand zusätzlich als erste Menüzeile |
| Arbeitsmittel im Tray-Menü | ✓ | ✓ | ✓ | dynamisches SNI-Menü |
| Globaler Hotkey | `tauri-plugin-global-shortcut` | Portal *GlobalShortcuts* | Portal (neuere GNOME) | MVP 1: `tasqlet --toggle`, im Desktop auf eine Taste gelegt. Portal in MVP 3 |
| Markierung übernehmen | jederzeit | nur mit Fokus | nur mit Fokus | `tasqlet capture` öffnet erst das Popover und liest dann die Markierung |
| Drop aufs Tray-Symbol | ✗ | ✗ | ✗ | **gibt es nicht**, Drop nur ins Popover |
| Autostart | XDG-Autostart | ✓ | ✓ | Eintrag beim ersten Start anbieten |

## 9. Technik

| Schicht | Wahl |
|---|---|
| App-Hülle | Tauri 2 (Rust), wie Maillet und CodeDeck |
| Domäne | Crate `tasqlet-core` ohne Tauri: Modell, Übergänge, Undo-Verlauf, Store, Kürzel-Parser, Smart-Labels, Rang der Arbeitsmittel, Themen und Kontrastprüfung |
| Tray | `ksni` (StatusNotifierItem): Symbol mit Zahl, Punkt oder Tasse, Tooltip, dynamisches Menü |
| Frontend | Svelte 5 + TypeScript + Vite, Notiz als `<textarea>`, Sortieren mit eigener Pointer-Logik |
| Speicher | `serde_json`, `tempfile`, `notify` |
| Einzelinstanz & CLI | Unix-Socket `$XDG_RUNTIME_DIR/bespex/tasqlet.sock` (Kit, `bespex-spexlet`). Läuft die App nicht, schreibt die CLI direkt in die Datei (`flock`) |
| MCP-Server | `tasqlet mcp` (stdio) mit `rmcp`, nutzt denselben Socket bzw. dieselbe Datei wie die CLI |
| Öffnen | `xdg-open` (`tauri-plugin-opener`) |
| i18n | Deutsch und Englisch |
| Pakete | `.deb`, AppImage, AUR. Flatpak später prüfen (Sandbox gegen `xdg-open` beliebiger Pfade) |

```
tasqlet/
├── Cargo.toml            # Workspace
├── crates/tasqlet-core/  # Domäne, ohne GUI, cargo test
├── src-tauri/            # Tray, Fenster, Socket, CLI-Subcommands, Commands → core
├── src/                  # Svelte: Ansichten, Bausteine, Themen
└── docs/                 # KONZEPT.md, ENTSCHEIDUNGEN.md, click-dummy/
```

Für ein Programm, das ständig im Tray liegt, wird das Fenster beim Schließen versteckt statt zerstört.
Der Speicherverbrauch wird früh gemessen.

## 10. Abgrenzung

- **Maillet** verwaltet eingehende Mails und hält die Inbox leer. Braucht eine Mail mehr, übergibt
  Maillet sie an Tasqlet: Betreff als Titel, die Mail als Link `mid:<Message-ID>` mit dem Absender
  als Namen; ein Klick darauf öffnet sie in Maillet (D76).
- **HatRack** wechselt ganze Arbeitskontexte (Makro-Ebene). Tasqlet ist die Mikro-Ebene: nächster
  Schritt, Checkliste, Gedanken. Eine Kopplung über `tags` spielt vorerst keine Rolle.
- **KI-Assistenten** prüfen und ergänzen Aufgaben über den MCP-Server (3.3), entscheiden aber nicht,
  was dran ist.
- **Sprint-Tray** zeigt den Team-Sprint. Tasqlet nimmt ein Ticket als Chip auf und zerlegt es
  persönlich.

## 11. Click-Dummy

`docs/click-dummy/index.html` zeigt das Zielbild: eine Datei ohne Build, im Browser öffnen. Er ist
**Vorlage, kein Bauplan**. Maßgeblich sind dieses Konzept und das gemeinsame Bedienkonzept; der Dummy zeigt
noch „Zwischendurch“ und „Delegiert“, die es nicht mehr gibt (D53). Wo der Dummy davon abweicht oder etwas offen
lässt, wird nachgefragt. Gestrichelte Markierungen im Dummy stammen aus dem Review und sind inzwischen
Teil dieses Konzepts.
