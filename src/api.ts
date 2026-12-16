import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppInfo,
  ChatEvent,
  ChatMessage,
  Engine,
  EngineStatus,
  Firewall,
  Folder,
  Hardware,
  Kind,
  MediaItem,
  MediaKind,
  MediaStatus,
  Memory,
  Model,
  Reference,
  ScanReport,
  Suggestion,
  Values,
} from "./types";

/** Einzige Stelle, an der die Oberfläche mit dem Rust-Kern spricht. */
export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  getSetting: <T>(key: string) => invoke<T | null>("get_setting", { key }),
  setSetting: (key: string, value: unknown) => invoke<void>("set_setting", { key, value }),

  models: () => invoke<Model[]>("list_models"),
  folders: () => invoke<Folder[]>("list_folders"),
  addFolder: (path: string) => invoke<ScanReport>("add_folder", { path }),
  scan: () => invoke<ScanReport>("scan_models"),
  addFile: (path: string) => invoke<number>("add_model_file", { path }),
  removeFolder: (id: number) => invoke<void>("remove_folder", { id }),
  removeModel: (id: number) => invoke<void>("remove_model", { id }),
  setKind: (id: number, kind: Kind | null) => invoke<void>("set_model_kind", { id, kind }),
  setParams: (id: number, params: Values) => invoke<void>("set_model_params", { id, params }),
  suggest: (id: number) => invoke<Suggestion>("suggest_model", { id }),

  hardware: () => invoke<{ profile: Hardware; changed: boolean }>("check_hardware"),
  memory: () => invoke<Memory>("memory_status"),

  engines: () => invoke<Engine[]>("list_engines"),
  addEngine: (adapter: string, path: string) => invoke<void>("add_engine", { adapter, path }),
  activateEngine: (id: number) => invoke<void>("activate_engine", { id }),
  removeEngine: (id: number) => invoke<void>("remove_engine", { id }),
  firewall: () => invoke<Firewall>("firewall_status"),
  setFirewall: (enabled: boolean) => invoke<Firewall>("set_firewall", { enabled }),
  status: () => invoke<EngineStatus>("engine_status"),
  onStatus: (handler: (status: EngineStatus) => void) =>
    listen<EngineStatus>("engine-status", (e) => handler(e.payload)),
  log: () => invoke<string[]>("engine_log"),
  load: (id: number) => invoke<void>("load_model", { id }),
  unload: () => invoke<void>("unload_model"),

  chat: (messages: ChatMessage[], onEvent: (event: ChatEvent) => void) => {
    const events = new Channel<ChatEvent>();
    events.onmessage = onEvent;
    return invoke<void>("send_chat", { messages, events });
  },
  stopChat: () => invoke<void>("stop_chat"),

  /** Ob ein Bild oder ein Video entsteht, entscheidet die Art des Modells. */
  create: (id: number, prompt: string, reference: Reference | null) =>
    invoke<void>("create_media", { id, prompt, reference }),
  stopMedia: () => invoke<void>("stop_media"),
  /** Letzter Auftrag je Seite: Bild, dann Video. */
  mediaStatus: () => invoke<[MediaStatus, MediaStatus]>("media_status"),
  onMediaStatus: (handler: (status: MediaStatus) => void) =>
    listen<MediaStatus>("media-status", (e) => handler(e.payload)),
  media: (kind: MediaKind) => invoke<MediaItem[]>("list_media", { kind }),
  readMedia: (kind: MediaKind, name: string) => invoke<ArrayBuffer>("read_media", { kind, name }),
  /** Speichert ein Einzelbild (JPEG) eines Videos und liefert den Pfad. */
  saveFrame: (path: string, jpeg: Uint8Array) =>
    invoke<string>("save_frame", { path, data: Array.from(jpeg) }),
  /** Ein gewähltes Video, auch von außerhalb des Datenordners. */
  videoItem: (path: string) => invoke<MediaItem>("video_item", { path }),
  readVideo: (path: string) => invoke<ArrayBuffer>("read_video", { path }),
  mediaFolder: (kind: MediaKind) => invoke<string>("media_folder", { kind }),
  showMedia: (kind: MediaKind, name: string) => invoke<void>("show_media", { kind, name }),
  openMediaFolder: (kind: MediaKind) => invoke<void>("open_media_folder", { kind }),
  /** Ein gewähltes Bild für die Vorschau. */
  readImage: (path: string) => invoke<ArrayBuffer>("read_image", { path }),
  setFullscreen: (on: boolean) => invoke<void>("set_fullscreen", { on }),
  missingFiles: (paths: string[]) => invoke<string[]>("missing_files", { paths }),

  pickFolder: () => open({ directory: true }),
  pickFile: (name: string, extensions: string[], defaultPath?: string) =>
    open({ defaultPath, filters: [{ name, extensions }] }),
};
