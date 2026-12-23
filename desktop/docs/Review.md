# Tasqlet: Review gegen die Ziele

Stand 2026-12-13. Geprüft wurden `docs/KONZEPT.md`, `docs/ENTSCHEIDUNGEN.md`, das gemeinsame Bedienkonzept
(`../../../kit/docs/bedienkonzept/KONZEPT.md`) und Konzept und Entscheidungen von Tasqlet für Android. Das Gegenstück
für Maillet liegt in `../../Maillet/desktop/docs/Review.md`; die Kennungen sind in beiden Dateien eigene (hier `R…`, dort `M…`).
Bilder zu den Vorschlägen: `../.scratch/review-vorschau/index.html` (lokal, nicht im Repository).

Die Empfehlungen sind am 2026-12-13 **angenommen**: Wo unten Varianten stehen, gilt die empfohlene; die anderen
bleiben als Begründung stehen. Was beide Apps betrifft, steht im gemeinsamen Bedienkonzept (dort 0.1 und 9).

**Nichts davon ist gebaut.** Dieses Dokument ist die Vorlage für die Umsetzung. Wer umsetzt, hält sich an
`CLAUDE.md`: Core zuerst, neue Entscheidung in `docs/ENTSCHEIDUNGEN.md`, `KONZEPT.md` nachziehen. Die
Schritte stehen in `../ROADMAP.md` (2.13 bis 2.16), für Android dort in E9.

## Die Ziele

1. **Übersicht:** Offene Aufgaben und Ideen sind auf einen Blick zu sehen.
2. **Abschließen:** Man kümmert sich um eine Aufgabe und schließt sie ab. Das saubere Beenden ist der wichtigste
   und schwierigste Schritt.
3. **Belohnung:** Das Abhaken bestätigt die Arbeit und macht den Kopf frei für die nächste Aufgabe.
4. Der Posteingang betrifft nur Maillet.

Darüber steht: einfach und einheitlich zu bedienen, am Desktop und am Handy.

## Übersicht und Stand

| Nr. | Thema | Ziel | Stand |
|---|---|---|---|
| R1 | Zurückgestellte Aufgaben bleiben sichtbar | 1 | **Umsetzen**, Variante A |
| R2 | Marke „wartet“ | 1 | **Umsetzen** |
| R3 | Brücke von Maillet nach Tasqlet | 1 | Jetzt nur die Faustregel (A), Übergabe (B) später |
| R4 | Angefangenes sichtbar machen | 2 | **Umsetzen**, Variante A (nur die Marke) |
| R5 | Reste beim Abschluss | 2 | **Umsetzen** |
| R6 | Der letzte Haken lädt zum Abschluss ein | 2, 3 | **Umsetzen** |
| R7 | Der Moment des Erledigens | 3 | **Umsetzen** |
| R8 | Die Spur: „Heute erledigt“ | 3 | **Umsetzen**, D1 ergänzen |
| R9 | Belohnung dosieren | 3 | **Umsetzen** (Regel) |
| R10 | Wortlaut der Meldungen | 3 | **Umsetzen** |
| R11 | Widerspruch: Zähler mit „Ziel 0“ | 1, 3 | **Umsetzen**, Variante A |

### Entschieden am 2026-12-13

| Nr. | Frage | Entscheidung |
|---|---|---|
| R1 | Wo liegen zurückgestellte Aufgaben? | A: eigener Abschnitt oben im Reiter „Ideen“ |
| R2 | Marke mit oder ohne Text „worauf“? | ohne Text beginnen |
| R3 | Den Fall überhaupt betrachten? | ja, aber später und nur am Desktop; jetzt die Faustregel |
| R4 | Marke „angefangen“, mit Hinweis? | Marke ja, Hinweis erst nach einer Woche Alltag |
| R5 | Wohin geht der Rest? | ans Ende von „Danach“ |
| R8 | Zählt „Heute erledigt“ als Auswertung (D1)? | nein, als Bestätigung; D1 um einen Satz ergänzen |
| R11 | Was zeigt die Zahl im Tray? | A: bleibt, aber als Auskunft, nicht als Ziel |
| R10 | Darf eine Meldung den Ablageort nennen? | nur, wenn man ihn gerade selbst gewählt hat, wie in Maillet |

---

## R1 Zurückgestellte Aufgaben bleiben sichtbar

**Befund.** „Zu Ideen“ ist die einzige Geste für „nicht jetzt“. In Maillet heißt der zweite Ort „später arbeiten“
(Gemerkt, mit leiser Zahl, älteste zuerst). In Tasqlet heißt er „noch nicht fertig gedacht“ (Ideen, ohne Zahl,
neueste oben, als Karten). Eine fertig beschriebene Aufgabe, die nur gerade nicht dran ist, landet damit zwischen
rohen Gedanken, verliert ihren Platz und taucht in keiner Zahl mehr auf. Für Ziel 1 ist das die größte Lücke: Die
Übersicht der offenen Aufgaben ist nach dem Zurückstellen nicht mehr vollständig.

**Variante A (empfohlen): Abschnitt „Zurückgestellt“ im Reiter „Ideen“.**

- Der Reiter „Ideen“ bekommt oben einen Abschnitt **Zurückgestellt**, darunter **Ideen** wie heute. Das entspricht
  „Zu erledigen“ und „Wartet auf Antwort“ unter Gemerkt in Maillet: ein Ort, zwei Abschnitte.
- Zurückgestelltes steht als **Zeile** wie unter „Danach“ (Titel, Checklisten-Fortschritt, `🔗`, Alter), nicht als
  Karte. Die Form sagt: Das ist eine Aufgabe, kein Gedanke.
- Reihenfolge: **das am längsten Zurückgestellte zuerst**, damit nichts versauert (wie Gemerkt).
- Alter leise an der Zeile: „seit 12 Tagen“. Das ist keine Frist, es wird nichts eingefärbt und nichts gemeldet.
- Der Reiter zeigt eine **leise Zahl** nur für Zurückgestelltes (wie Gemerkt). Ideen zählen weiterhin nicht.
- Werkzeuge der Zeile: „In den Fokus nehmen“ (Hauptaktion), „Danach“, „Ist noch eine Idee“ (Glühbirne: nimmt das
  Kennzeichen weg, der Eintrag wird eine gewöhnliche Idee), `⤢`. Erledigen geht hier nicht (nur die Fokus-Karte).
- Der Abschnitt erscheint nur, wenn er etwas enthält.
- Der Knopf heißt weiter **„Zu Ideen“** (entschieden am 2026-12-12). Die Meldung sagt, was geschehen ist:
  „Zurückgestellt: ‹Titel›“.

Datenmodell (Core):

- Neues Feld `parked_at: Option<DateTime<Utc>>`, ohne Angabe `null`.
- Gesetzt wird es, wenn ein Eintrag aus `focus` nach `idea` geht (Übergang „Zu Ideen“ an Karte, Zeile, Suche,
  Ausarbeitung, Wischen am Handy).
- Nicht gesetzt wird es beim Erfassen als Idee (`Alt ⏎`, `--idea`, MCP `add_task` als Idee).
- Gelöscht wird es bei jedem Wechsel aus `idea` heraus und durch „Ist noch eine Idee“.
- Invariante: `parked_at` gibt es nur bei `state = idea`. Test im Core wie bei `active`.
- Rückgängig stellt den alten Wert wieder her (ein Schritt).
- Abgleich: Das Feld reist wie jedes andere, das spätere gewinnt. Zu prüfen ist, ob ein Gerät mit älterem Stand das
  Feld beim Schreiben verliert; falls ja, gilt dasselbe Vorgehen wie bei D53 (Core und Android gemeinsam heben).
- Suche: Treffer zeigen als Ort „Zurückgestellt“ statt „Ideen“. `tasqlet list` und der Markdown-Export führen den
  Abschnitt ebenso.

**Variante B: Zurückgestelltes als eingeklappter Fuß unter „Danach“.** Der Eintrag bleibt `focus` mit Kennzeichen
und steht in „Im Blick“ unter einer Zeile „Zurückgestellt (n)“, ungezählt, wie der Fuß in Maillet. Vorteil: alle
Aufgaben auf einer Seite, „Ideen“ bleibt reines Denken. Nachteil: „nach links wischen stellt an den zweiten Ort“
gilt dann in Tasqlet nicht mehr, und „Zu Ideen“ bräuchte an Aufgaben einen anderen Namen.

**Variante C: nichts ändern.** Wer zurückstellt, nimmt „Ans Ende von „Danach““. Das gibt es schon, löst aber das
Problem nicht für alle, die „Zu Ideen“ benutzen, und „Danach“ wächst.

**Fertig, wenn:** Eine Aufgabe aus dem Fokus, die mit „Zu Ideen“ zurückgestellt wurde, steht unter
„Zurückgestellt“ über den Ideen, mit Alter; der Reiter zeigt die Zahl; „In den Fokus nehmen“ und „Ist noch eine
Idee“ räumen das Kennzeichen; eine frisch erfasste Idee erscheint dort nie.

## R2 Marke „wartet“

**Befund.** Seit D53 gibt es „Delegiert“ nicht mehr: „Wer etwas im Blick behalten will, notiert es an der
Aufgabe.“ Eine blockierte Aufgabe steht deshalb in „Danach“ wie eine machbare, zählt im Tray und löst den Hinweis
„Ist das alles dringend?“ mit aus. Maillet kennt „Wartet auf Antwort“; in Tasqlet fehlt das Gegenstück. Die
Leitlinie sagt selbst, dass Warten normaler Alltag ist, zeigt es aber nirgends.

**Vorschlag.** „Wartet“ ist **kein Zustand, sondern ein Kennzeichen** an einer Aufgabe im Fokus, in der Art von
„↩ zuletzt dran“.

- **Setzen:** Sanduhr an der Zeile unter „Danach“ und an der Fokus-Karte (bei den kleinen runden Knöpfen neben der
  Tasse). Ein Klick, keine Rückfrage.
- **An der Fokus-Karte** heißt das: „Ich kann gerade nicht weiter.“ Die Aufgabe bekommt die Marke und geht ans
  Ende von „Danach“ (wie „Ans Ende von „Danach““), die nächste steht „Bereit“.
- **An einer Zeile** bekommt sie die Marke und geht ebenfalls ans Ende. Von Hand lässt sie sich wieder verschieben.
- **Darstellung:** Zeile tritt zurück (Text in `ink-2`), davor ein bernsteinfarbener Punkt und das Wort
  „wartet“, dahinter leise „seit 3 Tagen“. Bernstein ist in der Familie schon die Farbe für „wartet“; die Regel
  „nie Farbe allein“ ist mit dem Wort erfüllt. Der Punkt nennt den Zustand und sieht immer gleich aus, nach Alter wird
  nichts gefärbt (wie Maillet M4).
- **Beenden:** „In den Fokus nehmen“ nimmt die Marke weg (es geht weiter). An der Zeile schaltet die Sanduhr sie
  auch ohne Fokuswechsel aus.
- **Zählen:** Wartende Aufgaben zählen nicht in der Zahl am Tray-Symbol und am Reiter und nicht für den Hinweis ab
  acht Einträgen. Der Tooltip nennt sie am Ende: „… · 2 warten“.
- **Abgrenzung zur Pause:** Pause heißt „ich bin weg“ und gilt global. „Wartet“ heißt „diese Aufgabe hängt an
  jemand anderem“ und gilt für eine Aufgabe.

Datenmodell (Core):

- Neues Feld `waiting_since: Option<DateTime<Utc>>`, ohne Angabe `null`.
- Invariante: nur bei `state = focus` und nie zusammen mit `active`. Jeder Wechsel aus `focus` heraus und das
  Aktivieren löschen es.
- Neue Aktion `SetWaiting(bool)`; beim Setzen wird die Aufgabe ans Ende der Fokus-Liste gestellt (ein Undo-Schritt).
- CLI: `tasqlet list` zeigt die Marke. MCP: nichts zu tun, die KI sieht nur #1, und #1 wartet nie.
- Abgleich wie bei R1.

**Text „worauf“: entschieden ist ohne Text.**

- **Ohne Text (empfohlen für den Anfang):** Die Marke ist ein Klick. Worauf man wartet, steht wie heute in der
  Notiz.
- **Mit Text:** Ein kurzes Feld „worauf“ (`waiting_for`), an der Zeile gezeigt: „wartet · auf Review von Jonas“.
  Das ist die bessere Übersicht, kostet aber eine Eingabe und holt „Delegiert an“ halb zurück. Nachrüstbar, ohne
  das Modell zu brechen.

**Fertig, wenn:** Eine Aufgabe lässt sich an Karte und Zeile als wartend kennzeichnen, steht danach leiser am
Ende von „Danach“, zählt nicht im Tray, und „In den Fokus nehmen“ hebt die Marke auf.

## R3 Brücke von Maillet nach Tasqlet

**Die Frage.** Eine gemerkte Mail ist eine offene Aufgabe, die nicht in Tasqlet steht. Wer beide Apps nutzt, hat
zwei Übersichten. Ist das ein Fall, den die Apps lösen sollen?

**Dafür spricht:** Ziel 1 will eine Übersicht. Das Konzept nennt die Übergabe schon (`KONZEPT.md` §10,
`tasqlet add --link`), und das Kit plant sie (`../../../kit/ROADMAP.md` K7: `maillet://message/<id>`, „An Tasqlet“
erscheint nur, wenn Tasqlet installiert ist).

**Dagegen spricht:** Beide Apps sollen für sich stehen. Eine Brücke ist nur am Desktop einfach, und jede Mail in
zwei Apps zu führen wäre doppelte Buchführung.

| Variante | Was geschieht | Bewertung |
|---|---|---|
| A: nicht betrachten | Nur eine Faustregel in der Doku: Was sich durch Antworten erledigt, bleibt in Gemerkt; was Arbeit braucht, legt man in Tasqlet selbst an | kein Aufwand; die Lücke bleibt bewusst |
| B: „Zu Tasqlet“ in Maillet | Aktion im Menü `⋯` der Mail: legt eine Aufgabe am Ende von „Danach“ an (Betreff als Titel, die Mail als Arbeitsmittel) und erledigt die Mail (Archiv) | schließt die Lücke am Desktop; braucht den Rückweg von Tasqlet zur Mail |
| C: wie B, die Mail bleibt gemerkt | Aufgabe und Stern zugleich | doppelte Buchführung, nicht empfohlen |

Offen bei B: Wie öffnet Tasqlet die Mail wieder (das geplante Schema `maillet://message/<id>` oder eine `.eml`)?
Was bedeutet „Erledigt“ in Tasqlet für die Mail (nichts, sie liegt schon im Archiv)? Am Handy gibt es keinen
Aufruf zwischen den Apps; dort ginge nur „Teilen → Tasqlet“ (steht in Tasqlet für Android unter „Später“).

**Entschieden:** Jetzt Variante A, die Faustregel steht im gemeinsamen Bedienkonzept (9.4). Variante B später und nur
am Desktop, zusammen mit K7 des Kits.

## R4 Angefangenes sichtbar machen

**Befund.** „In den Fokus nehmen“ ist billig, und es gibt höchstens ein „↩ zuletzt dran“. Nach drei Wechseln
liegen drei angefangene Aufgaben in „Danach“, die sich von unberührten nur durch den Checklisten-Fortschritt
unterscheiden, falls sie eine Checkliste haben. Für Ziel 2 wäre zu sehen, was schon offen auf dem Tisch liegt:
Abschließen ist leichter, wenn man weiß, was angefangen ist.

**Gegenargument.** Leitlinie 1.1: Zwischendurch etwas anderes zu tun ist normaler Alltag, das Tool zeigt das
ruhig, „ohne es als Unterbrechung zu werten“. Eine Marke darf deshalb nicht nach Vorwurf aussehen.

| Variante | Was zu sehen ist | Bewertung |
|---|---|---|
| A: Marke allein | Die Plakette der Zeile ist ein halb gefüllter Ring statt der Nummer im leeren Kreis; Tooltip „angefangen“ | ruhig, wertet nicht; empfohlen |
| B: Marke und Hinweis | wie A, dazu ab drei angefangenen eine leise Zeile unter „Danach“: „3 angefangen. Erst eine abschließen?“ | dient Ziel 2 am stärksten, drückt aber; erst nach einer Woche mit A entscheiden |
| C: Wort statt Symbol | Indikator „angefangen“ als Text wie „↩ zuletzt dran“ | deutlich, aber die Zeile wird voll |
| D: nichts | Fortschritt und „zuletzt dran“ genügen | kein Aufwand |

Die Vorschau zeigt A, B und C nebeneinander: `../.scratch/review-vorschau/index.html`, Abschnitt „Danach“.

**Entschieden:** Variante A; ob der Hinweis aus B dazukommt, zeigt eine Woche Alltag.

Datenmodell: neues Feld `started_at`, gesetzt beim ersten Aktivieren, gelöscht bei „Zu Ideen“. „↩ zuletzt
dran“ bleibt daneben bestehen und hat Vorrang in der Anzeige. Zusammen mit „wartet“ (R2) zeigt die Zeile nur
„wartet“. Der Hinweis aus B verschwindet wie der bei acht Einträgen, sperrt nichts und zählt Wartendes nicht mit.

## R5 Reste beim Abschluss

**Befund.** Das Konzept sagt nicht, was bei `✓` mit offenen Schritten geschieht: Die Aufgabe ist erledigt, die
offenen Schritte verschwinden mit ihr im Archiv. Genau hier scheitert sauberes Beenden oft: Man schließt nicht ab,
weil noch ein Rest hängt, oder man schließt ab und der Rest geht verloren.

**Vorschlag.** Erledigen bleibt ein Klick ohne Rückfrage. Der Rest wird **danach** angeboten, in der Meldung:

```
✓ Erledigt: CORE-418 Webhook-Auth        2 Schritte offen: als neue Aufgabe   Rückgängig
```

- Die zweite Aktion erscheint nur, wenn beim Erledigen Schritte offen waren.
- Sie legt **eine** neue Aufgabe an:
  - Titel: „‹alter Titel› (Rest)“, sofort umbenennbar.
  - Checkliste: die offenen Schritte, in ihrer Reihenfolge.
  - Arbeitsmittel: Kopie aller Arbeitsmittel der erledigten Aufgabe.
  - Notiz: nicht kopiert. Eine Zeile verweist zurück: „Rest von ‹alter Titel›“.
  - Ort: **ans Ende von „Danach“** (empfohlen, der Kopf soll frei werden). Variante: „Als Nächstes“ auf #2, wenn der
    Rest meist gleich folgt.
- Die erledigte Aufgabe bleibt im Archiv, wie sie war, mit ihren offenen Schritten. Das Archiv sagt die Wahrheit.
- Die Meldung bleibt mit offenen Schritten **zehn Sekunden** stehen statt sechs. Wer sie verpasst, findet die
  Aufgabe unter „Zuletzt erledigt“ in der Suche; dort gibt es dieselbe Aktion am aufgeklappten Treffer.
- Zwei Undo-Schritte: erst der Rest, dann das Erledigen.
- Der Knopf `✓` zeigt offene Schritte schon vorher im Tooltip: „Erledigt (2 Schritte offen)“.

Core: neue Aktion `SplitRest(id)` auf einen erledigten Eintrag, mit Test: offene Schritte werden kopiert, nicht
verschoben; ohne offene Schritte tut sie nichts.

**Fertig, wenn:** Nach `✓` mit offenen Schritten bietet die Meldung den Rest an, ein Klick legt die Aufgabe mit
genau diesen Schritten ans Ende von „Danach“, und zweimal Rückgängig stellt den alten Stand her.

## R6 Der letzte Haken lädt zum Abschluss ein

**Vorschlag.** Wird der letzte offene Schritt abgehakt (mindestens ein Schritt, alle erledigt):

- Der Knopf `✓` der Karte **pulsiert einmal** (Größe 1 → 1,12 → 1 in 400 ms, mit einem Schein im Akzent) und
  bleibt danach gefüllt statt umrandet, solange alle Schritte erledigt sind.
- Die Fußleiste zeigt „Alle Schritte erledigt“ statt „3/3“.
- Nichts wird automatisch erledigt, nichts fragt nach. Was fertig ist, entscheidet der Mensch (D4).
- Dasselbe geschieht, wenn ein KI-Assistent über `check_item` den letzten Schritt abhakt: Die Oberfläche reagiert
  auf den Zustand, nicht auf den Klick.
- Bei reduzierter Bewegung entfällt der Puls, die Füllung bleibt.

**Fertig, wenn:** Der letzte Haken lässt den Knopf einmal pulsieren und gefüllt stehen; ein wieder geöffneter
Schritt stellt den Umriss zurück.

## R7 Der Moment des Erledigens

**Befund.** Vorgesehen sind ein kurzer Impuls, die Meldung und das Gleiten der Karte. Die nächste Karte rückt
sofort nach. Auf den Erfolg folgt ohne Atempause die nächste Forderung, und Ziel 3 kommt im Konzept nicht vor.

**Vorschlag: eine feste Abfolge von gut einer Sekunde.**

| Zeit | Was geschieht |
|---|---|
| 0 ms | Klick auf `✓`: Der Knopf füllt sich grün (Zustandsfarbe „erledigt“), der Haken zeichnet sich in 180 ms |
| 180 ms | Die Karte gleitet 24 px nach rechts und blendet aus (300 ms): rechts heißt voran |
| 480 ms | **Ruhe.** Der Platz der Karte bleibt etwa 500 ms leer, „Danach“ springt nicht. Die Meldung erscheint: „Erledigt: ‹Titel›“ |
| ~1000 ms | Die nächste Aufgabe steigt als „Bereit“ auf (250 ms). Sie startet nicht von selbst (D4) |

- **Die Ruhe ist der Kern.** Sie ist der Moment, in dem der Kopf frei wird. „Bereit“ ohne Auto-Start verlängert
  ihn, solange man will.
- **Nie blockierend:** Der Zustand wechselt sofort im Core. Jede Taste und jeder Klick beendet die Abfolge und
  zeigt den Endzustand. Die Schnelleingabe nimmt währenddessen Text an.
- **Tray:** Das Symbol zeigt etwa zwei Sekunden den grünen Punkt („fertig“, `../../../../kit/docs/GESTALTUNG.md` §8), dann wieder
  die Zahl, um eins kleiner.
- **Kein Ton**, auch nicht einstellbar: Tasqlet liegt im Büro im Tray.
- **Rückgängig** holt die Karte von rechts zurück.
- **Reduzierte Bewegung:** Überblenden statt Gleiten, die Ruhe bleibt.
- **Schritte der Checkliste** bekommen die kleine Fassung: Der Haken zeichnet sich in 120 ms, der Fortschritt
  (Ring oder „2/4“) zählt sichtbar weiter.
- Erledigen in der Ausarbeitung läuft gleich, nur ohne Gleiten der Liste links.

**Fertig, wenn:** Die Abfolge ist in der Browser-Vorschau zu sehen und mit einem Tastendruck abzukürzen; nach
dem letzten Eintrag steht der Leerzustand aus R9.

## R8 Die Spur: „Heute erledigt“

**Befund.** Erledigtes ist nur in der Suche zu finden, am Handy gar nicht (dort A12). Nach dem Abhaken ist die
Arbeit unsichtbar. Für Ziel 3 fehlt die Bestätigung über den Moment hinaus.

**Vorschlag.**

- Am Fuß von „Im Blick“, unter „Danach“, steht leise (`ink-3`): **„Heute erledigt: 4“**.
- Ein Klick öffnet die Suche mit dem Filter „Erledigt“. Die Liste „Zuletzt erledigt“ gibt es dort schon; eine neue
  Ansicht entsteht nicht.
- Bei null steht die Zeile nicht da. Ein „0 erledigt“ wäre ein Vorwurf.
- „Heute“ ist der Kalendertag in Ortszeit, gezählt über `done_at`. Rückgängig zählt zurück.
- Der Leerzustand nimmt die Zahl auf: „Heute ist Luft. 5 erledigt.“

**Abgrenzung zu D1, D2 und „keine Auswertung“ (§1.2).** Die Zeile bestätigt, sie wertet nicht aus. Deshalb gilt:

- kein Ziel („4 von 6“), kein Vergleich mit gestern, keine Serie über Tage, kein Verlauf, kein Diagramm;
- keine Zeiten, keine Dauer;
- nichts davon im Tray.

Das braucht eine neue Entscheidung in `docs/ENTSCHEIDUNGEN.md`, die D1 um diesen Satz ergänzt: „Die Zahl der
heute erledigten Aufgaben ist Bestätigung, keine Auswertung.“ So entschieden am 2026-12-13; der Eintrag entsteht mit
dem Bau.

**Variante B:** die Zahl in der Statusleiste links statt am Fuß der Liste. Sie ist dort immer sichtbar, steht aber
neben technischen Zuständen (Speichern, Abgleich) und liest sich dann wie einer.

**Fertig, wenn:** Nach dem ersten Erledigen des Tages erscheint die Zeile, zählt mit, führt in die Liste des
Erledigten und ist am nächsten Tag wieder weg.

## R9 Belohnung dosieren

Regel für beide Apps, hier der Teil für Tasqlet:

- **Belohnt wird das Abschließen**, sonst nichts: nicht das Erfassen, nicht das Verschieben, nicht „In den Fokus
  nehmen“. Diese Handlungen bekommen die gewöhnliche kurze Rückmeldung.
- **Eine Aufgabe ist ein Moment** (R7), **ein Schritt ein kleiner** (R7, R6).
- **Der Leerzustand ist der große.** „Heute ist Luft.“ bekommt mehr Raum: der Satz in der Serife, darunter die
  Zahl aus R8, viel Weiß. Kein Konfetti, keine Figur, kein Ausrufezeichen.
- **Nichts treibt an:** keine Punkte, keine Serien, keine Ranglisten, keine Ziele. Belohnung bestätigt, sie fordert
  nichts. Das steht für Maillet schon im Bedienkonzept und gehört für Tasqlet in `KONZEPT.md` §1.2.
- In Maillet ist es umgekehrt gewichtet: Die einzelne Mail bekommt wenig, der leere Eingang viel (dort M6).

## R10 Wortlaut der Meldungen

**Regel.** Eine Meldung nennt die Sache und bestätigt die Handlung. Den Ablageort nennt sie nur,
wenn man ihn gerade selbst gewählt hat, und kein Wort aus der Technik (wie Maillet M8). Titel werden auf etwa 40 Zeichen gekürzt.

| Anlass | heute | künftig (DE) | künftig (EN) |
|---|---|---|---|
| Erledigt | „Erledigt“ | „Erledigt: ‹Titel›“ | “Done: ‹title›” |
| Erledigt, Schritte offen | „Erledigt“ | „Erledigt: ‹Titel›“ und „2 Schritte offen: als neue Aufgabe“ (R5) | “2 steps open: as a new task” |
| Zu Ideen, aus dem Fokus | „Zu Ideen gelegt“ | „Zurückgestellt: ‹Titel›“ (R1) | “Set aside: ‹title›” |
| Zu Ideen, sonst | „Zu Ideen gelegt“ | bleibt | |
| Wartet (R2) | – | „Wartet: ‹Titel›“ | “Waiting: ‹title›” |
| Rest angelegt (R5) | – | „Rest als neue Aufgabe angelegt“ | “Rest added as a new task” |
| Letzter Schritt (R6) | – | keine Meldung, nur der Puls | |

Die Texte am Handy ziehen gleich (`strings.xml`).

## R11 Widerspruch: Zähler mit „Ziel 0“

**Befund.** Das gemeinsame Bedienkonzept sagt für „Im Blick“ in beiden Apps: „Zähler: ja, Ziel ist 0“, und weiter
unten: „Zähler nur beim Fluss, nie beim Bestand“. Für Maillet stimmt das, Mails sind ein Fluss. In Tasqlet ist
„Danach“ aber ein **Vorrat an Vorhaben**. Er wird im Alltag nie leer und soll es auch nicht. Eine Zahl, die nie
null erreicht, kann nicht belohnen und drückt dauerhaft leicht. `KONZEPT.md` §4 will dagegen „leise Hinweise statt
Druck“.

| Variante | Was sich ändert | Bewertung |
|---|---|---|
| A (empfohlen): Auskunft statt Ziel | Die Zahl bleibt am Tray-Symbol und am Reiter, weil „ohne Öffnen überblicken“ ein Schwerpunkt ist. Sie wird aber nirgends als Ziel dargestellt, Wartendes zählt nicht mit (R2), und das gemeinsame Konzept bekommt für Tasqlet die Zeile „Zähler: ja, als Auskunft; kein Ziel“ | kleinster Eingriff, löst den Widerspruch im Text |
| B: keine Zahl im Tray | Das Symbol zeigt nur den Zustand (Punkt, Tasse), die Zahl steht im Tooltip | ruhiger, aber „was kommt danach?“ ist ohne Öffnen nicht mehr zu sehen |
| C: nur die Zahl der Aufgaben nach #1 ausblenden | Tray zeigt „in Arbeit“ oder „Bereit“, die Zahl nur am Kopf von „Danach“ | Zwischenweg; weicht vom Tray in Maillet ab |

Die Belohnung in Tasqlet kommt nicht aus der Zahl, sondern aus R7 und R8.

---

## Reihenfolge der Umsetzung (Vorschlag)

| Paket | Inhalt | Art |
|---|---|---|
| 1 | R10 Wortlaut, R6 letzter Haken, R7 Moment, R9 Leerzustand | nur Oberfläche, klein, wirkt sofort auf Ziel 3 |
| 2 | R5 Reste beim Abschluss | Core (`SplitRest`) und Meldung |
| 3 | R2 „wartet“, R1 „Zurückgestellt“, R4 Marke „angefangen“, Zählung nach R11 | je ein Feld im Core, Abgleich, beide Oberflächen |
| 4 | R8 „Heute erledigt“ | Oberfläche, mit neuer Entscheidung zu D1 |
| später | R3 Variante B, R4 Variante B | mit K7 des Kits; nach einer Woche Alltag |

Jedes Paket ist für sich abnehmbar. Paket 3 ändert das Datenformat und geht deshalb Desktop und Android gemeinsam
an.

## Was davon in die Android-App gehört

Das Handy hat wenig Platz und dient vor allem dem Erfassen, Nachsehen und Abhaken unterwegs. Es braucht nicht jede
Funktion, muss aber **jedes Kennzeichen verstehen**, das der Desktop setzt: Der Core ist derselbe, und was der
Abgleich bringt, darf am Handy nicht anders aussehen oder verloren gehen.

| Nr. | Android | Begründung und Form |
|---|---|---|
| R1 Zurückgestellt | **ja** | Der Abschnitt steht oben im Reiter „Ideen“ als Zeilen. „Nach links wischen“ auf Karte und Zeile setzt das Kennzeichen schon richtig, weil der Core es tut. „Ist noch eine Idee“ nur im Menü der geöffneten Aufgabe |
| R2 wartet | **ja, schlank** | Marke und zurücktretende Zeile immer. Setzen und Aufheben in der geöffneten Aufgabe und an der Fokus-Karte, kein eigener Wisch. Ein Text „worauf“ käme, wenn überhaupt, nur am Desktop zum Bearbeiten und am Handy zum Lesen |
| R3 Brücke | **nein** | Zwischen den Apps gibt es am Handy keinen Aufruf. Wenn überhaupt, später als „Teilen → Tasqlet“ |
| R4 angefangen | **nur die Marke** | Der halbe Ring in der Plakette kostet keinen Platz. Den Hinweis aus Variante B am Handy weglassen |
| R5 Reste | **ja, wenn die Meldung zwei Aktionen trägt** | Sonst zunächst nur am Desktop. Ohne Liste des Erledigten (A12) gäbe es am Handy keinen zweiten Weg zum Rest, deshalb nicht halb bauen |
| R6 letzter Haken | **ja** | Puls und Füllung, dazu der vorhandene leichte Impuls (`CLOCK_TICK`) |
| R7 Moment | **ja** | Dieselbe Abfolge. Statt des Tray-Punkts der Impuls „bestätigt“ (`CONFIRM`), der nur hier und nirgends sonst verwendet wird, damit er das Erledigen bedeutet |
| R8 Heute erledigt | **nur die Zahl** | Zeile am Fuß von „Im Blick“ und im Leerzustand, ohne Liste dahinter, solange A12 gilt. Die Daten sind da (`done_at` reist mit) |
| R9 Dosierung | **ja** | Regel, kein Bau |
| R10 Wortlaut | **ja** | Dieselben Texte |
| R11 Zähler | **betrifft das Handy kaum** | Es gibt kein Tray. Die Zahl im Kopf von „Im Blick“ folgt der gewählten Variante; Wartendes zählt nicht mit |

Nicht aufs Handy gehören: der Text „worauf“ zum Bearbeiten (R2), der Hinweis „3 angefangen“ (R4), die Liste des
Erledigten (bis A12 fällt) und alles zu R3.
