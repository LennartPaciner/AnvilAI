import { describe, expect, it } from "vitest";
import { clipModel, loraGroup, readLoras, restore, writeLoras } from "./clip";
import type { MediaInfo, Model, Part, Suggestion } from "./types";

const model = (id: number, path: string, params: Model["params"] = {}): Model => ({
  id,
  path,
  folder_id: null,
  name: `Modell ${id}`,
  size: 1,
  info: {
    format: "gguf",
    architecture: null,
    title: null,
    precision: null,
    parameters: 0,
    metadata: {},
  },
  detection: { kind: "component", role: null, label: null, needs: [] },
  kind_override: null,
  kind: "component",
  params,
  missing: false,
});

const main = model(1, "C:\\m.gguf", { steps: 50, "lora.4": 0.5, "part.vae": 3 });
const models = [
  main,
  model(2, "C:\\vae-a.st"),
  model(3, "C:\\vae-b.st"),
  model(4, "C:\\turbo.st"),
  model(5, "C:\\llm.gguf"),
];
const part = (role: string, ids: number[]): Part => ({
  role,
  wants: [],
  optional: false,
  candidates: ids.map((id) => ({ id, name: `${id}` })),
});
const suggestion: Suggestion = {
  params: { steps: 20, width: 832 },
  estimate: { weights: 0, context: null, fit: "gpu" },
  parts: [part("llm", [5]), part("vae", [2, 3])],
  inputs: [],
  notes: [],
};
const clip: MediaInfo = {
  prompt: "Ein Hund",
  model: "Modell 1",
  model_path: "C:\\m.gguf",
  params: { steps: 8, width: 832, seed: 7 },
  parts: { llm: "C:\\llm.gguf", vae: "C:\\vae-a.st" },
  loras: [{ path: "C:\\turbo.st", strength: 0.8 }],
  image: null,
  created: 0,
  duration: 1,
};

describe("LoRAs", () => {
  it("liest die alte Form mit und schreibt nur die neue", () => {
    expect(readLoras({ "part.lora": 4, "lora.5": 0.5, steps: 8 })).toEqual([
      { id: 5, strength: 0.5 },
      { id: 4, strength: 1 },
    ]);
    const saved = writeLoras({ "part.lora": 4, "part.vae": 2, steps: 8 }, [
      { id: 4, strength: 0.7 },
    ]);
    expect(saved).toEqual({ "part.vae": 2, steps: 8, "lora.4": 0.7 });
  });
});

describe("LoRAs zum Modell", () => {
  const lora = (target: "image" | "video" | null, fits: string[] = []): Model => ({
    ...model(9, "C:\\l.st"),
    detection: { kind: "component", role: "lora", label: null, needs: [], target, fits },
  });
  const krea: Model = { ...main, detection: { ...main.detection, family: "Krea 2" } };

  it("ordnet nach Seite und Modellfamilie", () => {
    expect(loraGroup(lora("image", ["Krea 2"]), krea, "image")).toBe("fitting");
    expect(loraGroup(lora("image", ["Flux"]), krea, "image")).toBe("other");
    expect(loraGroup(lora("video", ["Wan"]), krea, "image")).toBeNull();
    expect(loraGroup(lora(null), krea, "image")).toBe("unknown");
    // Kennt die App das Modell nicht, zählt nur die Seite.
    expect(loraGroup(lora("image", ["Flux"]), main, "image")).toBe("fitting");
  });
});

describe("Einstellungen übernehmen", () => {
  it("behält, was der User beim Modell eingeschaltet hat", () => {
    const own = { ...main, params: { ...main.params, "input.template": "on" } };
    expect(restore(clip, own, models, suggestion, []).params["input.template"]).toBe("on");
  });

  it("speichert nur, was vom Vorschlag abweicht, und den Seed", () => {
    expect(restore(clip, main, models, suggestion, [])).toEqual({
      params: { steps: 8, seed: 7, "part.vae": 2, "lora.4": 0.8 },
      missing: [],
    });
  });

  it("nennt fehlende Dateien und lässt sie weg", () => {
    const { params, missing } = restore(
      { ...clip, image: "D:\\start.png" },
      main,
      models.filter((m) => m.id !== 2),
      suggestion,
      ["D:\\start.png", "C:\\turbo.st"],
    );
    expect(params).toEqual({ steps: 8, seed: 7 });
    expect(missing.sort()).toEqual(["start.png", "turbo.st", "vae-a.st"]);
  });

  it("behält bei älteren Videos die jetzigen Zusatzdateien", () => {
    const { parts: _, loras: __, image: ___, model_path: ____, ...old } = clip;
    expect(restore(old, main, models, suggestion, []).params).toEqual({
      steps: 8,
      seed: 7,
      "part.vae": 3,
      "lora.4": 0.5,
    });
    expect(clipModel(old, models)).toBe(main);
    expect(clipModel({ ...old, model: "weg" }, models)).toBeUndefined();
  });
});
