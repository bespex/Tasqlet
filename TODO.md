# TODO

<!-- Nächste Kennungen: T102, I4. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen, notwendige Abklärungen -->
(zurzeit keine)

## Aufgaben

### Beide Apps

- [ ] T60 Beschädigte `sync-state.json`: anhalten, Knopf „Neu beitreten“
  - Warum: Eine fehlende Datei führt zum Neubeitritt (A17), eine unlesbare hält den Abgleich dauerhaft an, ohne Ausweg. Entschieden 2026-12-19: nicht ungefragt neu beitreten, weil lokal Ungesendetes verloren gehen kann.
  - Fertig, wenn: die Meldung am Handy und am Desktop sagt, was los ist; ein Knopf „Neu beitreten“ in den Einstellungen sichert die Datei als `.broken`, fragt nach und tritt dann neu bei.
- [ ] T64 Gerät vergessen, Anleitung für ein verlorenes Gerät
  - Warum: Pakete werden nur bis zur kleinsten Bestätigung aller Geräte gelöscht (`crates/tasqlet-sync/src/vault.rs`, `compact`); ein stillgelegtes Gerät hält das Aufräumen für immer an. Ein verlorenes Gerät behält Tresorschlüssel und Zugang.
  - Fertig, wenn: „Gerät vergessen“ Bestätigung und Pakete eines Geräts löscht (Desktop und Handy) und die Doku sagt, was bei Verlust zu tun ist (neuer Tresor, neuer Zugang zum Speicher).
- [ ] T65 Abgleichrunde und Einrichtung in den Core ziehen
  - Warum: Runde, Verbindungstest und Zuordnung der Fehler stehen fast gleich in `desktop/src-tauri/src/sync_run.rs`, `sync_setup.rs` und `android/ffi/src/sync.rs`; „Tresor gibt es schon“ wird am Text erkannt (`msg.contains("vault already")`).
  - Fertig, wenn: beide Hüllen eine Funktion des Core aufrufen und der Fehler einen eigenen Typ hat.
- [ ] T71 Wachstum des Abgleichs begrenzen
  - Warum: Gelöschtes bleibt für immer im Abgleichzustand und in jedem Snapshot; eine vorgehende Uhr gewinnt jeden Konflikt und zieht die anderen mit (`hlc.rs`, ohne Grenze). Beides wächst oder stört langsam, aber ohne Ende.
  - Fertig, wenn: alte Löschmarken nach einer Frist entfallen und eine Uhr weit in der Zukunft abgelehnt wird.

- [ ] T98 READMEs berichtigen
  - Warum: `android/README.md` sagt „There is no app yet“; der Abgleich zwischen Desktop und Handy kommt in den Beschreibungen zu kurz.
  - Fertig, wenn: beide READMEs den gebauten Stand nennen, mit dem Abgleich.

### Desktop

- [ ] T96 Mindestens drei folgende Aufgaben bleiben sichtbar
  - Warum: Eine lange Karte im Fokus schiebt „Danach“ aus dem Fenster; dann fehlt der Blick auf das, was kommt.
  - Fertig, wenn: unter der Karte immer die nächsten drei Aufgaben zu sehen sind (oder alle, wenn es weniger sind) und die Karte in sich scrollt.
- [ ] T73 Gemeinsames Bedienkonzept mit Maillet und Android nachziehen: geplant als 2.10 bis 2.12 in `ROADMAP.md` (freigegeben 2026-12-13).
- [ ] T74 Zustandsmarken im Tray-Symbol (Zahl-Pille, Zustandspunkt) mit Maillets Maßen vergleichen und angleichen, falls sie abweichen (Regeln in `../../kit/docs/GESTALTUNG.md` §8).
- [ ] T75 Erster Start: einmaliger Hinweis mit Angebot des Autostarts und Verweis auf eine Tastenübersicht in den Einstellungen (Entscheidung 2026-12-19, `desktop/docs/KONZEPT.md` §8 verspricht das Angebot). Nur beim ersten Start, danach nie wieder; die Bestätigung wird je Gerät gemerkt wie beim Hinweis auf die Konfliktkopie.
- [ ] T76 Sicherung zurückholen und exportieren: Auswahl der Tagessicherungen (`backups/`, D69) in den Einstellungen, dazu `tasqlet export --markdown` (Roadmap 3.3).
- [ ] T77 Erledigtes bearbeiten und löschen: Die Suche bietet nur „Wieder öffnen“; der Arbeitsbereich kann Erledigtes zeigen (`ElaborateView.svelte`), hat aber keinen Einstieg.
- [ ] T78 Arbeitsmittel umbenennen (das Feld `label` gibt es, eine Aktion dafür nicht).
- [ ] T79 Neuer Eintrag aus dem Arbeitsbereich: Er verdeckt Kopf und Schnelleingabe. Hinweise (Ladefehler, Konfliktkopie, „Abgleich fehlgeschlagen“) dürfen darunter nicht verschwinden.
- [ ] T80 Version und Datenordner in den Einstellungen zeigen (zusammen mit den Details der Statusleiste aus Roadmap 2.8).
- [ ] T81 Fehlertexte: `String(e)` erscheint an 13 Stellen unübersetzt (etwa `App.svelte`, `SettingsView.svelte`, `SyncView.svelte`); die Konfliktmarke „--- Konflikt vom …“ steht fest deutsch im Core und so in englischen Texten.
- [ ] T82 Tastenwege: Taste für „Erledigt“ an der Karte, Pfeiltasten durch die Treffer der Suche, `Alt+Bild↑/↓` über beide Listen; Ordnerauswahl statt getipptem Pfad beim Abgleich.
- [ ] T83 Bedienhilfen: Griffe zum Ziehen mit Rolle, Menü „…“ der Arbeitsmittel mit Pfeiltasten und ohne Schließen beim Verlassen, Meldungen anhaltbar, „×“ in den Einstellungen mit Namen.
- [ ] T84 Aufräumen: 32 unbenutzte Texte in `i18n.de.ts`, unbenutzte Aktionen der Brücke (`pause`, `resume`, `set_waiting`, `unpark`, `to_next`, `brainstorm`); Sortieren per Zeiger steht dreimal da (`Queue`, `ListSection`, `ElabEditor`), Speichern der Beschreibung zweimal (`WorkCard`, `ElabEditor`).
- [ ] T85 Mock und Bausteinseite aus dem ausgelieferten Bundle nehmen: `main.ts` lädt `Gallery` fest, `backend.ts` alle Mocks, `SearchView` nutzt `searchTerms` aus `mock-search`.
- [ ] T86 Tests für Komponenten und Tastatur (Reihenfolge von `Esc`, Fokus, Tasten der Liste); bisher prüft `vitest` nur Logik, zum Teil gegen den Mock.
- [ ] T87 `desktop/docs/KONZEPT.md` an D53 und D62 angleichen (Bereit, Wartet, Zurückgestellt, Pause im Tray stehen noch drin).
- [ ] T90 Werkzeuge für die Geschwister: `draft`, `open`, `links`, `undo`
  - Fertig, wenn: Daylet, Maillet und Spex eine Aufgabe vorausfüllen, zeigen, zurücknehmen und fragen können, was auf eine Adresse verweist; `tasqlet://item/<ID>` öffnet den Eintrag.
  - Siehe: ../../kit/docs/ZUSAMMENSPIEL.md §4.2
- [ ] T91 Zeile *Gehört dazu* und Sprung zu Mail und Termin
  - Fertig, wenn: verbundene Termine und Mails an Karte und Arbeitsbereich stehen, ein Klick hinspringt und ein fehlendes Ziel verständlich benannt ist. Keine Frist und keine Erinnerung aus dem Termin.
- [ ] T100 Einstellungen als Unterseite im Panel statt eigenem Fenster
  - Warum: Ein Weg in allen Apps. Das Fenster mit Navigation links zeigt keinen Stand und wird bei jedem Öffnen neu aufgebaut.
  - Fertig, wenn: `settings_window.rs` gelöscht ist: Regler, `Strg+,` und Tray-Menü öffnen die Übersicht im Panel; Bereiche Verbindungen (bisher „Abgleich“), Jira-Projekte, Darstellung und Fenster & Start (beide aus „Allgemein“), Über & Diagnose; `keep_open` ersetzt die Sonderregel für das zweite Fenster; D40 ist abgelöst und die Doku nachgezogen.
  - Hinweis: `SettingsView` läuft in der Vorschau schon im Panel. Übersicht, Zeile und Seitenwechsel aus `../Weathlet/desktop/src/lib/settings/` als eigene Dateien übernehmen.
  - [ ] Ort von „Alte Einträge löschen“ beim Umbau prüfen
  - [ ] Danach am Handy: Übersicht einführen, Reihenfolge und Namen angleichen (Schritt 6)
  - Siehe: ../../kit/docs/bedienkonzept/EINSTELLUNGEN.md (Schritt 3)

### Android

- [ ] T97 Reihenfolge am Handy ändern
  - Warum: Am Desktop lässt sich „Danach“ und jede Ideenliste umsortieren, am Handy geht nur „In den Fokus“.
  - Fertig, wenn: das Menü eines Eintrags „Nach oben“ und „Nach unten“ bietet, für Aufgaben und Ideen.
- [ ] T99 Mail-Link am Handy beim Namen nennen
  - Warum: Ein Link `mid:` vom Desktop lässt sich am Handy meist nicht öffnen; die Meldung sagt nicht, warum.
  - Fertig, wenn: das Handy sagt, dass die Mail am Desktop liegt.
- [~] T45 Moment des Erledigens und Wortlaut der Meldungen wie am Desktop
  - Warum: Beim Erledigen soll sich das Handy so anfühlen wie der Desktop (Abfolge, letzter Haken, Texte). Die übrigen Teile von E9 (offene Schritte als neue Aufgabe, „Heute erledigt“, Kennzeichen) sind gebaut oder durch A48 überholt und entfallen (A53).
  - Fertig, wenn: Abfolge, letzter Haken und Meldungstexte am Handy denen des Desktops entsprechen (Satz für Satz verglichen) und der Impuls `CONFIRM` nur beim Erledigen einer Aufgabe kommt; mit der Abnahme am Handy.
  - Siehe: desktop/docs/Review.md, R6, R7, R9 und R10
- [ ] T72 Teilen-Ziel am Handy abnehmen (A55)
  - Fertig, wenn: Teilen aus Browser und Notiz-App als neue Aufgabe, neue Idee und zu einem vorhandenen Eintrag läuft, bei geschlossener und offener App, und man danach wieder in der teilenden App ist.
- [ ] T88 Schnellaktion „Neu“ am Handy abnehmen (A56)
  - Fertig, wenn: langes Drücken auf das App-Symbol „Neu“ anbietet und das Formular öffnet, bei geschlossener und offener App; schon getippter Text bleibt stehen.
- [ ] T29 WebDAV-Anbieter
  - Warum: Nextcloud und Hetzner Storage Box; Eigenheiten der Server bei `PROPFIND` beachten.
  - Fertig, wenn: läuft gegen Nextcloud und mindestens einen zweiten Server; Anbieterliste um die Art `webdav` erweitert.
- [ ] T30 Dropbox-Anbieter (auf Wunsch)
  - Warum: Komfortweg für Nutzer, die schon dort sind; Long-Poll für schnelle Änderungen.
  - Fertig, wenn: OAuth2 mit PKCE, nur App-Ordner, Änderungsmeldung per Long-Poll.
- [ ] T38 Eigene Downloads: Signatur und Veröffentlichung der Android-App
  - Warum: Entschieden 2026-12-19 (A53): erst eigene Downloads, F-Droid später. Play Protect stufte die mit Debug-Schlüssel signierte Test-App als „HARMFUL“ ein (A30).
  - Fertig, wenn: ein eigener, dauerhafter Release-Schlüssel signiert das APK (Schlüssel und Passwörter nie im Repository, nur als Geheimnisse der CI), das APK hängt an einem GitHub-Release mit eigenem Tag-Präfix (`android-v<Version>`; `v<Version>` gehört dem Desktop), die Anleitung zum Installieren steht in der README.
  - Zu klären beim Bauen: wo der Schlüssel gesichert liegt (Verlust heißt: neue App-Kennung).
- [ ] T61 Release-Build der App
  - Warum: Es gibt nur das Debug-Build; `versionCode = 1` und `versionName` stehen fest in `android/app/build.gradle.kts`.
  - Fertig, wenn: ein signiertes Release mit R8 aus der CI kommt, die Versionsnummer aus einer Stelle stammt und der Schlüssel nicht im Repository liegt.
  - Voraussetzung: T38 (Schlüssel und Weg der Veröffentlichung).
- [ ] T63 Beschädigte Daten am Handy zurückholen
  - Warum: Der Desktop bietet die vorige Fassung an, das Handy zeigt nur den Fehlertext; während des Ladens ist der Bildschirm leer.
  - Fertig, wenn: die Brücke `restore_backup` und die Tagessicherungen (A51) anbietet, der Fehlerbildschirm „Erneut“ und „Vorige Fassung“ hat und beim Laden etwas zu sehen ist.
- [ ] T66 Schlankere Bibliothek, ein Stand der Abhängigkeiten
  - Warum: `tasqlet-core` bringt KI, CLI, Jira, Einstellungen und die Dateiüberwachung (`notify`) mit aufs Handy; `ffi` hat ein eigenes `Cargo.lock`, das schon vom Workspace abweicht. `panic = "abort"` beendet die App bei jedem Fehler im Rust-Teil.
  - Fertig, wenn: die Desktop-Module hinter einem Merkmal liegen, die CI abweichende Fassungen von Krypto und TLS meldet und entschieden ist, ob `panic = "abort"` bleibt.
- [ ] T67 Suche nicht auf dem Hauptthread
  - Warum: `TasksModel.search` ruft den Core bei jedem Tastendruck direkt und kann auf ein laufendes Speichern warten.
- [ ] T68 Bedienhilfen am Handy
  - [ ] Tippflächen unter 48 dp vergrößern (Kästchen 22 dp, Entfernen 36 und 40 dp, Dichteschalter, Tasse).
  - [ ] Wischen und langes Drücken einmal erklären (`swipe_hint` gibt es, wird nicht benutzt).
  - [ ] Entwürfe von „Schritt hinzufügen“ und neuem Link überleben das Drehen (`rememberSaveable`).
  - [ ] Verhalten bei großer Schrift und im Querformat prüfen.
- [ ] T69 Aufräumen
  - [ ] 34 unbenutzte Texte in beiden Sprachen (etwa `set_waiting`, `capture_help`, `done_today`).
  - [ ] Unbenutzte Funktionen der Brücke (`start`, `set_waiting`, `unpark`), `Overview.on_break`.
  - [ ] Feste Texte: englische Fehlertexte aus `SafFolder.kt` in der deutschen Oberfläche, „TASQLET“ in `DetailScreen.kt`.
  - [ ] `android/CLAUDE.md` (Stand, Verweis auf `tasqlet.rev`) und `android/docs/KONZEPT.md` an A48 bis A51 angleichen.
- [ ] T70 Tests für die Kotlin-Seite
  - Warum: `android/app/src/test` gibt es nicht; `TasksModel` und `SyncModel` (Auslöser, Fehlerzuordnung) sind ungeprüft.

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->

### Android

- I1 Eigenes Icon je Aufgabe
  - Ein Feld im Datenmodell statt des Emojis am Titelanfang (A33): wählbar am Desktop und am Handy,
    angezeigt in der Plakette der Zeile, beim Abgleich wie die übrigen Felder zusammengeführt.
- I3 Anzeige von Version und Datenstand in den Einstellungen
  - Version der App und Zeitpunkt des letzten Abgleichs an einer Stelle; hilft bei jeder Fehlersuche.
