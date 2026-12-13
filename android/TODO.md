# TODO

<!-- Nächste Kennungen: T45, I2. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen und notwendige Abklärungen -->
- [ ] T38 Vertriebsweg und Signatur der Android-App
  - Warum: Play Protect stufte die seitlich installierte Test-App als „HARMFUL“ ein (A30); Nutzer sollen keine Warnung sehen.
  - Zu klären: Play Store, F-Droid oder eigene Downloads; Release-Schlüssel und wo er liegt (nie im Repository).

## Aufgaben

- [ ] T29 WebDAV-Anbieter
  - Warum: Nextcloud und Hetzner Storage Box; Eigenheiten der Server bei `PROPFIND` beachten.
  - Fertig, wenn: läuft gegen Nextcloud und mindestens einen zweiten Server; Anbieterliste um die Art `webdav` erweitert.
- [ ] T30 Dropbox-Anbieter (auf Wunsch)
  - Warum: Komfortweg für Nutzer, die schon dort sind; Long-Poll für schnelle Änderungen.
  - Fertig, wenn: OAuth2 mit PKCE, nur App-Ordner, Änderungsmeldung per Long-Poll.

## Ideen
<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->
- I1 Eigenes Icon je Aufgabe
  - Ein Feld im Datenmodell statt des Emojis am Titelanfang (A33): wählbar am Desktop und am Handy,
    angezeigt in der Plakette der Zeile, beim Abgleich wie die übrigen Felder zusammengeführt.
