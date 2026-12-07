# ROADMAP: Tasqlet auf Android

Ziel: Dieselben Aufgaben und Ideen wie am Desktop auf dem Handy sehen und ändern (außer Delegieren), abgeglichen über selbst gewählten Speicher, Ende-zu-Ende verschlüsselt (Vorgabe `docs/KONZEPT.md`, Zielbild `docs/click-dummy/`).

Stand: 2026-12-07

Details der Aufgaben in `TODO.md`, Entscheidungen (A…) in `docs/ENTSCHEIDUNGEN.md`. Die Anbieterliste liegt in `../Data`. Die Etappen E3 bis E5 entstehen zum Teil in `../Tasqlet` (Crate `tasqlet-sync`, Einstellungen am Desktop).

## E1: Grundlagen

Status: in Arbeit

Ziel: Repository mit Konzept, Entscheidungen, Click-Dummy; die Anbieterliste liegt samt Schema und Prüfung in `Data` (A15).

Voraussetzung: keine

- [~] T31 Repository `Data` anlegen und die Anbieterliste dorthin umziehen

Prüfung: `Data` ist auf GitHub, die CI prüft die Liste; `Data` ist öffentlich, bevor eine App die Liste lädt (spätestens vor E4).

## E2: Machbarkeitstest

Status: in Arbeit

Ziel: Klarheit, ob der gemeinsame Rust-Kern auf dem Handy trägt (A1), bevor etwas darauf gebaut wird.

Voraussetzung: keine

- [ ] T6 Rust-Bibliothek per UniFFI auf dem Handy zum Laufen bringen
- [ ] T7 Aus Rust auf dem Gerät: HTTPS-Objekt schreiben und lesen, ein Paket verschlüsseln
- [x] T8 Ordner über `content://` aus Kotlin als `Transport` an Rust übergeben
- [ ] T9 Ergebnis des Machbarkeitstests festhalten

Prüfung: Alles läuft auf einem echten Gerät, oder der Rückfall auf reines Kotlin ist als Entscheidung eingetragen.

## E3: Core-Abgleich

Status: offen

Ziel: Der Abgleich funktioniert ohne Oberfläche, getestet mit zwei simulierten Geräten.

Voraussetzung: E2 (oder die dort getroffene Entscheidung)

- [ ] T10 Crate `tasqlet-sync` in `../Tasqlet` anlegen: Schnittstelle `Transport`, Ordner-Anbieter für den Desktop
- [ ] T11 Zeitmarken (Hybrid Logical Clock) und Änderungen aus dem Vergleich vor und nach dem Speichern
- [ ] T12 Zusammenführen mit Neuberechnung der Invarianten
- [ ] T13 Pakete, Verschlüsselung, Snapshots und Verdichten
- [ ] T14 Tests mit zwei simulierten Geräten (`proptest`)

Prüfung: Beliebige Folgen von Aktionen auf zwei Geräten führen nach dem Abgleich zum selben, gültigen Stand, unabhängig von der Reihenfolge des Abgleichs.

## E4: S3 und Anbieterliste

Status: offen

Ziel: Der Abgleich läuft über einen echten S3-Anbieter, die Anbieterliste ist geprüft und wird von der App geladen.

Voraussetzung: E3, `Data` ist öffentlich (A15)

- [ ] T15 S3-Anbieter im Core (Signatur, Auflisten, Lesen, Schreiben, Löschen), parametriert durch die Anbieterliste
- [ ] T16 Anbieterliste aus `Data` laden: Zwischenspeicher, mitgelieferte Kopie, Schema-Prüfung, bestätigter Endpunkt
- [ ] T17 Anbieterliste mit echten Zugängen prüfen, zuerst Backblaze B2
- [ ] T18 Verbindungstest (Probeobjekt schreiben, lesen, auflisten, löschen)

Prüfung: Verbindungstest und Abgleich bestehen gegen einen lokalen S3-Server (CI) und gegen Backblaze B2 (A16); der B2-Eintrag steht auf `tested: true`.

## E5: Desktop einrichten

Status: offen

Ziel: Am Desktop lässt sich der Abgleich einrichten und ein zweites Gerät koppeln.

Voraussetzung: E4

- [ ] T19 Einrichtungsassistent am Desktop (Einstellungen)
- [ ] T20 Kopplung eines zweiten Geräts per QR-Code
- [ ] T21 Statusanzeige des Abgleichs am Desktop

Prüfung: Zwei Desktop-Instanzen mit getrennten Datenordnern gleichen über den Speicher ab, ohne dass Aufgaben verloren gehen oder doppelt erscheinen.

## E6: Android-App, erster Stand

Status: offen

Ziel: Auf dem Handy alles sehen (außer Delegiertem), die aktuelle Aufgabe bearbeiten, abhaken, neue Aufgaben und Ideen anlegen, abgeglichen mit dem Desktop.

Voraussetzung: E5

- [ ] T22 Android-Projekt (Gradle, Compose) mit eingebundenem Core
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
