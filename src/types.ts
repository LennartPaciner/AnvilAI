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
  detection: { kind: Kind; role: string | null; label: string | null; needs: string[] };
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
  parts: { role: string; candidates: { id: number; name: string }[] }[];
  notes: string[];
}

export interface Param {
  key: string;
  scope: "load" | "generate";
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

export interface VideoStatus {
  phase: "idle" | "running" | "done" | "stopped" | "failed";
  model_id: number | null;
  /** Prompt des laufenden oder letzten Auftrags. */
  prompt: string;
  step: number;
  /** 0, solange die Engine noch lädt. */
  steps: number;
  started: number;
  file: string | null;
  error: AppError | null;
}

/** Angaben aus der JSON-Datei neben dem Video. */
export interface VideoInfo {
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
  image?: string | null;
}

export interface Video {
  name: string;
  info: VideoInfo | null;
}

export interface ChatMessage {
  role: "system" | "user" | "assistant";
  content: string;
}

export type ChatEvent =
  | { type: "text"; value: string }
  | { type: "thinking"; value: string }
  | { type: "speed"; value: number };
