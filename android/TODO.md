# TODO

<!-- Nächste Kennungen: T39, I1. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen und notwendige Abklärungen -->
- [ ] T38 Vertriebsweg und Signatur der Android-App
  - Warum: Play Protect stufte die seitlich installierte Test-App als „HARMFUL“ ein (A30); Nutzer sollen keine Warnung sehen.
  - Zu klären: Play Store, F-Droid oder eigene Downloads; Release-Schlüssel und wo er liegt (nie im Repository).

## Aufgaben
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
  - Ein gelesener Kopplungscode (`tasqlet_sync::pairing::Pairing::decode`) zeigt seinen Speicher zur Bestätigung, bevor die App ihn nutzt (A29); beim eigenen Ordner wählt das Handy danach den Ordner.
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
