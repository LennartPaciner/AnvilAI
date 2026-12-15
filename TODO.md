# AnvilAI: Plan und TODO

Stand: 15.12.2026. Planungsphase, noch kein Code.

## 1. Ziel

Eigenständige Windows-Anwendung, mit der man lokale KI-Modelle für Text, Bild und Video nutzt. Sie läuft vollständig offline, ohne Cloud oder externe API, und speichert alle Daten dauerhaft auf dem Gerät.

### Festgelegt

- **Primäre Features, in dieser Reihenfolge:** Text, Bild, Video
- **Tech-Stack:** Tauri 2 (Rust) + React/TypeScript
- **Modelle:** Der User bringt sie mit. Die App lädt keine herunter und liefert keine mit.
- **Modellunabhängig:** Die App baut auf keinem bestimmten Modell auf. Auch künftige Modelle sollen ohne Umbau der App nutzbar sein.
- **Hardware:** Keine Designgrenze. Keine festen VRAM-Limits, keine Modell-Sperren, höchstens Warnungen.
- **Vorerst nicht dabei (siehe Abschnitt 5):** Bildübersetzung, Sprache, Dokumenten-Chat, allgemeine Bildbearbeitung, Workflows

## 2. Architektur

```
React-UI  (Chat | Bild | Video | Galerie | Modelle | Einstellungen)
   │  Tauri-Commands + Events
Rust-Kern
   ├─ Features        Chat, Bild, Video
   ├─ Job-Queue       Status, Fortschritt, Abbruch
   ├─ Modell-Registry Scan, Erkennung, Profile
   ├─ Engine-Manager  Start, Health, Stopp, Logs
   └─ Speicher        SQLite + Dateien
   │  HTTP, nur 127.0.0.1
Engine-Prozesse
   ├─ llama-server    Text (GGUF)
   └─ sd-server       Bild + Video (GGUF, safetensors)
```

### Kernentscheidungen

1. **Engines sind separate Prozesse und werden mitgeliefert.** Ein Absturz oder Speichermangel reißt die App nicht mit. `llama.cpp` und `stable-diffusion.cpp` werden in getesteten Versionen mitgeliefert und sind einzeln austauschbar (siehe Modellunabhängigkeit).
2. **Adapter statt direkter Kopplung.** Features fragen Fähigkeiten an (`text`, `image`, `video`, später z. B. `vision`) und kennen keine Engine. Eine neue Engine ist ein neuer Adapter.
3. **Die UI spricht nie direkt mit einer Engine.** Ports, Schlüssel und Dateizugriffe bleiben im Rust-Kern.
4. **Ein Modell ist ein Profil, nicht eine Datei.** Es speichert alle Dateipfade (z. B. Diffusionsmodell, VAE und Text-Encoder), Fähigkeiten und Standardparameter. Die Erkennung schlägt vor, der User kann alles korrigieren.
5. **Modelle bleiben, wo sie liegen.** Die App kopiert, verschiebt oder löscht keine Modelldateien.
6. **Speicherverwaltung folgt dem Modell.** Standard ist die automatische Anpassung der Engine und eine schwere Engine gleichzeitig. Manuelle Werte und Parallelhalten sind einstellbar.
7. **Lange Aufgaben sind Jobs.** Bild und Video laufen über eine persistente Queue. Nach einem Neustart gelten unterbrochene Jobs als abgebrochen und lassen sich neu starten. Chat streamt direkt, nutzt aber dieselbe Ressourcensperre.

### Modellunabhängigkeit

Ob ein Modell läuft, hängt davon ab, ob eine Engine seine Architektur unterstützt. Neue Modellarten brauchen deshalb meist eine neuere oder andere Engine, aber keine neue App.

- **Keine Modellnamen in der Logik:** Features kennen nur Fähigkeiten. Modellspezifisches Wissen liegt in Vorlagen (Daten, kein Code), die der User ergänzen kann.
- **Parameter kommen vom Adapter:** Er beschreibt, welche Parameter und Modellteile es gibt. Die UI baut die Felder daraus auf. Unbekannte Zusatzparameter kann der User im Expertenmodus selbst eintragen.
- **Vorschläge bei neuen Modellen:** Beim ersten Laden schlägt die App passende Einstellungen vor. Der User kann sie übernehmen, ändern oder ignorieren.
  - **Inhalt:** Art des Modells, fehlende Teile samt passender Dateien aus den Modellordnern, Startparameter
  - **Quellen:** Modelldatei, Vorlagen, Angaben der Engine und lokale Hardware. Fehlen verlässliche Angaben, sagt die App das, statt zu raten.
  - **Hardware-Abgleich:** Die App analysiert GPU, VRAM, RAM und CPU und speichert das Ergebnis als Hardwareprofil. Ist schon eines vorhanden, gleicht sie es nur ab und analysiert bei Änderungen neu. Der aktuell freie Speicher wird immer frisch gemessen.
  - **Nur Empfehlung:** Die Hardware beeinflusst die Vorschläge, sperrt aber nichts.
- **Unbekannte Modelle werden nicht blockiert:** Der User legt das Profil von Hand an und versucht das Laden. Scheitert es, zeigt die App die Meldung der Engine.
- **Engines sind austauschbar:** Der User kann eine neuere Engine-Version offline aus einem Ordner einbinden. Mehrere Versionen liegen nebeneinander, pro Profil wählbar, mit Rückkehr zur mitgelieferten Version.
- **Weitere Engines als Adapter:** für Modelle und Formate, die die mitgelieferten Engines nicht unterstützen

### Speicher

Standardordner `%LOCALAPPDATA%\AnvilAI`, in den Einstellungen verlegbar.

- **SQLite mit Migrationen:** Einstellungen, Modellordner, Modellprofile, Hardwareprofil, Engine-Versionen, Chats, Nachrichten, Jobs, Medien-Metadaten
- **Dateien:** Bilder, Videos, Vorschaubilder, Logs. Die Datenbank hält für sie nur relative Pfade.
- Jedes Ergebnis speichert Prompt, Seed, Parameter, Modellprofil und Engine-Version.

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

- [ ] Testmodelle bereitlegen (User): pro Feature mindestens zwei verschiedene Modellarten. Sie dienen nur zum Testen.
- [ ] Prüfen, welche Modellarten, Parameter und Modellteile die Engines selbst melden und was in Vorlagen gehört
- [ ] Prüfen, wie stark sich Aufruf und API zwischen Engine-Versionen unterscheiden
- [ ] Verfügbare Windows-Builds beider Engines prüfen (CUDA, Vulkan, CPU) und Versionen zum Mitliefern festlegen
- [ ] `llama-server`: Streaming, Health-Status und Abbruch beim Trennen der Verbindung testen
- [ ] `sd-server`: Bild erzeugen, Fortschritt und Vorschau abfragen, laufenden Job abbrechen
- [ ] `sd-server`: Video erzeugen und Ausgabeformat wählen, das WebView2 abspielt
- [ ] `sd-server`: Authentifizierung, Modellwechsel zur Laufzeit und Flags für Modellteile klären
- [ ] Prüfen, wie gut sich der Speicherbedarf vor dem Laden schätzen lässt
- [ ] Prüfen, ob der Speicher nach dem Beenden einer Engine vollständig frei wird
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
- [ ] Unbekannte Modelle als solche anzeigen und manuelles Profil ermöglichen
- [ ] Vorlagen für Modellarten als Datendateien, vom User erweiterbar
- [ ] Hardware analysieren, als Profil speichern und bei Änderungen aktualisieren
- [ ] Vorschläge beim ersten Laden: Ablauf und Anzeige festlegen, dann aus Modell, Vorlagen, Engine und Hardware ableiten
- [ ] Vorschläge auf Wunsch neu berechnen, z. B. nach einem Hardwarewechsel, ohne eigene Werte ungefragt zu überschreiben
- [ ] Modellprofile anlegen, bearbeiten und löschen (nur das Profil, nie die Dateien)
- [ ] Fehlende oder verschobene Modelldateien erkennen und verständlich melden
- [ ] Adapter-Schnittstelle mit Fähigkeiten, Parameterbeschreibung und Modellteilen festlegen, dazu eine simulierte Engine für Tests
- [ ] Engine-Manager: Start, Health-Prüfung, Stopp, Logs, zufälliger Port
- [ ] Job Object einbauen, damit keine Engine übrig bleibt
- [ ] Adapter für `llama-server` und `sd-server`
- [ ] Eigene Engine-Versionen einbinden: Version prüfen, vor Ausführung fremder Programme warnen, zurückwechseln
- [ ] Ressourcensperre und Modellwechsel, Parallelhalten als Option
- [ ] Hardware und Speicherbelegung anzeigen, anhand des Hardwareprofils passenden Engine-Build wählen
- [ ] Modellseite in der UI mit Ladezustand und Fehlern

**Fertig, wenn:** Laden und Entladen funktioniert, nach hartem Beenden der App kein Engine-Prozess übrig bleibt und ein der App unbekanntes Modell per manuellem Profil geladen werden kann, sofern die Engine es unterstützt.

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
- [ ] Text zu Bild: Prompt und Parameterfelder aus der Adapterbeschreibung (z. B. Größe, Schritte, Seed)
- [ ] Vorschau während der Erzeugung
- [ ] Bilder mit Metadaten und Vorschaubild speichern
- [ ] Galerie: ansehen, filtern, exportieren, löschen
- [ ] Einstellungen eines Bildes erneut verwenden

**Fertig, wenn:** ein Bild mit gespeichertem Seed und denselben Einstellungen reproduzierbar ist.

### Phase 5: Video

- [ ] Text zu Video über die Job-Queue
- [ ] Bild zu Video, auch direkt aus der Galerie
- [ ] Parameterfelder aus der Adapterbeschreibung (z. B. Auflösung, Bildanzahl, Bildrate, Seed)
- [ ] Nur Modi anbieten, die das Modell laut Profil kann
- [ ] Player, Vorschaubild und Galerie-Integration
- [ ] Warnung bei voraussichtlich hohem Speicherbedarf, ohne zu blockieren

**Fertig, wenn:** ein Video erzeugt und abgespielt wird und sich ein laufender Job abbrechen lässt.

### Phase 6: Auslieferung

- [ ] Installer mit Engines und WebView2-Laufzeit
- [ ] Lizenzhinweise aller mitgelieferten Komponenten
- [ ] Datenordner verlegen, sichern und wiederherstellen
- [ ] Update und Deinstallation testen, Nutzerdaten bleiben erhalten
- [ ] Fehlermeldungen und ersten Start verständlich machen

**Fertig, wenn:** Installation und Nutzung auf einem PC ohne Netz klappen.

### Tests in jeder Phase

- [ ] Rust-Tests für Registry, Queue, Migrationen und Adapter gegen die simulierte Engine
- [ ] Durchlauf jedes fertigen Features mit mindestens zwei verschiedenen Modellarten
- [ ] Neustart-Test: alle Daten sind noch da
- [ ] Absturz-Test: App hart beenden, keine Engine läuft weiter
- [ ] Offline-Test mit deaktiviertem Netzwerk

## 4. Offene Fragen und Risiken

| Thema | Frage oder Risiko | Klärung |
|---|---|---|
| `sd-server`-API | Kann sich laut Projekt häufig ändern | Getestete Version mitliefern, Zugriff nur im Adapter, Version beim Start prüfen |
| `sd-server`-Zugriff | Authentifizierung noch nicht belegt | Phase 0 |
| Abbruch | Verhalten bei laufenden Anfragen nicht vollständig belegt | Phase 0 |
| Modellvielfalt | Nicht jedes Modell läuft in den mitgelieferten Engines | Engine-Version austauschen, sonst weiterer Adapter |
| Neuere Engines | Eine selbst eingebundene Version kann mit dem Adapter brechen | Verständliche Meldung, Rückkehr zur mitgelieferten Version |
| Modellerkennung | Dateien verraten nicht immer Typ und fehlende Teile | Profile manuell korrigierbar |
| Modellvorschläge | Wie werden sie angezeigt, welche Parameter hängen von der Hardware ab und wie genau ist die Speicherschätzung? | Nach Phase 0, vor der Umsetzung in Phase 2 |
| Installergröße | GPU-Laufzeiten können groß werden | Phase 0 messen, in Phase 6 entscheiden |

## 5. Später

### Bildübersetzung

Braucht ein Vision-Modell (GGUF + mmproj) und die Fähigkeit `vision` im Adapter für `llama-server`.

- **Vorab testen:** Bildeingabe, Ausgabe nach JSON-Schema und Genauigkeit der Textpositionen. Sind die Positionen zu ungenau, kommt ein eigenes OCR-Modell als weiterer Adapter dazu.
- **Stufe A:** Text im Bild erkennen, übersetzen und bearbeitbar neben dem Bild anzeigen
- **Stufe B:** Originaltext entfernen, Übersetzung an gleicher Stelle als echten Text einsetzen, Boxen korrigierbar, fertiges Bild exportieren

### Weitere Ideen

- Sprache: Transkription und Sprachausgabe
- Chat mit Dokumenten und lokalem Suchindex
- Bildbearbeitung: Bild zu Bild, Inpainting, Hochskalieren, LoRA
- Workflows: Features verketten
- Weitere Engines als Adapter
