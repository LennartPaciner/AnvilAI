import type { AppError } from "./types";

const de: Record<string, string> = {
  "nav.chat": "Chat",
  "nav.image": "Bild",
  "nav.video": "Video",
  "nav.gallery": "Galerie",
  "nav.models": "Modelle",
  "nav.settings": "Einstellungen",

  "kind.text": "Text",
  "kind.image": "Bild",
  "kind.video": "Video",
  "kind.component": "Einzelteil",
  "kind.unknown": "Nicht erkannt",
  "role.vae": "VAE",
  "role.text_encoder": "Text-Encoder",

  "common.cancel": "Abbrechen",
  "common.close": "Schließen",
  "common.remove": "Entfernen",
  "common.expert": "Erweiterte Einstellungen",

  "crash.title": "Dieser Bereich konnte nicht angezeigt werden",
  "crash.retry": "Erneut versuchen",

  "engine.idle": "Kein Modell geladen",
  "engine.loading": "{name} wird geladen",
  "engine.ready": "{name} ist geladen",
  "engine.failed": "{name} konnte nicht geladen werden",
  "engine.log": "Engine-Protokoll",
  "engine.logEmpty": "Noch keine Ausgabe.",
  "memory.vram": "VRAM",
  "memory.ram": "RAM",
  "memory.free": "{free} von {total} frei",
  "memory.total": "{total}, freier Anteil nicht messbar",

  "models.addFolder": "Ordner hinzufügen",
  "models.addFile": "Datei hinzufügen",
  "models.scan": "Neu einlesen",
  "models.scanning": "Liest ein …",
  "models.empty": "Noch keine Modelle",
  "models.emptyText":
    "Wähle den Ordner, in dem deine Modelle liegen (GGUF oder safetensors). Die Dateien werden nur gelesen und bleiben, wo sie sind.",
  "models.select": "Wähle links ein Modell, um Details zu sehen.",
  "models.found": "{count} Modelle eingelesen.",
  "models.unreadable": "{count} Dateien ließen sich nicht lesen",
  "models.missing": "Datei nicht gefunden",
  "models.missingText": "Die Datei wurde verschoben oder gelöscht: {path}",
  "models.kind": "Art",
  "models.kindAuto": "Automatisch: {kind}",
  "models.detected": "Erkannt als: {label}",
  "models.undetected":
    "Die App kennt diese Bauart nicht. Wenn du weißt, wofür das Modell ist, wähle die Art selbst und versuche es zu laden.",
  "models.load": "Modell laden",
  "models.reload": "Neu laden",
  "models.unload": "Entladen",
  "models.cancelLoad": "Laden abbrechen",
  "models.toChat": "Zum Chat",
  "models.noAdapter.kind":
    "Für {kind}modelle ist noch keine Engine angebunden. Einlesen geht, laden noch nicht.",
  "models.noAdapter.component":
    "Einzelteile werden zusammen mit einem Hauptmodell geladen, nicht allein.",
  "models.noAdapter.unknown": "Wähle zuerst die Art des Modells.",
  "models.noAdapter.format":
    "Textmodelle lassen sich zurzeit nur als GGUF laden. Dieses liegt als {format} vor.",
  "models.noEngine": "Es ist noch keine Engine eingerichtet, die dieses Modell ausführen kann.",
  "models.setupEngine": "Engine einrichten",
  "models.params": "Einstellungen beim Laden",
  "models.paramsLoaded": "Änderungen gelten erst, wenn du das Modell neu lädst.",
  "models.running": "Geladen mit: {values}",
  "models.memory": "Speicherbedarf",
  "models.weights": "Modell {size}",
  "models.context": "Kontext höchstens etwa {size}",
  "models.withoutParts": "Ohne die benötigten Teile gerechnet.",
  "models.parts": "Benötigte Teile",
  "models.partFound": "Vorhanden: {names}",
  "models.partMissing": "In deinen Modellordnern nicht gefunden",
  "models.details": "Alle Angaben aus der Datei",
  "models.architecture": "Architektur",
  "models.parameters": "Parameter",
  "models.precision": "Genauigkeit",
  "models.size": "Größe",
  "models.format": "Format",
  "models.file": "Datei",
  "models.remove": "Aus der Liste entfernen",

  "fit.gpu": "Passt voraussichtlich ganz in den freien VRAM.",
  "fit.mixed": "Passt nicht ganz in den VRAM. Ein Teil läuft im RAM, das ist langsamer.",
  "fit.ram": "Läuft voraussichtlich im RAM auf dem Prozessor, das ist langsam.",
  "fit.too_large":
    "Braucht voraussichtlich mehr Speicher, als gerade frei ist. Du kannst es trotzdem versuchen.",
  "note.context_unknown":
    "Die Datei verrät zu wenig für einen Kontext-Vorschlag. Die Engine entscheidet selbst.",
  "note.vram_free_unknown":
    "Der freie VRAM lässt sich auf dieser Grafikkarte nicht messen. Gerechnet wird mit dem gesamten VRAM.",

  "param.context": "Kontextlänge",
  "param.context.help": "Wie viele Token das Modell gleichzeitig im Blick hat.",
  "param.gpu_layers": "Schichten auf der GPU",
  "param.gpu_layers.help": "auto, all oder eine Zahl.",
  "param.threads": "CPU-Threads",
  "param.threads.help": "Leer lassen, damit die Engine entscheidet.",
  "param.extra_args": "Zusätzliche Argumente",
  "param.extra_args.help": "Werden unverändert an die Engine übergeben.",
  "param.temperature": "Temperatur",
  "param.temperature.help": "Niedrig antwortet sachlicher, hoch freier.",
  "param.top_p": "Top P",
  "param.top_p.help": "Begrenzt die Auswahl auf wahrscheinliche Wörter.",
  "param.max_tokens": "Maximale Antwortlänge",
  "param.max_tokens.help": "In Token. Leer bedeutet keine eigene Grenze.",
  "param.suggested": "Vorschlag",
  "param.reset": "Zurück zum Vorschlag",
  "param.clear": "Wert löschen",
  "param.default": "Standard",

  "chat.model": "Modell",
  "chat.choose": "Modell wählen",
  "chat.none": "Kein Textmodell vorhanden",
  "chat.noneText": "Lies zuerst ein Textmodell im GGUF-Format ein.",
  "chat.toModels": "Zu den Modellen",
  "chat.start": "Testchat",
  "chat.startText": "Der Verlauf wird noch nicht gespeichert und ist nach dem Beenden weg.",
  "chat.placeholder": "Nachricht schreiben",
  "chat.notReady": "Lade zuerst ein Modell",
  "chat.send": "Senden",
  "chat.stop": "Stopp",
  "chat.clear": "Verlauf leeren",
  "chat.system": "Systemprompt",
  "chat.systemHelp": "Legt fest, wie sich das Modell verhalten soll.",
  "chat.params": "Antwort",
  "chat.panel": "Einstellungen ein- oder ausblenden",
  "chat.thinking": "Gedankengang",
  "chat.speed": "{speed} Token/s",
  "chat.waiting": "Wartet auf die Antwort …",
  "chat.empty": "Keine Antwort erhalten.",

  "media.image": "Bilder erzeugen kommt in Phase 4",
  "media.video": "Videos erzeugen kommt in Phase 5",
  "media.text":
    "Du kannst passende Modelle schon einlesen und prüfen, ob die App sie richtig erkennt.",
  "media.models": "Eingelesene Modelle dafür: {count}",
  "media.gallery": "Die Galerie ist noch leer",
  "media.galleryText": "Hier erscheinen später deine erzeugten Bilder und Videos.",

  "settings.appearance": "Darstellung",
  "settings.theme.system": "Wie Windows",
  "settings.theme.light": "Hell",
  "settings.theme.dark": "Dunkel",
  "settings.engines": "Engines",
  "settings.enginesText":
    "Engines führen die Modelle aus. Zurzeit bindest du llama-server.exe aus einem offiziellen llama.cpp-Paket selbst ein, später wird eine Engine mitgeliefert.",
  "settings.addEngine": "llama-server.exe auswählen",
  "settings.active": "Aktiv",
  "settings.activate": "Verwenden",
  "settings.engineConfirm": "Dieses Programm ausführen?",
  "settings.engineConfirmText":
    "AnvilAI startet {path}, um die Version zu lesen und später Modelle damit zu laden. Nimm nur Programme aus Quellen, denen du vertraust.",
  "settings.engineRun": "Ausführen und hinzufügen",
  "settings.folders": "Modellordner",
  "settings.foldersEmpty": "Noch kein Ordner hinzugefügt.",
  "settings.folderConfirm": "Ordner aus AnvilAI entfernen?",
  "settings.folderConfirmText":
    "Die Modelle aus {path} verschwinden aus der Liste, samt deinen Einstellungen dafür. Die Dateien bleiben unverändert.",
  "settings.hardware": "Hardware",
  "settings.hardwareCheck": "Neu prüfen",
  "settings.hardwareChanged": "Die Hardware hat sich geändert. Vorschläge werden neu berechnet.",
  "settings.cpu": "Prozessor",
  "settings.threads": "{count} Threads",
  "settings.gpu": "Grafikkarte",
  "settings.integrated": "integriert, wird nicht mitgerechnet",
  "settings.noGpu": "Keine erkannt",
  "settings.offline": "Offline",
  "settings.offlineText":
    "AnvilAI arbeitet immer ohne Internet. Die Oberfläche kann keine fremden Adressen erreichen, und Engines starten im Offline-Modus. Es gibt keine Telemetrie und keine automatischen Updates.",
  "firewall.title": "Zusätzliche Sperre durch die Windows-Firewall",
  "firewall.text":
    "Windows blockiert dann jede Internet- und Netzwerkverbindung dieser Programme, auch wenn eine Engine sich nicht an den Offline-Modus hält. Zum Ändern fragt Windows nach Administratorrechten.",
  "firewall.blocked": "Gesperrt",
  "firewall.open": "Nicht gesperrt",
  "firewall.enable": "Sperre einschalten",
  "firewall.update": "Sperre vervollständigen",
  "firewall.disable": "Sperre aufheben",
  "firewall.waiting": "Wartet auf Windows …",
  "firewall.off":
    "Die Windows-Firewall ist im aktuellen Netzwerk ausgeschaltet. Die Sperre wirkt erst, wenn sie eingeschaltet ist.",
  "settings.data": "Datenordner",

  "error.database": "Die Datenbank meldet einen Fehler.",
  "error.database_too_new": "Die Datenbank stammt aus einer neueren Version von AnvilAI.",
  "error.io": "Auf eine Datei konnte nicht zugegriffen werden.",
  "error.invalid_data": "Gespeicherte Daten sind beschädigt.",
  "error.hardware": "Die Hardware konnte nicht ausgelesen werden.",
  "error.invalid_model_file": "Die Datei ist beschädigt, unvollständig oder kein gültiges Modell.",
  "error.unsupported_format": "Dieses Dateiformat wird nicht unterstützt.",
  "error.missing_shard": "Ein Teil des geteilten Modells fehlt.",
  "error.invalid_templates": "Deine templates.json enthält einen Fehler.",
  "error.model_not_found": "Dieses Modell steht nicht mehr in der Liste.",
  "error.model_file_missing": "Die Modelldatei wurde nicht gefunden.",
  "error.folder_not_found": "Der Ordner wurde nicht gefunden.",
  "error.unknown_adapter": "Diese Engine-Art ist nicht bekannt.",
  "error.no_adapter": "Für dieses Modell ist noch keine Engine angebunden.",
  "error.no_engine": "Es ist noch keine Engine eingerichtet. Das geht in den Einstellungen.",
  "error.firewall_read": "Der Zustand der Windows-Firewall ließ sich nicht lesen.",
  "error.firewall_cancelled":
    "Die Firewall wurde nicht geändert, weil die Administratorrechte abgelehnt wurden.",
  "error.firewall_failed": "Die Firewall-Regeln konnten nicht geändert werden.",
  "error.engine_start": "Die Engine konnte nicht gestartet werden.",
  "error.engine_invalid":
    "Das Programm hat keine Version gemeldet. Ist es wirklich llama-server.exe?",
  "error.engine_exited": "Die Engine hat sich beendet. Den Grund zeigt das Engine-Protokoll.",
  "error.engine_not_ready": "Es ist noch kein Modell bereit.",
  "error.reserved_argument": "Dieses Argument setzt AnvilAI selbst und lässt sich nicht ändern.",
  "error.network_argument":
    "Dieses Argument könnte eine Verbindung ins Internet öffnen und ist deshalb gesperrt.",
  "error.unclosed_quote":
    "In den zusätzlichen Argumenten fehlt ein schließendes Anführungszeichen.",
  "error.chat_failed": "Die Antwort konnte nicht erzeugt werden.",
  "error.unknown": "Unerwarteter Fehler.",
};

export const has = (key: string) => key in de;

export function t(key: string, values: Record<string, string | number> = {}): string {
  return (de[key] ?? key).replace(/\{(\w+)\}/g, (all, name) => String(values[name] ?? all));
}

export function toError(e: unknown): AppError {
  if (typeof e === "object" && e !== null && "code" in e && "detail" in e) return e as AppError;
  return { code: "unknown", detail: String(e) };
}

export const errorText = (e: AppError) =>
  t(has(`error.${e.code}`) ? `error.${e.code}` : "error.unknown");
