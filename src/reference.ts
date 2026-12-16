import type { Input, MediaInfo, Mode, Part, Reference, Values } from "./types";

/** Gewählte Bilder und was daraus übernommen wird. Bleibt auch bei einem Modellwechsel erhalten. */
export interface Choice {
  images: string[];
  /** Leer heißt: das Übliche für dieses Modell. */
  mode: Mode | null;
  strength: number;
}

export const NO_CHOICE: Choice = { images: [], mode: null, strength: 0.75 };

/**
 * Die Art, die gerade gilt. Kann das Modell die gewählte nicht, gibt es keine: Still auf eine
 * andere auszuweichen, ergäbe ein ganz anderes Bild.
 */
export function activeInput(inputs: Input[], mode: Mode | null): Input | undefined {
  const usable = inputs.filter((i) => i.enabled);
  return mode ? usable.find((i) => i.mode === mode) : usable[0];
}

/** Was an die Engine geht. `null`, wenn kein Bild gewählt ist oder das Modell keins annimmt. */
export function toReference(input: Input | undefined, choice: Choice): Reference | null {
  if (!input || choice.images.length === 0) return null;
  const images = choice.images.slice(0, input.max);
  return input.mode === "layout"
    ? { mode: input.mode, images, strength: choice.strength }
    : { mode: input.mode, images };
}

/** Hängt ein Bild an. Ist kein Platz mehr, ersetzt es das letzte, das noch zählt. */
export function addImage(images: string[], path: string, max: number): string[] {
  if (images.slice(0, max).includes(path)) return images;
  return [...images.slice(0, max - 1), path];
}

/** Vorgegebene Bilder eines fertigen Ergebnisses. `undefined`, wenn es die Angabe nicht gibt. */
export function usedReference(info: MediaInfo): Reference | null | undefined {
  if (info.reference !== undefined) return info.reference;
  if (info.image === undefined) return undefined;
  return info.image ? { mode: "start", images: [info.image] } : null;
}

/** Teile, für die es noch keine Datei gibt oder mehrere, zwischen denen der User wählen muss. */
export const openParts = (parts: Part[], params: Values): Part[] =>
  parts.filter((p) => !p.optional && params[`part.${p.role}`] == null && p.candidates.length !== 1);

/** Teile, für die gar nichts Passendes da ist. */
export const absentParts = (parts: Part[], params: Values): Part[] =>
  openParts(parts, params).filter((p) => p.candidates.length === 0);
