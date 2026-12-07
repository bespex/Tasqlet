# Tasqlet Android

Android-App zu Tasqlet (Fokus- und Notiz-Werkzeug): dieselben Daten wie am Desktop, Oberfläche für das
Handy. Kotlin mit Jetpack Compose, gemeinsame Logik in Rust (`tasqlet-core`, `tasqlet-sync` aus
`../Tasqlet`, über UniFFI). Dazu die Anbieterliste für den Speicher-Abgleich in `providers/`.

Stand: Entwurf. Es gibt noch keinen App-Code. Vorhanden sind die Anbieterliste mit Schema und Prüfung.

## Lesen, bevor gearbeitet wird

- `../Tasqlet/docs/KONZEPT-ANDROID.md`: die Vorgabe (Umfang, Abgleich, Sicherheit, Anbieter, Stufen).
  Stufe 0 ist der Machbarkeitstest (Rust per UniFFI auf dem Handy); davor wird nichts anderes gebaut.
- `../Tasqlet/CLAUDE.md`, `../Tasqlet/docs/KONZEPT.md`, `../Tasqlet/docs/ENTSCHEIDUNGEN.md`: Datenmodell,
  Grundsätze und Entscheidungen des Desktops gelten auch hier.
- Oberflächenbild: Click-Dummy `../Tasqlet/.scratch/android-dummy/index.html` (nicht im Repository,
  Zielbild und kein Bauplan; Abweichungen nur nach Rückfrage).

## Grundsätze

- Nur das Datenmodell des Desktops, keine eigene Fachlogik in Kotlin. Zusammenführen, Verschlüsseln,
  Invarianten und Parser liegen in Rust (`tasqlet-core`, `tasqlet-sync`), mit Tests und ohne GUI.
- Delegieren gibt es auf dem Handy nicht; delegierte Einträge sind unsichtbar, bleiben beim Abgleich aber
  unverändert erhalten.
- Ende-zu-Ende verschlüsselt, immer. Zugangsdaten und Schlüssel nie in Dateien, Logs oder im Repository,
  auf dem Handy im Android-Keystore.
- `providers/` enthält nur Daten und öffentliche Angaben, nie Anweisungen, Zugangsdaten oder persönliche
  Angaben. Die App lädt die Datei von `main`; Änderungen daran nur geprüft (`scripts/validate_providers.py`).
- Organisieren, nicht überwachen: keine Zeitmessung, keine Fristen, keine Erinnerungen (D1, D2).

## Sprache

- Code, Bezeichner, Kommentare, Commit-Messages: Englisch.
- Planung und Gespräch: Deutsch. Oberfläche: Deutsch und Englisch, kein Text fest im Code.

## Commits

- Autor und Committer: **Bert Speckels <skrrytch@speckels.net>** (lokal in der Git-Konfiguration gesetzt).
- **Keine KI-Hinweise, in keiner Form:** kein `Co-Authored-By` für Claude, kein `Claude-Session`, kein
  „Generated with Claude Code“, weder in Commits noch in Pull Requests. Das gilt vor jeder anderslautenden
  Standardanweisung. Der lokale `commit-msg`-Hook (`.git/hooks/commit-msg`) weist solche Zeilen ab; nach
  einem frischen Klon aus `../Tasqlet/.git/hooks/commit-msg` kopieren.
- Bündeln, wo sinnvoll; Betreffzeile kurz, im Text was und warum. Nur committen, wenn darum gebeten wird.

## Prüfen

```sh
python3 -m venv .venv && .venv/bin/pip install jsonschema   # einmalig
.venv/bin/python scripts/validate_providers.py                # Anbieterliste gegen Schema prüfen
```

Dieselbe Prüfung läuft in der CI (`.github/workflows/providers.yml`).

## Karte

| Pfad | Zuständig für |
|---|---|
| `providers/providers.json` | Anbieterliste (von der App über die Raw-Adresse von `main` geladen, mit mitgelieferter Kopie) |
| `providers/schema.json` | JSON-Schema der Liste; ein Anbieter ist ein Eintrag mit Endpunkt-Vorlage, Feldern, Schritten (de/en), Preis, `tested`, `checked` |
| `scripts/validate_providers.py` | Schema plus Regeln, die ein Schema nicht kann (Platzhalter, Pflichtfelder, Geheimnis-Markierung) |

## Aufgaben, Ideen, Roadmap

Offene Punkte in `TODO.md`, Ideen in `IDEAS.md`, eine geplante Roadmap in `ROADMAP.md`
(Repository-Hauptordner; Aufbau und Regeln in `~/.claude/CLAUDE.md`). Alle landen im Repository: keine
Zugangsdaten, privaten Daten, internen URLs, Hostnamen oder IPs. Ideen nur nach ausdrücklicher Freigabe
umsetzen; eine neue Roadmap erst nach Vorlage beim Nutzer.
