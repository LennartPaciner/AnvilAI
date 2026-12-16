// Spiegelt die Datentypen aus src-tauri/src. Änderungen immer auf beiden Seiten machen.

export type Kind = "text" | "image" | "video" | "component" | "unknown";
export type Values = Record<string, string | number | null>;

export interface AppError {
  code: string;
  detail: string;
}

export interface Model {
  id: number;
  path: string;
  folder_id: number | null;
  name: string;
  size: number;
  info: {
    format: "gguf" | "safetensors";
    architecture: string | null;
    title: string | null;
    precision: string | null;
    parameters: number;
    metadata: Record<string, unknown>;
  };
  detection: {
    kind: Kind;
    role: string | null;
    label: string | null;
    needs: string[];
    // Die folgenden Angaben fehlen bei Einträgen aus älteren Fassungen.
    family?: string | null;
    /** Nur bei LoRAs: für Bild- oder Videomodelle. */
    target?: Kind | null;
    /** Nur bei LoRAs: `family` der passenden Modelle. */
    fits?: string[];
  };
  kind_override: Kind | null;
  kind: Kind;
  params: Values;
  missing: boolean;
}

export interface Folder {
  id: number;
  path: string;
}

export interface ScanReport {
  found: number;
  unreadable: { path: string; error: AppError }[];
}

export interface Suggestion {
  params: Values;
  estimate: {
    weights: number;
    context: number | null;
    fit: "gpu" | "mixed" | "ram" | "too_large";
  };
  parts: Part[];
  inputs: Input[];
  notes: string[];
}

/** Was aus einem vorgegebenen Bild übernommen wird. */
export type Mode = "start" | "layout" | "style" | "person" | "template";

/** Eine Art, dem Modell Bilder vorzugeben. */
export interface Input {
  mode: Mode;
  max: number;
  /** Das Modell kann es und alles Nötige ist da, oder der User will es so. */
  enabled: boolean;
  /** Ohne eigene Wahl des Users bliebe es aus. */
  manual: boolean;
  parts: Part[];
}

/** Vorgegebene Bilder eines Auftrags. */
export interface Reference {
  mode: Mode;
  images: string[];
  /** Nur beim Aufbau. */
  strength?: number;
}

export interface Part {
  role: string;
  /** Was hier gebraucht wird, z. B. „Qwen3 4B“. Leer, wenn es die App nicht genau weiß. */
  wants: string[];
  optional: boolean;
  candidates: { id: number; name: string }[];
}

export interface Param {
  key: string;
  scope: "load" | "generate";
  /** Nur bei diesen Arten anzeigen, leer heißt immer. */
  kinds: Kind[];
  number: boolean;
  min: number | null;
  max: number | null;
  step: number | null;
  expert: boolean;
}

export interface Adapter {
  id: string;
  kinds: Kind[];
  formats: string[];
  /** Hält ein Modell geladen. Sonst läuft die Engine nur während eines Auftrags. */
  loads: boolean;
  params: Param[];
}

export interface AppInfo {
  version: string;
  data_dir: string;
  adapters: Adapter[];
}

export interface Hardware {
  cpu: string;
  threads: number;
  ram: number;
  gpus: { name: string; vram: number; dedicated: boolean }[];
}

export interface Memory {
  ram_total: number;
  ram_free: number;
  vram_total: number;
  vram_free: number | null;
}

export interface Engine {
  id: number;
  adapter: string;
  path: string;
  version: string;
  active: boolean;
}

export interface Firewall {
  active: boolean;
  targets: { path: string; blocked: boolean }[];
}

export interface EngineStatus {
  phase: "idle" | "loading" | "ready" | "failed";
  model_id: number | null;
  params: Values;
  error: AppError | null;
}

/** Was die Engine auf Auftrag erstellt. */
export type MediaKind = "image" | "video";

export interface MediaStatus {
  phase: "idle" | "running" | "done" | "stopped" | "failed";
  kind: MediaKind;
  model_id: number | null;
  /** Prompt des laufenden oder letzten Auftrags. */
  prompt: string;
  reference: Reference | null;
  step: number;
  /** 0, solange die Engine noch lädt. */
  steps: number;
  started: number;
  /** Zuletzt fertig geworden. Bleibt stehen, bis das nächste Ergebnis da ist. */
  file: string | null;
  error: AppError | null;
}

/** Angaben aus der JSON-Datei neben dem Bild oder Video. */
export interface MediaInfo {
  prompt: string;
  model: string;
  params: Values;
  created: number;
  /** Sekunden, die das Erzeugen gedauert hat. */
  duration: number;
  // Fehlen bei Videos aus der ersten Fassung.
  model_path?: string;
  /** Pfad je Rolle. */
  parts?: Record<string, string>;
  loras?: { path: string; strength: number }[];
  reference?: Reference | null;
  /** Startbild in älteren Fassungen. */
  image?: string | null;
}

export interface MediaItem {
  name: string;
  path: string;
  info: MediaInfo | null;
}

export interface ChatMessage {
  role: "system" | "user" | "assistant";
  content: string;
}

export type ChatEvent =
  | { type: "text"; value: string }
  | { type: "thinking"; value: string }
  | { type: "speed"; value: number };
