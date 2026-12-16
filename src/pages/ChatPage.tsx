import { ArrowUp, PanelRight, Square, Trash2 } from "lucide-react";
import { type Dispatch, type SetStateAction, useEffect, useRef, useState } from "react";
import { api } from "../api";
import { ParamForm } from "../components/ParamForm";
import { SavePrompt } from "../components/SavePrompt";
import { decimal } from "../format";
import { t } from "../i18n";
import { useStore } from "../state";
import type { ChatEvent, ChatMessage } from "../types";

/** Vorerst ausgeblendet, siehe NOTIZEN.md. Die Engine nutzt dafür ihre Standardwerte. */
const HIDDEN_PARAMS = ["top_p", "max_tokens"];

export interface Turn {
  id: number;
  role: "user" | "assistant";
  content: string;
  thinking?: string;
  speed?: number;
  pending?: boolean;
}

interface Props {
  turns: Turn[];
  setTurns: Dispatch<SetStateAction<Turn[]>>;
  system: string;
  setSystem: (text: string) => void;
  draft: string;
  setDraft: (text: string) => void;
}

function apply(turn: Turn, event: ChatEvent): Turn {
  switch (event.type) {
    case "text":
      return { ...turn, content: turn.content + event.value };
    case "thinking":
      return { ...turn, thinking: (turn.thinking ?? "") + event.value };
    case "speed":
      return { ...turn, speed: event.value };
  }
}

export function ChatPage({ turns, setTurns, system, setSystem, draft, setDraft }: Props) {
  const { models, info, status, run, go, select } = useStore();
  const [panel, setPanel] = useState(true);
  const scroller = useRef<HTMLDivElement>(null);
  const follow = useRef(true);

  const adapters = info?.adapters.filter((a) => a.kinds.includes("text")) ?? [];
  const usable = models.filter(
    (m) =>
      m.kind === "text" && !m.missing && adapters.some((a) => a.formats.includes(m.info.format)),
  );
  const current = usable.find((m) => m.id === status.model_id);
  const params = adapters
    .find((a) => current && a.formats.includes(current.info.format))
    ?.params.filter((p) => p.scope === "generate" && !HIDDEN_PARAMS.includes(p.key));
  const ready = status.phase === "ready" && current !== undefined;
  const busy = turns.at(-1)?.pending === true;

  useEffect(() => {
    if (follow.current) scroller.current?.scrollTo(0, scroller.current.scrollHeight);
  }, [turns]);

  const send = async () => {
    const content = draft.trim();
    if (!content || !ready || busy) return;
    const user: Turn = { id: Date.now(), role: "user", content };
    const answer: Turn = { id: user.id + 1, role: "assistant", content: "", pending: true };
    const history: ChatMessage[] = [...turns, user]
      .filter((turn) => turn.content)
      .map(({ role, content }) => ({ role, content }));
    if (system.trim()) history.unshift({ role: "system", content: system.trim() });

    const update = (change: (turn: Turn) => Turn) =>
      setTurns((all) => all.map((turn) => (turn.id === answer.id ? change(turn) : turn)));
    follow.current = true;
    setDraft("");
    setTurns([...turns, user, answer]);
    await run(() => api.chat(history, (event) => update((turn) => apply(turn, event))));
    update((turn) => ({ ...turn, pending: false }));
  };

  if (usable.length === 0) {
    return (
      <div className="empty">
        <h1>{t("chat.none")}</h1>
        <p>{t("chat.noneText")}</p>
        <button type="button" className="primary" onClick={() => go("models")}>
          {t("chat.toModels")}
        </button>
      </div>
    );
  }

  return (
    <div className="chat">
      <header className="row between">
        <div className="row">
          <label htmlFor="chat-model">{t("chat.model")}</label>
          <select
            id="chat-model"
            value={status.phase === "failed" ? "" : (current?.id ?? "")}
            disabled={busy || status.phase === "loading"}
            onChange={(e) => {
              const id = Number(e.target.value);
              select(id);
              void run(() => api.load(id));
            }}
          >
            <option value="" disabled>
              {t("chat.choose")}
            </option>
            {usable.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
          </select>
        </div>
        <div className="row">
          {turns.length > 0 && (
            <button type="button" disabled={busy} onClick={() => setTurns([])}>
              <Trash2 size={16} aria-hidden />
              {t("chat.clear")}
            </button>
          )}
          <button
            type="button"
            className="icon"
            aria-label={t("chat.panel")}
            title={t("chat.panel")}
            aria-expanded={panel}
            onClick={() => setPanel(!panel)}
          >
            <PanelRight size={18} />
          </button>
        </div>
      </header>

      <div className="chat-body">
        <div className="chat-main">
          <div
            className="turns"
            ref={scroller}
            onScroll={(e) => {
              const el = e.currentTarget;
              follow.current = el.scrollHeight - el.scrollTop - el.clientHeight < 60;
            }}
          >
            {turns.length === 0 && (
              <div className="empty">
                <h1>{t("chat.start")}</h1>
                <p>{t("chat.startText")}</p>
              </div>
            )}
            {turns.map((turn) => (
              <article key={turn.id} className={`turn turn-${turn.role}`}>
                {turn.thinking && (
                  <details>
                    <summary>{t("chat.thinking")}</summary>
                    <div className="pre muted">{turn.thinking}</div>
                  </details>
                )}
                <div className="pre">{turn.content}</div>
                {!turn.content && turn.role === "assistant" && (
                  <div className="muted">{t(turn.pending ? "chat.waiting" : "chat.empty")}</div>
                )}
                {turn.speed !== undefined && (
                  <div className="muted small">
                    {t("chat.speed", { speed: decimal(turn.speed) })}
                  </div>
                )}
              </article>
            ))}
          </div>
          <form
            className="composer"
            onSubmit={(e) => {
              e.preventDefault();
              void send();
            }}
          >
            <textarea
              rows={3}
              value={draft}
              aria-label={t("chat.placeholder")}
              placeholder={t(ready ? "chat.placeholder" : "chat.notReady")}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
                  e.preventDefault();
                  void send();
                }
              }}
            />
            <SavePrompt kind="text" text={draft} />
            {busy ? (
              <button type="button" onClick={() => void api.stopChat()}>
                <Square size={14} aria-hidden />
                {t("chat.stop")}
              </button>
            ) : (
              <button type="submit" className="primary" disabled={!ready || !draft.trim()}>
                <ArrowUp size={16} aria-hidden />
                {t("chat.send")}
              </button>
            )}
          </form>
        </div>

        {panel && (
          <aside className="panel">
            <div className="field">
              <label htmlFor="system">{t("chat.system")}</label>
              <textarea
                id="system"
                rows={5}
                value={system}
                onChange={(e) => setSystem(e.target.value)}
              />
              <p className="help">{t("chat.systemHelp")}</p>
            </div>
            {current && params && (
              <>
                <h2>{t("chat.params")}</h2>
                <ParamForm
                  params={params}
                  values={current.params}
                  onChange={(values) => run(() => api.setParams(current.id, values))}
                />
              </>
            )}
          </aside>
        )}
      </div>
    </div>
  );
}
