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
- Mehrere Chats in einer Liste: neu, öffnen, umbenennen, löschen, durchsuchen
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
