# ROADMAP: Tasqlet bis MVP 3

<!-- Status: [ ] offen, [~] in Arbeit, [x] erledigt. Etappen in Reihenfolge der Umsetzung. -->

Ziel: Tasqlet ist ein alltagstaugliches Fokus- und Notiz-Werkzeug im Linux-Tray mit drei Geschwindigkeiten, Delegation, Themen und Linux-Feinschliff (Vorgabe `docs/KONZEPT.md`, Zielbild `docs/click-dummy/`).
Stand: 2026-11-27

Arbeitsweise je Schritt und Testdesktops stehen in `CLAUDE.md`. Entscheidungen (D…) in `docs/ENTSCHEIDUNGEN.md`.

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
- [~] Eine Woche im Alltag nutzen, Befunde in `docs/ENTSCHEIDUNGEN.md` und als Schritte hier (in Arbeit: erster Befund D36 umgesetzt, Alltagstest läuft).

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
Ziel: Farbthema und Stil kommen aus dem be spex kit (`../kit`, D38) und sind in den Einstellungen wählbar.
Voraussetzung: Kit K1–K4

- [x] Auswahl des Kits (`<sx-appearance>`) im Abschnitt „Erscheinungsbild“, wirkt sofort, gespeichert als `appearance` in `settings.json`; Vorgabe Leitstand (Fjord, Leisten abgesetzt, Aufgabe betont); Achsen `shape`, `structure`, `chrome`, `emphasis`.
- [ ] Abnahme am Desktop.
- [ ] Eigene Theme-Dateien der Nutzer in `~/.config/tasqlet/themes/`, geprüft mit `check` des Kits und mit Hinweis abgelehnt, wenn sie die Prüfung verfehlen (hängt an der Kit-Idee „Eigene Themen der Nutzer“).

Prüfung: Die Auswahl wechselt Thema und Stil sofort und behält sie nach einem Neustart; die Bausteinseite (`#bausteine`) ist in jeder Kombination lesbar; ein absichtlich schlechtes eigenes Thema wird abgelehnt.

## 2.7: MCP-Server für KI-Assistenten
Status: offen
Ziel: Ein KI-Assistent liest und ergänzt Tasqlet, sichtbar und rückgängig zu machen.
Voraussetzung: 2.5 (Socket)

- [ ] Unterbefehl `tasqlet mcp` (stdio, `rmcp`), spricht über den Socket mit der laufenden App, sonst direkt mit der Datei.
- [ ] Werkzeuge und Prompt wie in `KONZEPT.md` 3.3: Lesen und Ergänzen, nicht übernehmen, erledigen, umsortieren oder löschen.
- [ ] Änderungen der KI laufen durch dieselbe `Session` (Undo) und erscheinen im Popover als Rückmeldung mit Kennzeichen „KI“ und „Rückgängig“.
- [ ] Kurze Anleitung im README: Eintrag für Claude Code (`claude mcp add tasqlet -- tasqlet mcp`) und Claude Desktop.

Prüfung: Ein KI-Assistent liest die aktuelle Aufgabe, zerlegt sie in Schritte und schreibt einen Befund in die Notiz; alles erscheint sofort im Popover und lässt sich rückgängig machen.

## 2.8: Rahmen der be-spex-Familie
Status: in Arbeit
Ziel: Tasqlet folgt dem gemeinsamen Rahmen der Tray-Apps (D41, `../kit/ROADMAP.md` K9); Maillet folgt mit denselben Regeln (`../Maillet/ROADMAP.md` P1, P2).
Voraussetzung: Kit `ui-v0.1.0` für die Bausteine

- [x] App-Symbol in der Kopfleiste, Werkzeuge Suche · Anheften · Einstellungen, Statusleiste statt der Hinweiszeile, Abschnittskopf „Danach“ über der Queue (2026-11-26).
- [x] „Öffnen als“ (Popover, Seitenleiste) und „Seite“ unter Allgemein, gilt für Tray-Klick, Taste und `--toggle`; Einstellungen im Rahmen von Maillet; Ausarbeitung wächst vom Rand zur Mitte (2026-11-26).
- [ ] **Statusleiste:** ein Klick auf den Zustand zeigt Details (Datenordner, letzte Speicherung).
- [ ] **Bausteine** auf die Klassen von `@bespex/ui` umstellen (Tabs, Karte, Zeile, Chip, Pille, Toast, Notice, runde Knöpfe); eigene Stile nur noch für Tasqlet-Eigenes.
- [ ] **Popover-Höhe** nach Inhalt in den Grenzen des Kits statt fest 680 px. Ob und wie, klärt der Praxistest.

Prüfung: Tasqlet und Maillet nacheinander öffnen; jeden Ablauf aus K9 einmal mit Tastatur und einmal mit Maus; Popover und Seitenleiste, Tray links und rechts, auf Cinnamon (X11) und einem Wayland-Desktop.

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
- [ ] AUR-Paket (`../aur`).
- [ ] Flatpak-Machbarkeit (Tray, `xdg-open`) prüfen und entscheiden.

Prüfung: Export erzeugt lesbares Markdown, AUR-Paket installiert, Flatpak-Entscheidung steht in `docs/ENTSCHEIDUNGEN.md`.

## 3.4: Übergabe aus Maillet
Status: offen
Ziel: Eine Mail aus Maillet wird zur Aufgabe in Tasqlet (Konzept 10).
Voraussetzung: 2.5 (CLI), Kit K7 (`docs/interop.md`)

- [ ] Maillet: „An Tasqlet“ ruft `tasqlet add "<Betreff>" --link <eml>` auf (Änderung in `../Maillet`). HatRack spielt vorerst keine Rolle.

Prüfung: Eine Mail aus Maillet erscheint als Aufgabe mit Betreff als Titel und der Mail als Chip.
