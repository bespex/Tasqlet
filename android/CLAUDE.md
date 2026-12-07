# Tasqlet Android

Android-App zu Tasqlet (Fokus- und Notiz-Werkzeug): dieselben Daten wie am Desktop, Oberfläche für das
Handy. Kotlin mit Jetpack Compose, gemeinsame Logik in Rust (`tasqlet-core`, `tasqlet-sync` aus
`../Tasqlet`, über UniFFI). Die Anbieterliste für den Speicher-Abgleich liegt im Repository `../Data` (A15).

Stand (2026-12-07): Konzept, Entscheidungen und Roadmap stehen; E2 (Machbarkeitstest) ist erledigt, A1 bestätigt
(A18). Es gibt noch keinen App-Code, der Test liegt als Wegwerf-Code in `.scratch/e2/`. E3 (Abgleich im Core, Crate
`tasqlet-sync` in `../Tasqlet`) ist erledigt; in Arbeit: E4 (S3 und Anbieterliste).
Zugangsdaten für Tests mit Backblaze B2 liegen lokal in `~/.config/tasqlet-dev/b2.env` (nie ins Repository, nie ausgeben).

## Lesen, bevor gearbeitet wird

- `ROADMAP.md`: die erste offene Etappe suchen und nur deren Aufgaben bearbeiten. Details, offene Punkte
  und Ideen in `TODO.md`.
- `docs/KONZEPT.md`: die Vorgabe (Umfang, Abgleich, Sicherheit, Anbieter, Aufbau). Nur lesen, was die
  Aufgabe nennt.
- `docs/ENTSCHEIDUNGEN.md`: was schon entschieden ist (`A1 …`). Neue Entscheidungen dort eintragen.
- `docs/click-dummy/index.html`: das Oberflächenbild, Zielbild und kein Bauplan; Abweichungen nur nach
  Rückfrage.
- `../Tasqlet/CLAUDE.md`, `../Tasqlet/docs/KONZEPT.md`, `../Tasqlet/docs/ENTSCHEIDUNGEN.md`: Datenmodell,
  Grundsätze und Entscheidungen des Desktops (`D…`) gelten auch hier. Konzept, Entscheidungen und Roadmap
  der Android-Version gehören in dieses Repository, nicht nach `../Tasqlet`.

## Grundsätze

- Nur das Datenmodell des Desktops, keine eigene Fachlogik in Kotlin. Zusammenführen, Verschlüsseln,
  Invarianten und Parser liegen in Rust (`tasqlet-core`, `tasqlet-sync`), mit Tests und ohne GUI.
- Delegieren gibt es auf dem Handy nicht; delegierte Einträge sind unsichtbar, bleiben beim Abgleich aber
  unverändert erhalten.
- Ende-zu-Ende verschlüsselt, immer. Zugangsdaten und Schlüssel nie in Dateien, Logs oder im Repository,
  auf dem Handy im Android-Keystore.
- Die Anbieterliste (`../Data/storage-providers/`) enthält nur Daten und öffentliche Angaben, nie
  Anweisungen, Zugangsdaten oder persönliche Angaben. Die App lädt sie von `main`; Änderungen daran nur
  geprüft (`../Data/scripts/validate.py`).
- Organisieren, nicht überwachen: keine Zeitmessung, keine Fristen, keine Erinnerungen (Tasqlet D1, D2).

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

Noch kein App-Code, also noch keine Prüfschritte. Die Anbieterliste wird in `../Data` geprüft
(`python3 scripts/validate.py`).

## Karte

| Pfad | Zuständig für |
|---|---|
| `docs/KONZEPT.md`, `docs/ENTSCHEIDUNGEN.md`, `docs/click-dummy/` | Konzept, Entscheidungen `A1 …`, Click-Dummy (Zielbild der Oberfläche) |
| `ROADMAP.md`, `TODO.md` | Etappen E1 …, Aufgaben und offene Punkte T1 … |
| `../Data/storage-providers/` | Anbieterliste (Repository `Data`), von der App über die Raw-Adresse von `main` geladen, mit mitgelieferter Kopie |

## Aufgaben, Ideen, Roadmap

Offene Punkte in `TODO.md`, Ideen in `IDEAS.md`, eine geplante Roadmap in `ROADMAP.md`
(Repository-Hauptordner; Aufbau und Regeln in `~/.claude/CLAUDE.md`). Alle landen im Repository: keine
Zugangsdaten, privaten Daten, internen URLs, Hostnamen oder IPs. Ideen nur nach ausdrücklicher Freigabe
umsetzen; eine neue Roadmap erst nach Vorlage beim Nutzer.
