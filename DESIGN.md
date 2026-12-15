# AnvilAI: Aufbau und Entscheidungen

Stand: 15.12.2026, Version 0.1.0. Beschreibt, was gebaut ist, warum, und was sich verbessern lässt. Der Gesamtplan steht in [TODO.md](TODO.md).

## Was die App jetzt kann

- Modellordner oder einzelne Dateien einlesen (GGUF und safetensors, auch geteilte Modelle)
- Art, Bauart, Größe und benötigte Teile erkennen, die Art lässt sich von Hand ändern
- Hardware analysieren und daraus Ladeeinstellungen vorschlagen
- Textmodelle über `llama-server` laden und in einem Testchat ausprobieren
- Einstellungen, Modelle und Engines dauerhaft speichern

**Noch nicht:** Bilder und Videos erzeugen, Chatverlauf speichern, mitgelieferte Engine, Galerie.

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

## Aufbau

```
src/                    Oberfläche (React, TypeScript)
  api.ts                einzige Verbindung zum Rust-Kern
  state.tsx             gemeinsamer Zustand, Fehlerbehandlung
  i18n.ts               alle sichtbaren Texte
  types.ts              Datentypen, gespiegelt aus Rust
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
    engine/             Adapter, Prozesssteuerung, Chat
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

## Entscheidungen

| Entscheidung | Grund |
|---|---|
| Sprachmodelle werden ohne Namensliste erkannt | Jedes GGUF mit Schichten, Kontextlänge und Tokenizer gilt als Textmodell. So funktionieren auch künftige Bauarten. |
| Modellwissen liegt in JSON statt im Code | Neue Bild- und Videomodelle brauchen nur einen Eintrag, kein neues Programm. |
| Gespeichert werden nur eigene Werte, nie Vorschläge | Vorschläge passen sich neuer Hardware an, ohne deine Werte zu überschreiben. |
| Belegt die Engine Speicher, zählt er für Vorschläge als frei | Beim Wechsel wird zuerst entladen. Sonst schlüge die App viel zu kleine Werte vor. |
| Parameterfelder kommen aus dem Adapter | Eine neue Engine bringt ihre Felder selbst mit. |
| Engine läuft in einem Windows Job Object | Windows beendet sie auch, wenn AnvilAI abstürzt. |
| Schlüssel als Umgebungsvariable | Er steht so nicht in der Prozessliste. |
| `--host`, `--port` und Schlüssel sind gesperrt | Sonst könnte ein Zusatzargument die Engine ins Netzwerk öffnen. |
| Version wird erst nach Rückfrage gelesen | Dabei wird ein fremdes Programm ausgeführt. |
| Fehler bestehen aus Code und Detail | Die Oberfläche übersetzt den Code. Ein Test prüft, dass jeder Code einen Text hat. |

### Offline-Betrieb

Die Grundsperre ist immer aktiv, es gibt keinen Schalter. Erlaubt ist nur Verkehr innerhalb des PCs.

| Stelle | Sperre |
|---|---|
| Oberfläche | CSP verbietet fremde Adressen, `offline.rs` verhindert das Öffnen fremder Seiten |
| WebView2 (Microsoft) | Startargumente in `tauri.conf.json` schalten Hintergrunddienste ab und lösen nur lokale Namen auf |
| Engine | `--offline`, keine geerbten `LLAMA_`- und `HF_`-Variablen, toter Proxy, netzfähige Zusatzargumente gesperrt |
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

**Eigene Modellart:** Datei `%LOCALAPPDATA%\AnvilAI\templates.json` anlegen, dann **Neu einlesen**. Eigene Vorlagen haben Vorrang.

```json
[
  {
    "label": "Mein Videomodell",
    "kind": "video",
    "needs": ["vae", "text_encoder"],
    "match": { "tensors": ["motion_blocks.", "patch_embed."] }
  }
]
```

- `kind`: `text`, `image`, `video` oder `component`. Bei `component` gehört eine `role` dazu, z. B. `vae`.
- `match`: `architecture`, `tensors`, `without_tensors`, `metadata`. Alle angegebenen Bedingungen müssen zutreffen.

**Neue Engine:** `Adapter` aus `engine/mod.rs` umsetzen, in `ADAPTERS` eintragen und neue Parameter in `i18n.ts` beschriften.

**Neue Datenbankfelder:** neuen Eintrag ans Ende von `MIGRATIONS` in `db.rs`, bestehende nie ändern.

**Getrennter Testbestand:** Umgebungsvariable `ANVILAI_DATA_DIR` auf einen anderen Ordner setzen.

## Geprüft

Auf diesem PC (RTX 5070 Ti Laptop, 12 GB) mit `llama.cpp` b13341, Vulkan-Version:

- 25 Rust-Tests und 4 Oberflächentests
- Erkennung an 19 echten Dateien, darunter Flux, SDXL, Qwen-Image, Z-Image, Wan, LTX, HunyuanVideo, VAEs und Text-Encoder. Von den Bild- und Videomodellen lagen nur die Dateiköpfe vor.
- Laden, Chat, Stopp und Modellwechsel mit zwei kleinen Textmodellen (Qwen2.5 0.5B, SmolLM2 135M)
- Zwei größere Modelle auf der GPU bei 131.072 Token Kontext: Qwen3.5 9B (64 Token/s) und Gemma 4 12B (48 Token/s), direkt mit der Engine gemessen. Die Schätzung des Kontextspeichers traf genau: 4.096 MB und 2.528 MB.
- Beschädigtes Modell, falsches Programm als Engine, gesperrtes Argument
- App hart beendet: keine Engine blieb übrig, der VRAM war wieder frei
- Neustart: Modelle, eigene Parameter und Engine waren noch da

**Nicht geprüft:** Anlegen und Entfernen der Firewall-Regeln mit Administratorrechten, Modelle, die nicht ganz in den VRAM passen, CUDA-Version, AMD- und Intel-Karten, mehrere Grafikkarten, Installer, Betrieb mit abgeschaltetem Netzwerkadapter.

## Bekannte Grenzen

- **Speicherschätzung:** Rechnet Schicht für Schicht mit einem 16-Bit-Kontextcache und 1 GB Reserve. Sparsame Schichten (gleitendes Fenster, Mischbauarten) zählen nur, wenn die Datei sie angibt, sonst ist der Wert eine Obergrenze. Für Bild und Video zählt nur die Dateigröße des Hauptmodells, nicht die der Zusatzteile.
- **Freier VRAM:** Nur auf NVIDIA messbar, sonst wird mit dem gesamten VRAM gerechnet.
- **Integrierte Grafik:** Alles unter 2 GB eigenem Speicher gilt als integriert. Meldet eine integrierte Karte mehr, wird sie fälschlich mitgezählt.
- **Benötigte Teile:** Die App zeigt alle VAEs und Text-Encoder an, weiß aber nicht, welche zum Modell passen.
- **Ähnliche Bauarten:** Manche Bild- und Videomodelle sind innen fast gleich. Dann hilft die Auswahl von Hand.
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
