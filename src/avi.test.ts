import { describe, expect, it } from "vitest";
import { lastFrame, parseAvi } from "./avi";

const u16 = (n: number) => [n & 255, (n >> 8) & 255];
const u32 = (n: number) => [...u16(n & 0xffff), ...u16(n >>> 16)];
const text = (s: string) => [...s].map((c) => c.charCodeAt(0));
const chunk = (id: string, body: number[]) => [
  ...text(id),
  ...u32(body.length),
  ...body,
  ...(body.length % 2 ? [0] : []),
];
const list = (id: string, ...parts: number[][]) => chunk("LIST", [...text(id), ...parts.flat()]);

function avi(movi: number[][], sound = false): ArrayBuffer {
  const header = (type: string, scale: number, rate: number) =>
    chunk("strh", [...text(type), ...Array(16).fill(0), ...u32(scale), ...u32(rate)]);
  const streams = [list("strl", header("vids", 1, 24), chunk("strf", Array(40).fill(0)))];
  if (sound) {
    const pcm = [...u16(1), ...u16(2), ...u32(48000), ...u32(192000), ...u16(4), ...u16(16)];
    streams.push(list("strl", header("auds", 4, 192000), chunk("strf", pcm)));
  }
  const body = [...text("AVI "), ...list("hdrl", ...streams), ...list("movi", ...movi)];
  return new Uint8Array(chunk("RIFF", body)).buffer;
}

describe("AVI", () => {
  it("liest Bilder und Bildrate, auch bei ungerader Blockgröße", () => {
    const clip = parseAvi(avi([chunk("00dc", [0xff, 0xd8, 1]), chunk("00dc", [0xff, 0xd8, 2, 3])]));
    expect(clip.fps).toBe(24);
    expect(clip.frames.map((f) => [...f])).toEqual([
      [0xff, 0xd8, 1],
      [0xff, 0xd8, 2, 3],
    ]);
    expect(clip.audio).toBeNull();
  });

  it("liefert das letzte Bild, auch wenn danach noch Ton kommt", () => {
    const frames = [chunk("00dc", [0xff, 0xd8, 1]), chunk("00dc", [0xff, 0xd8, 2])];
    expect([...lastFrame(avi([...frames, chunk("01wb", [0, 0, 0, 0])], true))]).toEqual([
      0xff, 0xd8, 2,
    ]);
  });

  it("trennt den Ton nach Kanälen", () => {
    const samples = [...u16(16384), ...u16(0x8000), ...u16(0), ...u16(16384)];
    const clip = parseAvi(avi([chunk("00dc", [0xff, 0xd8]), chunk("01wb", samples)], true));
    expect(clip.audio?.rate).toBe(48000);
    expect(clip.audio?.channels.map((c) => [...c])).toEqual([
      [0.5, 0],
      [-1, 0.5],
    ]);
  });

  it("lehnt andere und leere Dateien ab", () => {
    expect(() => parseAvi(new ArrayBuffer(4))).toThrow();
    expect(() => parseAvi(avi([]))).toThrow();
    expect(() => parseAvi(avi([chunk("00db", [1, 2, 3])]))).toThrow();
  });
});
