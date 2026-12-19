# TODO

## Offene Punkte & Prüfungen
<!-- Fragestellungen, offene Entscheidungen und notwendige Abklärungen -->

## Geplante Aufgaben & Anpassungen
<!-- Konkrete Features, Refactorings und umsetzbare Arbeitspakete -->
- [ ] Gemeinsames Bedienkonzept mit Maillet und Android nachziehen: geplant als 2.10 bis 2.12 in `ROADMAP.md` (freigegeben 2026-12-13).
- [ ] Zustandsmarken im Tray-Symbol (Zahl-Pille, Zustandspunkt) mit Maillets Maßen vergleichen und angleichen, falls sie abweichen (Regeln in `../../../GESTALTUNG.md` §8).
- [ ] Erster Start: einmaliger Hinweis mit Angebot des Autostarts und Verweis auf eine Tastenübersicht in den Einstellungen (Entscheidung 2026-12-19, `docs/KONZEPT.md` §8 verspricht das Angebot). Nur beim ersten Start, danach nie wieder; die Bestätigung wird je Gerät gemerkt wie beim Hinweis auf die Konfliktkopie.
- [ ] Sicherung zurückholen und exportieren: Auswahl der Tagessicherungen (`backups/`, D69) in den Einstellungen, dazu `tasqlet export --markdown` (Roadmap 3.3).
- [ ] Erledigtes bearbeiten und löschen: Die Suche bietet nur „Wieder öffnen“; der Arbeitsbereich kann Erledigtes zeigen (`ElaborateView.svelte`), hat aber keinen Einstieg.
- [ ] Arbeitsmittel umbenennen (das Feld `label` gibt es, eine Aktion dafür nicht).
- [ ] Neuer Eintrag aus dem Arbeitsbereich: Er verdeckt Kopf und Schnelleingabe. Hinweise (Ladefehler, Konfliktkopie, „Abgleich fehlgeschlagen“) dürfen darunter nicht verschwinden.
- [ ] Version und Datenordner in den Einstellungen zeigen (zusammen mit den Details der Statusleiste aus Roadmap 2.8).
- [ ] Fehlertexte: `String(e)` erscheint an 13 Stellen unübersetzt (etwa `App.svelte`, `SettingsView.svelte`, `SyncView.svelte`); die Konfliktmarke „--- Konflikt vom …“ steht fest deutsch im Core und so in englischen Texten.
- [ ] Tastenwege: Taste für „Erledigt“ an der Karte, Pfeiltasten durch die Treffer der Suche, `Alt+Bild↑/↓` über beide Listen; Ordnerauswahl statt getipptem Pfad beim Abgleich.
- [ ] Bedienhilfen: Griffe zum Ziehen mit Rolle, Menü „…“ der Arbeitsmittel mit Pfeiltasten und ohne Schließen beim Verlassen, Meldungen anhaltbar, „×“ in den Einstellungen mit Namen.
- [ ] Aufräumen: 32 unbenutzte Texte in `i18n.de.ts`, unbenutzte Aktionen der Brücke (`pause`, `resume`, `set_waiting`, `unpark`, `to_next`, `brainstorm`); Sortieren per Zeiger steht dreimal da (`Queue`, `ListSection`, `ElabEditor`), Speichern der Beschreibung zweimal (`WorkCard`, `ElabEditor`).
- [ ] Mock und Bausteinseite aus dem ausgelieferten Bundle nehmen: `main.ts` lädt `Gallery` fest, `backend.ts` alle Mocks, `SearchView` nutzt `searchTerms` aus `mock-search`.
- [ ] Tests für Komponenten und Tastatur (Reihenfolge von `Esc`, Fokus, Tasten der Liste); bisher prüft `vitest` nur Logik, zum Teil gegen den Mock.
- [ ] `docs/KONZEPT.md` an D53 und D62 angleichen (Bereit, Wartet, Zurückgestellt, Pause im Tray stehen noch drin).
- [ ] Abgleich: „Gerät vergessen“, Runde in den Core, Verhalten bei beschädigtem Abgleichzustand stehen für beide Apps in `../android/TODO.md` (T60, T64, T65, T71).
