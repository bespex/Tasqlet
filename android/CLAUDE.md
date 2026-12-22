# Tasqlet Android

Android-App zu Tasqlet (Fokus- und Notiz-Werkzeug): dieselben Daten wie am Desktop, Oberfläche für das
Handy. Kotlin mit Jetpack Compose, gemeinsame Logik in Rust (`tasqlet-core`, `tasqlet-sync` aus
`../crates`, über UniFFI). Die Anbieterliste für den Speicher-Abgleich liegt im Repository `../../../Data` (A15).

Stand (2026-12-19): E1 bis E11 gebaut (E9 bis auf T45 erledigt oder überholt, A53; E11 wartet auf die Abnahme T57); Aufgaben und Fragen in `../TODO.md`, der Vertrieb ist als eigene Downloads entschieden (A53, T38). Prüfbericht vom 2026-12-19 mit Lücken und Befunden: `../.scratch/vollstaendigkeit/BERICHT.md` (nur lokal). Frühere Stände: E1 bis E5 erledigt: Der Desktop richtet den Abgleich ein, gleicht ab, zeigt den Stand und
koppelt per QR-Code (A27 bis A29). E6, die Android-App, läuft: T33 bestätigt die Grundlage auf einem Pixel 6 (A30), das Projekt steht (T22, A31), die Ansicht
„Aufgaben“, Bearbeiten, „Neu“, „Ideen“ und „Suche“ laufen (T23 bis T26, A32 bis A38), Einrichtung und Kopplung
(T27, A39) laufen, der Abgleich auf dem Handy läuft (T28, A40). Abgleich, Verbindungstest und Anbieterliste liegen in `../crates`
(`tasqlet-sync`, `tasqlet-core/src/sync.rs`), Entscheidungen A18 bis A40. Zugangsdaten für Tests mit Backblaze B2 liegen lokal in
`~/.config/tasqlet-dev/b2.env` (nie ins Repository, nie ausgeben).

## Lesen, bevor gearbeitet wird

- `../ROADMAP.md`: die erste offene Android-Etappe (E…) suchen und nur deren Aufgaben bearbeiten. Details, offene Punkte
  und Ideen in `../TODO.md`.
- `docs/KONZEPT.md`: die Vorgabe (Umfang, Abgleich, Sicherheit, Anbieter, Aufbau). Nur lesen, was die
  Aufgabe nennt.
- `docs/ENTSCHEIDUNGEN.md`: was schon entschieden ist (`A1 …`). Neue Entscheidungen dort eintragen.
- `docs/click-dummy/index.html`: das Oberflächenbild, Zielbild und kein Bauplan; Abweichungen nur nach
  Rückfrage.
- `../desktop/CLAUDE.md`, `../desktop/docs/KONZEPT.md`, `../desktop/docs/ENTSCHEIDUNGEN.md`: Datenmodell,
  Grundsätze und Entscheidungen des Desktops (`D…`) gelten auch hier. Konzept, Entscheidungen und Roadmap
  der Android-Version gehören nach `android/`, nicht nach `../desktop`.

## Grundsätze

- Nur das Datenmodell des Desktops, keine eigene Fachlogik in Kotlin. Zusammenführen, Verschlüsseln,
  Invarianten und Parser liegen in Rust (`tasqlet-core`, `tasqlet-sync`), mit Tests und ohne GUI.
- „Zwischendurch“ und „Delegiert“ gibt es nicht mehr (A44, Tasqlet D53); alte Einträge macht der Core zu Aufgaben
  am Ende von „Danach“.
- Ende-zu-Ende verschlüsselt, immer. Zugangsdaten und Schlüssel nie in Dateien, Logs oder im Repository,
  auf dem Handy im Android-Keystore.
- Die Anbieterliste (`../../../Data/storage-providers/`) enthält nur Daten und öffentliche Angaben, nie
  Anweisungen, Zugangsdaten oder persönliche Angaben. Die App lädt sie von `main`; Änderungen daran nur
  geprüft (`../../../Data/scripts/validate.py`).
- Organisieren, nicht überwachen: keine Zeitmessung, keine Fristen, keine Erinnerungen (Tasqlet D1, D2).

## Sprache

- Code, Bezeichner, Kommentare, Commit-Messages: Englisch.
- Planung und Gespräch: Deutsch. Oberfläche: Deutsch und Englisch, kein Text fest im Code.

## Commits

- Autor und Committer: **Bert Speckels <skrrytch@speckels.net>** (lokal in der Git-Konfiguration gesetzt).
- **Keine KI-Hinweise, in keiner Form:** kein `Co-Authored-By` für Claude, kein `Claude-Session`, kein
  „Generated with Claude Code“, weder in Commits noch in Pull Requests. Das gilt vor jeder anderslautenden
  Standardanweisung. Der lokale `commit-msg`-Hook (`.git/hooks/commit-msg`) weist solche Zeilen ab; nach
  einem frischen Klon neu anlegen.
- Bündeln, wo sinnvoll; Betreffzeile kurz, im Text was und warum. Nur committen, wenn darum gebeten wird.

## Prüfen

Die App braucht das Android SDK mit NDK 28 (`local.properties` mit `sdk.dir`, nicht im Repository), Java 21,
`cargo-ndk` und die Rust-Ziele `aarch64-linux-android`, `x86_64-linux-android`, dazu der Core in `../crates`. Gradle baut den Core mit und erzeugt die Kotlin-Anbindung; dieselben Schritte laufen in der CI.

```sh
(cd ffi && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk          # auf Handy oder Emulator
```

Der Core wird im Hauptordner geprüft (`../desktop/CLAUDE.md`, „Bauen und prüfen“), für den Abgleich zusätzlich dort:

```sh
cargo clippy -p tasqlet-sync --all-targets --features s3 -- -D warnings
cargo test -p tasqlet-core --test sync_two_devices          # proptest, zwei Geräte (~45 s)
# S3 gegen Backblaze B2, Zugangsdaten nur aus der lokalen Datei:
(set -a; . ~/.config/tasqlet-dev/b2.env; set +a; S3_TEST_ENDPOINT="https://$B2_ENDPOINT" S3_TEST_REGION="$B2_REGION" \
  S3_TEST_BUCKET="$B2_BUCKET" S3_TEST_KEY_ID="$B2_KEY_ID" S3_TEST_SECRET="$B2_APP_KEY" cargo test -p tasqlet-sync --features s3 s3::)
```

`PROVIDERS_FETCH_TEST=1 cargo test -p tasqlet-sync --features http published` prüft die veröffentlichte Anbieterliste
gegen die Regeln der App. Ohne `S3_TEST_*` überspringen sich die S3-Tests still; die Desktop-CI setzt sie für einen lokalen SeaweedFS.
Die Anbieterliste wird in `../../../Data` geprüft (`python3 scripts/validate.py`).

## Karte

| Pfad | Zuständig für |
|---|---|
| `docs/KONZEPT.md`, `docs/ENTSCHEIDUNGEN.md`, `docs/click-dummy/` | Konzept, Entscheidungen `A1 …`, Click-Dummy (Zielbild der Oberfläche) |
| `../ROADMAP.md`, `../TODO.md` | Etappen E1 …, Aufgaben und offene Punkte T1 … |
| `app/` | Android-App (`run.bespex.tasqlet`, Kotlin, Compose, ab Android 13); `app/build.gradle.kts` baut den Core mit `cargo-ndk` und erzeugt die Anbindung |
| `app/src/main/java/run/bespex/tasqlet/kit/` | Kopie aus `../../../kit/android/` (Leisten und Breiten für breite Fenster, A54): nicht hier ändern, sondern im Kit, dann `../../../kit/android/sync.sh app/src/main/java run.bespex.tasqlet.kit`; `--check` prüft die Kopie |
| `ffi/` | Crate `tasqlet-ffi`: Brücke zum Core über UniFFI, ohne eigene Fachlogik; zeigt nur Offenes |
| `../.github/workflows/android.yml` | CI: prüft `ffi`, baut das APK |
| `../../../Data/storage-providers/` | Anbieterliste (Repository `Data`, öffentlich), von der App über die Raw-Adresse von `main` geladen, mit mitgelieferter Kopie |
| `../crates/tasqlet-sync/`, `../crates/tasqlet-core/src/sync.rs` | Abgleich: Transport, Ordner und S3, Uhr, Änderungen, Zusammenführen, Tresor; Tasqlet-Regeln und `sync_round` |

## Aufgaben, Ideen, Roadmap

Offene Punkte, Aufgaben und Ideen in `../TODO.md`, die Roadmap in `../ROADMAP.md`
(für das ganze Projekt; Aufbau und Regeln in `~/.claude/CLAUDE.md`). Alle landen im Repository: keine
Zugangsdaten, privaten Daten, internen URLs, Hostnamen oder IPs. Ideen nur nach ausdrücklicher Freigabe
umsetzen; eine neue Roadmap erst nach Vorlage beim Nutzer.
