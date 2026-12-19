# TODO

<!-- Nächste Kennungen: T72, I4. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen und notwendige Abklärungen -->
(zurzeit keine)

## Aufgaben

- [~] T45 Moment des Erledigens und Wortlaut der Meldungen wie am Desktop
  - Warum: Beim Erledigen soll sich das Handy so anfühlen wie der Desktop (Abfolge, letzter Haken, Texte). Die übrigen Teile von E9 (offene Schritte als neue Aufgabe, „Heute erledigt“, Kennzeichen) sind gebaut oder durch A48 überholt und entfallen (A53).
  - Fertig, wenn: Abfolge, letzter Haken und Meldungstexte am Handy denen des Desktops entsprechen (Satz für Satz verglichen) und der Impuls `CONFIRM` nur beim Erledigen einer Aufgabe kommt; mit der Abnahme am Handy.
  - Siehe: ../desktop/docs/Review.md, R6, R7, R9 und R10
- [ ] T29 WebDAV-Anbieter
  - Warum: Nextcloud und Hetzner Storage Box; Eigenheiten der Server bei `PROPFIND` beachten.
  - Fertig, wenn: läuft gegen Nextcloud und mindestens einen zweiten Server; Anbieterliste um die Art `webdav` erweitert.
- [ ] T30 Dropbox-Anbieter (auf Wunsch)
  - Warum: Komfortweg für Nutzer, die schon dort sind; Long-Poll für schnelle Änderungen.
  - Fertig, wenn: OAuth2 mit PKCE, nur App-Ordner, Änderungsmeldung per Long-Poll.
- [ ] T60 Beschädigte `sync-state.json`: anhalten, Knopf „Neu beitreten“
  - Warum: Eine fehlende Datei führt zum Neubeitritt (A17), eine unlesbare hält den Abgleich dauerhaft an, ohne Ausweg. Entschieden 2026-12-19: nicht ungefragt neu beitreten, weil lokal Ungesendetes verloren gehen kann.
  - Fertig, wenn: die Meldung am Handy und am Desktop sagt, was los ist; ein Knopf „Neu beitreten“ in den Einstellungen sichert die Datei als `.broken`, fragt nach und tritt dann neu bei.
- [ ] T38 Eigene Downloads: Signatur und Veröffentlichung der Android-App
  - Warum: Entschieden 2026-12-19 (A53): erst eigene Downloads, F-Droid später. Play Protect stufte die mit Debug-Schlüssel signierte Test-App als „HARMFUL“ ein (A30).
  - Fertig, wenn: ein eigener, dauerhafter Release-Schlüssel signiert das APK (Schlüssel und Passwörter nie im Repository, nur als Geheimnisse der CI), das APK hängt an einem GitHub-Release mit eigenem Tag-Präfix (`android-v<Version>`; `v<Version>` gehört dem Desktop), die Anleitung zum Installieren steht in der README.
  - Zu klären beim Bauen: wo der Schlüssel gesichert liegt (Verlust heißt: neue App-Kennung).
- [ ] T61 Release-Build der App
  - Warum: Es gibt nur das Debug-Build; `versionCode = 1` und `versionName` stehen fest in `app/build.gradle.kts`.
  - Fertig, wenn: ein signiertes Release mit R8 aus der CI kommt, die Versionsnummer aus einer Stelle stammt und der Schlüssel nicht im Repository liegt.
  - Voraussetzung: T38 (Schlüssel und Weg der Veröffentlichung).
- [ ] T62 Kopplung ohne Kamera
  - Warum: Wer die Kamera ablehnt, sieht nur einen Text und kommt nicht weiter (`QrScanner.kt`).
  - Fertig, wenn: man erneut fragen, die App-Einstellungen öffnen oder den Code als Text einfügen kann.
- [ ] T63 Beschädigte Daten am Handy zurückholen
  - Warum: Der Desktop bietet die vorige Fassung an, das Handy zeigt nur den Fehlertext; während des Ladens ist der Bildschirm leer.
  - Fertig, wenn: die Brücke `restore_backup` und die Tagessicherungen (A51) anbietet, der Fehlerbildschirm „Erneut“ und „Vorige Fassung“ hat und beim Laden etwas zu sehen ist.
- [ ] T64 Gerät vergessen, Anleitung für ein verlorenes Gerät
  - Warum: Pakete werden nur bis zur kleinsten Bestätigung aller Geräte gelöscht (`tasqlet-sync/src/vault.rs`, `compact`); ein stillgelegtes Gerät hält das Aufräumen für immer an. Ein verlorenes Gerät behält Tresorschlüssel und Zugang.
  - Fertig, wenn: „Gerät vergessen“ Bestätigung und Pakete eines Geräts löscht (Desktop und Handy) und die Doku sagt, was bei Verlust zu tun ist (neuer Tresor, neuer Zugang zum Speicher).
- [ ] T65 Abgleichrunde und Einrichtung in den Core ziehen
  - Warum: Runde, Verbindungstest und Zuordnung der Fehler stehen fast gleich in `desktop/src-tauri/src/sync_run.rs`, `sync_setup.rs` und `ffi/src/sync.rs`; „Tresor gibt es schon“ wird am Text erkannt (`msg.contains("vault already")`).
  - Fertig, wenn: beide Hüllen eine Funktion des Core aufrufen und der Fehler einen eigenen Typ hat.
- [ ] T66 Schlankere Bibliothek, ein Stand der Abhängigkeiten
  - Warum: `tasqlet-core` bringt KI, CLI, Jira, Einstellungen und die Dateiüberwachung (`notify`) mit aufs Handy; `ffi` hat ein eigenes `Cargo.lock`, das schon vom Workspace abweicht. `panic = "abort"` beendet die App bei jedem Fehler im Rust-Teil.
  - Fertig, wenn: die Desktop-Module hinter einem Merkmal liegen, die CI abweichende Fassungen von Krypto und TLS meldet und entschieden ist, ob `panic = "abort"` bleibt.
- [ ] T67 Suche nicht auf dem Hauptthread
  - Warum: `TasksModel.search` ruft den Core bei jedem Tastendruck direkt und kann auf ein laufendes Speichern warten.
- [ ] T68 Bedienhilfen am Handy
  - [ ] Tippflächen unter 48 dp vergrößern (Kästchen 22 dp, Entfernen 36 und 40 dp, Dichteschalter, Tasse).
  - [ ] Wischen und langes Drücken einmal erklären (`swipe_hint` gibt es, wird nicht benutzt).
  - [ ] „Neu“ fragt, bevor getippter Text verworfen wird.
  - [ ] Entwürfe von „Schritt hinzufügen“ und neuem Link überleben das Drehen (`rememberSaveable`).
  - [ ] Verhalten bei großer Schrift und im Querformat prüfen.
- [ ] T69 Aufräumen
  - [ ] 34 unbenutzte Texte in beiden Sprachen (etwa `set_waiting`, `capture_help`, `done_today`).
  - [ ] Unbenutzte Funktionen der Brücke (`start`, `set_waiting`, `unpark`, `capture`), `Overview.on_break`.
  - [ ] Feste Texte: englische Fehlertexte aus `SafFolder.kt` in der deutschen Oberfläche, „TASQLET“ in `DetailScreen.kt`.
  - [ ] `CLAUDE.md` (Stand, Verweise auf `tasqlet.rev` und `IDEAS.md`) und `docs/KONZEPT.md` an A48 bis A51 angleichen.
- [ ] T70 Tests für die Kotlin-Seite
  - Warum: `app/src/test` gibt es nicht; `TasksModel` und `SyncModel` (Auslöser, Fehlerzuordnung) sind ungeprüft.
- [ ] T71 Wachstum des Abgleichs begrenzen
  - Warum: Gelöschtes bleibt für immer im Abgleichzustand und in jedem Snapshot; eine vorgehende Uhr gewinnt jeden Konflikt und zieht die anderen mit (`hlc.rs`, ohne Grenze). Beides wächst oder stört langsam, aber ohne Ende.
  - Fertig, wenn: alte Löschmarken nach einer Frist entfallen und eine Uhr weit in der Zukunft abgelehnt wird.

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->
- I1 Eigenes Icon je Aufgabe
  - Ein Feld im Datenmodell statt des Emojis am Titelanfang (A33): wählbar am Desktop und am Handy,
    angezeigt in der Plakette der Zeile, beim Abgleich wie die übrigen Felder zusammengeführt.
- I2 „Teilen → Tasqlet“ vorziehen
  - Steht in der Roadmap unter „Später“. Am Handy ist Teilen der natürliche Weg, einen Link oder Text festzuhalten, und der Aufwand ist klein.
- I3 Anzeige von Version und Datenstand in den Einstellungen
  - Version der App und Zeitpunkt des letzten Abgleichs an einer Stelle; hilft bei jeder Fehlersuche.
