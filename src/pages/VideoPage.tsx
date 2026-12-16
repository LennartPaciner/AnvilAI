import { Clapperboard, FolderOpen, ImagePlus, RotateCcw, Square, X } from "lucide-react";
import { type Dispatch, type SetStateAction, useEffect, useState } from "react";
import { api } from "../api";
import { clipFiles, clipModel, type Lora, readLoras, restore, writeLoras } from "../clip";
import { ParamForm } from "../components/ParamForm";
import { SettingsDialog } from "../components/SettingsDialog";
import { VideoPlayer } from "../components/VideoPlayer";
import { clock, fileName } from "../format";
import { errorText, t } from "../i18n";
import type { Sound } from "../sound";
import { useStore } from "../state";
import type { Model, Param, Suggestion, Video, VideoInfo, VideoStatus } from "../types";

/** Ohne diese Teile entsteht trotzdem ein Video, nur eben ohne Ton. */
const OPTIONAL_PARTS = ["audio_vae"];

export interface VideoDraft {
  prompt: string;
  image: string | null;
  /** Angesehenes Video. Leer zeigt den laufenden oder letzten Auftrag. */
  shown: string | null;
  /** Ton des Players. Gilt für alle Videos bis zum Beenden. */
  sound: Sound;
}

interface Props {
  draft: VideoDraft;
  setDraft: Dispatch<SetStateAction<VideoDraft>>;
}

export function VideoPage({ draft, setDraft }: Props) {
  const { models, info, engines, video, selected, select, run, go, ask, say } = useStore();
  const [all, setAll] = useState<Video[]>([]);
  // Namen ausgeblendeter Videos. `null`, bis sie gelesen sind, sonst blitzen diese kurz auf.
  const [hidden, setHidden] = useState<string[] | null>(null);
  const [loaded, setLoaded] = useState<{ id: number; suggestion: Suggestion } | null>(null);

  const adapters = info?.adapters.filter((a) => a.kinds.includes("video")) ?? [];
  const usable = models.filter(
    (m) =>
      m.kind === "video" && !m.missing && adapters.some((a) => a.formats.includes(m.info.format)),
  );
  const current =
    usable.find((m) => m.id === selected) ??
    usable.find((m) => m.id === video.model_id) ??
    usable[0];
  const adapter = adapters.find((a) => current && a.formats.includes(current.info.format));
  const hasEngine = engines.some((e) => e.adapter === adapter?.id && e.active);
  const running = video.phase === "running";

  // Nach jedem Auftrag neu lesen.
  useEffect(() => {
    api.videos().then(setAll, () => {});
  }, [video.phase]);

  useEffect(() => {
    api.getSetting<string[]>("hidden_videos").then(
      (names) => setHidden(names ?? []),
      () => setHidden([]),
    );
  }, []);

  useEffect(() => {
    let active = true;
    if (current) {
      api.suggest(current.id).then(
        (suggestion) => active && setLoaded({ id: current.id, suggestion }),
        () => {},
      );
    }
    return () => {
      active = false;
    };
  }, [current]);

  if (!current) {
    return (
      <div className="empty">
        <h1>{t("video.none")}</h1>
        <p>{t("video.noneText")}</p>
        <button type="button" className="primary" onClick={() => go("models")}>
          {t("chat.toModels")}
        </button>
      </div>
    );
  }

  const suggestion = loaded?.id === current.id ? loaded.suggestion : null;
  const missing = (suggestion?.parts ?? []).filter(
    (p) =>
      !OPTIONAL_PARTS.includes(p.role) &&
      current.params[`part.${p.role}`] == null &&
      p.candidates.length !== 1,
  );
  const ready = hasEngine && suggestion !== null && missing.length === 0;

  const create = async () => {
    const prompt = draft.prompt.trim();
    if (!prompt || !ready || running) return;
    say(null);
    setDraft((d) => ({ ...d, shown: null }));
    const started = await run(() => api.createVideo(current.id, prompt, draft.image));
    // Erst nach dem Start leeren, und nur, wenn inzwischen nichts Neues getippt wurde.
    if (started) setDraft((d) => (d.prompt.trim() === prompt ? { ...d, prompt: "" } : d));
  };

  /** Fragt nach, bevor ein anderer Prompt im Eingabefeld verloren geht. */
  const replacing = (prompt: string, action: () => void) => {
    const typed = draft.prompt.trim();
    if (!typed || typed === prompt) return action();
    ask({
      title: t("video.replaceTitle"),
      text: t("video.replaceText"),
      action: t("video.replace"),
      run: action,
    });
  };
  const reuse = (info: VideoInfo) => {
    const model = clipModel(info, usable);
    if (!model) return say(t("video.reuseNoModel", { name: info.model }));
    replacing(info.prompt, () =>
      run(async () => {
        const [gone, suggestion] = await Promise.all([
          api.missingFiles(clipFiles(info)),
          api.suggest(model.id),
        ]);
        const { params, missing } = restore(info, model, models, suggestion, gone);
        await api.setParams(model.id, params);
        select(model.id);
        setDraft((d) => ({
          ...d,
          prompt: info.prompt,
          image:
            info.image === undefined
              ? d.image
              : gone.includes(info.image ?? "")
                ? null
                : info.image,
        }));
        const notes = [t("video.reuseDone")];
        if (!info.parts) notes.push(t("video.reuseOld"));
        if (missing.length > 0) {
          notes.push(t("video.reuseMissing", { files: missing.join(", ") }));
        }
        say(notes.join("\n"));
      }),
    );
  };

  const hide = (names: string[]) => {
    // Nur Namen behalten, zu denen es noch eine Datei gibt.
    const next = all.map((v) => v.name).filter((n) => names.includes(n));
    void run(async () => {
      await api.setSetting("hidden_videos", next);
      setHidden(next);
      setDraft((d) => (d.shown && next.includes(d.shown) ? { ...d, shown: null } : d));
    });
  };
  const clear = () =>
    ask({
      title: t("video.clearTitle"),
      text: t("video.clearText", { count: videos.length }),
      action: t("video.clear"),
      run: () => hide(all.map((v) => v.name)),
    });
  const pickImage = async () => {
    const image = await api.pickFile("Bilder", ["png", "jpg", "jpeg"]);
    if (image) setDraft((d) => ({ ...d, image }));
  };

  const videos = hidden ? all.filter((v) => !hidden.includes(v.name)) : [];
  const hiddenCount = hidden ? all.length - videos.length : 0;
  const shownName = draft.shown ?? (video.phase === "done" ? video.file : null);
  const shown = videos.find((v) => v.name === shownName);

  const params = adapter?.params.filter((p) => p.scope === "generate") ?? [];
  // Die erweiterten Werte stehen im Fenster offen da, nicht noch einmal eingeklappt.
  const expert = params.filter((p) => p.expert).map((p) => ({ ...p, expert: false }));
  const form = (shownParams: Param[]) => (
    <ParamForm
      key={current.id}
      params={shownParams}
      values={current.params}
      suggested={suggestion?.params}
      onChange={(values) => run(() => api.setParams(current.id, values))}
    />
  );

  return (
    <div className="chat">
      <header className="row between">
        <div className="row">
          <label htmlFor="video-model">{t("chat.model")}</label>
          <select
            id="video-model"
            value={current.id}
            onChange={(e) => select(Number(e.target.value))}
          >
            {usable.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
          </select>
        </div>
        {expert.length > 0 && (
          <SettingsDialog
            title={t("common.expert")}
            note={t("video.expertNote", { name: current.name })}
          >
            {form(expert)}
          </SettingsDialog>
        )}
      </header>

      <div className="chat-body">
        <div className="chat-main">
          <div className="turns">
            <div className="stage">
              {shown ? (
                <Result
                  key={shown.name}
                  video={shown}
                  sound={draft.sound}
                  setSound={(change) => setDraft((d) => ({ ...d, sound: change(d.sound) }))}
                  reuse={reuse}
                />
              ) : (
                <Progress
                  status={video}
                  restorePrompt={() =>
                    replacing(video.prompt, () => setDraft((d) => ({ ...d, prompt: video.prompt })))
                  }
                />
              )}
            </div>
            {(videos.length > 0 || hiddenCount > 0 || running) && (
              <section className="stage">
                <div className="row between">
                  <h2>{t("video.list")}</h2>
                  <div className="row">
                    {hiddenCount > 0 && (
                      <button type="button" className="link" onClick={() => hide([])}>
                        {t("video.unhide", { count: hiddenCount })}
                      </button>
                    )}
                    {videos.length > 0 && (
                      <button type="button" className="link" onClick={clear}>
                        {t("video.clear")}
                      </button>
                    )}
                  </div>
                </div>
                {running && (
                  <button
                    type="button"
                    className="video-row"
                    aria-pressed={!draft.shown}
                    onClick={() => setDraft((d) => ({ ...d, shown: null }))}
                  >
                    <span className="model-name grow">{t("video.current")}</span>
                  </button>
                )}
                {videos.map((v) => (
                  <div key={v.name} className="row">
                    <button
                      type="button"
                      className="video-row"
                      aria-pressed={shown?.name === v.name}
                      onClick={() => setDraft((d) => ({ ...d, shown: v.name }))}
                    >
                      <span className="model-name grow">{v.info?.prompt ?? v.name}</span>
                      {v.info && (
                        <span className="muted small">
                          {new Date(v.info.created).toLocaleString("de-DE", {
                            dateStyle: "short",
                            timeStyle: "short",
                          })}
                        </span>
                      )}
                    </button>
                    <button
                      type="button"
                      className="icon"
                      aria-label={t("video.hide")}
                      title={t("video.hide")}
                      onClick={() => hide([...(hidden ?? []), v.name])}
                    >
                      <X size={14} />
                    </button>
                  </div>
                ))}
              </section>
            )}
          </div>

          {!hasEngine && (
            <div className="hint composer-hint">
              <p>{t("video.noEngine")}</p>
              <button type="button" onClick={() => go("settings")}>
                {t("models.setupEngine")}
              </button>
            </div>
          )}
          {missing.length > 0 && (
            <p className="hint composer-hint">
              {t("video.partsMissing", {
                parts: missing.map((p) => t(`role.${p.role}`)).join(", "),
              })}
            </p>
          )}
          <form
            className="composer"
            onSubmit={(e) => {
              e.preventDefault();
              void create();
            }}
          >
            <textarea
              rows={3}
              value={draft.prompt}
              aria-label={t("video.prompt")}
              placeholder={t("video.prompt")}
              onChange={(e) => setDraft((d) => ({ ...d, prompt: e.target.value }))}
            />
            {running ? (
              <button type="button" onClick={() => run(api.stopVideo)}>
                <Square size={14} aria-hidden />
                {t("chat.stop")}
              </button>
            ) : (
              <button type="submit" className="primary" disabled={!ready || !draft.prompt.trim()}>
                <Clapperboard size={16} aria-hidden />
                {t("video.create")}
              </button>
            )}
          </form>
        </div>

        <aside className="panel">
          <div className="field">
            <div className="row between">
              <span>{t("video.image")}</span>
              {draft.image && (
                <button
                  type="button"
                  className="link"
                  onClick={() => setDraft((d) => ({ ...d, image: null }))}
                >
                  <X size={12} aria-hidden />
                  {t("common.remove")}
                </button>
              )}
            </div>
            <button type="button" title={draft.image ?? undefined} onClick={pickImage}>
              <ImagePlus size={16} aria-hidden />
              <span className="model-name">
                {draft.image ? fileName(draft.image) : t("video.pickImage")}
              </span>
            </button>
            <p className="help">{t("video.imageHelp")}</p>
          </div>
          <h2>{t("chat.panelTitle")}</h2>
          {form(params.filter((p) => !p.expert))}
          {suggestion && <Parts model={current} parts={suggestion.parts} />}
        </aside>
      </div>
    </div>
  );
}

/** Zusatzdateien wählen. Gespeichert wird nur eine eigene Wahl, als `part.<rolle>`. */
function Parts({ model, parts }: { model: Model; parts: Suggestion["parts"] }) {
  const { models, run } = useStore();
  const components = models.filter(
    (m) => m.kind === "component" && !m.missing && m.detection.role !== "unsupported",
  );
  const unsupported = models.find((m) => m.detection.role === "unsupported" && !m.missing);
  const loras = readLoras(model.params);
  const addable = components.filter(
    (m) => m.detection.role === "lora" && !loras.some((l) => l.id === m.id),
  );
  const missesEncoder = parts.some((p) => p.role === "llm" && p.candidates.length === 0);

  const save = (role: string, id: string) => {
    const { [`part.${role}`]: _, ...rest } = model.params;
    void run(() => api.setParams(model.id, id ? { ...rest, [`part.${role}`]: Number(id) } : rest));
  };
  const saveLoras = (next: Lora[]) =>
    void run(() => api.setParams(model.id, writeLoras(model.params, next)));
  const field = (
    role: string,
    empty: string,
    fitting: { id: number; name: string }[],
    others: Model[],
  ) => (
    <div key={role} className="field">
      <label htmlFor={`part-${role}`}>{t(`role.${role}`)}</label>
      <select
        id={`part-${role}`}
        value={model.params[`part.${role}`] ?? ""}
        onChange={(e) => save(role, e.target.value)}
      >
        <option value="">{empty}</option>
        {fitting.map((m) => (
          <option key={m.id} value={m.id}>
            {m.name}
          </option>
        ))}
        {others.length > 0 && (
          <optgroup label={t("video.otherFiles")}>
            {others.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
          </optgroup>
        )}
      </select>
    </div>
  );

  return (
    <>
      <h2>{t("video.parts")}</h2>
      {missesEncoder && unsupported && (
        <p className="hint">{t("video.unsupported", { name: unsupported.name })}</p>
      )}
      {parts.map(({ role, candidates }) => {
        const only = candidates.length === 1 ? candidates[0] : undefined;
        const empty = only
          ? t("video.partAuto", { name: only.name })
          : t(OPTIONAL_PARTS.includes(role) ? "video.noSound" : "video.partChoose");
        const others = components.filter(
          (m) => m.detection.role !== "lora" && !candidates.some((c) => c.id === m.id),
        );
        return field(role, empty, candidates, others);
      })}
      <div className="field">
        <label htmlFor="add-lora">{t("role.lora")}</label>
        {loras.map(({ id, strength }) => {
          const known = models.find((m) => m.id === id);
          const usable = known !== undefined && !known.missing;
          const others = loras.filter((l) => l.id !== id);
          const name = usable
            ? known.name
            : t("video.lostLora", { name: known?.name ?? `LoRA ${id}` });
          return (
            <div key={id} className="lora">
              <span className={usable ? "model-name grow" : "model-name grow muted"} title={name}>
                {name}
              </span>
              {usable && (
                <Strength
                  name={name}
                  value={strength}
                  save={(value) =>
                    saveLoras(loras.map((l) => (l.id === id ? { id, strength: value } : l)))
                  }
                />
              )}
              <button
                type="button"
                className="icon"
                aria-label={`${name}: ${t("common.remove")}`}
                title={t("common.remove")}
                onClick={() => saveLoras(others)}
              >
                <X size={14} />
              </button>
            </div>
          );
        })}
        {(addable.length > 0 || loras.length === 0) && (
          <select
            id="add-lora"
            value=""
            disabled={addable.length === 0}
            onChange={(e) => saveLoras([...loras, { id: Number(e.target.value), strength: 1 }])}
          >
            <option value="">{t(addable.length > 0 ? "video.addLora" : "video.noLora")}</option>
            {addable.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
          </select>
        )}
        <p className="help">{t("video.loraHelp")}</p>
      </div>
    </>
  );
}

function Strength({
  name,
  value,
  save,
}: {
  name: string;
  value: number;
  save: (value: number) => void;
}) {
  const [text, setText] = useState(String(value));
  useEffect(() => setText(String(value)), [value]);
  const commit = () => {
    const next = Number(text);
    if (text.trim() === "" || !Number.isFinite(next)) setText(String(value));
    else if (next !== value) save(next);
  };
  return (
    <input
      type="number"
      step={0.1}
      value={text}
      aria-label={t("video.strength", { name })}
      title={t("video.strength", { name })}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === "Enter" && commit()}
    />
  );
}

interface ResultProps {
  video: Video;
  sound: Sound;
  setSound: (change: (sound: Sound) => Sound) => void;
  reuse: (info: VideoInfo) => void;
}

function Result({ video, sound, setSound, reuse }: ResultProps) {
  const { run } = useStore();
  const info = video.info;
  return (
    <>
      <VideoPlayer name={video.name} sound={sound} setSound={setSound} />
      {info && (
        <p className="muted small">
          {t("video.facts", {
            model: info.model,
            seed: String(info.params.seed),
            time: clock(info.duration),
          })}
        </p>
      )}
      <div className="row">
        {info && (
          <button type="button" onClick={() => reuse(info)}>
            <RotateCcw size={16} aria-hidden />
            {t("video.reuse")}
          </button>
        )}
        <button type="button" onClick={() => run(() => api.showVideo(video.name))}>
          <FolderOpen size={16} aria-hidden />
          {t("video.folder")}
        </button>
      </div>
      {info && <p className="pre">{info.prompt}</p>}
    </>
  );
}

function Progress({ status, restorePrompt }: { status: VideoStatus; restorePrompt: () => void }) {
  const [now, setNow] = useState(Date.now);
  const running = status.phase === "running";

  useEffect(() => {
    if (!running) return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, [running]);

  // Nach Abbruch oder Fehler soll der geleerte Prompt nicht verloren sein.
  const lost = status.prompt && (
    <>
      <p className="clamp" title={status.prompt}>
        {status.prompt}
      </p>
      <button type="button" onClick={restorePrompt}>
        <RotateCcw size={16} aria-hidden />
        {t("video.promptBack")}
      </button>
    </>
  );

  if (running) {
    const { step, steps } = status;
    return (
      <div className="stage-empty">
        <h1>{t("video.running")}</h1>
        <p className="clamp" title={status.prompt}>
          {status.prompt}
        </p>
        {steps > 0 ? <progress max={steps} value={step} /> : <progress />}
        <p>
          {steps === 0
            ? t("video.loading")
            : step < steps
              ? t("video.step", { step, steps })
              : t("video.finishing")}
        </p>
        <p className="muted">
          {t("video.elapsed", { time: clock(Math.max(0, (now - status.started) / 1000)) })}
        </p>
      </div>
    );
  }
  if (status.phase === "failed") {
    return (
      <div className="stage-empty" role="alert">
        <h1>{t("video.failed")}</h1>
        {status.error && <p>{errorText(status.error)}</p>}
        {status.error?.detail && <p className="path">{status.error.detail}</p>}
        {lost}
      </div>
    );
  }
  return (
    <div className="stage-empty">
      <h1>{t(status.phase === "stopped" ? "video.stopped" : "video.start")}</h1>
      {status.phase === "stopped" ? lost : <p>{t("video.startText")}</p>}
    </div>
  );
}
