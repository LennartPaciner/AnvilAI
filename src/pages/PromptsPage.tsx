import { ArrowRight, Bookmark, Check, Copy, Trash2 } from "lucide-react";
import { useState } from "react";
import { t } from "../i18n";
import { addPrompt, filterPrompts, isSaved, type PromptKind, type SavedPrompt } from "../prompts";
import { useStore } from "../state";

const KINDS: PromptKind[] = ["text", "image", "video"];

interface Props {
  /** Setzt den Prompt auf der passenden Seite ein. */
  insert: (kind: PromptKind, text: string) => void;
}

export function PromptsPage({ insert }: Props) {
  const { prompts, changePrompts, ask } = useStore();
  const [text, setText] = useState("");
  const [kind, setKind] = useState<PromptKind>("video");
  const [only, setOnly] = useState<PromptKind | null>(null);
  const [search, setSearch] = useState("");

  const shown = filterPrompts(prompts, only, search);
  const exists = isSaved(prompts, kind, text);

  const add = async () => {
    if (!text.trim() || exists) return;
    if (await changePrompts((list) => addPrompt(list, kind, text))) setText("");
  };
  const remove = (gone: SavedPrompt[]) => {
    const ids = new Set(gone.map((p) => p.id));
    ask({
      title: t(gone.length === 1 ? "prompts.deleteTitle" : "prompts.deleteManyTitle", {
        count: gone.length,
      }),
      text: t("prompts.deleteText"),
      action: t("prompts.delete"),
      run: () => void changePrompts((list) => list.filter((p) => !ids.has(p.id))),
    });
  };

  return (
    <div className="page narrow">
      <h1>{t("nav.prompts")}</h1>
      <form
        className="form"
        onSubmit={(e) => {
          e.preventDefault();
          void add();
        }}
      >
        <textarea
          rows={3}
          value={text}
          aria-label={t("prompts.new")}
          placeholder={t("prompts.new")}
          onChange={(e) => setText(e.target.value)}
        />
        <div className="row prompt-tools">
          <label htmlFor="prompt-kind">{t("prompts.for")}</label>
          <select
            id="prompt-kind"
            value={kind}
            onChange={(e) => setKind(e.target.value as PromptKind)}
          >
            {KINDS.map((k) => (
              <option key={k} value={k}>
                {t(`kind.${k}`)}
              </option>
            ))}
          </select>
          <button type="submit" className="primary" disabled={!text.trim() || exists}>
            <Bookmark size={16} aria-hidden />
            {t(exists ? "prompts.saved" : "prompts.save")}
          </button>
        </div>
      </form>

      {prompts.length === 0 ? (
        <p className="muted">{t("prompts.none")}</p>
      ) : (
        <section>
          <div className="row prompt-tools">
            <input
              type="search"
              className="grow"
              value={search}
              aria-label={t("prompts.search")}
              placeholder={t("prompts.search")}
              onChange={(e) => setSearch(e.target.value)}
            />
            {[null, ...KINDS].map((k) => (
              <button
                key={k ?? "all"}
                type="button"
                className="tab"
                aria-pressed={only === k}
                onClick={() => setOnly(k)}
              >
                {t(k ? `kind.${k}` : "prompts.all")}
              </button>
            ))}
          </div>
          <div className="row between">
            <span className="muted small" role="status">
              {t("prompts.count", { shown: shown.length, all: prompts.length })}
            </span>
            {shown.length > 1 && (
              <button type="button" className="link" onClick={() => remove(shown)}>
                {t("prompts.deleteShown", { count: shown.length })}
              </button>
            )}
          </div>
          {shown.map((p) => (
            <Entry key={p.id} prompt={p} insert={insert} remove={() => remove([p])} />
          ))}
        </section>
      )}
    </div>
  );
}

interface EntryProps extends Props {
  prompt: SavedPrompt;
  remove: () => void;
}

function Entry({ prompt, insert, remove }: EntryProps) {
  const { say } = useStore();
  const [open, setOpen] = useState(false);
  const [copied, setCopied] = useState(false);
  const long = prompt.text.length > 240 || prompt.text.split("\n").length > 3;

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(prompt.text);
      setCopied(true);
    } catch {
      say(t("prompts.copyFailed"));
    }
  };

  return (
    <article className="item prompt">
      <div className={long && !open ? "pre clamp" : "pre"}>{prompt.text}</div>
      <div className="row between">
        <div className="row">
          <span className="muted small">
            {t(`kind.${prompt.kind}`)} ·{" "}
            {new Date(prompt.created).toLocaleDateString("de-DE", { dateStyle: "medium" })}
          </span>
          {long && (
            <button type="button" className="link" onClick={() => setOpen(!open)}>
              {t(open ? "prompts.less" : "prompts.more")}
            </button>
          )}
        </div>
        <div className="row">
          <button type="button" onClick={() => insert(prompt.kind, prompt.text)}>
            <ArrowRight size={16} aria-hidden />
            {t(`prompts.use.${prompt.kind}`)}
          </button>
          <button type="button" onClick={copy}>
            {copied ? <Check size={16} aria-hidden /> : <Copy size={16} aria-hidden />}
            {t(copied ? "guide.copied" : "prompts.copy")}
          </button>
          <button
            type="button"
            className="icon"
            aria-label={t("prompts.delete")}
            title={t("prompts.delete")}
            onClick={remove}
          >
            <Trash2 size={16} />
          </button>
        </div>
      </div>
    </article>
  );
}
