# IDEAS

<!-- Entwürfe. Nicht ohne ausdrückliche Freigabe umsetzen. -->

## Tasqlet auf Android
Unterwegs alle Daten sehen und ändern (aktuelle Aufgabe, Checklisten, neue Ideen und Aufgaben, Sprache
über die Tastatur; ohne Delegieren), mit automatischem Abgleich zum Desktop ohne Knopf. Ausgearbeitet
in `docs/KONZEPT-ANDROID.md` (Entwurf): Kotlin-App mit gemeinsamem Rust-Kern, Ende-zu-Ende verschlüsselte,
unveränderliche Änderungspakete in einer beliebigen Ablage (zuerst S3 mit Anbieterliste von GitHub, später
WebDAV und Dropbox), Zusammenführen je Feld mit Neuberechnung der Invarianten.