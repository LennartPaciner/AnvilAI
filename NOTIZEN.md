# Notizen

Ideen und Vorschläge, die noch nicht beschlossen oder gebaut sind. Was fest geplant ist, steht in `TODO.md`.

## Texterstellung

### Langtext-Modus

**Status:** Idee, noch nicht gebaut (15.12.2026)

**Ziel:** Auf Wunsch bis zu 10.000 Wörter mit einer einzigen Anfrage.

**Warum nötig:** Das Modell hört von selbst auf, wenn es seine Antwort für fertig hält, meist nach wenigen Tausend Token. Beispiel: Eine Antwort endete nach 3.969 Token, obwohl im Kontext noch rund 127.000 frei waren. Ein höheres Limit erlaubt nur mehr Text, erzwingt ihn aber nicht.

**Ablauf:** Die App steuert die Länge, nicht das Modell.

1. Ziellänge angeben, z. B. 10.000 Wörter.
2. Das Modell erstellt eine Gliederung, z. B. 10 Abschnitte mit je 1.000 Wörtern.
3. Die App lässt die Abschnitte nacheinander schreiben. Das Modell sieht dabei immer den ganzen bisherigen Text.
4. Die App zählt die Wörter und lässt zu kurze Abschnitte verlängern.
5. Alles erscheint als eine Antwort und lässt sich jederzeit stoppen.
6. Man kann dabei auch eine Mindestlänge angeben optional die mindestens erreicht werden muss an Wörtern

**Aufwand beim Schreiben (geschätzt):** 10.000 Wörter sind grob 16.000 bis 20.000 Token. Bei 67 Token pro Sekunde dauert das etwa 5 Minuten, mit Gedankengängen länger.

**Grenzen:**

- Die Länge wird ungefähr erreicht, nicht auf das Wort genau.
- Kleine Modelle können sich wiederholen oder sich widersprechen.
- Der gesamte Text muss in den Kontext passen.

**Verworfen:** Dem Modell das Beenden verbieten (`ignore_eos` in llama.cpp). Ist es inhaltlich fertig, wiederholt es sich oder schreibt Unsinn.

**Bis dahin von Hand:** Diesen Prompt schicken und danach jeweils „weiter“ schreiben.

> Schreibe einen Text über [Thema] mit insgesamt 10.000 Wörtern. Erstelle zuerst nur eine Gliederung mit 10 Abschnitten. Danach schreibst du bei jedem „weiter“ genau den nächsten Abschnitt mit mindestens 1.000 Wörtern. Fasse nichts zusammen und schreibe kein Fazit vor dem letzten Abschnitt.

### Anzeige unter jeder Antwort

**Status:** Idee, noch nicht gebaut

- Länge der Antwort
- Grund für das Ende: vom Modell beendet, gestoppt oder Kontext voll
- Knopf „Weiterschreiben“

### Fortschrittsbalken beim Warten auf die Antwort

**Status:** gewünscht, noch nicht gebaut

**Heute:** Es steht nur „Wartet auf die Antwort …“ da. Während das Modell nachdenkt, bleibt der Text stehen, auch wenn im Hintergrund schon etwas passiert.

**Zu beachten:** Wie lang eine normale Antwort wird, weiß vorher niemand. Ein Balken mit Prozent wäre dort geraten. Vorschlag je nach Phase:

- **Anfrage wird gelesen:** echter Balken, falls die Engine den Fortschritt meldet (noch zu prüfen)
- **Modell denkt nach oder schreibt:** laufender Balken ohne Prozent, dazu Phase, vergangene Zeit und bisherige Länge
- **Langtext-Modus:** echter Balken, weil die Ziellänge bekannt ist, z. B. „Abschnitt 4 von 10, 3.800 von 10.000 Wörtern“

### Anfrage abbrechen

**Status:** gewünscht, Grundfunktion vorhanden

**Heute:** Während einer Antwort wird „Senden“ zu „Stopp“. Das bricht die Anfrage auch in der Engine ab, und der bisherige Text bleibt stehen.

**Vorschläge zur Verbesserung:**

- Knopf auffälliger machen, am besten direkt beim Fortschrittsbalken
- Abbruch auch mit der Esc-Taste
- Abgebrochene Antworten als „Abgebrochen“ kennzeichnen
- Nach dem Abbruch anbieten: Anfrage bearbeiten, neu senden oder weiterschreiben

### Überarbeitete Oberfläche

**Status:** gewünscht, noch nicht gebaut

**Noch offen:** Was genau stört an der jetzigen Oberfläche, und gilt das nur für den Chat oder für die ganze App?

**Vorschläge für den Chat:**

- Fortschritt, Abbruch und die Anzeige unter jeder Antwort zusammen gestalten
- Anfrage und Antwort deutlicher voneinander absetzen
- Antworten formatiert anzeigen: Überschriften, Listen, Code
- Knöpfe zum Kopieren und Neu-Erzeugen an jeder Antwort
- Liste gespeicherter Chats an der Seite

### Voller Kontext im Chat

**Status:** Idee, noch nicht gebaut

**Heute (mit kleinem Testmodell und 512 Token Kontext geprüft, 15.12.2026):**

- **Voll während einer Antwort:** Die Antwort bricht mitten im Text ab, ohne dass die App den Grund nennt.
- **Verlauf beim Senden zu lang:** Die Engine lehnt die Anfrage ab (`exceed_context_size_error`). Die App zeigt nur „Die Antwort konnte nicht erzeugt werden“, und jede weitere Anfrage in diesem Chat scheitert ebenso.
- Es wird nichts automatisch gekürzt. Alte Gedankengänge werden nicht wieder mitgeschickt und belegen nur während ihrer Antwort Platz.

**Bis dahin von Hand:** Wichtiges herauskopieren und den Verlauf leeren, oder das Modell mit größerem Kontext neu laden.

**Vorschlag:**

1. Anzeige, wie voll der Kontext ist, z. B. „42.000 von 131.072“, mit Warnung ab etwa 80 %.
2. Klare Meldung, wenn der Kontext voll ist, in beiden Fällen.
3. Danach die Wahl: ältere Nachrichten zusammenfassen, die ältesten weglassen oder einen neuen Chat beginnen. Nichts davon geschieht ohne Hinweis.

**Zu beachten:** Das Zusammenfassen braucht selbst Platz im Kontext und muss deshalb angeboten werden, bevor er ganz voll ist.

### Mitscrollen während der Antwort

**Status:** gewünscht, noch nicht gebaut

**Ziel:** Sobald der User selbst scrollt, bleibt die Ansicht stehen, auch wenn die Antwort weiterläuft. Ohne Eingriff scrollt sie wie bisher mit.

**Heute:** Das Mitscrollen stoppt erst, wenn man mehr als 60 Pixel vom Ende entfernt ist (`src/pages/ChatPage.tsx`). Wahrscheinliche Ursache des Problems, noch nicht getestet: Bei kleinen oder langsamen Bewegungen zieht der nächste Textteil die Ansicht zurück, bevor diese Grenze erreicht ist.

**Vorschlag:**

- Jede Bewegung nach oben stoppt das Mitscrollen sofort, egal ob mit Mausrad, Scrollbalken, Tastatur oder Touch.
- Es beginnt wieder, wenn der User ganz nach unten scrollt oder eine neue Anfrage sendet.
- Solange es gestoppt ist, führt ein kleiner Knopf „Nach unten“ zurück ans Ende.

### Maximale Antwortlänge und Top P

**Status:** vorerst aus der Oberfläche entfernt (16.12.2026), vielleicht später wieder

**Heute:** Rechts neben dem Chat stehen nur noch Systemprompt und Temperatur. Die Antwortlänge hat keine eigene Grenze, für Top P gilt der Standard der Engine oder des Modells. Im Rust-Teil sind beide Werte weiter vorhanden. Zum Wiedereinblenden reicht es, sie in `src/pages/ChatPage.tsx` aus `HIDDEN_PARAMS` zu nehmen.

**Mögliche Ergänzungen:**

- Maximale Länge verständlicher machen: Hinweis, dass sie nur eine Obergrenze ist und der Gedankengang mitzählt, dazu die ungefähre Wortzahl
- Getrennt davon eine Ziellänge für den Langtext-Modus
- Top P besser erklären und den geltenden Standardwert anzeigen
- Fertige Voreinstellungen, z. B. „Sachlich“, „Ausgewogen“ und „Kreativ“, die Temperatur und Top P zusammen setzen

### Chatverlauf speichern

**Status:** gewünscht, noch nicht gebaut (siehe auch Phase 3 in `TODO.md`)

**Heute:** Der Verlauf und der Systemprompt sind nach dem Beenden der App weg. Auch ein Neustart der App während der Entwicklung löscht sie.

**Vorschlag:**

- Automatisch lokal in der vorhandenen Datenbank speichern, ohne Speichern-Knopf
- Auch während einer laufenden Antwort regelmäßig sichern, damit nach einem Absturz möglichst wenig fehlt
- Mehrere Chats in einer Liste: neu, öffnen, umbenennen, durchsuchen
- Einzelne Chats löschen und alle auf einmal. „Verlauf leeren“ im offenen Chat gibt es schon.
- Pro Chat mitspeichern: Systemprompt, Modell und Antwort-Einstellungen
- Export als Datei, siehe „Chatverlauf exportieren“

**Noch offen:** Soll der Gedankengang mitgespeichert werden, und soll es Chats geben, die bewusst nicht gespeichert werden?

### Rechtes Seitenfenster

**Status:** gewünscht, Einklappen vorhanden, Vergrößern noch nicht gebaut

**Ziel:** Das Fenster rechts neben dem Chat lässt sich einklappen und nach links breiter ziehen, z. B. für lange Systemprompts.

**Heute:** Einklappen geht über das Symbol oben rechts im Chat. Die Breite ist fest, und nach einem Seitenwechsel ist das Fenster wieder offen.

**Vorschlag:**

- Linken Rand mit der Maus ziehen, Doppelklick stellt die Standardbreite wieder her
- Mindest- und Höchstbreite, damit der Chat immer lesbar bleibt
- Das Feld für den Systemprompt wächst mit und nutzt den zusätzlichen Platz
- Knopf zum Einklappen besser sichtbar machen, am besten direkt am Fenster
- Breite und Zustand merken, auch nach einem Neustart

### Systemprompt: großes Fenster und Speichern pro Modell

**Status:** gewünscht, noch nicht gebaut

**Ziel:** Der Systemprompt lässt sich optional in einem großen Popup-Fenster lesen und bearbeiten und wird pro Modell gespeichert.

**Heute:** Es gibt nur das kleine Feld rechts neben dem Chat. Der Inhalt gilt für alle Modelle gemeinsam und ist nach dem Beenden der App weg.

**Popup-Fenster:**

- Knopf „Vergrößern“ am Feld, das kleine Feld bleibt für kurze Änderungen
- Viel Platz zum Schreiben und Lesen, mit Anzeige der ungefähren Länge in Token, weil der Systemprompt Platz im Kontext belegt
- „Übernehmen“ und „Abbrechen“, bei ungespeicherten Änderungen vor dem Schließen nachfragen

**Speichern pro Modell:**

- Jedes Modell hat seinen eigenen Systemprompt, der beim Modellwechsel automatisch erscheint
- Er bleibt nach einem Neustart erhalten
- Prompt von einem anderen Modell übernehmen können

**Zusammenspiel mit gespeicherten Chats (Vorschlag):** In `TODO.md` ist der Systemprompt pro Chat geplant. Beides passt zusammen: Der Prompt des Modells ist die Vorgabe für neue Chats. Jeder Chat merkt sich seinen eigenen Stand, damit spätere Änderungen alte Chats nicht verändern.

### Chatverlauf exportieren

**Status:** gewünscht, noch nicht gebaut

**Ziel:** Einen Chat als formatierte Textdatei speichern und dabei wählen, ob die eigenen Prompts enthalten sind oder nur die Antworten.

**Auswahl beim Export:**

- **Inhalt:** Prompts und Antworten oder nur die Antworten
- **Format:** Markdown (`.md`, behält Überschriften, Listen und Code) oder reiner Text (`.txt`, ohne Formatierungszeichen)
- **Optional dazu:** Gedankengang, Systemprompt sowie Modell und Datum, standardmäßig aus

**Aufbau der Datei:**

- Mit Prompts: „Du“ und „Antwort“ als klar getrennte Abschnitte
- Nur Antworten: fortlaufender Text ohne Zwischentitel, damit ein in mehreren Teilen geschriebener Text direkt am Stück lesbar ist

**Zu beachten:**

- Speicherort und Dateiname wählt der User, vorhandene Dateien werden nur nach Rückfrage überschrieben
- Umlaute müssen in gängigen Programmen richtig erscheinen (UTF-8)
- Geht auch ohne gespeicherte Chats und könnte deshalb schon vorher gebaut werden

**Mögliche Erweiterung:** Einzelne Antworten exportieren, später auch als Word oder PDF.

## Bilderstellung

Was gebaut ist, steht in `DESIGN.md`, „Bild-Seite“.

### Referenzbild: Option „Ohne“

**Status:** gewünscht, noch nicht gebaut (16.12.2026)

**Heute:** Bei „Was soll übernommen werden?“ ist immer eine Art markiert, auch wenn kein Bild gewählt ist. Ohne Bild hat sie keine Wirkung, das ist aber nicht zu erkennen.

**Ziel:**

- „Ohne“ steht als erste Option vor Aufbau, Stil, Person und Vorlage und ist die Vorgabe.
- Bei „Ohne“ entsteht das Bild nur aus dem Prompt. Die LoRA für Stil oder Person lädt die App dann nicht automatisch mit.
- Schon gewählte Bilder bleiben erhalten, werden aber nicht verwendet. So lässt sich schnell mit und ohne Referenz vergleichen.
- „Als Referenzbild“ an einem fertigen Bild schaltet von „Ohne“ auf eine passende Art um.

## Videoerstellung

**Vorgeschlagene Reihenfolge (16.12.2026):**

1. Warteschlange mit Varianten, weil ein Clip bei 864 × 480 schon 7 bis 9 Minuten dauert
2. Sofortige Rückmeldung beim Start und Formatauswahl
3. Entwurf und Endfassung, baut auf der Warteschlange auf
4. Clip fortsetzen (gebaut) und hochskalieren
5. Restzeit schätzen und Galerie (Galerie steht in `TODO.md`, Phase 4 und 5)

„Warteschlange mit Varianten“ und „Entwurf und Endfassung“ sind unter „Ideen aus ComfyUI“ beschrieben.

### Endbild und Referenzbilder

**Status:** gewünscht, noch nicht gebaut (16.12.2026)

**Heute:** Bei Videos geht nur ein Startbild.

**Ziel:**

- **Endbild:** Zusätzlich zum Startbild ein Bild wählen, mit dem das Video endet (`--end-img`).
- **Referenzbilder:** Ein oder mehrere Bilder vorgeben, damit z. B. Figuren gleich aussehen (`--ref-image`, mehrfach möglich). Im Prompt heißen sie `<Picture 1>`, `<Picture 2>` und so weiter. Die App zeigt die Nummer am Bild an.

**Zu beachten:**

- Start- und Endbild gehen bei MiniMax-H3 nicht zusammen mit Referenzbildern. Die App lässt eins von beidem wählen.
- Es hängt vom Modell ab: `fl2va` ist für Start- und Endbild, `ref2va` für Referenzbilder, Hybrid-Fassungen für beides. In der Datei selbst ist der Unterschied nicht zu sehen, deshalb eventuell den User wählen lassen.
- Mehr Referenzbilder brauchen mehr Speicher und Zeit. Auf 12 GB VRAM testen.
- Die Engine nimmt auch Videos und Ton als Referenz an. Das wäre eine spätere Erweiterung.

**Reihenfolge:** Zuerst das Endbild, weil es fast wie das Startbild funktioniert.

### Formatauswahl

**Status:** vorgeschlagen, noch nicht gebaut

**Heute:** Breite und Höhe werden als Zahlen eingetippt. Man muss wissen, welche Werte zum Modell passen.

**Ziel:** Form und Größe mit je einem Klick wählen, die App trägt Breite und Höhe ein.

| | Quer (wie YouTube) | Hoch (wie TikTok) | Quadrat |
|---|---|---|---|
| **Klein**, zum Testen | 608 × 352 | 352 × 608 | 448 × 448 |
| **Mittel** | 864 × 480 | 480 × 864 | 640 × 640 |
| **Groß**, langsam | 1120 × 640 | 640 × 1120 | 832 × 832 |

**Zu beachten:**

- **Entschieden:** Die Zahlenfelder für Breite und Höhe bleiben vorerst sichtbar. Die Knöpfe kommen nur dazu und füllen sie aus.
- Alle Werte sind Vielfache von 32, sonst rundet die Engine.
- Passende Größen hängen vom Modell ab und gehören deshalb in `templates.json`.
- Mit Startbild das Format vorschlagen, das am besten zum Bild passt. Vorher prüfen, was die Engine mit einem abweichenden Startbild macht (zuschneiden oder verzerren).

### Clip fortsetzen

**Status:** gebaut (16.12.2026), siehe `DESIGN.md`, „Video-Seite“. Das Zusammenfügen ist noch offen.

**Ziel:** Ein Knopf am fertigen Video nimmt das letzte Bild als Startbild für den nächsten Clip. So entstehen längere Szenen aus kurzen Stücken.

**Zu beachten:**

- Das Bild muss dafür als Datei gespeichert werden. Es gehört in den Datenordner, nicht ins Projekt.
- Bewegung und Ton gehen nicht nahtlos weiter, und die Qualität kann mit jedem Stück nachlassen.

**Mögliche Erweiterung:** Die Stücke zu einem Video zusammenfügen.

### Fertige Clips hochskalieren

**Status:** gewünscht, noch nicht gebaut

**Heute:** Für ein größeres Video muss man den Clip neu erstellen. Das dauert lange, und das Ergebnis sieht meist anders aus.

**Ziel:**

- Am fertigen Video gibt es einen Knopf „Hochskalieren“, z. B. auf das Doppelte. Inhalt und Bewegung bleiben gleich.
- Das ist freiwillig und läuft nie automatisch.
- Ergebnis ist ein neues Video in der Liste, mit Ton und denselben Angaben. Das Original bleibt erhalten.
- Fortschritt und Abbruch wie beim Erstellen

**Zu beachten:**

- Braucht ein eigenes, kleines Upscaler-Modell (ESRGAN). Die App muss es beim Einlesen erkennen. Fehlt es, sagen, was gebraucht wird.
- `sd-cli` kann hochskalieren (`--upscale-model`), nimmt dafür laut Quelltext aber nur ein einzelnes Bild an oder skaliert direkt beim Erstellen. Für fertige Clips müsste die App jedes Bild einzeln hochskalieren und das Video neu zusammensetzen. Vorher messen, wie lange das dauert.
- Jedes Bild wird für sich bearbeitet, dadurch kann es flimmern. Spezielle Video-Upscaler sind besser, brauchen aber mehr Speicher und vermutlich eine andere Engine.
- Hochskalieren macht schärfer und größer, repariert aber keine falschen Hände, Gesichter oder Bewegungen.

**Passt zu:** „Entwurf und Endfassung“ unter „Ideen aus ComfyUI“

### Sofortige Rückmeldung beim Start

**Status:** gewünscht, noch nicht gebaut

**Heute:** Nach dem Ruhezustand reagieren „Erstellen“ und das Laden eines Modells verzögert. Der Ladebalken beim Video erscheint erst, wenn die Engine gestartet ist. Bis dahin ist nicht zu erkennen, ob der Klick angekommen ist.

**Ziel:**

- Sofort nach dem Klick reagiert die Oberfläche: Der Knopf ist gesperrt, und ein Ladebalken mit „Wird vorbereitet …“ erscheint.
- Danach zeigt die App, was gerade passiert: vorbereiten, Modell laden, Schritte berechnen, Video speichern.
- Dauert das Vorbereiten ungewöhnlich lange, erscheint ein Hinweis, z. B. „Nach dem Ruhezustand kann der erste Start länger dauern.“
- Das gilt auch beim Laden eines Textmodells.

**Zu beachten:**

- Zuerst messen, wo die Zeit nach dem Ruhezustand verloren geht. Vor dem Start prüft die App Dateien, beendet ein geladenes Textmodell, fragt die Hardware ab und startet die Engine. Vielleicht lässt sich die Verzögerung selbst verkürzen.
- Keine erfundenen Prozentwerte. Solange der Fortschritt unbekannt ist, läuft der Balken ohne Zahl.
- Schlägt das Vorbereiten fehl, verschwindet der Balken, der Fehler erscheint und der Prompt bleibt stehen.
- Doppelte Klicks dürfen keinen zweiten Start auslösen.

### Restzeit schätzen

**Status:** vorgeschlagen, noch nicht gebaut

**Ziel:** Vor dem Start und während der Erstellung anzeigen, wie lange es ungefähr dauert, gelernt aus den bisherigen Clips mit demselben Modell.

**Zu beachten:** Auflösung, Länge, Schritte und Ladezeit zählen einzeln. Ohne passende Clips nichts anzeigen statt zu raten.

## Leistung und Hardware

### Engine-Grenzen an die Hardware anpassen

**Status:** gewünscht, noch nicht gebaut

**Heute:** Die Grenzen stehen fest im Code und gelten auf jedem PC gleich. Gemessen sind sie nur auf einem Gerät (16 Kerne, 12 GB VRAM, 64 GB RAM) und nur mit Text.

| Grenze | Fester Wert | Stelle |
|---|---|---|
| CPU | höchstens 75 % | `CPU_PERCENT` in `job.rs` |
| Priorität auf CPU und Grafikkarte | eine Stufe niedriger | `job.rs` |
| Freier VRAM bei Video | 1 GB | `--max-vram -1` in `sd.rs` |
| Freier VRAM bei Text | 1 GB | `RESERVE` in `suggest.rs` |
| Freier RAM bei Video | ein Achtel, mindestens 4 GB | `ram_budget` in `hardware.rs` |

**Warum das nicht überall passt:**

- Kleine PCs: Bei 4 Kernen lassen 75 % nur einen Kern frei. Bei 8 GB RAM sind 4 GB Reserve die Hälfte.
- Kleine Grafikkarten: 1 GB ist bei 6 GB VRAM viel, bei 24 GB wenig.
- Mehrere Grafikkarten oder ein Monitor an der integrierten Grafik: Dann braucht die Karte fürs Rechnen kaum Reserve.
- Reine KI-PCs: Dort soll die Engine alles nutzen dürfen.

**Ziel:**

- Die App schlägt die Grenzen aus der erkannten Hardware vor.
- In den Einstellungen lassen sie sich ändern, z. B. mit den Stufen „Sparsam“, „Ausgewogen“ und „Volle Leistung“ und eigenen Werten für Erfahrene.
- Gespeichert wird nur die eigene Wahl. Vorschläge passen sich so neuer Hardware an.

**Zu beachten:** Auf unterschiedlicher Hardware testen, auch mit AMD und Intel. Die Werte auch bei Video messen, nicht nur bei Text.

## Ideen aus ComfyUI

**Status:** Ideensammlung, nichts davon beschlossen oder gebaut (16.12.2026). Vorbild ist [ComfyUI](https://github.com/Comfy-Org/ComfyUI) 0.49.1, nach Doku und README, nicht selbst getestet.

**Leitlinie:** AnvilAI bleibt einfach und offline. Übernommen wird der Nutzen, nicht die Node-Oberfläche. Was in Phase 4 und 5 geht, hängt davon ab, was `sd-server` kann (Phase 0 in `TODO.md`).

### Zuerst interessant

#### Einstellungen in der Datei speichern

**Vorbild:** Ein erzeugtes Bild oder Video ins Fenster ziehen, und der ganze Ablauf samt Seed ist wieder da.

**Für AnvilAI:**

- Prompt, Seed, Parameter, Modell und Engine-Version zusätzlich zur Datenbank in die Bild- oder Videodatei schreiben
- Datei ins Fenster ziehen stellt die Einstellungen wieder her, auch auf einem anderen PC
- Fehlt das Modell, klar sagen, welches gebraucht wird

**Zu beachten:** Wer die Datei weitergibt, gibt auch den Prompt weiter. Deshalb beim Export „ohne Einstellungen“ anbieten.

**Heute:** Bei Bildern und Videos stehen die Angaben in einer JSON-Datei daneben, „Einstellungen übernehmen“ setzt sie wieder ein. Es fehlen die Angaben in der Videodatei selbst und das Hineinziehen.

**Passt zu:** Phase 4, „Einstellungen eines Bildes erneut verwenden“

#### Fertige Vorlagen

**Vorbild:** Vorlagen-Bibliothek mit startklaren Abläufen und Vorschaubild.

**Für AnvilAI:**

- Vorlagen nach Aufgabe, z. B. „Foto“, „Illustration“, „Bild animieren“, mit passenden Parametern
- Anzeigen, welche Modellart und welche Teile fehlen. Heruntergeladen wird nichts.
- Eigene Einstellungen als Vorlage speichern, als Datei weitergeben und einlesen
- Als Daten ablegen, nicht im Code, wie schon `templates.json`

#### Warteschlange mit Varianten

**Vorbild:** Aufträge einreihen und nebenbei weiterarbeiten.

**Für AnvilAI, zusätzlich zur geplanten Job-Queue:**

- Mehrere Seeds oder Werte auf einmal einreihen und nebeneinander vergleichen
- Reihenfolge ändern, anhalten, einzelne Aufträge löschen

#### Entwurf und Endfassung

**Vorbild:** In der H3-Anleitung zuerst klein testen, dann in voller Größe erzeugen.

**Für AnvilAI:**

- Umschalter „Entwurf“ (kleine Auflösung, wenige Schritte) und „Endfassung“
- Knopf „In voller Qualität erzeugen“ am Entwurf

**Zu beachten:** Bei anderer Auflösung entsteht trotz gleichem Seed meist ein anderes Bild. Näher am Entwurf bleibt es, wenn dieser hochskaliert und leicht überarbeitet wird.

### Später

#### Features verketten

**Vorbild:** Ergebnisse direkt weiterverarbeiten, z. B. Bild erzeugen, animieren, Ton ergänzen.

**Heute:** Ein fertiges Bild lässt sich mit einem Klick als Startbild für ein Video verwenden.

**Für AnvilAI:** Knöpfe am Ergebnis wie „Animieren“, „Hochskalieren“ oder „Bearbeiten“ statt eines Node-Editors. Danach eventuell gespeicherte Abläufe aus mehreren Schritten.

**Passt zu:** „Workflows“ in Abschnitt 5 von `TODO.md`

#### Bilder gezielt bearbeiten

- Bereich markieren und ersetzen (Inpainting)
- Bild über den Rand hinaus erweitern (Outpainting)
- Hintergrund entfernen
- Hochskalieren

#### Sprechblasen und Text auf Bilder setzen

**Status:** Idee für später (16.12.2026)

**Warum:** Bildmodelle schreiben Text oft fehlerhaft, besonders längere Sätze und Umlaute. Beim Bearbeiten verändern sie außerdem leicht den Rest des Bildes.

**Für AnvilAI:**

- Auf ein fertiges Bild eine Sprechblase ziehen, Text eintippen, Größe und Richtung der Spitze anpassen. Das braucht kein Modell.
- Auch Gedankenblasen und einfachen Text ohne Blase anbieten.
- Das Ergebnis als Kopie speichern, das Original bleibt unverändert.

**Zu beachten:** Schriften müssen lokal vorliegen. Die Position der Blasen mitspeichern, damit sich der Text später noch ändern lässt.

#### Ergebnis genauer steuern

- LoRAs auswählen und ihre Stärke einstellen
- Pose, Tiefe oder Umrisse aus einem Bild vorgeben (ControlNet)
- Referenzbilder, damit Figuren und Stil gleich bleiben
- Bei Videos Start- und Endbild festlegen

#### Nur Geändertes neu berechnen

**Vorbild:** Nach einer Änderung läuft nur der betroffene Teil neu.

**Für AnvilAI:** Bei gleichem Prompt den Schritt des Text-Encoders überspringen. Geht nur, wenn die Engine es unterstützt.

#### Assistent für Einstellungen

**Vorbild:** Comfy Agent plant und baut Abläufe nach einer Beschreibung.

**Für AnvilAI:** Ein lokales Textmodell verbessert Prompts oder schlägt Einstellungen vor, ganz ohne Cloud. Der User bestätigt jede Änderung.

**Zu beachten:** Es läuft nur eine schwere Engine gleichzeitig. Ein Wechsel zwischen Text- und Bildmodell kostet Ladezeit.

#### Musik, Sprache und 3D

**Vorbild:** ComfyUI erzeugt auch Songs, Sprache und 3D-Modelle. Für AnvilAI erst nach Text, Bild und Video, jeweils über eine eigene Engine.

### Bewusst nicht übernehmen

- **Node-Editor als Hauptansicht:** mächtig, aber für Einsteiger unübersichtlich
- **Kostenpflichtige Cloud-Modelle:** widersprechen dem Offline-Grundsatz
- **Erweiterungen mit fremdem Code:** Sicherheitsrisiko. Neue Möglichkeiten kommen über Engines und Vorlagen.
