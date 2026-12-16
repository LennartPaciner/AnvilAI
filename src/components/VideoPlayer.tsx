import { Pause, Play, Volume2, VolumeX } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../api";
import { type Clip, parseAvi } from "../avi";
import { decimal } from "../format";
import { t } from "../i18n";
import { grab, loudness, type Sound, setVolume, toggleMute } from "../sound";

interface Props {
  name: string;
  sound: Sound;
  setSound: (change: (sound: Sound) => Sound) => void;
}

/** Spielt ein Video aus dem Datenordner. Pro Video mit eigenem `key` einsetzen. */
export function VideoPlayer({ name, sound, setSound }: Props) {
  const [clip, setClip] = useState<Clip | null>(null);
  const [failed, setFailed] = useState(false);
  const [playing, setPlaying] = useState(false);
  const [frame, setFrame] = useState(0);
  const canvas = useRef<HTMLCanvasElement>(null);
  const wanted = useRef(0);
  const drawing = useRef(false);
  const gain = useRef<GainNode>(null);
  const audible = loudness(sound);
  const level = useRef(audible);

  // Über Refs, damit ein neuer Wert sofort wirkt, ohne die Wiedergabe neu zu starten.
  useEffect(() => {
    level.current = audible;
    if (gain.current) gain.current.gain.value = audible;
  }, [audible]);

  useEffect(() => {
    let current = true;
    api
      .readMedia("video", name)
      .then((data) => current && setClip(parseAvi(data)))
      .catch(() => current && setFailed(true));
    return () => {
      current = false;
    };
  }, [name]);

  /** Zeigt ein Bild. Kommt das Dekodieren nicht nach, fallen Bilder dazwischen weg. */
  const show = useCallback(async (source: Clip, index: number) => {
    wanted.current = index;
    setFrame(index);
    if (drawing.current) return;
    drawing.current = true;
    try {
      for (let shown = -1; shown !== wanted.current; ) {
        shown = wanted.current;
        const data = source.frames[shown];
        if (!data) break;
        const image = await createImageBitmap(new Blob([data], { type: "image/jpeg" }));
        const target = canvas.current;
        if (target) {
          if (target.width !== image.width) target.width = image.width;
          if (target.height !== image.height) target.height = image.height;
          target.getContext("2d")?.drawImage(image, 0, 0);
        }
        image.close();
      }
    } catch {
      setFailed(true);
    } finally {
      drawing.current = false;
    }
  }, []);

  useEffect(() => {
    if (clip) void show(clip, 0);
  }, [clip, show]);

  useEffect(() => {
    if (!clip || !playing) return;
    const last = clip.frames.length - 1;
    const offset = wanted.current >= last ? 0 : wanted.current / clip.fps;

    let output: AudioContext | null = null;
    if (clip.audio) {
      const { rate, channels } = clip.audio;
      output = new AudioContext();
      const buffer = output.createBuffer(channels.length, channels[0]?.length ?? 1, rate);
      channels.forEach((samples, i) => {
        buffer.copyToChannel(samples, i);
      });
      const source = output.createBufferSource();
      source.buffer = buffer;
      gain.current = output.createGain();
      gain.current.gain.value = level.current;
      source.connect(gain.current).connect(output.destination);
      source.start(0, offset);
    }

    const begin = performance.now();
    let request = 0;
    const tick = () => {
      const seconds = offset + (performance.now() - begin) / 1000;
      const index = Math.floor(seconds * clip.fps);
      if (index > last) {
        void show(clip, last);
        setPlaying(false);
        return;
      }
      if (index !== wanted.current) void show(clip, index);
      request = requestAnimationFrame(tick);
    };
    tick();
    return () => {
      cancelAnimationFrame(request);
      gain.current = null;
      void output?.close();
    };
  }, [clip, playing, show]);

  if (failed) return <p className="hint">{t("video.unreadable")}</p>;
  const label = t(playing ? "video.pause" : "video.play");
  const muteLabel = t(audible > 0 ? "video.mute" : "video.unmute");
  return (
    <div className="player">
      <canvas ref={canvas} aria-label={t("video.canvas")} />
      {clip && (
        <div className="player-bar">
          <button
            type="button"
            className="icon"
            aria-label={label}
            title={label}
            onClick={() => setPlaying(!playing)}
          >
            {playing ? <Pause size={18} /> : <Play size={18} />}
          </button>
          <input
            type="range"
            min={0}
            max={clip.frames.length - 1}
            value={frame}
            aria-label={t("video.position")}
            onChange={(e) => {
              setPlaying(false);
              void show(clip, Number(e.target.value));
            }}
          />
          <span className="muted small">
            {t("video.length", { seconds: decimal(clip.frames.length / clip.fps) })}
          </span>
          {clip.audio && (
            <div className={sound.muted ? "volume muted-sound" : "volume"}>
              <button
                type="button"
                className="icon"
                aria-label={muteLabel}
                title={muteLabel}
                onClick={() => setSound(toggleMute)}
              >
                {audible > 0 ? <Volume2 size={18} /> : <VolumeX size={18} />}
              </button>
              <input
                type="range"
                min={0}
                max={100}
                value={Math.round(sound.volume * 100)}
                aria-label={t("video.volume")}
                title={t("video.volume")}
                onPointerDown={() => setSound(grab)}
                onKeyDown={(e) => !e.repeat && setSound(grab)}
                onChange={(e) => {
                  const volume = Number(e.target.value) / 100;
                  setSound((s) => setVolume(s, volume));
                }}
              />
              <span className="muted small">
                {sound.muted ? t("video.muted") : `${Math.round(sound.volume * 100)} %`}
              </span>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
