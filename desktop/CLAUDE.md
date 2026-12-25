# Tasqlet

Persönliches Fokus- und Notiz-Werkzeug im Linux-Tray: einfach erfassen, schnell überblicken, kurze
Wege zu den Arbeitsmitteln. Tauri 2 (Rust, `src-tauri/`), Domäne in `../crates/tasqlet-core/`, Frontend
Svelte 5 + TypeScript (`src/`). Stand: Phase 0 und Schritte 1.1–1.10, 2.1 bis 2.5, schlanke Einstellungen, Release 0.2.0 und 0.3.0 (Rahmen der Familie, Popover oder Seitenleiste, D41, D42) fertig, 2.7 (MCP für die Aufgabe im Fokus) fertig, 2.6 Themenwahl über das Kit gebaut, Alltagstest läuft, gemeinsames Bedienkonzept (2.10, 2.11, D53) gebaut, Review umgesetzt (2.13 bis 2.16), Release 0.7.0, neues Logo (D59) in 0.7.1, Inhalt von Aufgaben und Ideen (2.18) in 0.8.0, MCP liest alle Einträge in 0.9.0, aus 2.12 ist die Webseite offen, bei 1.4 steht die Abnahme am Desktop noch aus.

## Lesen, bevor gearbeitet wird

- `../ROADMAP.md`: den ersten offenen Desktop-Schritt (Zahlen, nicht E…) suchen und nur diesen bearbeiten; Vorgehen unter
  „So läuft jeder Schritt“ unten. Offene Fragen, kleinere Aufgaben und Ideen in `../TODO.md`.
- `docs/KONZEPT.md`: die Vorgabe. Nur die Abschnitte lesen, die der Schritt nennt.
- `docs/click-dummy/`: das Zielbild. Es ist Vorlage, kein Bauplan. Abweichungen nur nach Rückfrage.
  Begriffe und Wege gibt das gemeinsame Bedienkonzept vor (`../../../kit/docs/bedienkonzept/KONZEPT.md`, D53), es geht dem Dummy vor.
- `docs/ENTSCHEIDUNGEN.md`: was schon entschieden ist. Neue Entscheidungen dort eintragen.
- `docs/archiv/`: Entwurf und Review, nur zur Nachvollziehbarkeit, nicht maßgeblich.


## So läuft jeder Schritt

1. **Klären.** Ist etwas im Konzept offen oder widerspricht der Dummy dem Konzept: kurz nachfragen,
   bevor gebaut wird. Abweichungen vom Dummy nur nach Rückfrage.
2. **Core zuerst.** Domänenlogik kommt in `tasqlet-core`, mit Tests, ohne GUI. Die Funktionen im Dummy
   (`start`, `finish`, `toNext`, `moveBy`, `setState`, `delegate`) zeigen das erwartete Verhalten.
3. **Dann die Oberfläche.** Sie bekommt Daten nur über `src/backend.ts`. Jede Funktion dort hat einen
   Mock, damit die Ansicht in der Browser-Vorschau (`npm run dev`) ohne Tauri läuft (wie CodeDeck).
4. **Prüfen.** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `npm run check`,
   `npm test`. Bei Oberfläche zusätzlich ein Screenshot der Vorschau und der Vergleich mit dem Dummy.
5. **Abschließen.** Abnahme des Schritts vorführen, den Schritt in `../ROADMAP.md` abhaken. Neue
   Erkenntnisse als Entscheidung in `docs/ENTSCHEIDUNGEN.md` festhalten, bei Bedarf `KONZEPT.md` anpassen.

Vorlagen aus den Geschwisterprojekten nutzen, statt neu zu erfinden: `../../Maillet/desktop` (Tray mit `ksni`,
Popover-Positionierung, Packaging), `../../../CodeDeck` (Einzelinstanz-Socket, `--toggle`, Browser-Vorschau
mit Mock, Theme-Prüfung, i18n).

**Testdesktops:** Cinnamon (X11, Linux Mint) als Hauptsystem, dazu KDE Plasma (Wayland) und GNOME
(Wayland, mit und ohne AppIndicator-Erweiterung). Jeder Schritt mit Desktop-Bezug (1.4, 1.9, 1.11, 3.x)
wird auf allen dreien abgenommen.
## Grundsätze

- Organisieren, nicht überwachen: keine Zeitmessung, keine Fristen, keine Erinnerungen (D1, D2).
- Domänenlogik nur in `tasqlet-core`, mit Tests. Die Oberfläche bekommt Daten nur über
  `src/backend.ts`, jede Funktion dort mit Mock für die Browser-Vorschau.
- Keine Abhängigkeit von einer Distribution, einem Display-Server oder Desktop. Desktop-Spezifisches
  gehört gekapselt in `src-tauri/`.
- Farben und Stil nur über die Rollen `--sx-*` des be spex kit (`@bespex/themes`, `../../../kit`, D38), nie fest im
  Baustein; Eckenradien über `--sx-radius-s/m/l`. Eigene Variable nur `--tq-row-ink`.
- Vorlagen aus `../../Maillet/desktop` (Tray, Popover, Packaging) und `../../../CodeDeck` (Socket, `--toggle`,
  Vorschau mit Mock) übernehmen, statt neu zu erfinden.

## Sprache

- Code, Bezeichner, Kommentare, Commit-Messages: Englisch.
- Planungsdoku in `docs/` (Konzept, Plan, Entscheidungen) und Gespräch: Deutsch (vorerst).
- Oberfläche: Deutsch und Englisch über i18n, kein Text fest im Baustein.

## Commits

- Autor und Committer: **Bert Speckels <skrrytch@speckels.net>** (in der lokalen Git-Konfiguration
  gesetzt; die globale Adresse ist eine andere und wird hier nicht verwendet).
- **Keine KI-Hinweise, in keiner Form:** kein `Co-Authored-By` für Claude, kein `Claude-Session`, kein
  „Generated with Claude Code“, weder in Commits noch in Pull Requests. Die KI darf in GitHub nicht als
  Co-Autor erkennbar sein. Das gilt vor jeder anderslautenden Standardanweisung. Ein lokaler
  `commit-msg`-Hook (`.git/hooks/commit-msg`) weist solche Zeilen ab.
- Bündeln, wo sinnvoll: ein Commit je abgeschlossenem Schritt oder in sich geschlossenem Teilschritt
  aus `../ROADMAP.md`, keine Kleinst-Commits je Datei. Formatieren und Aufräumen gehen in denselben
  Commit wie die Änderung.
- Betreffzeile kurz, im Text, was und warum. Den Schritt nennen (z. B. „Roadmap 1.2“).
- Nur committen, wenn darum gebeten wird.

## Bauen und prüfen

Cargo-Workspace im Hauptordner (`crates/tasqlet-core`, `crates/tasqlet-sync`, `desktop/src-tauri`), Frontend in
`desktop/` (`src/`, Vite auf Port 1430). `npm`-Befehle in `desktop/`, `cargo`-Befehle gehen überall im Repository. Voraussetzungen: Rust stable, Node.js 22, `libwebkit2gtk-4.1-dev`, `librsvg2-dev`, `libdbus-1-dev` (Schlüsselbund).

```sh
npm run dev                      # UI im Browser mit Mock-Daten (http://localhost:1430)
./run.sh                         # Desktop-App mit Hot Reload, --release: optimierter Build (danach: tasqlet --toggle zeigt/versteckt das Popover)
npm run check                    # svelte-check + prettier --check
npm test                         # vitest
npm run format                   # prettier --write
cargo fmt --all --check
mkdir -p dist && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Dieselben Schritte laufen in der CI (`../.github/workflows/desktop.yml`, gemeinsame Schritte in `bespex/.github`). Vor einem Commit müssen alle grün sein.

Ein lauffähiges Release-Binary nur über `npm run tauri build` (bzw. `-- --no-bundle`). Ein reines
`cargo build --release` bettet das Frontend nicht ein und lädt stattdessen den Dev-Server (leeres Fenster).
Datenordner: `~/.local/share/tasqlet`, Konfiguration: `~/.config/tasqlet`; für Entwicklung und Tests mit
`TASQLET_DATA_DIR` und `TASQLET_CONFIG_DIR` umlenken.
Die Versionen von `tauri` (Cargo) und `@tauri-apps/api` (npm) müssen in Major/Minor übereinstimmen.

Release (D35): Version in `src-tauri/tauri.conf.json`, `package.json` (mit `npm install`, damit
`package-lock.json` folgt) und `../Cargo.toml` gleich setzen, `release-notes/<Version>.md` schreiben,
committen, dann Tag `v<Version>` pushen. `../.github/workflows/release.yml` baut `.deb` und signiertes AppImage,
veröffentlicht das GitHub-Release und stößt das APT-Repository `bespex/apt` an (dort `repos.json`).
Tag und Push nur auf ausdrücklichen Wunsch.
Keine Testfenster auf dem Desktop des Nutzers öffnen, ohne es vorher anzukündigen; Oberfläche lieber in der
Browser-Vorschau prüfen.

## Karte

| Pfad | Zuständig für |
|---|---|
| `../crates/tasqlet-core/src/model.rs` | Typen `Item`, `State`, `Resource`, `ChecklistItem`, `NewItem`, `Target` |
| `../crates/tasqlet-core/src/store.rs` | `Store`: Übergänge (`Action`), Invarianten (`check_invariants`) |
| `../crates/tasqlet-core/src/session.rs` | `Session`: Store mit Undo-Verlauf (50 Schritte) |
| `../crates/tasqlet-core/src/storage/` | `Storage` (Laden, Speichern in zwei Phasen, Archiv je Jahr, `.bak`), `Saver` (300 ms gebündelt), Tagessicherung `backups/` (D69), Kopie des Archivs vor dem Löschen (D78), `watch` (Änderungen von außen), `migrate` (`schema`) |
| `../crates/tasqlet-core/src/legacy.rs` | Frühere Zustände (`intermezzo`, `delegated`) aus Dateien und von älteren Geräten als Aufgaben am Ende des Fokus (D53); muss bleiben, solange ältere Geräte synchronisieren |
| `../crates/tasqlet-core/src/quick.rs` | Schnelleingabe-Parser (`!Datum`, Links und Pfade) |
| `../crates/tasqlet-core/src/jira.rs` | Jira-Projekte aus Links lernen, Keys verlinken, vergessen (`~/.config/tasqlet/jira.json`) |
| `../crates/tasqlet-core/src/resources.rs` | Arbeitsmittel erkennen, Smart-Labels, Rang mit fester `Alt+n`-Ziffer |
| `../crates/tasqlet-core/tests/crash.rs` | Abnahme 1.2: `kill -9` mitten im Schreiben, Daten bleiben ladbar und vollständig |
| `../crates/tasqlet-core/tests/invariants.rs` | `proptest`: beliebige Aktionsfolgen halten alle Invarianten |
| `../crates/tasqlet-core/tests/sync_two_devices.rs` | `proptest`: zwei Geräte, beliebige Aktionen und Abgleiche über einen verschlüsselten Ordner, am Ende gleicher, gültiger, stabiler Stand |
| `../crates/tasqlet-core/src/search.rs` | Volltextsuche über alle Einträge (`find` für beide Apps, `search`, `recently_done`), Rang je Fundstelle |
| `../crates/tasqlet-core/src/cleanup.rs`, `src-tauri/src/cleanup.rs`, `src/lib/ui/CleanupCard.svelte` | Altes Erledigtes löschen: Grenzen, Zählen (D78) |
| `../crates/tasqlet-core/src/cli.rs`, `src-tauri/src/cli.rs` | Kommandozeile `add`/`open`/`current`/`list`: Argumente und Ausführung im Core; Hülle führt sie in der App (Socket) oder direkt auf den Dateien aus |
| `../crates/tasqlet-core/src/ai.rs` | Werkzeuge für KI-Assistenten (MCP, D50): ändern nur an der Aufgabe im Fokus, ID-Prüfung, je Aufruf ein Undo-Schritt, Beschreibungen und Schemas, Prompt `review_task` |
| `../crates/tasqlet-core/src/ai_read.rs` | Lesen aller Einträge für KI-Assistenten (D72): `list_tasks` als flache Zeilen, `read_tasks` ganz |
| `src-tauri/src/ai.rs` | Werkzeuge für Geschwister (am Socket: `tools`, `call`) und Assistenten (`tasqlet mcp`, Server aus `bespex-spexlet` im Kit); Aufruf über den Socket der App oder direkt auf den Dateien, Ereignis `ai-changed` |
| `../crates/tasqlet-sync/` | Abgleich ohne Server für Tasqlet auf Android (Konzept und Roadmap in `../android/`): `Transport` mit Namensregeln (`Key`), Ordner-Anbieter, `conformance::check` für jeden Anbieter; Uhr (`hlc`), flaches Datenmodell (`doc`), `SyncState` (`sync-state.json`) mit Änderungen aus dem Vergleich, Zusammenführen von Bündeln mit Mengen gleichzeitiger Werte (`merge`, `Policy`), Verschlüsselung (`crypto`), Tresor mit Paketen, Snapshots, Bestätigungen und Verdichten (`vault`), S3-Anbieter mit eigener SigV4-Signatur hinter dem Merkmal `s3` (`s3`, Tests gegen echten Dienst über `S3_TEST_*`), Verbindungstest der Einrichtung (`probe`), Anbieterliste aus dem Repository `Data` mit Prüfung, Zwischenspeicher und mitgelieferter Kopie `providers/v1/providers.json` (`providers`, Abruf hinter dem Merkmal `http`; die Kopie vor einem Release aus `Data` erneuern), Einrichtung eines Geräts: `sync.json` ohne Geheimnisse, Geräte-ID, Passphrase-Vorschlag aus der EFF-Wortliste (`words/`), Tresor anlegen oder beitreten (`setup`), Kopplungscode für ein weiteres Gerät mit strenger Prüfung beim Lesen (`pairing`, A29); kennt keine Aufgaben |
| `../crates/tasqlet-core/src/sync.rs` | `Store` als flaches Dokument für den Abgleich (`doc_of`), Regeln für Gleichzeitiges (`TasqletPolicy`), Zusammenführen mit Neuberechnung der Invarianten (`merge_into`), eine Abgleichsrunde (`sync_round`, in Schritten `Round`: senden und holen, zusammenführen ohne Speicherzugriff, Rest senden; Beitritt mit leerem Zustand nach A17) |
| `../crates/tasqlet-core/src/overview.rs` | Stand auf einen Blick (Modus, Zahl, aktuelle und nächste Aufgabe) für das Tray |
| `src-tauri/src/lib.rs` | Start (Einzelinstanz, `--toggle`), Tauri-Builder, Commands (`schema_version`, `snapshot`) |
| `src-tauri/src/act.rs` | Befehl `act`: Änderungen an einem Eintrag (Karte) als `Action` an den Core |
| `../crates/tasqlet-core/src/settings.rs`, `src-tauri/src/prefs.rs`, `autostart.rs` | `settings.json` (Sprache, Popover-Position, Fensterform und Seite, `appearance`), Befehle der Einstellungen, Autostart-Eintrag |
| `src-tauri/src/hotkey.rs`, `src/lib/keys.ts` | Globale Taste zum Ein-/Ausblenden (X11, D36); Tastenkombinationen aufnehmen und anzeigen |
| `src-tauri/src/open.rs` | Befehle `open_resource`, `open_all`: `xdg-open`, `used_at` setzen (D30) |
| `src-tauri/src/marq.rs`, `src/lib/marq.svelte.ts` | „In Marq zeigen“ (D65): Marq erkennen (`marq --help`), Vorschau als Kindprozess `marq --stdin`, Beschreibung je Änderung mit NUL über stdin, Ereignis `marq-closed` |
| `src-tauri/src/search.rs` | Befehl `search` (Treffer im Snapshot-Format) |
| `src-tauri/src/capture.rs` | Befehle `parse_quick`, `capture`, `undo` für die Schnelleingabe |
| `src-tauri/src/data.rs` | `Session` der App, Speichern im Hintergrund, Neuladen bei Änderung von außen, Ereignis `store-changed` |
| `src-tauri/src/tray.rs` | Tray (`ksni`): Symbol mit Zahl, Punkt, Tasse und Warnmarke bei fehlgeschlagenem Abgleich; Tooltip; Menü |
| `src-tauri/src/sync_setup.rs`, `src/lib/ui/SyncView.svelte`, `src/lib/sync.ts` | Bereich „Synchronisieren“ der Einstellungen (Tasqlet-Android T19): Anbieterliste, bestätigter Endpunkt, Verbindungstest, Passphrase, Kopplung per QR-Code (`sync_pair`, `qrcode`); Geheimnisse im Schlüsselbund (`keyring`, Secret Service), Meldungen je Fehlerart |
| `src-tauri/src/sync_run.rs` | Abgleich im Hintergrund (Tasqlet-Android T34): eigener Thread, Runde kurz nach jeder Änderung, beim Öffnen des Popovers (höchstens alle 30 s), alle 5 Minuten, beim Start und nach der Einrichtung; Neubeitritt bei fehlenden Paketen; Stand für die Statusanzeige im Bereich „Synchronisieren“ (`sync_activity` mit Einträgen mit Konfliktkopie, `sync_now`, Ereignis `sync-activity`) |
| `src-tauri/src/settings_window.rs` | Einstellungen als eigenes Fenster (`?view=settings`, D40): öffnen (`open_settings`, Tray-Menü), `is_open` hält das Popover offen, beim Schließen `popover::refocus` |
| `src-tauri/src/popover.rs` | Popover oder Seitenleiste (D41) zeigen/verstecken, Position am Symbol (X11), in der Ecke oder am Rand, Schließen bei Fokusverlust, Anheften |
| `src-tauri/src/instance.rs` | Einzelinstanz über `bespex-spexlet`: Sperre und Socket `$XDG_RUNTIME_DIR/bespex/tasqlet.sock` (eigener Datenordner: eigener Socket), Befehle der CLI mit Antwort. Nimmt auch die Sperre der Fassungen bis 0.9 in `$XDG_RUNTIME_DIR/tasqlet/`, damit nie zwei auf denselben Daten arbeiten |
| `src-tauri/src/platform.rs` | X11 oder Wayland, Fenster aktivieren (`x11rb`), Tray-Host vorhanden? |
| `src-tauri/src/i18n.rs` | Texte der Hülle (Tray) auf Deutsch und Englisch |
| `src-tauri/tauri.conf.json` | Fenster `popover` (700 px wie Maillet, rahmenlos, D39), Bundle `.deb`/AppImage, Identifier `run.bespex.tasqlet` |
| `src-tauri/tasqlet.desktop`, `../.github/workflows/release.yml`, `release-notes/` | Vorlage des Menüeintrags; Release bei Tag `v*`; Text je Version |
| `src-tauri/icons/icon.svg` | Quelle der App-Symbole (`npx tauri icon src-tauri/icons/icon.svg -o src-tauri/icons`) |
| `src/lib/backend.ts` | alle Aufrufe an Rust, mit Mock (`inTauri`, `mock`) |
| `src/lib/types.ts`, `src/lib/mock-data.ts` | Datenmodell aus Sicht der UI, Beispieldaten aus dem Dummy |
| `src/app.css` | bindet `@bespex/themes/sx.css` ein (Rollen `--sx-*`, Zonen `.sx-emphasis` und `.sx-chrome`), Basis-Stile |
| `src/lib/ui/Tabs.svelte`, `Logo.svelte` | Kopf (D54): Logo aus dem Kit öffnet die Suche, Umschalter Im Blick/Ideen in der Mitte, Einstellungen und Anheften rechts |
| `src/lib/places.ts` | Symbol und Name je Ort (Im Blick, Im Fokus, Danach, Ideen, Erledigt; D45, D53) |
| `src/lib/theme.ts` | Erscheinungsbild: Vorgabe (Leitstand), angebotene Achsen, `appearanceOf`, `applyAppearance` |
| `src/lib/i18n.ts`, `src/lib/i18n.de.ts` | `t("English text")`, deutsches Wörterbuch |
| `src/lib/toast.svelte.ts`, `src/lib/ai.ts`, `src/lib/ui/` | Rückmeldung mit „Rückgängig“ (Marke „KI“ für Änderungen des Assistenten); Bausteine: Tabs, Chip, Row, Section, Notice, Toast |
| `src/lib/ui/WorkCard.svelte` | Karte im Fokus (#1 der Aufgaben oder Ideen, D62): Arbeitsmittel, Checkliste, Notiz, Verben als beschriftete Knöpfe am Fuß |
| `src/lib/ui/SearchView.svelte`, `Mark.svelte`, `src/lib/mock-search.ts` | Suchansicht mit Markierung; vereinfachte Suche nur für die Vorschau |
| `src/lib/ui/PauseView.svelte` | Kaffeepause als eigene Ansicht (D62) |
| `src/lib/ui/ElaborateView.svelte`, `ElabEditor.svelte` | Ausarbeitung: breites Fenster, links Listen, rechts Editor (`Strg+E`) |
| `src/lib/ui/SettingsView.svelte` | Einstellungen in Reitern (Allgemein, Theme mit `<sx-appearance>`, Jira-Projekte), als Fenster (D40), in der Vorschau im Popover |
| `src/lib/ui/Queue.svelte`, `src/lib/queue.ts` | Liste #2 … n der Aufgaben oder Ideen: Tasten wie in Maillet, Schnellaktionen, Sortieren per Zeiger am Griff, reine Hilfen dazu |
| `src/lib/ui/QuickEntry.svelte`, `src/lib/mock-quick.ts` | Schnelleingabe mit Live-Erkennung und drei Tasten; vereinfachter Parser nur für die Vorschau |
| `src/Gallery.svelte` | Bausteinseite, `http://localhost:1430/#bausteine` |

## Aufgaben, Ideen, Roadmap

Offene Punkte, Aufgaben und Ideen stehen in `../TODO.md`, die Roadmap in `../ROADMAP.md`, beide für das ganze Projekt (Aufbau und Regeln in `~/.claude/CLAUDE.md`). Beide landen im Git-Repository: keine Zugangsdaten, privaten Daten, internen URLs, Hostnamen oder IPs. Ideen nur nach ausdrücklicher Freigabe umsetzen.
