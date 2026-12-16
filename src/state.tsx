import {
  createContext,
  type ReactNode,
  use,
  useCallback,
  useEffect,
  useMemo,
  useState,
} from "react";
import { api } from "./api";
import { toError } from "./i18n";
import type {
  AppError,
  AppInfo,
  Engine,
  EngineStatus,
  Folder,
  Hardware,
  Memory,
  Model,
  VideoStatus,
} from "./types";

export type Page = "chat" | "image" | "video" | "gallery" | "models" | "info" | "settings";
export type Theme = "system" | "light" | "dark";

export interface Question {
  title: string;
  text: string;
  action: string;
  run: () => void;
}

interface Store {
  page: Page;
  go: (page: Page) => void;
  info: AppInfo | null;
  models: Model[];
  folders: Folder[];
  engines: Engine[];
  hardware: Hardware | null;
  memory: Memory | null;
  status: EngineStatus;
  video: VideoStatus;
  theme: Theme;
  setTheme: (theme: Theme) => void;
  selected: number | null;
  select: (id: number | null) => void;
  error: AppError | null;
  notice: string | null;
  say: (notice: string | null) => void;
  clearError: () => void;
  question: Question | null;
  ask: (question: Question | null) => void;
  /** Führt eine Aktion aus, zeigt Fehler an und lädt danach alle Listen neu. */
  run: (action: () => Promise<unknown>) => Promise<boolean>;
  checkHardware: () => Promise<boolean>;
}

const Context = createContext<Store | null>(null);

export function useStore(): Store {
  const store = use(Context);
  if (!store) throw new Error("StoreProvider fehlt");
  return store;
}

export function StoreProvider({ children }: { children: ReactNode }) {
  const [page, go] = useState<Page>("models");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [models, setModels] = useState<Model[]>([]);
  const [folders, setFolders] = useState<Folder[]>([]);
  const [engines, setEngines] = useState<Engine[]>([]);
  const [hardware, setHardware] = useState<Hardware | null>(null);
  const [memory, setMemory] = useState<Memory | null>(null);
  const [status, setStatus] = useState<EngineStatus>({
    phase: "idle",
    model_id: null,
    params: {},
    error: null,
  });
  const [video, setVideo] = useState<VideoStatus>({
    phase: "idle",
    model_id: null,
    prompt: "",
    step: 0,
    steps: 0,
    started: 0,
    file: null,
    error: null,
  });
  const [theme, applyTheme] = useState<Theme>("system");
  const [selected, select] = useState<number | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const [notice, say] = useState<string | null>(null);
  const [question, ask] = useState<Question | null>(null);

  const refresh = useCallback(async () => {
    const [m, f, e] = await Promise.all([api.models(), api.folders(), api.engines()]);
    setModels(m);
    setFolders(f);
    setEngines(e);
  }, []);

  const run = useCallback(
    async (action: () => Promise<unknown>) => {
      setError(null);
      try {
        await action();
        await refresh();
        return true;
      } catch (e) {
        setError(toError(e));
        // Auch nach einem Fehler kann sich etwas geändert haben.
        await refresh().catch(() => {});
        return false;
      }
    },
    [refresh],
  );

  const checkHardware = useCallback(async () => {
    const report = await api.hardware();
    setHardware(report.profile);
    return report.changed;
  }, []);

  useEffect(() => {
    void run(async () => {
      setInfo(await api.appInfo());
      applyTheme((await api.getSetting<Theme>("theme")) ?? "system");
      setStatus(await api.status());
      setVideo(await api.videoStatus());
      await checkHardware();
    });
    const listening = [api.onStatus(setStatus), api.onVideoStatus(setVideo)];
    return () => {
      for (const l of listening) void l.then((stop) => stop());
    };
  }, [run, checkHardware]);

  // `status` als Abhängigkeit: Nach jedem Laden oder Entladen sofort neu messen.
  useEffect(() => {
    const measure = () => {
      if (!document.hidden) api.memory().then(setMemory, () => {});
    };
    measure();
    const timer = setInterval(measure, 4000);
    return () => clearInterval(timer);
  }, [status]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  const setTheme = useCallback(
    (next: Theme) => {
      applyTheme(next);
      void run(() => api.setSetting("theme", next));
    },
    [run],
  );

  const store = useMemo<Store>(
    () => ({
      page,
      go,
      info,
      models,
      folders,
      engines,
      hardware,
      memory,
      status,
      video,
      theme,
      setTheme,
      selected,
      select,
      error,
      notice,
      say,
      clearError: () => setError(null),
      question,
      ask,
      run,
      checkHardware,
    }),
    [
      page,
      info,
      models,
      folders,
      engines,
      hardware,
      memory,
      status,
      video,
      theme,
      setTheme,
      selected,
      error,
      notice,
      question,
      run,
      checkHardware,
    ],
  );
  return <Context value={store}>{children}</Context>;
}
