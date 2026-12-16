# AnvilAI: Aufbau und Entscheidungen

Stand: 16.12.2026, Version 0.1.0. Beschreibt, was gebaut ist, warum, und was sich verbessern lässt. Der Gesamtplan steht in [TODO.md](TODO.md), Regeln für Agenten in [AGENTS.md](AGENTS.md).

## Letzte Änderungen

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
- Kurze Videos aus Text oder Startbild über `sd-cli` erzeugen und abspielen, auch mit mehreren LoRAs
- Einstellungen eines fertigen Videos übernehmen und anpassen
- Auf der Info-Seite nachlesen, wie Text-, Bild- und Videomodelle funktionieren und welche sich lohnen
- Einstellungen, Modelle und Engines dauerhaft speichern

**Noch nicht:** Bilder erzeugen, Warteschlange für Videos, Chatverlauf speichern, mitgelieferte Engine, Galerie.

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

Für Videos kommt eine zweite Engine dazu:

1. Auf der [Release-Seite von stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp/releases) das Paket mit `win-vulkan-x64` laden und entpacken, z. B. nach `C:\KI\sd`.
2. Unter **Einstellungen > Engines** die `sd-cli.exe` auswählen.
3. Videomodell, Text-Encoder und VAE in den Modellordner legen und **Neu einlesen**. Text-Encoder im nvfp4-Format laufen nur in ComfyUI.

## Aufbau

```
src/                    Oberfläche (React, TypeScript)
  api.ts                einzige Verbindung zum Rust-Kern
  state.tsx             gemeinsamer Zustand, Fehlerbehandlung
  i18n.ts               alle sichtbaren Texte
  guide.ts              Inhalte der Info-Seite
  types.ts              Datentypen, gespiegelt aus Rust
  avi.ts                zerlegt Videodateien für den Player
  clip.ts               LoRA-Auswahl und Einstellungen eines fertigen Videos
  sound.ts              Lautstärke und Stummschalten im Player
  pages/, components/   Seiten und Bausteine
src-tauri/
  resources/templates.json   Wissen über Modellarten
  src/
    commands.rs         Schnittstelle zur Oberfläche
    db.rs               SQLite und Migrationen
    hardware.rs         Hardwareprofil, freier Speicher
    offline.rs          Netzsperre für Fenster und Engine
    firewall.rs         optionale Sperre durch die Windows-Firewall
    models/             Einlesen, Erkennung, Verzeichnis, Vorschläge
    engine/
      mod.rs            Adapter: was eine Engine kann und welche Werte sie annimmt
      llama.rs, sd.rs   Adapter für llama-server (Text) und sd-cli (Video)
      manager.rs        lädt Textmodelle und überwacht sie
      video.rs          Videoaufträge, Fortschritt, Dateien
      process.rs        startet jede Engine und liest ihre Ausgabe
      job.rs            beendet Engines mit der App, begrenzt CPU und Priorität
      args.rs           prüft zusätzliche Argumente
      chat.rs           Chat mit der Text-Engine
```

### So läuft das Einlesen

1. **Lesen:** `gguf.rs` und `safetensors.rs` lesen nur den Dateikopf, nie die Gewichte. Das geht auch bei sehr großen Dateien schnell.
2. **Erkennen:** `detect.rs` vergleicht Metadaten und Tensornamen mit den Vorlagen. Der erste Treffer gilt, ohne Treffer bleibt das Modell „Nicht erkannt“.
3. **Speichern:** `registry.rs` legt den Eintrag an. Beim erneuten Einlesen bleiben eigene Einstellungen erhalten.
4. **Vorschlagen:** `suggest.rs` rechnet mit Modellgröße, Kontextbedarf und freiem Speicher.

### So läuft das Laden

1. Der passende Adapter baut den Programmaufruf.
2. `manager.rs` startet die Engine auf einem zufälligen lokalen Port mit zufälligem Schlüssel.
3. Die Überwachung fragt, bis das Modell bereit ist, und meldet danach auch Abstürze.

### So entsteht ein Video

1. `create_video` in `commands.rs` sammelt Modell, Zusatzdateien und Werte und entlädt ein geladenes Textmodell.
2. `sd.rs` baut den Aufruf, `video.rs` startet `sd-cli` und liest den Fortschritt aus der Ausgabe.
3. Das Ergebnis liegt als AVI im Datenordner unter `videos`, daneben eine JSON-Datei mit Prompt, Seed, Werten, Modell, Zusatzdateien, LoRAs und Startbild. Dateien stehen dort als Pfad.
4. `avi.ts` zerlegt die Datei, `VideoPlayer.tsx` zeigt die Bilder und spielt den Ton.

Eigene Wahl von Zusatzdateien steht als `part.<rolle>` bei den Werten des Modells. Passt genau eine Datei, nimmt die App sie von selbst.

LoRAs stehen als `lora.<modell>` mit ihrer Stärke bei den Werten. Die Engine sucht LoRAs nur in einem Ordner. Liegen sie verstreut, übergibt `sd.rs` den gemeinsamen Oberordner und im Prompt den Weg von dort, z. B. `<lora:LoRA\stil.safetensors:0.7>`. Die alte Form `part.lora` (eine LoRA, Stärke 1) gilt weiter, bis die Auswahl geändert wird.

„Einstellungen übernehmen“ rechnet `clip.ts` aus der JSON-Datei zurück: Modell und Dateien findet es über den Pfad, das Modell notfalls über den Namen. Gespeichert wird nur, was vom Vorschlag abweicht, dazu immer der Seed.

## Oberfläche

| Seite | Was sie macht |
|---|---|
| Chat | Textmodell wählen und laden, Testchat mit Systemprompt. Der Verlauf ist nach dem Beenden weg. |
| Bild | Platzhalter, Bilder erzeugen geht noch nicht |
| Video | siehe unten |
| Galerie | Platzhalter |
| Modelle | Ordner und Dateien einlesen, Details, Ladeeinstellungen. Bei Videomodellen führt „Zum Video“ weiter, weil sie erst beim Erzeugen laden. |
| Info | Themen mit Erklärungen, Empfehlungen und kopierbaren Links |
| Einstellungen | Engines, Modellordner, Hardware, Darstellung, Offline-Sperre |

Die Statusleiste unten zeigt immer geladenes Modell oder laufendes Video, freien Speicher und das Engine-Protokoll.

### Video-Seite

- **Mitte:** laufendes Video mit Prompt (höchstens drei Zeilen), Schritt und vergangener Zeit, danach der Player. Darunter die bisherigen Videos.
- **Player:** Lautstärke bei jedem Start 30 %, danach für alle Videos gleich bis zum Beenden. Das Lautsprecher-Symbol schaltet stumm und wieder auf die vorige Lautstärke, auch nach dem Ziehen auf 0. Wer den Regler bewegt, hebt „stumm“ auf. Ohne Ton gibt es weder Symbol noch Regler.
- **Fertiges Video:** „Im Ordner zeigen“ öffnet den Explorer. „Einstellungen übernehmen“ setzt Prompt, Seed, Werte, Modell, Startbild, Zusatzdateien und LoRAs ein. Fehlende Dateien nennt die App, fehlt das Modell, ändert sie nichts. Bei Videos aus der ersten Fassung bleiben Startbild und Zusatzdateien, wie sie gerade eingestellt sind.
- **Verlauf:** Videos lassen sich einzeln oder alle auf einmal ausblenden und wieder zeigen. Die Dateien bleiben immer im Ordner. Die ausgeblendeten Namen stehen in der Einstellung `hidden_videos`.
- **Unten:** Prompt und „Erstellen“, während eines Auftrags „Stopp“. Nach dem Start wird das Feld leer, scheitert der Start, bleibt der Prompt stehen. Nach Abbruch oder Fehler holt „Prompt wieder einsetzen“ ihn zurück. Einen anderen Prompt im Feld ersetzt die App nie ohne Rückfrage. Fehlt die Engine oder eine Datei, steht dort, was zu tun ist.
- **Oben rechts:** Das Zahnrad öffnet die erweiterten Einstellungen: Prompt-Stärke (CFG), Flow Shift, Bilder pro Sekunde und zusätzliche Argumente. Sie gelten für das gewählte Modell und werden sofort gespeichert, auch wenn man das Fenster mitten in der Eingabe mit Esc schließt. Welche Werte dort stehen, legt der Adapter mit `expert` fest. Auf der Seite „Modelle“ bleiben sie eingeklappt unter den Ladeeinstellungen.
- **Rechts:** Startbild, einfache Einstellungen und Zusatzdateien (Text-Encoder, VAEs, LoRAs mit Stärke). Ohne VAE für den Ton entsteht ein stummes Video.
- Prompt und Startbild bleiben bei einem Seitenwechsel erhalten, nach dem Beenden nicht.
- Ohne eigenen Seed würfelt die App einen und zeigt ihn beim fertigen Video. So lässt es sich wiederholen. Einen festen Seed setzt „Wieder zufällig“ zurück.
- Es läuft ein Auftrag zur Zeit. Solange ein Video entsteht, lässt sich kein Textmodell laden.

## Entscheidungen

| Entscheidung | Grund |
|---|---|
| Sprachmodelle werden ohne Namensliste erkannt | Jedes GGUF mit Schichten, Kontextlänge und Tokenizer gilt als Textmodell. So funktionieren auch künftige Bauarten. |
| Modellwissen liegt in JSON statt im Code | Neue Bild- und Videomodelle brauchen nur einen Eintrag, kein neues Programm. |
| Gespeichert werden nur eigene Werte, nie Vorschläge | Vorschläge passen sich neuer Hardware an, ohne deine Werte zu überschreiben. |
| Belegt die Engine Speicher, zählt er für Vorschläge als frei | Beim Wechsel wird zuerst entladen. Sonst schlüge die App viel zu kleine Werte vor. |
| Parameterfelder kommen aus dem Adapter | Eine neue Engine bringt ihre Felder selbst mit. |
| Video über `sd-cli` statt `sd-server` | Ein Prozess pro Auftrag: Abbrechen heißt beenden, danach ist der Speicher frei. Dafür lädt das Modell jedes Mal neu. |
| AVI mit eigenem Player | WebView2 spielt AVI nicht ab, MP4 braucht FFmpeg, und das WebM der Engine hat dort keinen Ton. |
| Videoverlauf leeren blendet nur aus | Fertige Videos kosten Zeit. Die App löscht sie nie von selbst, das geht nur im Ordner. |
| Dateien eines Videos als Pfad gespeichert | Die Nummern in der Datenbank ändern sich, wenn ein Modell neu eingelesen wird. |
| Nutzerdaten liegen außerhalb des Projekts | Prompts, Chats, Videos und Modelle gelangen so nicht ins Git. `.gitignore` sperrt sie zusätzlich im Projektordner. |
| Engine läuft in einem Windows Job Object | Windows beendet sie auch, wenn AnvilAI abstürzt. |
| Schlüssel als Umgebungsvariable | Er steht so nicht in der Prozessliste. |
| `--host`, `--port` und Schlüssel sind gesperrt | Sonst könnte ein Zusatzargument die Engine ins Netzwerk öffnen. |
| Version wird erst nach Rückfrage gelesen | Dabei wird ein fremdes Programm ausgeführt. |
| Fehler bestehen aus Code und Detail | Die Oberfläche übersetzt den Code. Ein Test prüft, dass jeder Code einen Text hat. |

### PC bleibt benutzbar

Gilt für jede Engine, also auch für eine spätere Bild-Engine, weil alle über `process.rs` starten.

| Was | Grenze |
|---|---|
| CPU | höchstens 75 %, niedrigere Priorität als normale Programme (`job.rs`) |
| Grafikkarte | niedrigere Priorität. Die Auslastung zeigt trotzdem fast 100 %, aber der Desktop kommt zuerst dran. |
| VRAM | Text: Vorschläge lassen 1 GB frei. Video: `--max-vram -1` |
| RAM bei Video | ein Achtel, mindestens 4 GB, bleibt frei (`Memory::ram_budget`). Was nicht passt, lädt die Engine von der Platte nach. |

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
    "defaults": { "seconds": 2, "fps": 24 },
    "match": { "tensors": ["motion_blocks.", "patch_embed."] }
  }
]
```

- `kind`: `text`, `image`, `video` oder `component`. Bei `component` gehört eine `role` dazu, z. B. `vae`.
- `defaults`: Startwerte zum Erzeugen, Namen wie in den Parametern des Adapters. Optional.
- `match`: `architecture`, `tensors`, `without_tensors`, `metadata`. Alle angegebenen Bedingungen müssen zutreffen.

**Neue Engine:** `Adapter` aus `engine/mod.rs` umsetzen, in `ADAPTERS` eintragen und neue Parameter in `i18n.ts` beschriften.

**Neue Datenbankfelder:** neuen Eintrag ans Ende von `MIGRATIONS` in `db.rs`, bestehende nie ändern.

**Getrennter Testbestand:** Umgebungsvariable `ANVILAI_DATA_DIR` auf einen anderen Ordner setzen.

## Geprüft

Auf diesem PC (RTX 5070 Ti Laptop, 12 GB) mit `llama.cpp` b13341, Vulkan-Version:

- 39 Rust-Tests und 15 Oberflächentests
- Video mit `sd-cli` master-1248 (Vulkan) und MiniMax-H3 (pruned int8, Text-Encoder Q4_K_M): drei Clips mit Ton, 480 × 224, 39 Bilder, 8 Schritte, je 70 bis 92 Sekunden. Davon sind grob 40 Sekunden Laden und Prompt auswerten.
- Video mit zwei LoRAs (Turbo und eine zweite, je Stärke 1): drei Clips, 864 × 480, 2 Sekunden, 8 Schritte, je 7 bis 9 Minuten, zwei davon mit Startbild. Vom User in der App erstellt, also auch mit der neuen Bedienung. Die Bildqualität ist nicht bewertet.
- Video: Fehler und Abbruch mit einem nachgestellten Programm, Player mit einer selbst gebauten AVI-Datei
- Neue Bedienung der Video-Seite durchgeklickt, im Browser mit nachgestelltem Rust-Kern und selbst gebautem Testvideo: Prompt, Lautstärke während der Wiedergabe, Übernehmen mit fehlenden Dateien, LoRAs, Ausblenden und Einblenden
- Fenster für erweiterte Einstellungen, im Browser mit nachgestelltem Rust-Kern: öffnen, Werte ändern, Schließen per Knopf und Esc, zurück zum Vorschlag
- Stummschalten im Player mit Maus und Tastatur, im Browser mit selbst gebautem Testvideo: während der Wiedergabe, nach dem Ziehen auf 0 und beim Wechsel des Videos. Gemessen am Lautstärkewert, nicht gehört.
- Erkennung an 19 echten Dateien, darunter Flux, SDXL, Qwen-Image, Z-Image, Wan, LTX, HunyuanVideo, VAEs und Text-Encoder. Von den Bild- und Videomodellen lagen nur die Dateiköpfe vor.
- Laden, Chat, Stopp und Modellwechsel mit zwei kleinen Textmodellen (Qwen2.5 0.5B, SmolLM2 135M)
- Zwei größere Modelle auf der GPU bei 131.072 Token Kontext: Qwen3.5 9B (64 Token/s) und Gemma 4 12B (48 Token/s), direkt mit der Engine gemessen. Die Schätzung des Kontextspeichers traf genau: 4.096 MB und 2.528 MB.
- Beschädigtes Modell, falsches Programm als Engine, gesperrtes Argument
- App hart beendet: keine Engine blieb übrig, der VRAM war wieder frei
- Neustart: Modelle, eigene Parameter und Engine waren noch da

**Nicht geprüft:** andere LoRA-Stärken als 1 und LoRAs aus verschiedenen Ordnern mit der echten Engine (der Aufruf folgt ihrem Quelltext), Auflösungen über 864 × 480, andere Videomodelle wie Wan, wie benutzbar der PC während eines Videos bleibt, Anlegen und Entfernen der Firewall-Regeln mit Administratorrechten, Modelle, die nicht ganz in den VRAM passen, CUDA-Version, AMD- und Intel-Karten, mehrere Grafikkarten, Installer, Betrieb mit abgeschaltetem Netzwerkadapter.

## Bekannte Grenzen

- **Speicherschätzung:** Rechnet Schicht für Schicht mit einem 16-Bit-Kontextcache und 1 GB Reserve. Sparsame Schichten (gleitendes Fenster, Mischbauarten) zählen nur, wenn die Datei sie angibt, sonst ist der Wert eine Obergrenze. Für Bild und Video zählt nur die Dateigröße des Hauptmodells, nicht die der Zusatzteile.
- **Freier VRAM:** Nur auf NVIDIA messbar, sonst wird mit dem gesamten VRAM gerechnet.
- **Integrierte Grafik:** Alles unter 2 GB eigenem Speicher gilt als integriert. Meldet eine integrierte Karte mehr, wird sie fälschlich mitgezählt.
- **Benötigte Teile:** Die App zeigt alle VAEs und Text-Encoder an, weiß aber nicht, welche zum Modell passen.
- **Ähnliche Bauarten:** Manche Bild- und Videomodelle sind innen fast gleich. Dann hilft die Auswahl von Hand.
- **Videomodell lädt jedes Mal neu:** auch beim selben Modell, siehe Entscheidungen. Geladen halten wurde besprochen und vorerst verworfen.
- **Video-Maße:** Die Engine rundet Breite und Höhe auf Vielfache von 32 und die Bildanzahl auf einen Wert, der zum Modell passt. Ein Clip wird dadurch etwas länger als eingestellt.
- **LoRAs auf verschiedenen Laufwerken:** gehen nicht zusammen, die App sagt das beim Start.
- **LoRA passt nicht zum Modell:** Das erkennt die App nicht.
- **Ein Modell gleichzeitig:** Parallelhalten ist geplant, aber nicht gebaut.

## Verbesserungen

**Als Nächstes sinnvoll**
1. `sd-server` als zweiten Adapter anbinden, damit Bilder möglich werden
2. Chatverlauf speichern und Markdown darstellen
3. Simulierte Engine für automatische Tests des ganzen Ladevorgangs

**Später**
- Passende VAEs und Text-Encoder pro Bauart vorschlagen und fest zuordnen
- Schätzung aus gemessenen Werten lernen: Verbrauch nach dem Laden speichern
- Suche und Filter in der Modellliste, sobald sie lang wird
- Einlesen im Hintergrund mit Fortschritt, unveränderte Dateien überspringen
- Datentypen für TypeScript automatisch aus Rust erzeugen, statt sie doppelt zu pflegen
- Freien VRAM auch auf AMD und Intel messen
- Engine-Version pro Modell wählen
