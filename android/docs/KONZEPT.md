# Konzept: Tasqlet auf Android

Stand: 2026-12-07. Die Entscheidungen stehen in `ENTSCHEIDUNGEN.md` (A1 …), die Umsetzung in `ROADMAP.md`,
Offenes in `TODO.md`. Gebaut ist noch nichts außer der Anbieterliste. Das Oberflächenbild ist der
Click-Dummy `click-dummy/index.html` (Zielbild, kein Bauplan). Das Datenmodell des Desktops steht in
`../Tasqlet/docs/KONZEPT.md`.

## 1. Ziel und Umfang

Dieselben Daten wie am Desktop, von überall: ansehen, ergänzen, ändern. Die Oberfläche ist eigens für
das Handy gebaut (groß, daumenfreundlich, viel Platz, lieber scrollen als quetschen), das Modell ist
dasselbe.

| Auf dem Handy | Ja | Anmerkung |
|---|---|---|
| Fokus, Zwischendurch und Ideen sehen und durchsuchen | ja | Erledigtes erst später, weder als Liste noch in der Suche (A12) |
| Aktuelle Aufgabe bearbeiten (Titel, Notiz, Checkliste, Arbeitsmittel) | ja | Kern |
| Checkliste abhaken, Punkte ergänzen, löschen | ja | |
| Neue Aufgabe oder Idee anlegen | ja | Vollbild-Eingabe, vier Ziele wie am Desktop |
| Zustand ändern (übernehmen, erledigen, zur Idee, zurück in den Fokus) | ja | auch per Wischen in der Liste |
| Spracheingabe | ja | über die Diktiertaste der Tastatur, kein eigener Code |
| Reihenfolge ändern | später | |
| **Delegieren** und **Delegierte Einträge** | **nein** | Weder anlegen noch anzeigen; delegierte Einträge sind auf dem Handy unsichtbar. Sie bleiben beim Abgleich unberührt erhalten. |
| Tray, Hotkey, Popover, Arbeitsmittel mit `xdg-open` | nein | Links öffnet Android selbst |

Leitlinien der Oberfläche (siehe Click-Dummy): große Titel, die mit dem Inhalt scrollen; Zeilen von
mindestens 56 bis 60 px, Checkboxen 34 px; Eingabe als eigener Vollbildschirm; „Rückgängig“ in jeder
Rückmeldung; Wischen nach rechts übernimmt, nach links erledigt.

## 2. Der Kern: Abgleich ohne Server

Zwei Geräte schreiben nie in dieselbe Datei. Das macht jeden einfachen Speicher brauchbar, weil nie zwei
Schreiber um ein Objekt streiten.

### 2.1 Ablage

```
<Ablage>/tasqlet/
  meta.json                     Format-Version, Schlüsselableitung, Salz, Schlüssel-Prüfwert (kein Geheimnis)
  ops/<Gerät>/<Nr>.enc          unveränderliche Änderungspakete eines Geräts, fortlaufend nummeriert
  snapshots/<Gerät>/<Nr>.enc    Gesamtstand eines Geräts nach seinem Paket <Nr>, nur der neueste bleibt
  acks/<Gerät>.enc              welche Pakete jedes Geräts dieses Gerät übernommen hat
```

- **Nur neue Objekte, nie Überschreiben.** Jedes Gerät schreibt ausschließlich Objekte mit eigenem
  Namen (Geräte-ID plus Nummer); es kann deshalb nie einen fremden Namen belegen. Ein bedingtes
  „nur anlegen, wenn neu“ braucht der Speicher dafür nicht.
- **Was der Speicher können muss:** Auflisten nach Präfix, Lesen, Schreiben, Löschen. Mehr nicht.
- **Verdichten:** Ab etwa 200 Paketen schreibt ein Gerät einen Snapshot. Seine eigenen älteren Pakete
  löscht es erst, wenn alle bekannten Geräte sie in `acks/` bestätigt haben (A21). Ein neues Gerät steigt
  über den neuesten Snapshot jedes Geräts ein und liest danach die Pakete.

**Archiv:** Abgeglichen wird nur der aktuelle Stand (`items.json`), nicht `archive/<Jahr>.json` (A13). Das
Erledigen eines Eintrags wird als Zustandsänderung übertragen; jedes Gerät archiviert selbst. Das Handy
führt kein Archiv und zeigt Erledigtes vorerst nicht.

### 2.2 Wie aus Änderungen Pakete werden

Der Core erzeugt die Änderungen **aus dem Vergleich** des Standes vor und nach dem Speichern, nicht aus
einzelnen `Action`s. So erfasst der Abgleich auch Änderungen von CLI und MCP-Server, die direkt auf die
Dateien schreiben.

- Eine Änderung ist `(Eintrag, Feld, Wert, Zeitmarke)`. Die Zeitmarke ist eine *Hybrid Logical Clock*
  (Uhr, Zähler, Gerät), damit falsch gehende Handyuhren nichts zerstören.
- Checklistenpunkte und Arbeitsmittel haben eigene IDs und werden je Punkt zusammengeführt.
- Löschen ist ein Vermerk (*Tombstone*), kein Verschwinden.

### 2.3 Zusammenführen

| Datenart | Regel |
|---|---|
| Einfache Felder (Titel, Zustand, Datum, …) | das spätere gewinnt, je Feld |
| Notiz (langer Text) | das spätere gewinnt; der unterlegene Text wird als **Konfliktkopie** (`--- Konflikt vom … ---`) an die Notiz gehängt, damit nie Text verloren geht |
| Checkliste, Arbeitsmittel | je Punkt (ID); neue Punkte beider Seiten bleiben erhalten |
| Zustand `done` | „erledigt“ gewinnt gegen gleichzeitige Zustandsänderungen eines anderen Geräts; eine spätere bewusste Änderung nach Kenntnis des Vermerks (Wiederaufnehmen) gewinnt (A14). Dafür tragen Pakete „gesehen bis“-Marken je Gerät |
| Reihenfolge (`order`), `active`, `last_active`, `on_break` | **nicht zusammengeführt, sondern danach neu berechnet** |

`order` ist lückenlos, höchstens ein Eintrag ist `active`. Nach dem Zusammenführen stellt der Core die
Invarianten (Tasqlet `docs/KONZEPT.md` 2.3) mit fester Regel her: Reihenfolge nach `(order, Zeitmarke, ID)`; gibt es zwei
`active`, bleibt der mit der späteren Zeitmarke, der andere wird `last_active`. Die Regel ist
deterministisch, jedes Gerät kommt zum selben Ergebnis. Die `proptest`-Invariantentests werden auf
„beliebige Mischung zweier Geräte“ erweitert.

## 3. Sicherheit

- **Ende-zu-Ende verschlüsselt, immer.** Der Speicher sieht nur Chiffretext. Verfahren:
  XChaCha20-Poly1305 mit zufälliger Nonce je Objekt, Schlüssel aus einer Passphrase über Argon2id.
- **Kopplung per QR-Code** vom Desktop: Ablage-Zugang und Schlüsselmaterial, einmalig. Auf dem Handy
  liegt der Schlüssel im Android-Keystore, am Desktop im Schlüsselbund (Secret Service). Nie in
  `settings.json`, nie im Repository.
- **Manipulation:** Authentifizierte Verschlüsselung erkennt veränderte Pakete. Gerät und Paketnummer
  gehören zu den authentifizierten Daten (kein Umordnen, kein Wiedereinspielen).
- **Zugangsdaten zum Speicher** sind je Gerät eigene Schlüssel mit möglichst engen Rechten (nur der
  eine Bucket). „Gerät sperren“ widerruft den Schlüssel des Geräts und erzeugt einen neuen
  Verschlüsselungsschlüssel (letzte Stufe).
- Ehrliche Grenzen: Wer Handy und Passphrase hat, hat alles. Metadaten (Größe, Zeitpunkt der Pakete)
  schützt das Verfahren nicht.

## 4. Speicher und Anbieter

### 4.1 Schnittstelle und Anbieter-Wrapper

Der Core (`tasqlet-sync`) kennt nur `Transport` mit `list(Präfix)`, `get`, `put`, `delete`. Darunter
liegen **Anbieter** als austauschbare Umsetzungen:

Erster echter Testanbieter ist Backblaze B2 (A16); weitere Anbieter folgen nach Bedarf.

| Anbieter | Stufe | Anmerkung |
|---|---|---|
| `folder` | früh | Ordner, den ein anderes Programm abgleicht (Syncthing, Nextcloud-App, …). Auf Android über das *Storage Access Framework* (`content://`, kein Dateipfad), deshalb in Kotlin umgesetzt und dem Core als Gegenstück zum `Transport` übergeben. |
| `s3` | **erster Netzwerk-Anbieter** | Ein allgemeiner S3-Client, den die Anbieterliste je Dienst parametriert (Endpunkt, Region, Adressierungsart). Deckt Cloudflare R2, Backblaze B2, Hetzner Object Storage, MinIO u. a. |
| `webdav` | danach | Nextcloud, Hetzner Storage Box; `PROPFIND`-Eigenheiten der Server beachten |
| `dropbox` | zuletzt, auf Wunsch | OAuth2 mit PKCE, nur App-Ordner; Long-Poll für schnelle Änderungsmeldung |

Warum S3 zuerst: Anmeldung ohne Browser (fester Zugangsschlüssel, passt in den QR-Code), eindeutige
Antworten, ein Client für viele Anbieter, billig. Nicht aufgenommen: Google Drive und OneDrive (geprüfte
App-Registrierung nötig, kein Vorteil gegenüber Dropbox), SFTP (SSH-Bibliothek auf dem Handy, bringt
gegenüber S3 nichts).

HTTP-Client auf Android: `reqwest` mit `rustls`, kein OpenSSL. Ob es ein S3-Crate gibt, das auf Android
baut, ist beim Bau zu prüfen; sonst ist die Signatur (SigV4) überschaubar selbst zu schreiben.

### 4.2 Anbieterliste (von GitHub geladen)

Die Liste liegt im Repository `bespex/Data` (A15), Datei `storage-providers/v1/providers.json` mit
Schema, und wird von dort über die Raw-Adresse des Zweigs `main` geladen. `Data` ist die zentrale Ablage
geteilter Daten der Familie und ist je Datensatz als Ordner mit versionierten Unterordnern `v<N>/`
aufgebaut (Aufbau in `../Data/README.md`). Ein neuer Anbieter erscheint ohne App-Release. Desktop und
Handy laden dieselbe Datei. Die Adresse steht an genau einer Stelle im Code. Ein Bruch im Format bekommt
einen neuen Ordner `v2/`, `v1/` bleibt, solange veröffentlichte Apps ihn lesen. **Voraussetzung:** Die App
lädt ohne Anmeldung, das Repository muss dafür öffentlich lesbar sein; der Nutzer stellt `Data` rechtzeitig auf öffentlich. Ein Eintrag enthält:

- Name, Art (`s3`, später `webdav`), Endpunkt-Vorlage mit Regionen, Adressierungsart,
- Gratis-Kontingent und Preis als Text (nur Information),
- Link zur Anmeldung beim Anbieter,
- Einrichtungsschritte auf Deutsch und Englisch,
- welche Felder die App abfragt (Zugangsschlüssel, Geheimnis, Bucket, Region),
- bekannte Eigenheiten und ob der Anbieter getestet ist.

Regeln:

- **Mitgelieferte Kopie in der App**, die offline und bei Fehlern gilt; die geladene Fassung wird
  zwischengespeichert.
- **Nur Daten, nie Anweisungen.** Die App prüft die Datei gegen das Schema, sonst wird sie verworfen.
  Unbekannte Felder und Anbieterarten überspringt sie, damit Ergänzungen in `v1` ältere Apps nicht
  aussperren (A25).
- **Endpunkt anzeigen und bestätigen lassen**, bevor Zugangsdaten eingegeben werden. Auch ein
  manipulierter Eintrag sähe nur Chiffretext, die Zugangsdaten gingen aber an ihn.
- **Der Abruf enthält nichts vom Nutzer**, keine Kennung; er verrät GitHub nur die IP-Adresse.
- Änderungen an der Liste nur über Pull Requests mit Prüfung gegen das Schema (`scripts/validate.py` und
  CI in `Data`). Weil die App vom Zweig `main` lädt, darf dort nichts Halbfertiges stehen.

### 4.3 Einrichtung in der App

Ein Assistent: Anbieter wählen, Schritte des Anbieters mit Link, Zugangsdaten einfügen oder per QR-Code
vom Desktop holen, **„Verbindung testen“** (Probeobjekt schreiben, lesen, auflisten, löschen), erst
dann speichern. Ein zweites Gerät koppelt per QR-Code (Ablage und Schlüssel). Der Desktop bekommt
dieselbe Einrichtung in den Einstellungen.

### 4.4 Anbieter im Überblick (Stand Dezember 2026, Quellen in der Besprechung)

Nur Orientierung, die verbindlichen Angaben liegen in `providers.json`. Zahlen netto, einzelne Quellen
widersprachen sich (mit * markiert).

| Anbieter | Art | Kosten |
|---|---|---|
| Cloudflare R2 | S3 | 10 GB gratis, Abfragen und Egress ohne Gebühr (Zahlungsmittel nötig? nicht geprüft) |
| Backblaze B2 | S3 | erste 10 GB gratis, danach ab 6,95 $/TB |
| Hetzner Storage Box BX11 | WebDAV, SFTP u. a. | 3,20 €/Monat für 1 TB* (WebDAV je nach Seite widersprüchlich) |
| Hetzner Object Storage | S3 | ab 6,49 €/Monat* |
| Hetzner Storage Share | WebDAV (Nextcloud) | etwa 4 bis 5 €/Monat* |
| Dropbox Basic | eigene API | 2 GB gratis |
| Koofr | WebDAV | 10 GB gratis, WebDAV im Gratis-Tarif unklar* |
| Infomaniak kDrive | WebDAV | 15 GB gratis, WebDAV laut Preisseite nur bezahlt |
| eigener Nextcloud- oder MinIO-Server | WebDAV oder S3 | 0 € |

Unsere Datenmenge ist winzig (wenige KB bis MB); jeder Gratis-Tarif reicht. Entscheidend sind
Verlässlichkeit, Aufwand der Einrichtung und dass der Anbieter nur Chiffretext sieht.

Wann abgeglichen wird: am Desktop bei Änderung und alle paar Minuten, am Handy beim Öffnen, nach jeder
Änderung und per Wischen zum Aktualisieren. Kein dauerhaftes Abfragen im Hintergrund (Akku); echtes
„sofort“ gibt es ohne Server nicht (außer später mit dem Long-Poll von Dropbox).

## 5. Technik und Aufbau

**Oberfläche: Kotlin mit Jetpack Compose** (Android-Standard). **Gemeinsame Logik in Rust**
(`tasqlet-core`, `tasqlet-sync`), über UniFFI in die App eingebunden.

Warum gemeinsam: Zusammenführen und Verschlüsseln müssen auf Desktop und Handy bis ins Byte gleich
arbeiten (Zeitmarken, Reihenfolgeregeln, Paketformat, Schlüsselableitung); ein Unterschied wäre
Datenverlust, der sich schwer findet. Dazu gelten `proptest`-Tests und Schema für beide Seiten, und
Schnelleingabe-Parser und Suche müssen nicht nachgebaut werden.

Nachteile, die wir bewusst tragen:

- Bauaufwand: NDK, `cargo-ndk`, UniFFI, mehrere Architekturen, schwerere CI; Rust-Code im Android Studio
  umständlich zu debuggen.
- Ordnerzugriff über `content://` verlangt Kotlin-Code an der Schnittstelle (siehe `folder`).
- Netzwerkcode in Rust auf Android braucht Handgriffe (Zertifikatsspeicher, DNS).
- Zwei Sprachen beim Fehlersuchen.
- Der Abgleich ist in beiden Fällen neu; gespart wird nur die zweite Fassung.

Rückfall, falls der Test (Stufe 0) scheitert: alles in Kotlin, die Übereinstimmung mit dem Desktop über
gemeinsame Testdateien gesichert (feste Pakete und erwarteter Endzustand, die beide Seiten bestehen).

**Repositories (unter `~/projects/bespex/`, auf GitHub unter `bespex`):**

| Repository | Inhalt |
|---|---|
| `Tasqlet` (besteht) | Desktop, `tasqlet-core`, neu `tasqlet-sync` (Pakete, Zusammenführen, Verschlüsselung, `Transport`, Anbieter `folder`-Schnittstelle, `s3`; später `webdav`, `dropbox`) |
| `Tasqlet-Android` (dieses Repository, öffentlich) | Kotlin-App, Crate `tasqlet-ffi` (UniFFI); bindet `tasqlet-core` und `tasqlet-sync` per Git-Tag ein, in der Entwicklung per Pfad (`../Tasqlet`); Konzept, Entscheidungen, Roadmap der Android-Version |
| `Data` (neu, wird öffentlich, sobald die Apps laden) | zentrale Ablage geteilter Daten der Familie: `storage-providers/` (Anbieterliste mit Schema und Prüfung); später u. a. die Maillet-Regeln |

Gründe für getrennte Repositories: Gradle, Android SDK, eigene Release-Tags und eigene CI passen nicht
zu Release über Tag `v*` und Linux-CI von Tasqlet; das Kit bindet Teile ohnehin per Tag ein
(`themes-v1.0.0`, `desktop-v0.1.0`). `tasqlet-sync` kennt keine Aufgaben, nur Pakete, Schlüssel,
Transporte und Zeitmarken, und kann später als `bespex-sync` ins Kit wandern, sobald eine zweite App es
nutzt.

Die Zeitmarken je Feld liegen in einer Begleitdatei (`sync-state.json`, A17); `items.json` bleibt lesbar
und unverändert. Geht die Begleitdatei verloren, tritt das Gerät dem Abgleich neu bei (erst den Stand aus
der Ablage holen). Ohne eingerichteten Abgleich ändert sich am Desktop nichts.

## 6. Stufen (Umsetzung als Etappen in `ROADMAP.md`)

0. **Machbarkeitstest** (ein bis zwei Tage, Wegwerf-Code): Rust-Bibliothek per UniFFI auf dem Handy;
   HTTPS-Objekt schreiben und lesen, ein Paket verschlüsseln, Ordnerzugriff über `content://` durch
   Kotlin. *Prüfung:* läuft auf echtem Gerät; sonst Rückfall auf reines Kotlin.
1. **Core-Abgleich ohne Oberfläche** (`tasqlet-sync`): Pakete, Zeitmarken, Zusammenführen,
   Invarianten, Verschlüsselung, `Transport` mit Ordner-Anbieter. *Prüfung:* beliebige Folgen auf zwei
   simulierten Geräten führen nach dem Abgleich zum selben, gültigen Stand.
2. **S3-Anbieter und Anbieterliste:** S3-Client, Anbieterliste aus `Data`, mitgelieferte Kopie, Abruf mit
   Zwischenspeicher. *Prüfung:* Verbindungstest gegen einen lokalen S3-Server und gegen Backblaze B2.
3. **Desktop:** Einrichtungsassistent, Kopplung per QR-Code, Statusanzeige.
4. **Android-App, erster Stand:** alles ansehen (außer Delegiertem), aktuelle Aufgabe bearbeiten,
   abhaken, neue Aufgabe oder Idee, Spracheingabe über die Tastatur, Einrichtung und Abgleich.
5. **WebDAV.**
6. **Dropbox** (auf Wunsch).
7. Später: Teilen-Ziel („Teilen → Tasqlet“), Widget, Reihenfolge ändern, Gerät sperren.

## 7. Offene Fragen (als Punkte in `TODO.md`)

- Beim Bau je S3-Anbieter prüfen, ob unser Auflisten und Schreiben ohne Eigenheiten klappt.
