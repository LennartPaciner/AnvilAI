export interface Sound {
  /** Stellung des Reglers, von 0 bis 1. */
  volume: number;
  muted: boolean;
  /** Lautstärke vor der letzten Bewegung des Reglers, immer über 0. */
  before: number;
}

export const DEFAULT_SOUND: Sound = { volume: 0.3, muted: false, before: 0.3 };

/** Was wirklich zu hören ist, von 0 bis 1. */
export const loudness = (sound: Sound): number => (sound.muted ? 0 : sound.volume);

/** Beginn einer Bewegung. Sonst bliebe beim Ziehen auf 0 nur der letzte Zwischenwert übrig. */
export const grab = (sound: Sound): Sound =>
  sound.volume > 0 ? { ...sound, before: sound.volume } : sound;

export const setVolume = (sound: Sound, volume: number): Sound => ({
  ...sound,
  volume,
  muted: false,
});

export function toggleMute(sound: Sound): Sound {
  if (loudness(sound) > 0) return { ...sound, muted: true };
  return setVolume(sound, sound.volume > 0 ? sound.volume : sound.before);
}
