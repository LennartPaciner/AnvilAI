# AnvilAI: Plan und TODO

Stand: 15.12.2026. Planungsphase, noch kein Code.

## 1. Ziel

Eigenständige Windows-Anwendung, mit der man lokale KI-Modelle für Text, Bild, Video und Bildübersetzung nutzt. Sie läuft vollständig offline, ohne Cloud oder externe API, und speichert alle Daten dauerhaft auf dem Gerät.

### Festgelegt

- **Tech-Stack:** Tauri 2 (Rust) + React/TypeScript
- **Modelle:** Der User bringt sie mit. Die App lädt keine herunter und liefert keine mit.
- **Hardware:** Keine Designgrenze. Keine festen VRAM-Limits, keine Modell-Sperren, höchstens Warnungen.
- **Bildübersetzung:** Zuerst Text neben dem Bild (Stufe A), danach das fertige Bild mit ersetztem Text (Stufe B).
- **Vorerst nicht dabei:** Sprache, Dokumenten-Chat, allgemeine Bildbearbeitung, Workflows

## 2. Architektur

```
React-UI  (Chat | Bild | Video | Übersetzen | Galerie | Modelle | Einstellungen)
   │  Tauri-Commands + Events
Rust-Kern
   ├─ Features        Chat, Bild, Video, Übersetzen
   ├─ Job-Queue       Status, Fortschritt, Abbruch
   ├─ Modell-Registry Scan, Erkennung, Profile
   ├─ Engine-Manager  Start, Health, Stopp, Logs
   └─ Speicher        SQLite + Dateien
   │  HTTP, nur 127.0.0.1
Engine-Prozesse
   ├─ llama-server    Text + Bildverständnis (GGUF, mmproj)
   └─ sd-server       Bild + Video (GGUF, safetensors)
```

### Kernentscheidungen

1. **Engines sind separate Prozesse und werden mitgeliefert.** Ein Absturz oder Speichermangel reißt die App nicht mit. `llama.cpp` und `stable-diffusion.cpp` werden auf feste Versionen gepinnt.
2. **Adapter statt direkter Kopplung.** Features fragen Fähigkeiten an (`text`, `vision`, `image`, `video`) und kennen keine Engine. Eine neue Engine ist ein neuer Adapter.
3. **Die UI spricht nie direkt mit einer Engine.** Ports, Schlüssel und Dateizugriffe bleiben im Rust-Kern.
4. **Ein Modell ist ein Profil, nicht eine Datei.** Es speichert alle Dateipfade (z. B. Diffusionsmodell, VAE, Text-Encoder oder GGUF + mmproj), Fähigkeiten und Standardparameter. Die Erkennung schlägt vor, der User kann alles korrigieren.
5. **Modelle bleiben, wo sie liegen.** Die App kopiert, verschiebt oder löscht keine Modelldateien.
6. **Speicherverwaltung folgt dem Modell.** Standard ist die automatische Anpassung der Engine und eine schwere Engine gleichzeitig. Manuelle Werte und Parallelhalten sind einstellbar.
7. **Lange Aufgaben sind Jobs.** Bild und Video laufen über eine persistente Queue. Nach einem Neustart gelten unterbrochene Jobs als abgebrochen und lassen sich neu starten. Chat streamt direkt, nutzt aber dieselbe Ressourcensperre.

### Speicher

Standardordner `%LOCALAPPDATA%\AnvilAI`, in den Einstellungen verlegbar.

- **SQLite mit Migrationen:** Einstellungen, Modellordner, Modellprofile, Chats, Nachrichten, Jobs, Medien-Metadaten, Übersetzungen
- **Dateien:** Bilder, Videos, Vorschaubilder, Logs. Die Datenbank hält für sie nur relative Pfade.
- Jedes Ergebnis speichert Prompt, Seed, Parameter und Modellprofil.

### Offline und Sicherheit

- Keine Telemetrie, kein Auto-Updater, keine CDN-Schriften oder -Skripte. Eine strikte CSP blockiert externe Verbindungen der UI.
- Engines binden nur an `127.0.0.1` mit zufälligem Port. `llama-server` läuft mit `--offline` und zufälligem API-Key.
- Ein Windows Job Object beendet die Engines auch bei einem Absturz der App.
- Der Installer enthält die WebView2-Laufzeit.

### Oberfläche

- Links Feature-Navigation, in der Mitte Arbeitsbereich, rechts einklappbare Parameter
- Modellauswahl, Ladezustand, Speicherbelegung und Queue immer sichtbar
- Einfache Ansicht als Standard, Expertenparameter ausklappbar
- Dunkles und helles Design, deutsch zuerst, Texte von Anfang an übersetzbar

## 3. Phasen

Die nächste Phase beginnt erst, wenn das Kriterium der vorherigen erfüllt ist. Erste wirklich nutzbare Version: nach Phase 4.

### Phase 0: Machbarkeit

Engines von Hand testen, noch ohne App.

- [ ] Testmodelle bereitlegen (User): Text, Vision mit mmproj, Bild, Video
- [ ] Verfügbare Windows-Builds beider Engines prüfen (CUDA, Vulkan, CPU) und Versionen pinnen
- [ ] `llama-server`: Streaming, Health-Status und Abbruch beim Trennen der Verbindung testen
- [ ] `llama-server`: Bildeingabe und Ausgabe nach JSON-Schema testen
- [ ] `sd-server`: Bild erzeugen, Fortschritt und Vorschau abfragen, laufenden Job abbrechen
- [ ] `sd-server`: Video erzeugen und Ausgabeformat wählen, das WebView2 abspielt
- [ ] `sd-server`: Authentifizierung, Modellwechsel zur Laufzeit und Flags für Modellteile klären
- [ ] Prüfen, ob der Speicher nach dem Beenden einer Engine vollständig frei wird
- [ ] Genauigkeit der Textpositionen von Vision-Modellen an etwa 10 Testbildern messen
- [ ] Ergebnisse hier eintragen und den Plan bei Bedarf anpassen

**Fertig, wenn:** jede Annahme belegt oder der Plan angepasst ist.

### Phase 1: Fundament

- [ ] Node.js und Rust installieren, MSVC Build Tools prüfen und bei Bedarf installieren
- [ ] Tauri-Projekt mit React und TypeScript anlegen
- [ ] Formatierung, Linting und Tests für Rust und TypeScript einrichten
- [ ] UI-Rahmen: Navigation, Arbeitsbereich, Parameterleiste, Statusleiste
- [ ] Designsystem mit hellem und dunklem Design, lokale Schriften und Icons
- [ ] Übersetzbare UI-Texte einrichten
- [ ] Datenordner, SQLite und Migrationen
- [ ] Einstellungen speichern und laden
- [ ] Lokale Logdateien mit Größenbegrenzung
- [ ] Einheitliches Fehlerformat zwischen Rust und UI
- [ ] Strikte CSP und minimale Tauri-Berechtigungen

**Fertig, wenn:** Einstellungen einen Neustart überstehen.

### Phase 2: Modelle und Engines

- [ ] Modellordner hinzufügen, scannen und entfernen
- [ ] Metadaten aus GGUF und safetensors lesen, Typ und Fähigkeiten vorschlagen
- [ ] Modellprofile anlegen, bearbeiten und löschen (nur das Profil, nie die Dateien)
- [ ] Fehlende oder verschobene Modelldateien erkennen und verständlich melden
- [ ] Adapter-Schnittstelle festlegen, dazu eine simulierte Engine für Tests
- [ ] Engine-Manager: Start, Health-Prüfung, Stopp, Logs, zufälliger Port
- [ ] Job Object einbauen, damit keine Engine übrig bleibt
- [ ] Adapter für `llama-server` und `sd-server`
- [ ] Ressourcensperre und Modellwechsel, Parallelhalten als Option
- [ ] Hardware und Speicherbelegung anzeigen, passenden Engine-Build wählen
- [ ] Modellseite in der UI mit Ladezustand und Fehlern

**Fertig, wenn:** Laden und Entladen funktioniert und auch nach hartem Beenden der App kein Engine-Prozess übrig bleibt.

### Phase 3: Text

- [ ] Chat mit Streaming und Stopp
- [ ] Markdown und Codeblöcke sicher darstellen
- [ ] Chats speichern, umbenennen, suchen und löschen
- [ ] Antwort neu erzeugen, Nachricht bearbeiten
- [ ] Systemprompt und Parameter pro Chat, speicherbare Vorlagen
- [ ] Verhalten bei vollem Kontext festlegen und anzeigen

**Fertig, wenn:** der Chat offline läuft und nach einem Neustart vollständig da ist.

### Phase 4: Bild

- [ ] Persistente Job-Queue mit Status, Fortschritt, Abbruch und Neustart
- [ ] Text zu Bild: Prompt, negativer Prompt, Größe, Schritte, Seed, Anzahl
- [ ] Vorschau während der Erzeugung
- [ ] Bilder mit Metadaten und Vorschaubild speichern
- [ ] Galerie: ansehen, filtern, exportieren, löschen
- [ ] Einstellungen eines Bildes erneut verwenden

**Fertig, wenn:** ein Bild mit gespeichertem Seed und denselben Einstellungen reproduzierbar ist.

### Phase 5: Bildübersetzung, Stufe A

- [ ] Bild per Dateiauswahl, Drag-and-drop und Zwischenablage laden
- [ ] Text erkennen und strukturiert zurückgeben
- [ ] Übersetzen mit wählbarer Zielsprache, optional mit separatem Textmodell
- [ ] Original und Übersetzung neben dem Bild anzeigen und bearbeiten
- [ ] Übersetzungen speichern, kopieren und exportieren
- [ ] Testbilder festlegen: Screenshot, Foto/Schild, Dokument, Comic

**Fertig, wenn:** die Testbilder nutzbare Ergebnisse liefern.

### Phase 6: Video

- [ ] Text zu Video über die Job-Queue
- [ ] Bild zu Video, auch direkt aus der Galerie
- [ ] Parameter: Auflösung, Bildanzahl, Bildrate, Schritte, Seed
- [ ] Player, Vorschaubild und Galerie-Integration
- [ ] Warnung bei voraussichtlich hohem Speicherbedarf, ohne zu blockieren

**Fertig, wenn:** ein Video erzeugt und abgespielt wird und sich ein laufender Job abbrechen lässt.

### Phase 7: Bildübersetzung, Stufe B

- [ ] Anhand von Phase 0 entscheiden: Vision-Modell oder eigenes OCR-Modell für die Positionen
- [ ] Boxen-Editor: verschieben, Größe ändern, hinzufügen, löschen
- [ ] Originaltext entfernen: einfache Flächen füllen, komplexe Hintergründe per Inpainting
- [ ] Übersetzung als echten Text einsetzen: Schrift, Größe, Farbe, Umbruch
- [ ] Vorher-Nachher-Ansicht und Export

**Fertig, wenn:** sich ein fertig übersetztes Bild exportieren lässt.

### Phase 8: Auslieferung

- [ ] Installer mit Engines und WebView2-Laufzeit
- [ ] Lizenzhinweise aller mitgelieferten Komponenten
- [ ] Datenordner verlegen, sichern und wiederherstellen
- [ ] Update und Deinstallation testen, Nutzerdaten bleiben erhalten
- [ ] Fehlermeldungen und ersten Start verständlich machen

**Fertig, wenn:** Installation und Nutzung auf einem PC ohne Netz klappen.

### Tests in jeder Phase

- [ ] Rust-Tests für Registry, Queue, Migrationen und Adapter gegen die simulierte Engine
- [ ] Durchlauf jedes fertigen Features mit einem echten Modell
- [ ] Neustart-Test: alle Daten sind noch da
- [ ] Absturz-Test: App hart beenden, keine Engine läuft weiter
- [ ] Offline-Test mit deaktiviertem Netzwerk

## 4. Offene Fragen und Risiken

| Thema | Frage oder Risiko | Klärung |
|---|---|---|
| Textpositionen | Vision-Modelle liefern eventuell ungenaue Boxen | Phase 0, Entscheidung in Phase 7 |
| `sd-server`-API | Kann sich laut Projekt häufig ändern | Version pinnen, Zugriff nur im Adapter |
| `sd-server`-Zugriff | Authentifizierung noch nicht belegt | Phase 0 |
| Abbruch | Verhalten bei laufenden Anfragen nicht vollständig belegt | Phase 0 |
| Modellvielfalt | Nicht jedes Modell läuft in diesen Engines | Verständliche Meldung, später weitere Adapter |
| Modellerkennung | Dateien verraten nicht immer Typ und fehlende Teile | Profile manuell korrigierbar |
| Installergröße | GPU-Laufzeiten können groß werden | Phase 0 messen, in Phase 8 entscheiden |

## 5. Später

- Sprache: Transkription und Sprachausgabe
- Chat mit Dokumenten und lokalem Suchindex
- Bildbearbeitung: Bild zu Bild, Inpainting, Hochskalieren, LoRA
- Workflows: Features verketten
- Weitere Engines als Adapter
