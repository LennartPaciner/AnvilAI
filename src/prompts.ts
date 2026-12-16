export type PromptKind = "text" | "image" | "video";

export interface SavedPrompt {
  id: string;
  kind: PromptKind;
  text: string;
  created: number;
}

export const isSaved = (list: SavedPrompt[], kind: PromptKind, text: string): boolean =>
  list.some((p) => p.kind === kind && p.text === text.trim());

/** Neue zuerst. Denselben Prompt gibt es je Art nur einmal. */
export function addPrompt(list: SavedPrompt[], kind: PromptKind, text: string): SavedPrompt[] {
  const clean = text.trim();
  if (!clean || isSaved(list, kind, clean)) return list;
  return [{ id: crypto.randomUUID(), kind, text: clean, created: Date.now() }, ...list];
}

/** Jedes Suchwort muss vorkommen, egal in welcher Reihenfolge. */
export function filterPrompts(
  list: SavedPrompt[],
  kind: PromptKind | null,
  search: string,
): SavedPrompt[] {
  const words = search.toLocaleLowerCase("de").split(/\s+/).filter(Boolean);
  return list.filter((p) => {
    const text = p.text.toLocaleLowerCase("de");
    return (!kind || p.kind === kind) && words.every((w) => text.includes(w));
  });
}
