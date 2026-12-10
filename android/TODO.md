# TODO

<!-- Nächste Kennungen: T38, I1. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen und notwendige Abklärungen -->

## Aufgaben
- [ ] T33 Machbarkeitstest auf einem echten arm64-Handy wiederholen
  - Warum: Der Test aus E2 lief nur im x86_64-Emulator (A18).
  - Fertig, wenn: die Test-App aus E2 (Parser, `items.json`, HTTPS, Verschlüsseln, Ordner über `content://`) läuft auf dem Handy des Nutzers; sonst neue Entscheidung.
- [ ] T20 Kopplung eines zweiten Geräts per QR-Code
  - Fertig, wenn: der Desktop zeigt einen QR-Code mit Ablage und Schlüsselmaterial; das Handy übernimmt ihn ohne Tippen.
- [ ] T37 Hinweis auf einen fehlgeschlagenen Abgleich im Tray und im Popover
  - Warum: Ein Fehler steht sonst nur in den Einstellungen; wer dort nicht hinschaut, merkt nicht, dass nichts mehr abgeglichen wird.
  - Fertig, wenn: solange die letzte Runde fehlschlug, zeigen Tray-Menü und Popover einen dezenten Hinweis, der zu den Einstellungen führt; nach einer erfolgreichen Runde verschwindet er.
- [ ] T22 Android-Projekt (Gradle, Compose) mit eingebundenem Core
  - Fertig, wenn: App startet, lädt Daten über `tasqlet-ffi` und zeigt sie; CI baut sie.
- [ ] T23 Ansicht „Aufgaben“ (Fokus-Karte, Danach mit Wischen, Zwischendurch)
  - Siehe: docs/click-dummy/index.html
  - Fertig, wenn: entspricht dem Click-Dummy und der Leitlinie A9 (große Ziele, Titel scrollen mit).
- [ ] T24 Bearbeiten einer Aufgabe (Titel, Checkliste, Notiz, Arbeitsmittel, Verschieben, Löschen)
  - Fertig, wenn: alles lässt sich mit dem Daumen bedienen; Änderungen kommen am Desktop an.
- [ ] T25 Eingabe „Neu“ als Vollbild mit vier Zielen
  - Fertig, wenn: erste Zeile ist Titel, `- ` wird Schritt, Links werden Arbeitsmittel, Diktieren über die Tastatur funktioniert.
- [ ] T26 Ansichten „Ideen“ und „Suche“ (nur offene Einträge, A12)
  - Fertig, wenn: Erledigtes und Delegiertes erscheinen nirgends; delegierte Einträge bleiben beim Abgleich unverändert.
- [ ] T27 Einrichtung und Kopplung in der App, Schlüssel im Android-Keystore
  - Fertig, wenn: Anbieterliste, Verbindungstest (Meldungen je Fehlerart, A24) und QR-Kopplung laufen auf dem Handy; kein Geheimnis liegt in einer Datei.
- [ ] T28 Auslöser des Abgleichs auf dem Handy (beim Öffnen, nach Änderung, Wischen zum Aktualisieren)
  - Fertig, wenn: kein dauerhaftes Abfragen im Hintergrund (A10); Akkuverbrauch unauffällig.
- [ ] T29 WebDAV-Anbieter
  - Warum: Nextcloud und Hetzner Storage Box; Eigenheiten der Server bei `PROPFIND` beachten.
  - Fertig, wenn: läuft gegen Nextcloud und mindestens einen zweiten Server; Anbieterliste um die Art `webdav` erweitert.
- [ ] T30 Dropbox-Anbieter (auf Wunsch)
  - Warum: Komfortweg für Nutzer, die schon dort sind; Long-Poll für schnelle Änderungen.
  - Fertig, wenn: OAuth2 mit PKCE, nur App-Ordner, Änderungsmeldung per Long-Poll.

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->
