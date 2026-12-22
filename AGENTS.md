# Tasqlet

Ein Repository für den Desktop und Android.

| Pfad | Inhalt |
|---|---|
| `crates/` | gemeinsamer Rust-Code: `tasqlet-core` (Domäne), `tasqlet-sync` (Abgleich) |
| `desktop/` | Tauri-App (Linux-Tray), siehe `desktop/AGENTS.md` |
| `android/` | Android-App, siehe `android/AGENTS.md` |
| `docs/` | Konzepte für beide Apps: `INHALT.md` (Beschreibung und Checkliste) |

- Vor der Arbeit die `AGENTS.md` der betroffenen App lesen; Entscheidungen liegen je App dort.
- `TODO.md` (Aufgaben und Ideen) und `ROADMAP.md` gibt es nur im Hauptordner, für beide Apps; die Unterordner bekommen keine.
- Eine Änderung an `crates/` trifft beide Apps: beide prüfen.
- Release-Tags `v<Version>` gehören dem Desktop.
- **Keine KI-Hinweise in Commits und Pull Requests** (kein `Co-Authored-By`, kein `Codex-Session`, kein
  „Generated with“). Autor: die lokale Git-Konfiguration.
