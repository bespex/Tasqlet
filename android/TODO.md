# TODO

<!-- Nächste Kennungen: T33, I1. -->

## Offene Punkte
<!-- Fragestellungen, offene Entscheidungen und notwendige Abklärungen -->

## Aufgaben
- [~] T31 Repository `Data` anlegen und die Anbieterliste dorthin umziehen
  - Warum: A15: alles Geteilte an einer Stelle, flexibel für weitere Datensätze.
  - Fertig, wenn: `Data` enthält Struktur, `storage-providers/v1/` mit Schema und Prüfung samt CI, ist committet; `providers/` und die zugehörige CI sind aus diesem Repository entfernt.
  - Stand: Struktur angelegt, geprüft, committet und gepusht (alle drei Repositories, 2026-12-07); lokale Prüfung `ok: 1 data files`. Auf GitHub lief in `Data` noch kein CI-Lauf: prüfen, ob die Workflow-Datei auslöst. Der Nutzer stellt `Data` rechtzeitig vor dem ersten Abruf durch eine App auf öffentlich (A15); davor prüfen, dass nichts Vertrauliches in Dateien oder Verlauf steht.
- [~] T6 Rust-Bibliothek per UniFFI auf dem Handy zum Laufen bringen
  - Warum: Erste Prüfung von A1; ohne sie baut nichts darauf auf.
  - Fertig, wenn: eine Funktion aus `tasqlet-core` (etwa Parser oder Laden von `items.json`) läuft auf einem echten Gerät, gebaut mit NDK und `cargo-ndk`.
  - Stand (2026-12-07): `tasqlet-core` baut ohne Änderung für `aarch64-linux-android` und `x86_64-linux-android` (`dirs`, `notify` stören nicht); UniFFI-Bindings (0.33, Proc-Makros) erzeugt; Parser und Laden von `items.json` laufen im x86_64-Emulator (Android 16). `.so` je Ziel etwa 1,2 MB (Release, ohne Verkleinern). Offen: Lauf auf einem echten arm64-Gerät.
- [~] T7 Aus Rust auf dem Gerät: HTTPS-Objekt schreiben und lesen, ein Paket verschlüsseln
  - Warum: Netzwerk (`reqwest` mit `rustls`, Zertifikatsspeicher, DNS) und Verschlüsselung sind die Risiken von A1.
  - Fertig, wenn: ein Objekt wird gegen einen echten S3-Speicher geschrieben und gelesen, ein verschlüsseltes Paket auf dem Desktop wieder entschlüsselt.
  - Stand (2026-12-07, Emulator x86_64): `reqwest` 0.13 mit `rustls` und `aws-lc` baut mit dem NDK für beide Ziele. HTTPS-GET klappt (`example.org` 200, Backblaze-Endpunkt antwortet, abgelaufenes Zertifikat wird abgelehnt), aber nur mit gebündelten Wurzelzertifikaten (`webpki-root-certs`, `tls_certs_only`); mit dem Standard (Plattform-Prüfer von Android) stürzt der Aufruf ab, weil dieser eine JNI-Initialisierung braucht. XChaCha20-Poly1305 mit Argon2id (19 MiB, 2 Durchläufe) braucht auf dem Emulator rund 180 ms; ein auf dem Gerät versiegeltes Paket öffnet der Desktop, eine veränderte Fassung wird abgelehnt. Offen: Schreiben und Lesen gegen einen echten S3-Speicher (Zugangsdaten), echtes arm64-Gerät; Entscheidung nötig: gebündelte Wurzelzertifikate oder Plattform-Prüfer (dann Kotlin-Teil).
- [ ] T9 Ergebnis des Machbarkeitstests festhalten
  - Fertig, wenn: A1 bestätigt oder der Rückfall (reines Kotlin mit gemeinsamen Testdateien) als neue Entscheidung eingetragen ist; Aufbau und Aufwand notiert.
  - Befund T8 (2026-12-07, Emulator): `Transport` als UniFFI-Schnittstelle mit `with_foreign`, in Kotlin über das Storage Access Framework (`DocumentFile`) umgesetzt; Rust schreibt, listet, liest (auch ein verschlüsseltes Paket), überschreibt ohne Doppel und löscht in einem frei gewählten Ordner, die Freigabe bleibt über einen Neustart erhalten. Etwa 1,4 s für zehn Zugriffe: `DocumentFile.findFile` listet jedes Mal den Ordner, für viele Pakete später direkt mit `DocumentsContract` arbeiten. Leere Unterordner bleiben nach dem Löschen stehen.
- [ ] T10 Crate `tasqlet-sync` in `../Tasqlet` anlegen: Schnittstelle `Transport`, Ordner-Anbieter für den Desktop
  - Warum: Kern des Abgleichs, unabhängig von Aufgaben (später als `bespex-sync` ins Kit).
  - Fertig, wenn: Crate baut, kennt weder `Item` noch Aufgaben, Tests laufen in der CI von Tasqlet.
  - Siehe: docs/KONZEPT.md#4-speicher-und-anbieter
- [ ] T11 Zeitmarken (Hybrid Logical Clock) und Änderungen aus dem Vergleich vor und nach dem Speichern
  - Fertig, wenn: eine Änderung durch CLI oder MCP, direkt auf die Dateien, erzeugt dieselben Änderungen wie eine in der App.
  - Siehe: docs/KONZEPT.md#22-wie-aus-änderungen-pakete-werden
- [ ] T12 Zusammenführen mit Neuberechnung der Invarianten
  - Fertig, wenn: beliebige Mischungen zweier Geräte ergeben nach dem Zusammenführen einen gültigen Stand (`order` lückenlos, höchstens ein `active`) und auf jedem Gerät denselben; „erledigt“ gewinnt gegen gleichzeitige Zustandsänderungen, eine spätere bewusste Wiederaufnahme gewinnt (A14, „gesehen bis“-Marken).
  - Siehe: docs/KONZEPT.md#23-zusammenführen
- [ ] T13 Pakete, Verschlüsselung, Snapshots und Verdichten
  - Warum: Nur `items.json` wird abgeglichen, nicht das Archiv (A13); „erledigt“ wandert als Zustandsänderung.
  - Fertig, wenn: Pakete sind verschlüsselt und authentifiziert, ein Gerät, das lange offline war, steigt über den Snapshot wieder ein, alte Pakete werden erst nach Bestätigung aller Geräte gelöscht.
  - Siehe: docs/KONZEPT.md#3-sicherheit
- [ ] T14 Tests mit zwei simulierten Geräten (`proptest`)
  - Fertig, wenn: beliebige Folgen von Aktionen auf zwei Geräten führen nach dem Abgleich zum selben, gültigen Stand; verschiedene Reihenfolgen des Abgleichs ändern nichts.
- [ ] T15 S3-Anbieter im Core (Signatur, Auflisten, Lesen, Schreiben, Löschen), parametriert durch die Anbieterliste
  - Warum: Erster Netzwerk-Anbieter (A6); ein Client für viele Dienste.
  - Fertig, wenn: läuft gegen einen lokalen S3-Server (z. B. MinIO) in der CI und gegen einen echten Anbieter; Ergebnis, ob ein Crate auf Android baut oder die Signatur selbst geschrieben wird, ist notiert.
- [ ] T16 Anbieterliste aus `Data` laden: Zwischenspeicher, mitgelieferte Kopie, Schema-Prüfung, bestätigter Endpunkt
  - Warum: Ort nach A15; `Data` ist dann öffentlich.
  - Fertig, wenn: offline und bei kaputter Datei gilt die mitgelieferte Kopie; eine Datei, die das Schema verfehlt, wird verworfen; kein Abruf enthält eine Kennung.
  - Siehe: docs/KONZEPT.md#42-anbieterliste-von-github-geladen, `../Data/README.md`
- [ ] T17 Anbieterliste mit echten Zugängen prüfen, zuerst Backblaze B2
  - Warum: Alle Einträge stehen auf `tested: false`; Endpunkt und Signaturregion von Hetzner sind eine Annahme, die Regionen von Backblaze unvollständig.
  - Fertig, wenn: Backblaze B2 ist vom Nutzer getestet (A16) und steht auf `tested: true`, `checked` aktuell, Regionen vollständig; die übrigen Einträge bleiben `tested: false`, bis jemand sie prüft (Hetzner: Endpunkt und Signaturregion sind eine Annahme).
- [ ] T18 Verbindungstest (Probeobjekt schreiben, lesen, auflisten, löschen)
  - Fertig, wenn: Fehler (falscher Schlüssel, Bucket fehlt, kein Netz) zeigen eine verständliche Meldung statt eines Rohfehlers.
- [ ] T19 Einrichtungsassistent am Desktop (Einstellungen)
  - Fertig, wenn: Anbieter wählen, Schritte mit Link, Zugangsdaten eintragen, Verbindung testen, speichern; Schlüssel liegt im Schlüsselbund.
- [ ] T20 Kopplung eines zweiten Geräts per QR-Code
  - Fertig, wenn: der Desktop zeigt einen QR-Code mit Ablage und Schlüsselmaterial; das Handy übernimmt ihn ohne Tippen.
- [ ] T21 Statusanzeige des Abgleichs am Desktop
  - Fertig, wenn: letzter Abgleich, Fehler und Konfliktkopien sind sichtbar.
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
  - Fertig, wenn: Anbieterliste, Verbindungstest und QR-Kopplung laufen auf dem Handy; kein Geheimnis liegt in einer Datei.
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
