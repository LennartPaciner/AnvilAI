import { X } from "lucide-react";
import { useState } from "react";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { Nav } from "./components/Nav";
import { StatusBar } from "./components/StatusBar";
import { errorText, t } from "./i18n";
import { ChatPage, type Turn } from "./pages/ChatPage";
import { CreatePage, type Draft, NO_DRAFT } from "./pages/CreatePage";
import { InfoPage } from "./pages/InfoPage";
import { GalleryPage } from "./pages/MediaPage";
import { ModelsPage } from "./pages/ModelsPage";
import { PromptsPage } from "./pages/PromptsPage";
import { SettingsPage } from "./pages/SettingsPage";
import type { PromptKind } from "./prompts";
import { DEFAULT_SOUND } from "./sound";
import { useStore } from "./state";
import type { MediaKind } from "./types";

const EMPTY: Draft = { ...NO_DRAFT, sound: DEFAULT_SOUND };

export function App() {
  const { page, go, error, clearError, notice, say, ask } = useStore();
  // Liegt hier, damit Verlauf und Entwürfe einen Seitenwechsel überstehen.
  const [turns, setTurns] = useState<Turn[]>([]);
  const [system, setSystem] = useState("");
  const [message, setMessage] = useState("");
  const [drafts, setDrafts] = useState({ image: EMPTY, video: EMPTY });

  const changeDraft = (kind: MediaKind) => (change: (draft: Draft) => Draft) =>
    setDrafts((all) => ({ ...all, [kind]: change(all[kind]) }));
  const animate = (path: string) => {
    changeDraft("video")((d) => ({ ...d, choice: { ...d.choice, images: [path] } }));
    go("video");
  };

  const insert = (kind: PromptKind, text: string) => {
    const typed = (kind === "text" ? message : drafts[kind].prompt).trim();
    const put = () => {
      if (kind === "text") setMessage(text);
      else changeDraft(kind)((d) => ({ ...d, prompt: text }));
      go(kind === "text" ? "chat" : kind);
    };
    if (!typed || typed === text) return put();
    ask({
      title: t("create.replaceTitle"),
      text: t("create.replaceText"),
      action: t("create.replace"),
      run: put,
    });
  };

  return (
    <div className="app">
      <Nav />
      <main className="main">
        {error && (
          <div className="banner banner-error" role="alert">
            <div>
              <strong>{errorText(error)}</strong>
              {error.detail && <div className="detail">{error.detail}</div>}
            </div>
            <button
              type="button"
              className="icon"
              aria-label={t("common.close")}
              onClick={clearError}
            >
              <X size={16} />
            </button>
          </div>
        )}
        {notice && (
          <div className="banner" role="status">
            <div className="pre">{notice}</div>
            <button
              type="button"
              className="icon"
              aria-label={t("common.close")}
              onClick={() => say(null)}
            >
              <X size={16} />
            </button>
          </div>
        )}
        <ErrorBoundary key={page}>
          {page === "chat" && (
            <ChatPage
              turns={turns}
              setTurns={setTurns}
              system={system}
              setSystem={setSystem}
              draft={message}
              setDraft={setMessage}
            />
          )}
          {(page === "image" || page === "video") && (
            <CreatePage
              kind={page}
              draft={drafts[page]}
              setDraft={changeDraft(page)}
              animate={animate}
            />
          )}
          {page === "gallery" && <GalleryPage />}
          {page === "prompts" && <PromptsPage insert={insert} />}
          {page === "models" && <ModelsPage />}
          {page === "info" && <InfoPage />}
          {page === "settings" && <SettingsPage />}
        </ErrorBoundary>
      </main>
      <StatusBar />
      <ConfirmDialog />
    </div>
  );
}
