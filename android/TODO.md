# TODO

<!-- Nächste Kennungen: T49, I2. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen und notwendige Abklärungen -->
- [ ] T38 Vertriebsweg und Signatur der Android-App
  - Warum: Play Protect stufte die seitlich installierte Test-App als „HARMFUL“ ein (A30); Nutzer sollen keine Warnung sehen.
  - Zu klären: Play Store, F-Droid oder eigene Downloads; Release-Schlüssel und wo er liegt (nie im Repository).

## Aufgaben

- [~] T45 Moment des Erledigens und Wortlaut der Meldungen
  - Fertig, wenn: Abfolge, letzter Haken und Texte denen des Desktops entsprechen und der Impuls `CONFIRM` nur beim Erledigen einer Aufgabe kommt.
  - Siehe: ../Tasqlet-Desktop/docs/Review.md, R6, R7, R9 und R10
- [~] T46 Reste beim Abschluss
  - Fertig, wenn: die Meldung neben „Rückgängig“ die offenen Schritte als neue Aufgabe anbietet. Trägt die Meldung keine zwei Aktionen, bleibt es beim Desktop; nicht halb bauen.
  - Siehe: ../Tasqlet-Desktop/docs/Review.md, R5
- [~] T47 Kennzeichen „wartet“, „Zurückgestellt“ und „angefangen“
  - Warum: Der Core bekommt drei Felder; das Handy muss jedes Kennzeichen verstehen, das der Desktop setzt.
  - Fertig, wenn: die Kennzeichen nach dem Synchronisieren gleich aussehen, „wartet“ an der Fokus-Karte und in der geöffneten Aufgabe zu setzen ist, Wartendes nicht zählt und `tasqlet.rev` nachgezogen ist. Zusammen mit Tasqlet 2.15.
  - Siehe: ../Tasqlet-Desktop/docs/Review.md, R1, R2, R4 und R11
- [~] T48 „Heute erledigt“ als Zahl
  - Fertig, wenn: die Zahl am Fuß von „Im Blick“ und im Leerzustand steht, ohne Liste dahinter (A12).
  - Siehe: ../Tasqlet-Desktop/docs/Review.md, R8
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
