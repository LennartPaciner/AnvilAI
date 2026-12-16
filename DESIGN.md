# AnvilAI: Aufbau und Entscheidungen

Stand: 16.12.2026, Version 0.1.0. Beschreibt, was gebaut ist, warum, und was sich verbessern lässt. Der Gesamtplan steht in [TODO.md](TODO.md), Regeln für Agenten in [AGENTS.md](AGENTS.md).

## Letzte Änderungen

- **16.12.2026, Clip fortsetzen:** Ein Knopf am fertigen Video und an jedem Eintrag unter „Bisherige Videos“ nimmt dessen letztes Bild als Startbild für das nächste und setzt den Prompt wieder ein.
- **16.12.2026, Referenzbild:** Aufbau, Stil oder Person aus vorhandenen Bildern übernehmen. Dazu Vollbild, LoRAs nach Modell sortiert, Knopf zum Ordner, und das letzte Ergebnis bleibt je Seite stehen. Nach dem Update einmal **Neu einlesen**.
- **16.12.2026, Bild:** Bilder aus Text erzeugen. Die App erkennt rund 25 Bildmodell-Familien und nennt zu jeder die passenden Zusatzdateien. Nach dem Update einmal **Neu einlesen**.
- **16.12.2026, Navigation:** Die Einträge links lassen sich mit der Maus umsortieren.
- **16.12.2026, Prompts:** Neue Seite zum Speichern, Filtern, Einsetzen und Löschen von Prompts.
- **16.12.2026, Zahnrad:** Die erweiterten Einstellungen der Video-Seite stehen in einem eigenen Fenster.
- **16.12.2026, Stummschalten:** Ein Klick auf das Lautsprecher-Symbol im Player schaltet den Ton aus und wieder ein.
- **16.12.2026, Video-Bedienung:** Prompt beim laufenden Video, Lautstärkeregler, „Einstellungen übernehmen“, mehrere LoRAs mit Stärke, Videoverlauf leeren.
- **16.12.2026, Agenten:** `AGENTS.md` angelegt, `CLAUDE.md` verweist darauf.
- **16.12.2026, Leistung:** Engines lassen CPU, Grafikkarte und Speicher für andere Programme frei, siehe „PC bleibt benutzbar“.
- **16.12.2026, Video:** Videos aus Text oder Startbild erzeugen, mit Fortschritt, Abbruch und Player.
- **16.12.2026, Info-Seite:** Einführung zu Text, Bild und Video mit Modellempfehlungen und Links zum Kopieren.

## Was die App jetzt kann

- Modellordner oder einzelne Dateien einlesen (GGUF und safetensors, auch geteilte Modelle)
- Art, Bauart, Größe und benötigte Teile erkennen, die Art lässt sich von Hand ändern
- Hardware analysieren und daraus Ladeeinstellungen vorschlagen
- Textmodelle über `llama-server` laden und in einem Testchat ausprobieren
- Bilder aus Text über `sd-cli` erzeugen, mit allen Bildmodellen, die diese Engine kann
- Aufbau, Stil oder Person aus vorhandenen Bildern übernehmen, soweit das Modell es kann
- Kurze Videos aus Text oder Startbild über `sd-cli` erzeugen und abspielen, auch mit mehreren LoRAs
- Einstellungen eines fertigen Bildes oder Videos übernehmen und anpassen, ein Bild als Startbild für ein Video nehmen
- Ein fertiges Video mit einem neuen Clip fortsetzen, ausgehend von seinem letzten Bild
- Auf der Info-Seite nachlesen, wie Text-, Bild- und Videomodelle funktionieren und welche sich lohnen
- Prompts speichern, durchsuchen und im Chat, beim Bild oder beim Video wieder einsetzen
- Einstellungen, Modelle und Engines dauerhaft speichern

**Noch nicht:** einzelne Bildstellen bearbeiten, Endbild und Referenzbilder für Videos, mehrere Bilder auf einmal, Warteschlange, Chatverlauf speichern, mitgelieferte Engine, Galerie.

## Starten

```powershell
npm.cmd install        # einmalig
npm.cmd run app        # Entwicklungsmodus mit Live-Aktualisierung
npm.cmd run check      # Lint, Build und alle Tests
npm.cmd run app:build  # Installer bauen (noch ungetestet)
```

`npm.cmd` statt `npm`, weil Windows PowerShell das gleichnamige Skript `npm.ps1` in der Standardeinstellung blockiert. Wird `npm.cmd` nicht gefunden, VS Code nach der Node-Installation einmal komplett neu starten.

Für Textmodelle brauchst du einmalig eine Engine:

1. Auf der [Release-Seite von llama.cpp](https://github.com/ggml-org/llama.cpp/releases) das Windows-Paket für deine Grafikkarte laden. Für NVIDIA ist das CUDA samt `cudart`-Paket im selben Ordner, Vulkan läuft auf den meisten Karten ohne Zusatzpaket.
2. Entpacken, z. B. nach `C:\KI\llama.cpp`.
3. In AnvilAI unter **Einstellungen > Engines** die `llama-server.exe` auswählen.

Danach unter **Modelle** einen Ordner hinzufügen, ein Modell wählen und laden.

Für Bilder und Videos kommt eine zweite Engine dazu:

1. Auf der [Release-Seite von stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp/releases) das Paket mit `win-vulkan-x64` laden und entpacken, z. B. nach `C:\KI\sd`.
2. Unter **Einstellungen > Engines** die `sd-cli.exe` auswählen.
3. Bild- oder Videomodell samt Text-Encoder und VAE in den Modellordner legen und **Neu einlesen**. Welche Dateien ein Modell braucht, steht auf der Seite „Modelle“. Text-Encoder im nvfp4-Format laufen nur in ComfyUI.

## Aufbau

```
src/                    Oberfläche (React, TypeScript)
  api.ts                einzige Verbindung zum Rust-Kern
  state.tsx             gemeinsamer Zustand, Fehlerbehandlung
  i18n.ts               alle sichtbaren Texte
  guide.ts              Inhalte der Info-Seite
  types.ts              Datentypen, gespiegelt aus Rust
  avi.ts                zerlegt Videodateien für den Player
  clip.ts               LoRA-Auswahl und Einstellungen eines fertigen Bildes oder Videos
  reference.ts          vorgegebene Bilder: welche Art gilt, was mitgeschickt wird
  nav.ts                Reihenfolge der Navigation
  prompts.ts            gespeicherte Prompts: hinzufügen und filtern
  sound.ts              Lautstärke und Stummschalten im Player
  pages/, components/   Seiten und Bausteine
src-tauri/
  resources/templates.json   Wissen über Modellarten
  resources/krea2-person.dgl Ablauf der Engine für „Person“ bei Krea 2
  src/
    commands.rs         Schnittstelle zur Oberfläche
    db.rs               SQLite und Migrationen
    hardware.rs         Hardwareprofil, freier Speicher
    offline.rs          Netzsperre für Fenster und Engine
    firewall.rs         optionale Sperre durch die Windows-Firewall
    models/             Einlesen, Erkennung, Verzeichnis, Vorschläge
    engine/
      mod.rs            Adapter: was eine Engine kann und welche Werte sie annimmt
      llama.rs, sd.rs   Adapter für llama-server (Text) und sd-cli (Bild, Video)
      manager.rs        lädt Textmodelle und überwacht sie
      media.rs          Aufträge für Bild und Video, Fortschritt, Dateien
      process.rs        startet jede Engine und liest ihre Ausgabe
      job.rs            beendet Engines mit der App, begrenzt CPU und Priorität
      args.rs           prüft zusätzliche Argumente
      chat.rs           Chat mit der Text-Engine
```

### So läuft das Einlesen

1. **Lesen:** `gguf.rs` und `safetensors.rs` lesen nur den Dateikopf, nie die Gewichte. Das geht auch bei sehr großen Dateien schnell.
2. **Erkennen:** `detect.rs` vergleicht Metadaten, Tensornamen und bei Bedarf Tensormaße mit den Vorlagen. Über die Maße unterscheidet es Dateien, die innen gleich heißen, z. B. Qwen3 4B und 8B oder die VAEs von SDXL und Flux. Der erste Treffer gilt, ohne Treffer bleibt das Modell „Nicht erkannt“.
3. **Speichern:** `registry.rs` legt den Eintrag an. Beim erneuten Einlesen bleiben eigene Einstellungen erhalten.
4. **Vorschlagen:** `suggest.rs` rechnet mit Modellgröße, Kontextbedarf und freiem Speicher.

### So läuft das Laden

1. Der passende Adapter baut den Programmaufruf.
2. `manager.rs` startet die Engine auf einem zufälligen lokalen Port mit zufälligem Schlüssel.
3. Die Überwachung fragt, bis das Modell bereit ist, und meldet danach auch Abstürze.

### So entsteht ein Bild oder Video

1. `create_media` in `commands.rs` sammelt Modell, Zusatzdateien und Werte und entlädt ein geladenes Textmodell.
2. `sd.rs` baut den Aufruf, `media.rs` startet `sd-cli` und liest den Fortschritt aus der Ausgabe.
3. Das Ergebnis liegt im Datenordner, Bilder als PNG unter `images`, Videos als AVI unter `videos`. Daneben liegt eine JSON-Datei mit Prompt, Seed, Werten, Modell, Zusatzdateien, LoRAs und vorgegebenen Bildern. Dateien stehen dort als Pfad.
4. `Picture.tsx` zeigt das Bild, `Viewer.tsx` im Vollbild. Bei Videos zerlegt `avi.ts` die Datei, `VideoPlayer.tsx` zeigt die Bilder und spielt den Ton.

**Clip fortsetzen:** `lastFrame` in `avi.ts` holt das letzte Einzelbild aus dem Video, `save_frame` legt es unter `frames` im Datenordner ab. Je Video gibt es dort höchstens eine JPEG-Datei, bei Videos aus anderen Ordnern mit einem Kürzel für den Pfad im Namen. Den Prompt liest die App aus der JSON-Datei neben dem Video. Die App löscht sie nicht, weil „Einstellungen übernehmen“ sie später wieder brauchen kann.

Eigene Wahl von Zusatzdateien steht als `part.<rolle>` bei den Werten des Modells. Passt genau eine Datei, nimmt die App sie von selbst.

**Was passt, steht in den Vorlagen:** Jede Datei kann eine `family` haben (z. B. `Qwen3 4B` oder `Flux-VAE`), und ein Modell nennt unter `wants`, welche es braucht. Auch gewöhnliche Textmodelle haben eine, weil viele Bildmodelle sie als Text-Encoder benutzen. Sie bleiben trotzdem Textmodelle für den Chat. Andere Dateien lassen sich von Hand wählen.

Steckt schon ein Teil in der Modelldatei (`bundled`) oder ist gar keins gewählt, übergibt `sd.rs` sie mit `--model`, sonst mit `--diffusion-model`. Nur so liest die Engine die enthaltenen Teile mit.

LoRAs stehen als `lora.<modell>` mit ihrer Stärke bei den Werten. Die Engine sucht LoRAs nur in einem Ordner. Liegen sie verstreut, übergibt `sd.rs` den gemeinsamen Oberordner und im Prompt den Weg von dort, z. B. `<lora:LoRA\stil.safetensors:0.7>`. Die alte Form `part.lora` (eine LoRA, Stärke 1) gilt weiter, bis die Auswahl geändert wird.

**Wofür eine LoRA ist:** Die Vorlagen erkennen es an Tensornamen und Maßen. `target` sagt Bild oder Video, `fits` nennt die Modellfamilien. `loraGroup` in `clip.ts` macht daraus die Gruppen der Auswahl.

**Bilder vorgeben:** Jedes Modell nennt in der Vorlage unter `inputs`, welche Arten es kann, wie viele Bilder und welche Dateien dafür nötig sind. `suggest.rs` prüft, ob alles da ist, und liefert `enabled`.

| Art | Aufruf | Nötig |
|---|---|---|
| Startbild (Video) | `--init-img` | nichts |
| Aufbau | `--init-img` mit `--strength` | nichts |
| Stil (Krea 2) | `--ref-image`, höchstens 2 | Style-LoRA, mmproj |
| Person (Krea 2) | Skript `krea2-person.dgl`, höchstens 2: Ort, Person | Identity-LoRA v1, mmproj |
| Vorlage | `--ref-image`, mehrfach | je nach Modell mmproj |

- Die LoRA für Stil und Person setzt die App selbst mit Stärke 1 ein. Hat der User sie auch in der Liste, gilt seine Stärke.
- Enthält der Text-Encoder schon das Bildverständnis (`includes`), entfällt die mmproj-Datei.
- „Person“ kann `sd-cli` nur als Skript (`-M dgl`). Es liegt zur Laufzeit unter `scripts` im Datenordner und enthält keinen Prompt, alle Werte kommen als `--dgl-arg`. Prompt-Stärke, Flow Shift und negativer Prompt wirken dabei nicht.
- Weicht das Seitenverhältnis ab, schneidet die Engine bei Aufbau und Person mittig zu, sie verzerrt nicht.
- Eigene Wahl des Users steht als `input.<art>` (`on` oder `off`) bei den Werten des Modells.

„Einstellungen übernehmen“ rechnet `clip.ts` aus der JSON-Datei zurück: Modell und Dateien findet es über den Pfad, das Modell notfalls über den Namen. Gespeichert wird nur, was vom Vorschlag abweicht, dazu immer der Seed.

## Oberfläche

| Seite | Was sie macht |
|---|---|
| Chat | Textmodell wählen und laden, Testchat mit Systemprompt. Der Verlauf ist nach dem Beenden weg. |
| Bild, Video | siehe unten |
| Galerie | Platzhalter |
| Prompts | siehe unten |
| Modelle | Ordner und Dateien einlesen, Details, Ladeeinstellungen. Bei Bild- und Videomodellen führt „Zum Bild“ oder „Zum Video“ weiter, weil sie erst beim Erzeugen laden. |
| Info | Themen mit Erklärungen, Empfehlungen und kopierbaren Links |
| Einstellungen | Engines, Modellordner, Hardware, Darstellung, Offline-Sperre |

Die Statusleiste unten zeigt immer geladenes Modell oder laufenden Auftrag, freien Speicher und das Engine-Protokoll.

### Navigation

- Einen Eintrag links gedrückt halten und ziehen verschiebt ihn, auch zwischen der oberen und der unteren Gruppe. Esc bricht ab, ein normaler Klick öffnet weiter die Seite. Mit der Tastatur geht es mit Alt und Pfeil hoch oder runter.
- Die Reihenfolge steht in der Einstellung `nav_order` und übersteht Neustarts. Kommt später eine Seite dazu, erscheint sie hinter ihrem üblichen Vorgänger (`nav.ts`).

### Bild-Seite

Bild und Video sind dieselbe Seite (`CreatePage.tsx`) und verhalten sich gleich. Was unter „Video-Seite“ steht, gilt auch hier, außer:

- **Mitte:** statt des Players das fertige Bild. „Als Startbild fürs Video“ wechselt zur Video-Seite und setzt es dort ein.
- **Vollbild:** Klick auf das Bild oder „Vollbild“. Klick oder Esc schließt, die Pfeiltasten blättern durch die Liste, das Mausrad zoomt bis 8-fach, Ziehen verschiebt.
- **Referenzbild (rechts):** Bilder wählen, entfernen und sortieren. „Als Referenzbild“ am fertigen Bild und in der Liste nimmt ein erzeugtes. Gehen mehrere Arten, fragt die Seite „Was soll übernommen werden?“: Aufbau, Stil, Person oder Vorlage. Beim Aufbau stellt ein Regler ein, wie viel sich ändern darf (Vorgabe 75 %). Der Prompt kommt immer dazu.
- **Modellwechsel:** Gewählte Bilder bleiben. Kann das neue Modell die gewählte Art nicht, schickt die App sie nicht mit und sagt das. Sie weicht nie still auf eine andere Art aus.
- **Rechts außerdem:** keine Länge und keine Bildrate.
- **Startwerte:** Größe, Schritte und Prompt-Stärke kommen aus der Vorlage der Modellfamilie.
- **Unbekanntes Modell:** Wählt man bei einem nicht erkannten Modell die Art „Bild“, bietet die Seite alle Zusatzdateien an, verlangt aber keine.
- Ausgeblendete Namen stehen in `hidden_images`. Jede Seite hat ihren eigenen Entwurf.

### Video-Seite

- **Mitte:** laufendes Video mit Prompt (höchstens drei Zeilen), Schritt, vergangener Zeit und Startbild, danach der Player. Darunter die bisherigen Videos.
- **Letztes Ergebnis:** Es bleibt stehen, bis das nächste fertig ist. Der Fortschritt steht so lange darüber. Jede Seite merkt sich ihren letzten Auftrag samt Abbruch oder Fehler, ein Auftrag der anderen Seite ändert daran nichts. Nach einem Neustart der App beginnt sie leer, die Liste bleibt.
- **Player:** Lautstärke bei jedem Start 30 %, danach für alle Videos gleich bis zum Beenden. Das Lautsprecher-Symbol schaltet stumm und wieder auf die vorige Lautstärke, auch nach dem Ziehen auf 0. Wer den Regler bewegt, hebt „stumm“ auf. Ohne Ton gibt es weder Symbol noch Regler.
- **Fertiges Video:** „Im Ordner zeigen“ öffnet den Explorer. „Einstellungen übernehmen“ setzt Prompt, Seed, Werte, Modell, Startbild, Zusatzdateien und LoRAs ein. Fehlende Dateien nennt die App, fehlt das Modell, ändert sie nichts. Bei Videos aus der ersten Fassung bleiben Startbild und Zusatzdateien, wie sie gerade eingestellt sind.
- **Als neuen Clip fortsetzen:** am fertigen Video und als Symbol an jedem Eintrag unter „Bisherige Videos“, geht also auch nach einem Neustart und mit älteren Videos. „Letztes Bild aus Video“ rechts beim Startbild öffnet dafür den Videoordner: So gehen auch ausgeblendete Videos und AVI-Dateien aus anderen Ordnern. Setzt das letzte Bild des Videos als Startbild ein, ersetzt ein schon gewähltes und holt den Prompt zurück. Steht im Feld ein anderer Prompt, fragt die App vorher. Modell, Seed und alle übrigen Werte bleiben, wie sie gerade eingestellt sind. Ist zum Video kein Prompt gespeichert, bleibt das Feld unverändert. Den Knopf gibt es nur, wenn das gewählte Modell ein Startbild annimmt.
- **Verlauf:** Videos lassen sich einzeln oder alle auf einmal ausblenden und wieder zeigen. Die Dateien bleiben immer im Ordner. Die ausgeblendeten Namen stehen in der Einstellung `hidden_videos`.
- **Unten:** Prompt und „Erstellen“, während eines Auftrags „Stopp“. Nach dem Start wird das Feld leer, scheitert der Start, bleibt der Prompt stehen. Nach Abbruch oder Fehler holt „Prompt wieder einsetzen“ ihn zurück. Einen anderen Prompt im Feld ersetzt die App nie ohne Rückfrage. Fehlt die Engine oder eine Datei, steht dort, was zu tun ist.
- **Oben rechts:** Das Zahnrad öffnet die erweiterten Einstellungen: negativer Prompt, Prompt-Stärke (CFG), Flow Shift, Bilder pro Sekunde, Sampler, Scheduler und zusätzliche Argumente. Sie gelten für das gewählte Modell und werden sofort gespeichert, auch wenn man das Fenster mitten in der Eingabe mit Esc schließt. Welche Werte dort stehen, legt der Adapter mit `expert` fest. Auf der Seite „Modelle“ bleiben sie eingeklappt unter den Ladeeinstellungen. Im selben Fenster lässt sich je Modell festlegen, welche Bilder man vorgeben kann (automatisch, immer, nie), und „Ordner öffnen“ führt zu den fertigen Dateien. Das Zahnrad gibt es auch ohne passendes Modell.
- **Rechts:** Startbild mit Vorschau (nur wenn das Modell eins annimmt), einfache Einstellungen und Zusatzdateien (Text-Encoder, VAEs, LoRAs mit Stärke). Zur Auswahl stehen nur LoRAs für Videos, auf der Bild-Seite nur die für Bilder: zuerst die passenden, dann die für andere Modelle, dann „Nicht erkannt“. Schon gewählte bleiben sichtbar, unpassende mit Hinweis. Fehlt eine, steht dabei, welche gebraucht wird. Ohne VAE für den Ton entsteht ein stummes Video.
- Prompt und Startbild bleiben bei einem Seitenwechsel erhalten, nach dem Beenden nicht.
- Ohne eigenen Seed würfelt die App einen und zeigt ihn beim fertigen Video. So lässt es sich wiederholen. Einen festen Seed setzt „Wieder zufällig“ zurück.
- Es läuft ein Auftrag zur Zeit, Bild und Video zusammen gezählt. Läuft auf der anderen Seite einer, ist „Erstellen“ gesperrt und ein Hinweis nennt den Grund. Auch ein Textmodell lässt sich so lange nicht laden.

### Prompts-Seite

- **Speichern:** oben auf der Seite mit Angabe, wofür der Prompt ist (Text, Bild, Video), oder mit dem Lesezeichen neben dem Eingabefeld im Chat, beim Bild und beim Video. Denselben Prompt gibt es je Art nur einmal.
- **Filtern:** nach Art und nach Suchwörtern. Alle Wörter müssen vorkommen, Reihenfolge und Großschreibung sind egal. Neue stehen oben.
- **Einsetzen:** „Im Chat einsetzen“, „Im Bild einsetzen“ und „Im Video einsetzen“ wechseln auf die Seite. Steht dort schon etwas anderes, fragt die App vorher.
- **Löschen:** einzeln oder alle angezeigten, immer mit Rückfrage. Danach sind sie wirklich weg.
- Die Liste liegt als Einstellung `prompts` in der Datenbank im Datenordner und übersteht Neustarts. Ein gespeicherter Prompt lässt sich nicht bearbeiten, nur neu speichern.
- Der angefangene Text im Chat bleibt bei einem Seitenwechsel jetzt erhalten.

## Entscheidungen

| Entscheidung | Grund |
|---|---|
| Sprachmodelle werden ohne Namensliste erkannt | Jedes GGUF mit Schichten, Kontextlänge und Tokenizer gilt als Textmodell. So funktionieren auch künftige Bauarten. |
| Modellwissen liegt in JSON statt im Code | Neue Bild- und Videomodelle brauchen nur einen Eintrag, kein neues Programm. |
| Gespeichert werden nur eigene Werte, nie Vorschläge | Vorschläge passen sich neuer Hardware an, ohne deine Werte zu überschreiben. |
| Belegt die Engine Speicher, zählt er für Vorschläge als frei | Beim Wechsel wird zuerst entladen. Sonst schlüge die App viel zu kleine Werte vor. |
| Parameterfelder kommen aus dem Adapter | Eine neue Engine bringt ihre Felder selbst mit. |
| Bild und Video über `sd-cli` statt `sd-server` | Ein Prozess pro Auftrag: Abbrechen heißt beenden, danach ist der Speicher frei. Dafür lädt das Modell jedes Mal neu. |
| Bild und Video teilen sich Seite, Aufträge und Aufruf | Sie brauchen fast dasselbe. Neue Funktionen kommen so beiden zugute. |
| Ein Feld „Referenzbild“ statt drei Funktionen | Die Frage „Was soll übernommen werden?“ versteht man ohne Fachwissen. LoRA und Technik dahinter wählt die App. |
| Dateiname als Hinweis, User kann umschalten | `fl2va`, `ref2va`, Edit-Fassungen und die Krea-LoRAs für Stil und Person sind innen gleich gebaut. Der Name hilft meistens, sicher ist er nicht. |
| Skript mit festen Platzhaltern statt einer Datei pro Auftrag | So landet kein Prompt in einer Hilfsdatei, und es bleibt nichts liegen. |
| Unpassende Zusatzdateien wählt die App nie von selbst | Ein falscher Text-Encoder oder eine falsche VAE führt zu Fehlern oder kaputten Bildern. Lieber fehlt die Datei sichtbar. |
| Der Prompt bleibt im PNG | Die Engine schreibt ihn von sich aus hinein, so lässt sich ein Bild auch später noch zuordnen. Wer ein Bild weitergibt, gibt ihn mit. `--disable-image-metadata` unter „Zusätzliche Argumente“ schaltet es ab. |
| AVI mit eigenem Player | WebView2 spielt AVI nicht ab, MP4 braucht FFmpeg, und das WebM der Engine hat dort keinen Ton. |
| Letztes Bild unverändert aus der Videodatei | Die Engine speichert jedes Bild als JPEG. Ohne neues Komprimieren geht beim Fortsetzen nichts zusätzlich verloren. |
| Fortsetzen übernimmt nur Startbild und Prompt | Alles Übrige holt „Einstellungen übernehmen“. So lässt sich der nächste Clip auch mit anderen Werten erstellen. |
| Videoverlauf leeren blendet nur aus | Fertige Videos kosten Zeit. Die App löscht sie nie von selbst, das geht nur im Ordner. |
| Dateien eines Videos als Pfad gespeichert | Die Nummern in der Datenbank ändern sich, wenn ein Modell neu eingelesen wird. |
| Gespeicherte Prompts als eine Einstellung statt eigener Tabelle | Reicht für eine Liste dieser Größe und braucht keine Migration. |
| Ziehen in der Navigation mit Zeiger-Ereignissen | Das Ziehen des Browsers fängt Tauri unter Windows für Dateien ab. |
| Nutzerdaten liegen außerhalb des Projekts | Prompts, Chats, Videos und Modelle gelangen so nicht ins Git. `.gitignore` sperrt sie zusätzlich im Projektordner. |
| Engine läuft in einem Windows Job Object | Windows beendet sie auch, wenn AnvilAI abstürzt. |
| Schlüssel als Umgebungsvariable | Er steht so nicht in der Prozessliste. |
| `--host`, `--port` und Schlüssel sind gesperrt | Sonst könnte ein Zusatzargument die Engine ins Netzwerk öffnen. |
| Version wird erst nach Rückfrage gelesen | Dabei wird ein fremdes Programm ausgeführt. |
| Fehler bestehen aus Code und Detail | Die Oberfläche übersetzt den Code. Ein Test prüft, dass jeder Code einen Text hat. |

### PC bleibt benutzbar

Gilt für jede Engine, weil alle über `process.rs` starten.

| Was | Grenze |
|---|---|
| CPU | höchstens 75 %, niedrigere Priorität als normale Programme (`job.rs`) |
| Grafikkarte | niedrigere Priorität. Die Auslastung zeigt trotzdem fast 100 %, aber der Desktop kommt zuerst dran. |
| VRAM | Text: Vorschläge lassen 1 GB frei. Bild und Video: `--max-vram -1` |
| RAM bei Bild und Video | ein Achtel, mindestens 4 GB, bleibt frei (`Memory::ram_budget`). Was nicht passt, lädt die Engine von der Platte nach. |

**Gemessen** mit Qwen3.5 9B (16.12.2026): Auf der Grafikkarte blieb der Desktop so flüssig wie im Leerlauf. Nur auf der CPU mit allen 32 Threads lag der ganze PC bei 84 statt 100 %, das Modell schrieb dabei 5,6 statt 7,2 Token/s.

### Offline-Betrieb

Die Grundsperre ist immer aktiv, es gibt keinen Schalter. Erlaubt ist nur Verkehr innerhalb des PCs.

| Stelle | Sperre |
|---|---|
| Oberfläche | CSP verbietet fremde Adressen, `offline.rs` verhindert das Öffnen fremder Seiten |
| WebView2 (Microsoft) | Startargumente in `tauri.conf.json` schalten Hintergrunddienste ab und lösen nur lokale Namen auf |
| Engine | keine geerbten `LLAMA_`- und `HF_`-Variablen, toter Proxy, netzfähige Zusatzargumente gesperrt, bei `llama-server` zusätzlich `--offline` |
| Rust-Kern | spricht nur mit der Engine auf `127.0.0.1`, ohne Proxy und Weiterleitungen |

**Gemessen** über je rund 80 Sekunden mit dem Netzwerkprotokoll von WebView2: Ohne Sperre gingen Daten an `edge.microsoft.com` und `config.edge.skype.com`, mit Sperre 0 Bytes.

**Grenze:** Die Engine ist ein fremdes Programm. AnvilAI startet sie offline, kann ihr das Netz aber nicht selbst entziehen. Dafür gibt es die Firewall-Option. `npm install` und der erste Rust-Build brauchen beim Entwickeln Internet, die fertige App nicht.

**Firewall-Option** (Einstellungen > Offline): Legt je eine ausgehende Blockierregel für `anvilai.exe` und jede Engine an, in der Gruppe „AnvilAI“. Ausschalten entfernt die ganze Gruppe.

- Die App liest den Zustand direkt aus Windows und speichert ihn nicht selbst. So stimmt die Anzeige auch, wenn jemand die Regeln außerhalb der App ändert.
- WebView2 ist nicht enthalten, weil andere Apps dieselbe Programmdatei nutzen. Dafür gilt die Grundsperre.
- Regeln hängen am Dateipfad. Nach einer neuen Engine oder einem Umzug zeigt die App „Nicht gesperrt“ und bietet das Vervollständigen an.
- Die Entwicklungsversion und die installierte App haben verschiedene Pfade und brauchen je eine eigene Regel.

### Gestaltung

Ruhige, kühle Stahltöne in Hell und Dunkel. Glut-Orange bedeutet immer nur eines: Dieses Modell lädt gerade oder ist geladen. Die Statusleiste zeigt Modell und freien Speicher auf jeder Seite. Schrift ist Segoe UI aus Windows, es wird nichts nachgeladen.

## Anpassen

**Info-Seite:** Texte, Modelle und Links stehen in `src/guide.ts`. Bei Änderungen `GUIDE_DATE` mitziehen. Links lassen sich nur kopieren, weil die App keine fremden Seiten öffnet.

**Eigene Modellart:** Datei `%LOCALAPPDATA%\AnvilAI\templates.json` anlegen, dann **Neu einlesen**. Eigene Vorlagen haben Vorrang.

```json
[
  {
    "label": "Mein Videomodell",
    "kind": "video",
    "needs": ["vae", "text_encoder"],
    "wants": { "text_encoder": ["UMT5-XXL"] },
    "defaults": { "seconds": 2, "fps": 24 },
    "match": { "tensors": ["motion_blocks.", "patch_embed."] }
  }
]
```

- `kind`: `text`, `image`, `video` oder `component`. Bei `component` gehört eine `role` dazu: `vae`, `audio_vae`, `llm`, `text_encoder` (T5), `clip_l`, `clip_g`, `vision_projector` (mmproj) oder `lora`.
- `target` und `fits`: nur bei LoRAs, `image` oder `video` und die `family` der passenden Modelle.
- `inputs`: Bilder, die man dem Modell vorgeben kann, z. B. `{ "mode": "template", "max": 4, "names": ["edit"] }`. `mode` ist `start`, `layout`, `style`, `person` oder `template`, `needs` nennt zusätzliche Dateien, `names` und `without_names` prüfen den Dateinamen, `manual` heißt: nur nach Einschalten durch den User.
- `includes`: Rollen, die eine Datei gleich mit erfüllt.
- `needs`: Rollen der Dateien, die das Modell zusätzlich braucht.
- `wants`: welche `family` zu einer Rolle passt. Ohne Angabe passt jede Datei mit dieser Rolle. Die Namen stehen in `resources/templates.json`.
- `family`: was eine Datei genau ist. Die Oberfläche zeigt diesen Namen an.
- `defaults`: Startwerte zum Erzeugen, Namen wie in den Parametern des Adapters. Optional.
- `match`: `architecture`, `tensors`, `any_tensors` (einer genügt), `names` (Dateiname), `without_tensors`, `sizes`, `metadata`. `sizes` nennt zu einem Teil des Tensornamens Maße, die vorkommen müssen, z. B. `{ "embed_tokens.": [2560] }`. Alle angegebenen Bedingungen müssen zutreffen.

**Neue Engine:** `Adapter` aus `engine/mod.rs` umsetzen, in `ADAPTERS` eintragen und neue Parameter in `i18n.ts` beschriften.

**Neue Datenbankfelder:** neuen Eintrag ans Ende von `MIGRATIONS` in `db.rs`, bestehende nie ändern.

**Getrennter Testbestand:** Umgebungsvariable `ANVILAI_DATA_DIR` auf einen anderen Ordner setzen.

## Geprüft

Auf diesem PC (RTX 5070 Ti Laptop, 12 GB) mit `llama.cpp` b13341, Vulkan-Version:

- 52 Rust-Tests und 28 Oberflächentests
- Clip fortsetzen, im Browser mit nachgestelltem Rust-Kern und selbst gebautem Testvideo: richtiges Bild, Prompt, Rückfrage mit Abbrechen und Ersetzen, Start mit dem neuen Startbild, Video ohne Angaben, beschädigtes Video, Modell ohne Startbild, direkt aus der Liste nach neu geladener Seite, über die Dateiauswahl (nachgestellt)
- Referenzbild, Vollbild mit Zoom und Pfeiltasten, LoRA-Gruppen, Ordner-Knopf, Umschalter im Zahnrad, letztes Ergebnis über Seitenwechsel und neue Aufträge hinweg, Übernehmen und Modellwechsel durchgeklickt, im Browser mit nachgestelltem Rust-Kern
- Erkennung von 43 LoRAs an echten Dateien (meist nur Dateiköpfe): Krea 2, Z-Image, Flux.1, Flux.2, Chroma, Qwen-Image, SDXL, SD 1.5, SD 3.5, Anima, MiniMax-H3, Wan, LTX, HunyuanVideo. Eine Flux.2-LoRA mit wenigen Schichten blieb „Nicht erkannt“.
- Bild-Seite durchgeklickt, im Browser mit nachgestelltem Rust-Kern: erstellen, Fortschritt, Anzeige, Einstellungen übernehmen, als Startbild verwenden, Prompt merken und einsetzen, fehlende Dateien, unbekanntes Modell, Fehler, Ausblenden, gesperrte Video-Seite während eines Bildes
- Bildaufträge mit einem nachgestellten Programm, der Aufruf folgt Quelltext und Anleitung der Engine
- Video mit `sd-cli` master-1248 (Vulkan) und MiniMax-H3 (pruned int8, Text-Encoder Q4_K_M): drei Clips mit Ton, 480 × 224, 39 Bilder, 8 Schritte, je 70 bis 92 Sekunden. Davon sind grob 40 Sekunden Laden und Prompt auswerten.
- Video mit zwei LoRAs (Turbo und eine zweite, je Stärke 1): drei Clips, 864 × 480, 2 Sekunden, 8 Schritte, je 7 bis 9 Minuten, zwei davon mit Startbild. Vom User in der App erstellt, also auch mit der neuen Bedienung. Die Bildqualität ist nicht bewertet.
- Video: Fehler und Abbruch mit einem nachgestellten Programm, Player mit einer selbst gebauten AVI-Datei
- Neue Bedienung der Video-Seite durchgeklickt, im Browser mit nachgestelltem Rust-Kern und selbst gebautem Testvideo: Prompt, Lautstärke während der Wiedergabe, Übernehmen mit fehlenden Dateien, LoRAs, Ausblenden und Einblenden
- Navigation umsortieren, im Browser mit nachgestelltem Rust-Kern: ziehen in beide Gruppen, Esc, Klick, Tastatur und neu laden der Seite
- Prompts-Seite, im Browser mit nachgestelltem Rust-Kern: speichern, filtern, einsetzen mit Rückfrage, löschen und neu laden der Seite. Das Speichern von Einstellungen über einen Neustart prüft ein eigener Rust-Test.
- Fenster für erweiterte Einstellungen, im Browser mit nachgestelltem Rust-Kern: öffnen, Werte ändern, Schließen per Knopf und Esc, zurück zum Vorschlag
- Stummschalten im Player mit Maus und Tastatur, im Browser mit selbst gebautem Testvideo: während der Wiedergabe, nach dem Ziehen auf 0 und beim Wechsel des Videos. Gemessen am Lautstärkewert, nicht gehört.
- Erkennung an 49 echten Dateien, darunter Krea 2, Z-Image, Flux.1, Flux.2, Chroma, Qwen-Image, SDXL, SD 1.5, SD 3.5, Anima, Ovis, MiniMax-H3, VAEs und Text-Encoder. Von den meisten lagen nur die Dateiköpfe vor. Wan, LTX und HunyuanVideo wurden mit einer früheren Fassung geprüft.
- Laden, Chat, Stopp und Modellwechsel mit zwei kleinen Textmodellen (Qwen2.5 0.5B, SmolLM2 135M)
- Zwei größere Modelle auf der GPU bei 131.072 Token Kontext: Qwen3.5 9B (64 Token/s) und Gemma 4 12B (48 Token/s), direkt mit der Engine gemessen. Die Schätzung des Kontextspeichers traf genau: 4.096 MB und 2.528 MB.
- Beschädigtes Modell, falsches Programm als Engine, gesperrtes Argument
- App hart beendet: keine Engine blieb übrig, der VRAM war wieder frei
- Neustart: Modelle, eigene Parameter und Engine waren noch da

**Nicht geprüft:** Clip fortsetzen in der fertigen App (samt Dateiauswahl) und mit der echten Engine, also auch wie gut der Übergang aussieht, Aufbau, Stil, Person und Vorlage mit der echten Engine (Aufruf und Skript folgen ihrem Quelltext und ihren Beispielen), Vollbild und Ordner-Knopf in der fertigen App, ein echtes Bild mit der Engine, also auch Startwerte, Geschwindigkeit und Speicherbedarf bei Bildern, die Erkennung von Flux.3, Iris, ERNIE, Boogu, Nucleus, PixArt, LongCat, HiDream, SenseNova und Z-Image L2P an echten Dateien (Merkmale aus dem Quelltext der Engine), andere LoRA-Stärken als 1 und LoRAs aus verschiedenen Ordnern mit der echten Engine (der Aufruf folgt ihrem Quelltext), Auflösungen über 864 × 480, andere Videomodelle wie Wan, wie benutzbar der PC während eines Videos bleibt, Anlegen und Entfernen der Firewall-Regeln mit Administratorrechten, Modelle, die nicht ganz in den VRAM passen, CUDA-Version, AMD- und Intel-Karten, mehrere Grafikkarten, Installer, Betrieb mit abgeschaltetem Netzwerkadapter.

## Bekannte Grenzen

- **Speicherschätzung:** Rechnet Schicht für Schicht mit einem 16-Bit-Kontextcache und 1 GB Reserve. Sparsame Schichten (gleitendes Fenster, Mischbauarten) zählen nur, wenn die Datei sie angibt, sonst ist der Wert eine Obergrenze. Für Bild und Video zählt nur die Dateigröße des Hauptmodells, nicht die der Zusatzteile.
- **Freier VRAM:** Nur auf NVIDIA messbar, sonst wird mit dem gesamten VRAM gerechnet.
- **Integrierte Grafik:** Alles unter 2 GB eigenem Speicher gilt als integriert. Meldet eine integrierte Karte mehr, wird sie fälschlich mitgezählt.
- **Passende Teile:** Die VAEs von Flux und SD3 sind innen gleich, ebenso die von SD 1 und SDXL sowie Wan 2.1 und Qwen-Image. Liegen zwei davon vor, musst du wählen.
- **Turbo oder nicht:** Das verrät die Datei nicht. Bei Krea 2, Z-Image, Flux.2 Klein und ERNIE gelten die Startwerte für die Turbo-Fassung. Die Basisfassung braucht mehr Schritte und mehr Prompt-Stärke.
- **Bildmodelle mit Sonderdateien:** Modelle, die einen eigenen Tokenizer oder ein zweites Modell brauchen (z. B. Ming-Image, Lens, Ideogram 4), gehen höchstens über „Zusätzliche Argumente“.
- **Ähnliche Bauarten:** Manche Bild- und Videomodelle sind innen fast gleich. Dann hilft die Auswahl von Hand.
- **Bild- und Videomodelle laden jedes Mal neu:** auch beim selben Modell, siehe Entscheidungen. Geladen halten wurde besprochen und vorerst verworfen.
- **Video-Maße:** Die Engine rundet Breite und Höhe auf Vielfache von 32 und die Bildanzahl auf einen Wert, der zum Modell passt. Ein Clip wird dadurch etwas länger als eingestellt.
- **Clip fortsetzen:** Geht nur mit AVI-Dateien, wie die App sie erzeugt, nicht mit MP4. Der neue Clip kennt nur das letzte Bild. Bewegung und Ton gehen nicht nahtlos weiter, und die Qualität kann mit jedem Stück nachlassen. Die Clips bleiben einzelne Dateien.
- **LoRAs auf verschiedenen Laufwerken:** gehen nicht zusammen, die App sagt das beim Start.
- **LoRA passt nicht zum Modell:** Die App sortiert nach Modellfamilie, sperrt aber nichts. Flux und Chroma unterscheidet sie bei LoRAs nicht, ebenso wenig Wan mit 5B und 14B.
- **Krea 2, Person:** nur mit den Identity-LoRAs der Version 1. Version 2 braucht einen anderen Ablauf, den die Engine nicht beschreibt. Umbenannte Dateien erkennt die App nicht als Stil- oder Person-LoRA, dann im Zahnrad „Immer anbieten“ wählen und die Datei rechts selbst aussuchen.
- **Ein Modell gleichzeitig:** Parallelhalten ist geplant, aber nicht gebaut.

## Verbesserungen

**Als Nächstes sinnvoll**
1. Chatverlauf speichern und Markdown darstellen
2. Warteschlange für Bilder und Videos
3. Simulierte Engine für automatische Tests des ganzen Ladevorgangs

**Später**
- Passende VAEs und Text-Encoder pro Bauart vorschlagen und fest zuordnen
- Schätzung aus gemessenen Werten lernen: Verbrauch nach dem Laden speichern
- Suche und Filter in der Modellliste, sobald sie lang wird
- Einlesen im Hintergrund mit Fortschritt, unveränderte Dateien überspringen
- Datentypen für TypeScript automatisch aus Rust erzeugen, statt sie doppelt zu pflegen
- Freien VRAM auch auf AMD und Intel messen
- Engine-Version pro Modell wählen
