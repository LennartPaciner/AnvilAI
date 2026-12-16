import { describe, expect, it } from "vitest";
import { DEFAULT_SOUND, grab, loudness, setVolume, toggleMute } from "./sound";

describe("Ton des Players", () => {
  it("schaltet stumm und danach auf die alte Lautstärke", () => {
    const muted = toggleMute(setVolume(DEFAULT_SOUND, 0.6));
    expect(loudness(muted)).toBe(0);
    expect(loudness(toggleMute(muted))).toBe(0.6);
  });

  it("wird hörbar, wenn man bei stummem Ton den Regler bewegt", () => {
    expect(loudness(setVolume(grab(toggleMute(DEFAULT_SOUND)), 0.4))).toBe(0.4);
  });

  it("stellt nach dem Ziehen auf 0 die Lautstärke vor dem Ziehen wieder her", () => {
    let sound = grab(setVolume(DEFAULT_SOUND, 0.8));
    for (const step of [0.5, 0.01, 0]) sound = setVolume(sound, step);
    expect(loudness(sound)).toBe(0);
    // Ein weiterer Griff bei 0 vergisst den Wert nicht.
    expect(loudness(toggleMute(grab(sound)))).toBe(0.8);
  });
});
