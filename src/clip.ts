import { fileName } from "./format";
import type { Model, Suggestion, Values, VideoInfo } from "./types";

export interface Lora {
  id: number;
  strength: number;
}

const isLora = (key: string) => key === "part.lora" || key.startsWith("lora.");
const isFile = (key: string) => isLora(key) || key.startsWith("part.");

const without = (params: Values, drop: (key: string) => boolean): Values =>
  Object.fromEntries(Object.entries(params).filter(([key]) => !drop(key)));

/** LoRAs stehen als `lora.<modell>` mit ihrer Stärke bei den Werten. `part.lora` ist die alte Form. */
export function readLoras(params: Values): Lora[] {
  const list = Object.entries(params)
    .filter(([key]) => key.startsWith("lora."))
    .map(([key, strength]) => ({ id: Number(key.slice(5)), strength: Number(strength) }));
  const old = params["part.lora"];
  if (old != null && !list.some((l) => l.id === Number(old))) {
    list.push({ id: Number(old), strength: 1 });
  }
  return list;
}

export function writeLoras(params: Values, loras: Lora[]): Values {
  const entries = loras.map((l) => [`lora.${l.id}`, l.strength]);
  return { ...without(params, isLora), ...Object.fromEntries(entries) };
}

/** Das Modell eines Videos. Der Pfad zählt, der Name hilft nach einem Umzug der Datei. */
export function clipModel(info: VideoInfo, models: Model[]): Model | undefined {
  return (
    models.find((m) => m.path === info.model_path) ?? models.find((m) => m.name === info.model)
  );
}

/** Alle Dateien außer dem Modell, die ein Video gebraucht hat. */
export const clipFiles = (info: VideoInfo): string[] => [
  ...Object.values(info.parts ?? {}),
  ...(info.loras ?? []).map((l) => l.path),
  ...(info.image ? [info.image] : []),
];

/**
 * Rechnet die Angaben eines Videos in Werte für sein Modell um. Was dem Vorschlag entspricht,
 * wird nicht gespeichert. Nur der Seed bleibt immer fest.
 */
export function restore(
  info: VideoInfo,
  model: Model,
  models: Model[],
  suggestion: Suggestion,
  gone: string[],
): { params: Values; missing: string[] } {
  const params = without(
    info.params,
    (key) => key !== "seed" && info.params[key] === suggestion.params[key],
  );
  const missing = clipFiles(info).filter((path) => gone.includes(path));
  const find = (path: string) => {
    const found = models.find((m) => m.path === path && !m.missing && !gone.includes(path));
    if (!found && !missing.includes(path)) missing.push(path);
    return found;
  };

  if (!info.parts) {
    // Ältere Videos kennen ihre Zusatzdateien nicht. Dann bleibt die jetzige Auswahl.
    return { params: { ...without(model.params, (key) => !isFile(key)), ...params }, missing };
  }
  for (const { role, candidates } of suggestion.parts) {
    const path = info.parts[role];
    const part = path && find(path);
    const automatic = candidates.length === 1 ? candidates[0]?.id : undefined;
    if (part && part.id !== automatic) params[`part.${role}`] = part.id;
  }
  const loras = (info.loras ?? []).flatMap(({ path, strength }) => {
    const lora = find(path);
    return lora ? [{ id: lora.id, strength }] : [];
  });
  return { params: writeLoras(params, loras), missing: missing.map(fileName) };
}
