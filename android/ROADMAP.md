# ROADMAP: Tasqlet auf Android

Ziel: Dieselben Aufgaben und Ideen wie am Desktop auf dem Handy sehen und ändern, abgeglichen über selbst gewählten Speicher, Ende-zu-Ende verschlüsselt (Vorgabe `docs/KONZEPT.md`, Zielbild `docs/click-dummy/`).

Stand: 2026-12-16

Details der Aufgaben in `TODO.md`, Entscheidungen (A…) in `docs/ENTSCHEIDUNGEN.md`. Die Anbieterliste liegt in `../../../Data`. Die Etappen E3 bis E5 entstehen zum Teil in `../desktop` und `../crates` (Crate `tasqlet-sync`, Einstellungen am Desktop).

## E1: Grundlagen

Status: erledigt

Ergebnis: Konzept, Entscheidungen und Click-Dummy stehen; die Anbieterliste liegt mit Schema, Prüfung und CI im öffentlichen Repository `Data` (A15).

## E2: Machbarkeitstest

Status: erledigt

Ergebnis: A1 bestätigt (A18, A30): Core, UniFFI, HTTPS, Verschlüsselung und Ordner über `content://` laufen im Emulator und auf einem Pixel 6.

## E3: Core-Abgleich

Status: erledigt

Ergebnis: Abgleich in `tasqlet-sync` und `tasqlet_core::sync` (A19 bis A22): Änderungen aus dem Vergleich, Zusammenführen mit Mengen gleichzeitiger Werte, verschlüsselte Pakete mit Snapshots; ein `proptest` mit zwei Geräten über einen verschlüsselten Ordner konvergiert.

## E4: S3 und Anbieterliste

Status: erledigt

Ergebnis: S3-Anbieter, Verbindungstest und Anbieterliste in `tasqlet-sync` (A23 bis A25), geprüft gegen SeaweedFS in der CI und gegen Backblaze B2; B2 steht in der Liste auf `tested: true` (A26).

## E5: Desktop einrichten

Status: erledigt

Ergebnis: Am Desktop lässt sich der Abgleich einrichten (A27), er läuft im Hintergrund und beim Öffnen des Popovers (A28), Stand und Fehler sind in Einstellungen, Tray und Popover sichtbar, ein weiteres Gerät koppelt per QR-Code (A29); zwei Desktop-Instanzen gleichen über einen gemeinsamen Ordner ohne Verlust oder Doppelte ab.

## E6: Android-App, erster Stand

Status: in Arbeit

Ziel: Auf dem Handy alles sehen, die aktuelle Aufgabe bearbeiten, abhaken, neue Aufgaben und Ideen anlegen, abgeglichen mit dem Desktop.

Voraussetzung: E5

- [x] T22 Android-Projekt (Gradle, Compose) mit eingebundenem Core
- [x] T33 Machbarkeitstest auf einem echten arm64-Handy wiederholen
- [x] T23 Ansicht „Aufgaben“ (Fokus-Karte, Danach mit Wischen, Zwischendurch)
- [x] T24 Bearbeiten einer Aufgabe (Titel, Checkliste, Notiz, Arbeitsmittel, Verschieben, Löschen)
- [x] T25 Eingabe „Neu“ als Vollbild mit vier Zielen
- [x] T26 Ansichten „Ideen“ und „Suche“ (nur offene Einträge, A12)
- [x] T27 Einrichtung und Kopplung in der App, Schlüssel im Android-Keystore
- [x] T28 Auslöser des Abgleichs auf dem Handy (beim Öffnen, nach Änderung, Wischen zum Aktualisieren)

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

## E9: Review gegen die Ziele

Status: offen

Ziel: Erledigen, Warten und Zurückstellen sehen aus und wirken wie am Desktop (`../desktop/docs/Review.md`).

Voraussetzung: Tasqlet 2.13 bis 2.16, je Aufgabe der entsprechende Schritt; T47 zusammen mit 2.15

- [~] T45 Moment des Erledigens und Wortlaut der Meldungen
- [~] T46 Reste beim Abschluss
- [~] T47 Kennzeichen „wartet“, „Zurückgestellt“ und „angefangen“
- [~] T48 „Heute erledigt“ als Zahl

Prüfung: Eine am Desktop als wartend gekennzeichnete Aufgabe sieht am Handy gleich aus und umgekehrt; Erledigen fühlt sich auf beiden gleich an.

## E10: Neue Bedienung

Status: erledigt

Ziel: Aufgaben und Ideen gleich bedienen: Kachel im Fokus, Liste wie in Maillet, geöffneter Eintrag wie eine Mail, Neu als Formular, Kaffeepause (A48).

Voraussetzung: E6

- [x] T49 Ideen mit eigener Reihenfolge im Core (Tasqlet D61), Brücke mit In den Fokus nehmen, Zurückstellen, Neu als Formular und Zeitpunkt der letzten Änderung
- [x] T50 Kachel, Liste, geöffneter Eintrag, Neu und Kaffeepause auf dem Handy
- [x] T51 Abnahme am Handy (2026-12-17, Pixel 6; Tasse im Kopf auf die Höhe des Titels gehoben; Verschieben der Liste und kleinere Schrift kommen mit E11)

Prüfung: Am Handy durchgespielt: Fokus, Zurückstellen, Umwandeln (auch im geöffneten Eintrag), Wischen, langes Drücken, Neu mit beiden Zielen, Pause; eine am Handy umsortierte Idee kommt am Desktop an, ohne dass dort etwas anders aussieht.

## E11: Inhalt: Beschreibung und Liste

Status: in Arbeit

Ziel: Beschreibung und Liste wie in `../docs/INHALT.md` 3.4 und Tasqlet 2.18, nach dem Handy-Dummy (`../.scratch/click-dummy-inhalt/handy.html`, nur lokal) mit den Abweichungen aus A50.

Voraussetzung: E10, Tasqlet 2.18 (Core `markdown.rs`, `SetChecklist`)

- [x] T52 Brücke: Punkte verschieben, angezeigter Titel, Vorschauzeilen und Konfliktmarke aus dem Core, je mit Test
- [x] T53 Detailseite: Reihenfolge Beschreibung, Liste, Arbeitsmittel; Beschreibung als Markdown-Textfeld, Enter setzt eine Liste fort
- [x] T54 Liste: Kästchen bei Aufgaben, • bei Ideen (abgehakt durchgestrichen, dort nicht abhakbar), umbenennen, löschen mit Rückgängig, anlegen, verschieben mit langem Drücken und Ziehen; enge Zeilen
- [x] T55 Listen und Kachel: Titel und Vorschau aus dem Core, drei Dichten wie am Desktop
- [x] T56 Konfliktkopie: einmaliger Hinweis, Marke an der Beschreibung
- [ ] T57 Abnahme am Handy, zusammen mit der Abnahme von Tasqlet 2.18

Prüfung: Am Desktop eine Checkliste als Markdown geändert und zurück: am Handy keine doppelten Punkte; am Handy verschobene Punkte stehen am Desktop an derselben Stelle; Titel und Vorschau überall ohne Markdown-Zeichen.

## Später

- Erledigtes auf dem Handy sehen und durchsuchen.
- Teilen-Ziel („Teilen → Tasqlet“), Widget, Reihenfolge ändern, „Gerät sperren“ mit neuem Schlüssel.
- Eigener Mikrofonknopf mit Android-Spracherkennung, falls die Diktiertaste der Tastatur nicht reicht.
