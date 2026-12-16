import { Bookmark, BookmarkCheck } from "lucide-react";
import { t } from "../i18n";
import { addPrompt, isSaved, type PromptKind } from "../prompts";
import { useStore } from "../state";

/** Merkt den Text aus einem Eingabefeld auf der Seite „Prompts“. */
export function SavePrompt({ kind, text }: { kind: PromptKind; text: string }) {
  const { prompts, changePrompts } = useStore();
  const saved = isSaved(prompts, kind, text);
  const label = t(saved ? "prompts.saved" : "prompts.keep");
  return (
    <button
      type="button"
      className="icon"
      aria-label={label}
      title={label}
      disabled={saved || !text.trim()}
      onClick={() => void changePrompts((list) => addPrompt(list, kind, text))}
    >
      {saved ? <BookmarkCheck size={18} /> : <Bookmark size={18} />}
    </button>
  );
}
