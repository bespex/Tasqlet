# ROADMAP: Tasqlet auf Android

Ziel: Dieselben Aufgaben und Ideen wie am Desktop auf dem Handy sehen und ändern (außer Delegieren), abgeglichen über selbst gewählten Speicher, Ende-zu-Ende verschlüsselt (Vorgabe `docs/KONZEPT.md`, Zielbild `docs/click-dummy/`).

Stand: 2026-12-10

Details der Aufgaben in `TODO.md`, Entscheidungen (A…) in `docs/ENTSCHEIDUNGEN.md`. Die Anbieterliste liegt in `../Data`. Die Etappen E3 bis E5 entstehen zum Teil in `../Tasqlet` (Crate `tasqlet-sync`, Einstellungen am Desktop).

## E1: Grundlagen

Status: erledigt

Ergebnis: Konzept, Entscheidungen und Click-Dummy stehen; die Anbieterliste liegt mit Schema, Prüfung und CI im öffentlichen Repository `Data` (A15).

## E2: Machbarkeitstest

Status: erledigt

Ergebnis: A1 bestätigt (A18): Core, UniFFI, HTTPS, Verschlüsselung und Ordner über `content://` laufen im Emulator; der Lauf auf einem echten Handy ist T33.

## E3: Core-Abgleich

Status: erledigt

Ergebnis: Abgleich in `tasqlet-sync` und `tasqlet_core::sync` (A19 bis A22): Änderungen aus dem Vergleich, Zusammenführen mit Mengen gleichzeitiger Werte, verschlüsselte Pakete mit Snapshots; ein `proptest` mit zwei Geräten über einen verschlüsselten Ordner konvergiert.

## E4: S3 und Anbieterliste

Status: erledigt

Ergebnis: S3-Anbieter, Verbindungstest und Anbieterliste in `tasqlet-sync` (A23 bis A25), geprüft gegen SeaweedFS in der CI und gegen Backblaze B2; B2 steht in der Liste auf `tested: true` (A26).

## E5: Desktop einrichten

Status: in Arbeit

Ziel: Am Desktop lässt sich der Abgleich einrichten und ein zweites Gerät koppeln.

Voraussetzung: E4

- [x] T19 Einrichtungsassistent am Desktop (Einstellungen)
- [x] T34 Abgleich am Desktop ausführen (bei Änderung, alle paar Minuten, Beitritt)
- [x] T35 Wartezeit, bis eine Änderung am anderen Desktop erscheint
- [x] T36 „Eigener Ordner“ im Einrichtungsassistenten auffindbar machen
- [ ] T20 Kopplung eines zweiten Geräts per QR-Code
- [x] T21 Statusanzeige des Abgleichs am Desktop
- [ ] T37 Hinweis auf einen fehlgeschlagenen Abgleich im Tray und im Popover

Prüfung: Zwei Desktop-Instanzen mit getrennten Datenordnern gleichen über den Speicher ab, ohne dass Aufgaben verloren gehen oder doppelt erscheinen.

## E6: Android-App, erster Stand

Status: offen

Ziel: Auf dem Handy alles sehen (außer Delegiertem), die aktuelle Aufgabe bearbeiten, abhaken, neue Aufgaben und Ideen anlegen, abgeglichen mit dem Desktop.

Voraussetzung: E5

- [ ] T22 Android-Projekt (Gradle, Compose) mit eingebundenem Core
- [ ] T33 Machbarkeitstest auf einem echten arm64-Handy wiederholen
- [ ] T23 Ansicht „Aufgaben“ (Fokus-Karte, Danach mit Wischen, Zwischendurch)
- [ ] T24 Bearbeiten einer Aufgabe (Titel, Checkliste, Notiz, Arbeitsmittel, Verschieben, Löschen)
- [ ] T25 Eingabe „Neu“ als Vollbild mit vier Zielen
- [ ] T26 Ansichten „Ideen“ und „Suche“ (nur offene Einträge, A12)
- [ ] T27 Einrichtung und Kopplung in der App, Schlüssel im Android-Keystore
- [ ] T28 Auslöser des Abgleichs auf dem Handy (beim Öffnen, nach Änderung, Wischen zum Aktualisieren)

Prüfung: Eine Aufgabe am Handy angelegt und abgehakt erscheint am Desktop und umgekehrt; zwei gleichzeitig geänderte Notizen ergeben eine Konfliktkopie statt Datenverlust; die Bedienung mit dem Daumen ist im Alltag angenehm (Abnahme durch den Nutzer).

## E7: WebDAV

Status: offen

Ziel: Nextcloud und andere WebDAV-Server als Speicher.

Voraussetzung: E4

- [ ] T29 WebDAV-Anbieter

Prüfung: Abgleich läuft gegen Nextcloud und einen zweiten Server.

## E8: Dropbox

Status: offen

Ziel: Dropbox als Speicher für Nutzer, die schon dort sind (auf Wunsch).

Voraussetzung: E4, Freigabe durch den Nutzer

- [ ] T30 Dropbox-Anbieter (auf Wunsch)

Prüfung: Abgleich über den App-Ordner, Änderungen kommen per Long-Poll an.

## Später

- Erledigtes auf dem Handy sehen und durchsuchen.
- Teilen-Ziel („Teilen → Tasqlet“), Widget, Reihenfolge ändern, „Gerät sperren“ mit neuem Schlüssel.
- Eigener Mikrofonknopf mit Android-Spracherkennung, falls die Diktiertaste der Tastatur nicht reicht.
