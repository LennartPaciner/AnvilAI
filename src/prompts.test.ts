import { describe, expect, it } from "vitest";
import { addPrompt, filterPrompts, isSaved } from "./prompts";

const list = addPrompt(
  addPrompt(addPrompt([], "video", "Ein Boot auf dem See"), "image", "Ein See im Winter"),
  "text",
  "Schreibe ein ÄRGERLICHES Gedicht",
);

describe("Gespeicherte Prompts", () => {
  it("stellt neue nach vorn und speichert nichts doppelt oder leer", () => {
    expect(list.map((p) => p.kind)).toEqual(["text", "image", "video"]);
    expect(addPrompt(list, "video", "  Ein Boot auf dem See ")).toBe(list);
    expect(addPrompt(list, "video", "  ")).toBe(list);
    expect(addPrompt(list, "image", "Ein Boot auf dem See")).toHaveLength(4);
    expect(isSaved(list, "image", "Ein Boot auf dem See")).toBe(false);
  });

  it("filtert nach Art und Suchwörtern", () => {
    expect(filterPrompts(list, null, " ")).toHaveLength(3);
    expect(filterPrompts(list, null, "see ein")).toHaveLength(2);
    expect(filterPrompts(list, "video", "see")).toHaveLength(1);
    expect(filterPrompts(list, null, "ärgerlich")).toHaveLength(1);
    expect(filterPrompts(list, "image", "boot")).toHaveLength(0);
  });
});
