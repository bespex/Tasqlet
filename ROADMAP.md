# ROADMAP: Tasqlet

<!-- Status: [ ] offen, [~] in Arbeit, [x] erledigt. Etappen in Reihenfolge der Umsetzung, je App. -->

Ziel: Tasqlet ist ein alltagstaugliches Fokus- und Notiz-Werkzeug, mit denselben Aufgaben und Ideen im Linux-Tray und auf dem Handy.

Stand: 2026-12-24

Etappen mit Zahlen (0.1 bis 3.4) gehören zum Desktop, Etappen E… zu Android. Die Kürzel bleiben.

Desktop: Tasqlet ist ein alltagstaugliches Fokus- und Notiz-Werkzeug im Linux-Tray mit drei Geschwindigkeiten, Delegation, Themen und Linux-Feinschliff (Vorgabe `desktop/docs/KONZEPT.md`, Zielbild `desktop/docs/click-dummy/`). Arbeitsweise je Schritt und Testdesktops stehen in `desktop/CLAUDE.md`, Entscheidungen (D…) in `desktop/docs/ENTSCHEIDUNGEN.md`.

Android: Dieselben Aufgaben und Ideen wie am Desktop auf dem Handy sehen und ändern, abgeglichen über selbst gewählten Speicher, Ende-zu-Ende verschlüsselt (Vorgabe `android/docs/KONZEPT.md`, Zielbild `android/docs/click-dummy/`). Entscheidungen (A…) in `android/docs/ENTSCHEIDUNGEN.md`. Die Anbieterliste liegt in `../../Data`. Die Etappen E3 bis E5 entstanden zum Teil in `desktop` und `crates` (Crate `tasqlet-sync`, Einstellungen am Desktop).

Details der Aufgaben (T…) in `TODO.md`.

## 0.1–0.2: Gerüst
Status: erledigt
Ergebnis: Cargo-Workspace mit `tasqlet-core` und `src-tauri`, Svelte-Frontend, Werkzeuge und CI; Tauri-Hülle mit Popover und Browser-Vorschau mit Mock.

## 1.1–1.3: Core
Status: erledigt
Ergebnis: Modell mit Invarianten, Übergängen und Undo (`proptest`), Speichern und Laden (atomar, `.bak`, Änderungen von außen), Schnelleingabe-Parser, Smart-Labels und Rang der Arbeitsmittel.

## 1.4: Tray, Popover-Fenster, Einzelinstanz, `--toggle`
Status: in Arbeit
Ziel: Ein Klick aufs Tray-Symbol oder eine Taste auf `tasqlet --toggle` öffnet das Popover ohne spürbare Verzögerung.
Voraussetzung: keine

- [x] Tray mit `ksni` (Zahl, Punkt, Tasse, Tooltip, Menü), Popover am Symbol bzw. in Ecke oder Mitte, Einzelinstanz über Unix-Socket, Hinweis ohne Tray (D24).
- [ ] Abnahme am Desktop durch den Nutzer (Cinnamon/X11 und Wayland).

Prüfung: Auf Cinnamon (X11) und einem Wayland-Desktop öffnet Klick oder `--toggle`-Taste das Popover ohne spürbare Verzögerung.

## 1.5–1.10: Oberfläche des MVP 1
Status: erledigt
Ergebnis: Rollen-Theming und Bausteine (D25), Schnelleingabe mit Jira-Keys (D26, D27; am Desktop noch nicht ausprobiert), Arbeitskarte (D20), Queue und Tastatur, kurze Wege zu den Arbeitsmitteln (D30), Suche über Offenes und Archiv.

## 1.11: Pakete, Autostart, Alltagstest
Status: in Arbeit
Ziel: Tasqlet ist installierbar und hat eine Woche Alltag ohne Datenverlust bestanden.
Voraussetzung: keine

- [x] `.deb` und AppImage, `.desktop`-Datei, Symbol; Release-Workflow, Paket und Eintrag im APT-Repository (D35); Autostart in den Einstellungen (D33).
- [~] Eine Woche im Alltag nutzen, Befunde in `desktop/docs/ENTSCHEIDUNGEN.md` und als Schritte hier (in Arbeit: erster Befund D36 umgesetzt, Alltagstest läuft).

Prüfung: Installiert auf einem frischen System, Autostart klappt, eine Woche ohne Datenverlust.

## 2.1–2.4: Drei Geschwindigkeiten und Delegation
Status: erledigt
Ergebnis: Zwischendurch-Leiste, Ideen (vor 1.11 gezogen), Delegiert (vor 1.11 gezogen) und Ausarbeitung als Split-View.

## 2.5: Ablegen ins Popover, CLI
Status: in Arbeit
Ziel: Ein Skript legt eine Aufgabe mit Link an, sie erscheint sofort im Popover.
Voraussetzung: keine

- [x] Drop von Dateien und Links auf Zeile, Karte oder Idee; CLI `add`, `open`, `current`, `list` über den Socket; ohne laufende App hält die CLI die Einzelinstanz-Sperre; Knopf „Anheften“ (D37).
- [ ] Abnahme am Desktop.

Prüfung: Ein Skript legt eine Aufgabe mit Link an, sie erscheint sofort im Popover.

## 2.6: Themen
Status: in Arbeit
Ziel: Farbthema und Stil kommen aus dem be spex kit (`../../kit`, D38) und sind in den Einstellungen wählbar.
Voraussetzung: Kit K1–K4

- [x] Auswahl des Kits (`<sx-appearance>`) im Abschnitt „Erscheinungsbild“, wirkt sofort, gespeichert als `appearance` in `settings.json`; Vorgabe Leitstand (Fjord, seit D67 Dämmerung; Leisten abgesetzt, Aufgabe betont); Achsen `shape`, `structure`, `chrome`, `emphasis`.
- [ ] Abnahme am Desktop.
- [ ] Eigene Theme-Dateien der Nutzer in `~/.config/tasqlet/themes/`, geprüft mit `check` des Kits und mit Hinweis abgelehnt, wenn sie die Prüfung verfehlen (hängt an der Kit-Idee „Eigene Themen der Nutzer“).

Prüfung: Die Auswahl wechselt Thema und Stil sofort und behält sie nach einem Neustart; die Bausteinseite (`#bausteine`) ist in jeder Kombination lesbar; ein absichtlich schlechtes eigenes Thema wird abgelehnt.

## 2.7: MCP für die Aufgabe im Fokus
Status: erledigt
Ergebnis: `tasqlet mcp` (stdio, `rmcp`) zeigt einem KI-Assistenten die Aufgabe im Fokus und lässt ihn sie auf Wunsch ändern (Checkliste, Titel, Notiz, Arbeitsmittel, neuer Eintrag als Aufgabe, für zwischendurch oder Idee), mit ID-Prüfung, Undo und Rückmeldung „KI“ (D50, D51).

## 2.8: Rahmen der be-spex-Familie
Status: in Arbeit
Ziel: Tasqlet folgt dem gemeinsamen Rahmen der Tray-Apps (D41, `../../kit/ROADMAP.md` K9); Maillet folgt mit denselben Regeln (`../Maillet/ROADMAP.md` P1, P2).
Voraussetzung: Kit `ui-v0.1.0` für die Bausteine

- [x] App-Symbol in der Kopfleiste, Werkzeuge Suche · Anheften · Einstellungen, Statusleiste statt der Hinweiszeile, Abschnittskopf „Danach“ über der Queue (2026-11-26).
- [x] „Öffnen als“ (Popover, Seitenleiste) und „Seite“ unter Allgemein, gilt für Tray-Klick, Taste und `--toggle`; Einstellungen im Rahmen von Maillet; Ausarbeitung wächst vom Rand zur Mitte (2026-11-26).
- [ ] **Statusleiste:** ein Klick auf den Zustand zeigt Details (Datenordner, letzte Speicherung).
- [ ] **Bausteine** auf die Klassen von `@bespex/ui` umstellen (Tabs, Karte, Zeile, Chip, Pille, Toast, Notice, runde Knöpfe); eigene Stile nur noch für Tasqlet-Eigenes.
- [ ] **Popover-Höhe** nach Inhalt in den Grenzen des Kits statt fest 680 px. Ob und wie, klärt der Praxistest.

Prüfung: Tasqlet und Maillet nacheinander öffnen; jeden Ablauf aus K9 einmal mit Tastatur und einmal mit Maus; Popover und Seitenleiste, Tray links und rechts, auf Cinnamon (X11) und einem Wayland-Desktop.

## 2.9: MCP liest alle Aufgaben und Ideen
Status: erledigt
Ergebnis: Ein Assistent listet, sucht und liest alle Einträge, auch erledigte (`list_tasks`, `read_tasks`); schreiben darf er weiter nur an #1 (D72).

## 2.10: Bedienkonzept, Core ohne Zwischendurch und Delegiert
Status: erledigt
Ergebnis: Der Core kennt nur noch Fokus, Ideen und Erledigt; alte Einträge stehen am Ende von „Danach“, auch wenn ein älteres Gerät sie sendet (D53).

## 2.11: Bedienkonzept, Oberfläche
Status: erledigt
Ergebnis: Reiter „Im Blick“ und „Ideen“, Begriffe, Symbole und Wege wie am Handy und in Maillet (D53).

## 2.12: Bedienkonzept, Doku, Release und Android
Status: in Arbeit (freigegeben 2026-12-13)
Ziel: Desktop 0.7.0 und Android bauen auf demselben Core.
Voraussetzung: 2.10, 2.11

- [x] Entscheidung D53 (Zwischendurch und Delegieren entfallen; ersetzt D5 für `@`, D32 und D33 in diesen Teilen, Teile von D18, D22, D44, D45, D48, D51), `KONZEPT.md`, `README.md`, Karte in `desktop/CLAUDE.md`; Hinweis am Click-Dummy, dass das Bedienkonzept vorgeht.
- [x] Tasqlet-Android T42 gleich nach dem Core-Commit: Zwischendurch und die Sonderfälle für Delegiertes aus `ffi` und Oberfläche, `tasqlet.rev` nachziehen (bis dahin baut Android lokal nicht, weil es `../Tasqlet-Desktop` als Pfad einbindet).
- [ ] Texte und Bilder auf der Webseite (`../../bespex.github.io`).
- [x] Release 0.7.0, nur auf ausdrücklichen Wunsch.

Prüfung: Desktop und Handy gleichen echte Daten ab und zeigen dieselben Einträge in derselben Reihenfolge unter denselben Namen.

## 2.13: Der Moment des Erledigens
Status: erledigt
Ziel: Das Abschließen ist zu spüren: eigener Moment, klare Meldungen, einladender letzter Haken (`desktop/docs/Review.md` R6, R7, R9, R10).
Voraussetzung: 2.11

- [x] Wortlaut der Meldungen nach R10, deutsch und englisch.
- [x] Letzter Haken: Der Knopf `✓` pulsiert einmal und bleibt gefüllt, die Fußleiste zeigt „Alle Schritte erledigt“ (R6).
- [x] Abfolge beim Erledigen mit Ruhe vor der nächsten Karte, jederzeit abzukürzen; grüner Punkt im Tray (R7).
- [x] Leerzustand mit mehr Raum; Regel zur Belohnung in `KONZEPT.md` §1.2 (R9).

Prüfung: In der Browser-Vorschau zu sehen, mit einem Tastendruck abzukürzen, mit reduzierter Bewegung ohne Gleiten und Puls.

## 2.14: Reste beim Abschluss
Status: erledigt
Ziel: Offene Schritte gehen beim Erledigen nicht verloren und halten es nicht auf (`desktop/docs/Review.md` R5).
Voraussetzung: 2.13

- [x] Core: `SplitRest(id)` mit Tests (Schritte werden kopiert, ohne offene Schritte geschieht nichts).
- [x] Meldung mit zweiter Aktion „2 Schritte offen: als neue Aufgabe“, zehn Sekunden; dieselbe Aktion am erledigten Treffer in der Suche; Tooltip am `✓`.

Prüfung: Ein Klick legt die Aufgabe mit genau den offenen Schritten ans Ende von „Danach“, zweimal Rückgängig stellt den alten Stand her.

## 2.15: Wartet, Zurückgestellt, Angefangen
Status: erledigt
Ziel: Die Übersicht der offenen Aufgaben ist vollständig und sagt, was hängt (`desktop/docs/Review.md` R1, R2, R4, R11).
Voraussetzung: 2.13; zusammen mit Tasqlet-Android T47, weil sich das Datenformat ändert

- [x] Vorab klären: Verliert ein Gerät mit älterem Stand die neuen Felder beim Schreiben? Falls ja, Vorgehen wie bei D53.
- [x] Core: `waiting_since`, `parked_at`, `started_at` mit Invarianten, Abgleich, Rückgängig und Tests.
- [x] „wartet“ an Karte und Zeile setzen und aufheben (R2).
- [x] Abschnitt „Zurückgestellt“ oben im Reiter „Ideen“, auch in Suche und CLI (R1).
- [x] Marke „angefangen“ als halb gefüllter Ring, ohne Hinweis (R4, Variante A).
- [x] Zahl an Tray und Reiter ohne Wartendes, Tooltip nennt es; die Zahl ist Auskunft, kein Ziel (R11).

Prüfung: Zwei Geräte zeigen nach dem Synchronisieren dieselben Kennzeichen; Wartendes zählt nicht; eine frisch erfasste Idee steht nie unter „Zurückgestellt“.

## 2.16: „Heute erledigt“
Status: erledigt
Ziel: Die Arbeit des Tages bleibt als leise Zahl sichtbar (`desktop/docs/Review.md` R8).
Voraussetzung: 2.13

- [x] Entscheidung in `desktop/docs/ENTSCHEIDUNGEN.md`, die D1 ergänzt: Bestätigung, keine Auswertung.
- [x] Zeile am Fuß von „Im Blick“, Klick öffnet das Erledigte in der Suche; Zahl im Leerzustand.

Prüfung: Die Zeile erscheint nach dem ersten Erledigen, zählt mit Rückgängig zurück und ist am nächsten Tag weg.

## 2.17: Ein Modell mit Android
Status: in Arbeit
Ziel: Aufgaben und Ideen wie am Handy (Tasqlet-Android A48), Layout und Navigation wie Maillet am Desktop (D61, D62).
Voraussetzung: 2.16

- [x] Core: Ideen mit eigener Reihenfolge (`ToFront`, `ToBack`, `IdeaLast`, `move_by` auch für Ideen).
- [x] Popover: beide Reiter mit Karte im Fokus und Liste dahinter; Verben als beschriftete Knöpfe auf der Karte, Schnellaktionen beim Überfahren, Tasten wie in Maillet.
- [x] Kaffeepause als eigene Ansicht (Tasse im Kopf, `Strg+P`); Starten, Wartet und „Zurückgestellt“ nicht mehr in der Oberfläche; Tray ohne Pause.
- [ ] Abnahme am Desktop, danach Release zusammen mit der Android-App.
- [~] Arbeitsbereich (`Strg+E`) ausbauen: alle Aufgaben und Ideen gleichzeitig sehen und bearbeiten; Inhalt nach `docs/INHALT.md` (D63). Click-Dummy abgestimmt (2026-12-17, D64), Bau in 2.18.

Prüfung: Eine am Handy umsortierte Idee steht am Desktop an derselben Stelle und umgekehrt; Fokus, Zurückstellen, Umwandeln und Erledigt wirken in beiden Reitern gleich; die Pause zeigt keine Aufgaben.

## 2.18: Inhalt: Beschreibung und Liste
Status: in Arbeit
Ziel: Beschreibung als Markdown und Liste (Checkliste oder Stichpunkte) wie in `docs/INHALT.md` und dem Dummy (D64), zuerst im Arbeitsbereich.
Voraussetzung: Core-Teil von INHALT (`markdown.rs`, `SetChecklist`)

- [x] Brücke: Snapshot mit `shown_title` und `preview` aus dem Core, Aktion `set_checklist`; „Danach“ zeigt die Vorschau des Core; Mock in `mock-markdown.ts`.
- [~] Arbeitsbereich: obere Leiste (Art, Stelle, ‹ ›, Gliederung, In Marq zeigen, Aktionen), Abschnitte Beschreibung, Liste, Arbeitsmittel als Felder, zwei Statuszeilen; Liste links mit drei Dichten, ohne Fokus und ohne Schnellaktionen. Gebaut bis auf „In Marq zeigen“ (`ElaborateView`, `ElabEditor`, `view.svelte.ts`). Eigenes Symbol und Name der Ansicht, Einstieg im Kopf neben dem Umschalter und an Karte und Zeilen (D66).
- [x] Beschreibung als Markdown-Editor mit leiser Hervorhebung, Listen fortsetzen, `Tab`, `/`-Menü, Einfügen als Markdown-Liste; schwebende Gliederung ab drei Überschriften.
- [x] Liste: Umschalter Liste ↔ Markdown, Speichern mit `set_checklist` und Meldung; Kopieren als Markdown.
- [~] „In Marq zeigen“ (statt „Öffnen mit …“, D65): gebaut (`desktop/src-tauri/src/marq.rs`, `desktop/src/lib/marq.svelte.ts`, Knopf in der oberen Leiste des Arbeitsbereichs). Erkennung über `marq --help` (enthält `--stdin`), einmal je Start; Kindprozess `marq --stdin --title …`, jede Änderung der Beschreibung als Dokument mit NUL; Eintrag schließen, anderer Eintrag, Beenden → stdin zu. Der Knopf schaltet: zweiter Klick schließt die Vorschau. Abnahme mit Marq 0.18 steht aus (noch nicht installiert).
- [x] Popover: drei Dichten für „Danach“ (ein Umschalter `DensitySwitch` für Popover und Arbeitsbereich), Karte mit Beschreibung als Textfeld und Liste mit Umschalter; Symbole der Ziele (◉, Danach, 💡).
- [x] Hinweis beim ersten Auftreten einer Konfliktkopie (INHALT 4.8): Snapshot trägt `conflict` aus dem Core, einmaliger Hinweis im Popover („Ansehen“ öffnet den Eintrag, „Verstanden“), Bestätigung je Gerät gemerkt; Marke „Konfliktkopie“ an der Beschreibung im Arbeitsbereich.

Prüfung: Eine Checkliste als Markdown umgestellt und zurück behält die IDs (Abgleich mit dem Handy zeigt keine Doppelten); Vorschau und Titel ohne Markdown-Zeichen in allen Listen; Bildschirmfotos der Vorschau gegen den Dummy.

## 3.1: `tasqlet capture`
Status: offen
Ziel: Markierten Text oder eine markierte URL mit einem Aufruf übernehmen.
Voraussetzung: keine

- [ ] Popover öffnen, dann Primary Selection lesen: Text in die Schnelleingabe, URL oder Pfad an die aktuelle Aufgabe (Konzept 3.2, 8).

Prüfung: funktioniert unter X11 und auf KDE und GNOME unter Wayland.

## 3.2: Globale Tastenkürzel
Status: in Arbeit
Ziel: Eine in den Einstellungen festgelegte Taste wirkt auf allen Testdesktops.
Voraussetzung: keine

- [x] X11 über `tauri-plugin-global-shortcut`, mit Aufnahme in den Einstellungen (D36).
- [ ] Wayland über das Portal *GlobalShortcuts* (`ashpd`); fällt beides aus, bleibt `--toggle`.

Prüfung: Die Taste wirkt auf allen drei Testdesktops oder zeigt, warum nicht.

## 3.3: Export, AUR, Flatpak
Status: offen
Ziel: Daten lassen sich exportieren, Tasqlet ist über AUR verfügbar, Flatpak ist entschieden.
Voraussetzung: keine

- [ ] `tasqlet export --markdown`.
- [ ] AUR-Paket (die gemeinsame AUR-Ablage der be-spex-Apps wird neu aufgesetzt).
- [ ] Flatpak-Machbarkeit (Tray, `xdg-open`) prüfen und entscheiden.

Prüfung: Export erzeugt lesbares Markdown, AUR-Paket installiert, Flatpak-Entscheidung steht in `desktop/docs/ENTSCHEIDUNGEN.md`.

## 3.4: Übergabe aus Maillet
Status: offen
Ziel: Eine Mail aus Maillet wird zur Aufgabe in Tasqlet (Konzept 10).
Voraussetzung: 2.5 (CLI)

- [x] Maillet: *Weitergeben* › *Als Aufgabe* ruft `tasqlet add "<Betreff>" --link mid:<Message-ID>` auf (dort P23, T177 und T178). HatRack spielt vorerst keine Rolle.
- [x] T89 Mail aus Maillet als Arbeitsmittel lesbar zeigen

Prüfung: Eine Mail aus Maillet erscheint als Aufgabe mit Betreff als Titel und der Mail als Chip; ein Klick öffnet sie in Maillet.

## 3.5: Verbinden mit Daylet, Maillet und Spex
Status: in Arbeit
Ziel: Aufgaben kennen den Termin oder die Mail, zu der sie gehören (`../../kit/docs/ZUSAMMENSPIEL.md`).
Voraussetzung: 2.17 und 2.18 abgenommen, Kit K10

- [x] T92 Auf den gemeinsamen Baustein `bespex-spexlet` umstellen
- [ ] T90 Werkzeuge für die Geschwister: `draft`, `open`, `links`, `undo`
- [ ] T91 Zeile *Gehört dazu* und Sprung zu Mail und Termin

Prüfung: Eine Vorbereitung aus Daylet wird Aufgabe, der Sprung geht in beide Richtungen; ohne die anderen Apps sieht Tasqlet aus wie vorher.

## E1: Grundlagen

Status: erledigt

Ergebnis: Konzept, Entscheidungen und Click-Dummy stehen; die Anbieterliste liegt mit Schema, Prüfung und CI im öffentlichen Repository `Data` (A15).

## E2: Machbarkeitstest

Status: erledigt

Ergebnis: A1 bestätigt (A18, A30): Core, UniFFI, HTTPS, Verschlüsselung und Ordner über `content://` laufen im Emulator und auf einem Pixel 6.

## E3: Core-Abgleich

Status: erledigt

Ergebnis: Abgleich in `tasqlet-sync` und `tasqlet_core::sync` (A19 bis A22): Änderungen aus dem Vergleich, Zusammenführen mit Mengen gleichzeitiger Werte, verschlüsselte Pakete mit Snapshots; ein `proptest` mit zwei Geräten über einen verschlüsselten Ordner konvergiert.

## E4: S3 und Anbieterliste

Status: erledigt

Ergebnis: S3-Anbieter, Verbindungstest und Anbieterliste in `tasqlet-sync` (A23 bis A25), geprüft gegen SeaweedFS in der CI und gegen Backblaze B2; B2 steht in der Liste auf `tested: true` (A26).

## E5: Desktop einrichten

Status: erledigt

Ergebnis: Am Desktop lässt sich der Abgleich einrichten (A27), er läuft im Hintergrund und beim Öffnen des Popovers (A28), Stand und Fehler sind in Einstellungen, Tray und Popover sichtbar, ein weiteres Gerät koppelt per QR-Code (A29); zwei Desktop-Instanzen gleichen über einen gemeinsamen Ordner ohne Verlust oder Doppelte ab.

## E6: Android-App, erster Stand

Status: in Arbeit

Ziel: Auf dem Handy alles sehen, die aktuelle Aufgabe bearbeiten, abhaken, neue Aufgaben und Ideen anlegen, abgeglichen mit dem Desktop.

Voraussetzung: E5

- [x] T22 Android-Projekt (Gradle, Compose) mit eingebundenem Core
- [x] T33 Machbarkeitstest auf einem echten arm64-Handy wiederholen
- [x] T23 Ansicht „Aufgaben“ (Fokus-Karte, Danach mit Wischen, Zwischendurch)
- [x] T24 Bearbeiten einer Aufgabe (Titel, Checkliste, Notiz, Arbeitsmittel, Verschieben, Löschen)
- [x] T25 Eingabe „Neu“ als Vollbild mit vier Zielen
- [x] T26 Ansichten „Ideen“ und „Suche“ (nur offene Einträge, A12)
- [x] T27 Einrichtung und Kopplung in der App, Schlüssel im Android-Keystore
- [x] T28 Auslöser des Abgleichs auf dem Handy (beim Öffnen, nach Änderung, Wischen zum Aktualisieren)

Prüfung: Eine Aufgabe am Handy angelegt und abgehakt erscheint am Desktop und umgekehrt; zwei gleichzeitig geänderte Notizen ergeben eine Konfliktkopie statt Datenverlust; die Bedienung mit dem Daumen ist im Alltag angenehm (Abnahme durch den Nutzer).

## E7: WebDAV

Status: offen

Ziel: Nextcloud und andere WebDAV-Server als Speicher.

Voraussetzung: E4

- [ ] T29 WebDAV-Anbieter

Prüfung: Abgleich läuft gegen Nextcloud und einen zweiten Server.

## E8: Dropbox

Status: offen

Ziel: Dropbox als Speicher für Nutzer, die schon dort sind (auf Wunsch).

Voraussetzung: E4, Freigabe durch den Nutzer

- [ ] T30 Dropbox-Anbieter (auf Wunsch)

Prüfung: Abgleich über den App-Ordner, Änderungen kommen per Long-Poll an.

## E9: Review gegen die Ziele

Status: in Arbeit

Ziel: Erledigen, Warten und Zurückstellen sehen aus und wirken wie am Desktop (`desktop/docs/Review.md`).

Voraussetzung: Tasqlet 2.13 bis 2.16, je Aufgabe der entsprechende Schritt

- [~] T45 Moment des Erledigens und Wortlaut der Meldungen wie am Desktop
- [x] T46 Reste beim Abschluss
- [x] T47 Kennzeichen „wartet“, „Zurückgestellt“ und „angefangen“
- [x] T48 „Heute erledigt“ als Zahl

Prüfung: Eine am Desktop als wartend gekennzeichnete Aufgabe sieht am Handy gleich aus und umgekehrt; Erledigen fühlt sich auf beiden gleich an.

## E10: Neue Bedienung

Status: erledigt

Ziel: Aufgaben und Ideen gleich bedienen: Kachel im Fokus, Liste wie in Maillet, geöffneter Eintrag wie eine Mail, Neu als Formular, Kaffeepause (A48).

Voraussetzung: E6

- [x] T49 Ideen mit eigener Reihenfolge im Core (Tasqlet D61), Brücke mit In den Fokus nehmen, Zurückstellen, Neu als Formular und Zeitpunkt der letzten Änderung
- [x] T50 Kachel, Liste, geöffneter Eintrag, Neu und Kaffeepause auf dem Handy
- [x] T51 Abnahme am Handy (2026-12-17, Pixel 6; Tasse im Kopf auf die Höhe des Titels gehoben; Verschieben der Liste und kleinere Schrift kommen mit E11)

Prüfung: Am Handy durchgespielt: Fokus, Zurückstellen, Umwandeln (auch im geöffneten Eintrag), Wischen, langes Drücken, Neu mit beiden Zielen, Pause; eine am Handy umsortierte Idee kommt am Desktop an, ohne dass dort etwas anders aussieht.

## E11: Inhalt: Beschreibung und Liste

Status: in Arbeit

Ziel: Beschreibung und Liste wie in `docs/INHALT.md` 3.4 und Tasqlet 2.18, nach dem Handy-Dummy (`.scratch/click-dummy-inhalt/handy.html`, nur lokal) mit den Abweichungen aus A50.

Voraussetzung: E10, Tasqlet 2.18 (Core `markdown.rs`, `SetChecklist`)

- [x] T52 Brücke: Punkte verschieben, angezeigter Titel, Vorschauzeilen und Konfliktmarke aus dem Core, je mit Test
- [x] T53 Detailseite: Reihenfolge Beschreibung, Liste, Arbeitsmittel; Beschreibung als Markdown-Textfeld, Enter setzt eine Liste fort
- [x] T54 Liste: Kästchen bei Aufgaben, • bei Ideen (abgehakt durchgestrichen, dort nicht abhakbar), umbenennen, löschen mit Rückgängig, anlegen, verschieben mit langem Drücken und Ziehen; enge Zeilen
- [x] T55 Listen und Kachel: Titel und Vorschau aus dem Core, drei Dichten wie am Desktop
- [x] T56 Konfliktkopie: einmaliger Hinweis, Marke an der Beschreibung
- [ ] T57 Abnahme am Handy, zusammen mit der Abnahme von Tasqlet 2.18

Prüfung: Am Desktop eine Checkliste als Markdown geändert und zurück: am Handy keine doppelten Punkte; am Handy verschobene Punkte stehen am Desktop an derselben Stelle; Titel und Vorschau überall ohne Markdown-Zeichen.

## Später

### Android

- Erledigtes auf dem Handy sehen und durchsuchen.
- Widget, Reihenfolge ändern, „Gerät sperren“ mit neuem Schlüssel.
- Eigener Mikrofonknopf mit Android-Spracherkennung, falls die Diktiertaste der Tastatur nicht reicht.
