/**
 * Liest die AVI-Dateien der Video-Engine: JPEG-Einzelbilder und unkomprimierter Ton.
 * WebView2 spielt AVI nicht ab, deshalb zerlegt die App die Datei selbst.
 */
export interface Clip {
  fps: number;
  frames: Uint8Array<ArrayBuffer>[];
  audio: { rate: number; channels: Float32Array<ArrayBuffer>[] } | null;
}

interface AudioFormat {
  float: boolean;
  channels: number;
  rate: number;
  bytes: number;
}

export function parseAvi(data: ArrayBuffer): Clip {
  const view = new DataView(data);
  const tag = (at: number) => String.fromCharCode(...new Uint8Array(data, at, 4));
  if (data.byteLength < 12 || tag(0) !== "RIFF" || tag(8) !== "AVI ") throw new Error("kein AVI");

  let fps = 0;
  let stream = "";
  let format: AudioFormat | null = null;
  const frames: Clip["frames"] = [];
  const sound: [start: number, size: number][] = [];

  const walk = (from: number, to: number) => {
    let at = from;
    while (at + 8 <= to) {
      const id = tag(at);
      const start = at + 8;
      const size = Math.min(view.getUint32(at + 4, true), to - start);
      if (id === "LIST" && size >= 4) {
        walk(start + 4, start + size);
      } else if (id === "strh" && size >= 28) {
        stream = tag(start);
        if (stream === "vids") {
          fps = view.getUint32(start + 24, true) / view.getUint32(start + 20, true);
        }
      } else if (id === "strf" && stream === "auds" && size >= 16) {
        format = {
          float: view.getUint16(start, true) === 3,
          channels: view.getUint16(start + 2, true),
          rate: view.getUint32(start + 4, true),
          bytes: view.getUint16(start + 14, true) / 8,
        };
      } else if (/^\d\dd[bc]$/.test(id) && size > 0) {
        frames.push(new Uint8Array(data, start, size));
      } else if (/^\d\dwb$/.test(id)) {
        sound.push([start, size]);
      }
      // Blöcke beginnen immer an geraden Adressen.
      at = start + size + (size % 2);
    }
  };
  walk(12, data.byteLength);

  const first = frames[0];
  if (!first || !Number.isFinite(fps) || fps <= 0) throw new Error("keine Bilder");
  if (first[0] !== 0xff || first[1] !== 0xd8) throw new Error("unbekanntes Bildformat");
  return { fps, frames, audio: format && readSound(view, format, sound) };
}

/** Das letzte Einzelbild als JPEG, unverändert aus der Datei. */
export function lastFrame(data: ArrayBuffer): Uint8Array<ArrayBuffer> {
  const frame = parseAvi(data).frames.at(-1);
  if (!frame) throw new Error("keine Bilder");
  return frame;
}

function readSound(view: DataView, format: AudioFormat, blocks: [number, number][]): Clip["audio"] {
  const { float, channels, rate, bytes } = format;
  if (channels < 1 || rate < 1 || bytes !== (float ? 4 : 2)) return null;
  const step = channels * bytes;
  const total = blocks.reduce((sum, [, size]) => sum + Math.floor(size / step), 0);
  if (total === 0) return null;
  const out = Array.from({ length: channels }, () => new Float32Array(total));
  let sample = 0;
  for (const [start, size] of blocks) {
    for (let at = start; at + step <= start + size; at += step, sample++) {
      out.forEach((channel, c) => {
        const pos = at + c * bytes;
        channel[sample] = float ? view.getFloat32(pos, true) : view.getInt16(pos, true) / 32768;
      });
    }
  }
  return { rate, channels: out };
}
