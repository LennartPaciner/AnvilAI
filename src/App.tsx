import {
  Box,
  Film,
  Image as ImageIcon,
  Images,
  type LucideIcon,
  MessageSquare,
  Settings,
  X,
} from "lucide-react";
import { useState } from "react";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { StatusBar } from "./components/StatusBar";
import { errorText, t } from "./i18n";
import { ChatPage, type Turn } from "./pages/ChatPage";
import { GalleryPage, MediaPage } from "./pages/MediaPage";
import { ModelsPage } from "./pages/ModelsPage";
import { SettingsPage } from "./pages/SettingsPage";
import { type Page, useStore } from "./state";

const NAV: [Page, LucideIcon][] = [
  ["chat", MessageSquare],
  ["image", ImageIcon],
  ["video", Film],
  ["gallery", Images],
  ["models", Box],
  ["settings", Settings],
];

export function App() {
  const { page, go, error, clearError, notice, say } = useStore();
  // Liegt hier, damit der Verlauf einen Seitenwechsel übersteht.
  const [turns, setTurns] = useState<Turn[]>([]);
  const [system, setSystem] = useState("");

  return (
    <div className="app">
      <nav className="nav">
        <div className="brand">AnvilAI</div>
        {NAV.map(([id, Icon]) => (
          <button
            key={id}
            type="button"
            className={id === "models" ? "nav-item nav-gap" : "nav-item"}
            aria-current={page === id ? "page" : undefined}
            onClick={() => go(id)}
          >
            <Icon size={18} aria-hidden />
            {t(`nav.${id}`)}
          </button>
        ))}
      </nav>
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
            <ChatPage turns={turns} setTurns={setTurns} system={system} setSystem={setSystem} />
          )}
          {page === "image" && <MediaPage kind="image" />}
          {page === "video" && <MediaPage kind="video" />}
          {page === "gallery" && <GalleryPage />}
          {page === "models" && <ModelsPage />}
          {page === "settings" && <SettingsPage />}
        </ErrorBoundary>
      </main>
      <StatusBar />
      <ConfirmDialog />
    </div>
  );
}
