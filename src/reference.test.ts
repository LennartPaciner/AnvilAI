import { describe, expect, it } from "vitest";
import {
  activeInput,
  addImage,
  NO_CHOICE,
  openParts,
  toReference,
  usedReference,
} from "./reference";
import type { Input, MediaInfo, Mode } from "./types";

const input = (mode: Mode, enabled = true, max = 1): Input => ({
  mode,
  max,
  enabled,
  manual: false,
  parts: [],
});
const inputs = [input("layout"), input("style", true, 2), input("person", false, 2)];

describe("Referenzbild", () => {
  it("nimmt ohne eigene Wahl das Übliche und weicht sonst nicht still aus", () => {
    expect(activeInput(inputs, null)?.mode).toBe("layout");
    expect(activeInput(inputs, "style")?.mode).toBe("style");
    expect(activeInput(inputs, "person")).toBeUndefined();
  });

  it("schickt nur so viele Bilder mit, wie das Modell annimmt", () => {
    const choice = { ...NO_CHOICE, images: ["a", "b", "c"] };
    expect(toReference(inputs[0], choice)).toEqual({
      mode: "layout",
      images: ["a"],
      strength: 0.75,
    });
    expect(toReference(inputs[1], choice)).toEqual({ mode: "style", images: ["a", "b"] });
    expect(toReference(undefined, choice)).toBeNull();
    expect(toReference(inputs[0], NO_CHOICE)).toBeNull();
  });

  it("hängt Bilder an und ersetzt das letzte, wenn es voll ist", () => {
    expect(addImage([], "a", 2)).toEqual(["a"]);
    expect(addImage(["a"], "b", 2)).toEqual(["a", "b"]);
    expect(addImage(["a", "b"], "c", 2)).toEqual(["a", "c"]);
    expect(addImage(["a"], "a", 2)).toEqual(["a"]);
  });

  it("liest auch das Startbild älterer Videos", () => {
    const info = (more: Partial<MediaInfo>) => usedReference(more as MediaInfo);
    expect(info({ image: "a" })).toEqual({ mode: "start", images: ["a"] });
    expect(info({ image: null })).toBeNull();
    expect(info({})).toBeUndefined();
    expect(info({ reference: null, image: "a" })).toBeNull();
  });

  it("nennt Teile, bei denen noch etwas fehlt", () => {
    const part = (role: string, count: number) => ({
      role,
      wants: [],
      optional: false,
      candidates: Array.from({ length: count }, (_, id) => ({ id, name: "" })),
    });
    const parts = [part("a", 0), part("b", 1), part("c", 2)];
    expect(openParts(parts, {}).map((p) => p.role)).toEqual(["a", "c"]);
    expect(openParts(parts, { "part.c": 1 }).map((p) => p.role)).toEqual(["a"]);
  });
});
