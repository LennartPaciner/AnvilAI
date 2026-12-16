# Anleitung für Agenten

Lies diese Datei und danach [DESIGN.md](DESIGN.md), bevor du etwas änderst.

## Vor der Arbeit

`DESIGN.md` beschreibt, was die App gerade kann, wie es funktioniert und warum es so gebaut ist:

- **Was die App jetzt kann:** Stand der Funktionen und was noch fehlt
- **Aufbau:** welche Datei wofür zuständig ist, dazu die Abläufe beim Einlesen, Laden und Erzeugen
- **Oberfläche:** was jede Seite zeigt und wie sie sich verhält
- **Entscheidungen:** was festgelegt ist. Nicht nebenbei ändern, sondern vorher ansprechen.
- **Geprüft** und **Bekannte Grenzen:** was wirklich getestet ist und was nicht

Weicht der Code von `DESIGN.md` ab, gilt der Code. Korrigiere dann die Datei und sag es dem User.

| Datei | Inhalt |
|---|---|
| `DESIGN.md` | was gebaut ist |
| `TODO.md` | was fest geplant ist |
| `NOTIZEN.md` | Ideen und Wünsche, noch nicht gebaut. Nur auf Auftrag umsetzen. |

## Nach jeder Änderung an App oder Gestaltung

Trag sie in `DESIGN.md` ein. Erst dann ist die Aufgabe fertig. Das gilt für Funktionen, Verhalten, Aussehen, Aufbau, Engines und Grenzen, nicht für reine Tippfehler oder Umbauten ohne Wirkung.

1. Passe den Abschnitt an, zu dem die Änderung gehört. Beschreibe, was jetzt funktioniert und wie. Ersetze Überholtes, statt es stehen zu lassen.
2. Halte neue Entscheidungen mit Grund in der Tabelle „Entscheidungen“ fest.
3. Trag unter „Geprüft“ nur ein, was wirklich getestet wurde. Alles andere gehört zu „Nicht geprüft“.
4. Ergänze oben unter „Letzte Änderungen“ eine kurze Zeile mit Datum und aktualisiere den Stand.
5. Hake Erledigtes in `TODO.md` ab. Setz umgesetzte Ideen in `NOTIZEN.md` auf „gebaut“.

## Regeln für die App

- **Git:** Ins Repo gehört nur die Anwendung. Keine Modelle, Prompts, Chats, erzeugten Inhalte oder Nutzerdaten, auch nicht in Tests, Dokumenten und Commit-Texten. `.gitignore` sperrt die üblichen Dateien, nie mit `git add -f` umgehen.
- **Offline:** keine Verbindung ins Internet, auch nicht aus Engines. Nichts nachladen, keine Telemetrie.
- **Texte:** alles Sichtbare steht auf Deutsch in `src/i18n.ts`, Inhalte der Info-Seite in `src/guide.ts`. Jeder Fehlercode aus Rust braucht dort einen Text.
- **Modelle:** Wissen über Bauarten gehört in `templates.json`, nicht in den Code.
- **Engines:** nur über einen Adapter anbinden und über `process.rs` starten, damit die Grenzen für CPU und Grafikkarte gelten.
- **Einstellungen:** nur eigene Werte des Users speichern, nie Vorschläge.
- **Farbe:** Glut-Orange nur für ein ladendes oder geladenes Modell.
- **Datentypen:** Änderungen in Rust auch in `src/types.ts` nachziehen.

## Prüfen

In PowerShell ausführen. In Git Bash scheitern die Oberflächentests an der Schreibweise des Pfads.

```powershell
npm.cmd run check    # Lint, Build und alle Tests
npm.cmd run format   # Formatierung der Oberfläche
```

Rust formatierst du mit `cargo fmt` im Ordner `src-tauri`. Sag ehrlich, was du nicht testen konntest. Commits nur auf Auftrag.
