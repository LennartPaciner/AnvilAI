import {
  Clapperboard,
  FolderOpen,
  ImagePlus,
  Images,
  Maximize2,
  RotateCcw,
  Square,
  StepForward,
  X,
} from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../api";
import { lastFrame } from "../avi";
import { clipFiles, clipModel, restore } from "../clip";
import { InputSwitches } from "../components/InputSwitches";
import { ParamForm } from "../components/ParamForm";
import { Parts, partName } from "../components/Parts";
import { Picture } from "../components/Picture";
import { ReferenceField } from "../components/ReferenceField";
import { SavePrompt } from "../components/SavePrompt";
import { SettingsDialog } from "../components/SettingsDialog";
import { VideoPlayer } from "../components/VideoPlayer";
import { Viewer } from "../components/Viewer";
import { clock, fileName } from "../format";
import { errorText, t } from "../i18n";
import {
  activeInput,
  addImage,
  type Choice,
  NO_CHOICE,
  openParts,
  toReference,
  usedReference,
} from "../reference";
import type { Sound } from "../sound";
import { useStore } from "../state";
import type {
  MediaInfo,
  MediaItem,
  MediaKind,
  MediaStatus,
  Param,
  Reference,
  Suggestion,
} from "../types";

export interface Draft {
  prompt: string;
  choice: Choice;
  /**
   * In der Liste angeklickt. Gilt, bis ein neues Ergebnis fertig wird: `after` ist das, was
   * beim Anklicken das letzte war.
   */
  shown: { name: string; after: string | null } | null;
  /** Beginn des Auftrags, dessen Fehler oder Abbruch der User weggeklickt hat. */
  dismissed: number;
  /** Ton des Players. Gilt für alle Videos bis zum Beenden. */
  sound: Sound;
}

export const NO_DRAFT: Omit<Draft, "sound"> = {
  prompt: "",
  choice: NO_CHOICE,
  shown: null,
  dismissed: 0,
};

interface Props {
  kind: MediaKind;
  draft: Draft;
  setDraft: (change: (draft: Draft) => Draft) => void;
  /** Nimmt ein fertiges Bild als Startbild für ein Video. */
  animate: (path: string) => void;
}

/** Seite „Bild“ und Seite „Video“. Beide arbeiten gleich und unterscheiden sich nur in Details. */
export function CreatePage({ kind, draft, setDraft, animate }: Props) {
  const { models, info, engines, media, selected, select, run, go, ask, say } = useStore();
  const [all, setAll] = useState<MediaItem[]>([]);
  // Namen ausgeblendeter Einträge. `null`, bis sie gelesen sind, sonst blitzen diese kurz auf.
  const [hidden, setHidden] = useState<string[] | null>(null);
  const [fullscreen, setFullscreen] = useState<string | null>(null);
  const [loaded, setLoaded] = useState<{ id: number; suggestion: Suggestion } | null>(null);

  const adapters = info?.adapters.filter((a) => a.kinds.includes(kind)) ?? [];
  const usable = models.filter(
    (m) => m.kind === kind && !m.missing && adapters.some((a) => a.formats.includes(m.info.format)),
  );
  const status = media[kind];
  const current =
    usable.find((m) => m.id === selected) ??
    usable.find((m) => m.id === status.model_id) ??
    usable[0];
  const adapter = adapters.find((a) => current && a.formats.includes(current.info.format));
  const hasEngine = engines.some((e) => e.adapter === adapter?.id && e.active);
  const running = status.phase === "running";
  // Die andere Seite teilt sich die Engine.
  const busy = media[kind === "image" ? "video" : "image"].phase === "running";
  const hiddenKey = `hidden_${kind}s`;

  // Nach jedem Auftrag neu lesen.
  useEffect(() => {
    api.media(kind).then(setAll, () => {});
  }, [kind, status.phase]);

  useEffect(() => {
    api.getSetting<string[]>(hiddenKey).then(
      (names) => setHidden(names ?? []),
      () => setHidden([]),
    );
  }, [hiddenKey]);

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

  const openFolder = (
    <button type="button" onClick={() => run(() => api.openMediaFolder(kind))}>
      <FolderOpen size={16} aria-hidden />
      {t(`${kind}.openFolder`)}
    </button>
  );

  if (!current) {
    return (
      <div className="chat">
        <header className="row between">
          <span />
          <SettingsDialog title={t("common.expert")}>{openFolder}</SettingsDialog>
        </header>
        <div className="empty">
          <h1>{t(`${kind}.none`)}</h1>
          <p>{t(`${kind}.noneText`)}</p>
          <button type="button" className="primary" onClick={() => go("models")}>
            {t("chat.toModels")}
          </button>
        </div>
      </div>
    );
  }

  const suggestion = loaded?.id === current.id ? loaded.suggestion : null;
  const inputs = suggestion?.inputs ?? [];
  const input = activeInput(inputs, draft.choice.mode);
  const reference = toReference(input, draft.choice);
  const parts = [...(suggestion?.parts ?? []), ...(reference && input ? input.parts : [])];
  const missing = openParts(parts, current.params);
  const ready = hasEngine && suggestion !== null && missing.length === 0;

  const create = async () => {
    const prompt = draft.prompt.trim();
    if (!prompt || !ready || running || busy) return;
    say(null);
    const started = await run(() => api.create(current.id, prompt, reference));
    // Erst nach dem Start leeren, und nur, wenn inzwischen nichts Neues getippt wurde.
    if (started) setDraft((d) => (d.prompt.trim() === prompt ? { ...d, prompt: "" } : d));
  };

  /** Fragt nach, bevor ein anderer Prompt im Eingabefeld verloren geht. */
  const replacing = (prompt: string, action: () => void) => {
    const typed = draft.prompt.trim();
    if (!typed || typed === prompt) return action();
    ask({
      title: t("create.replaceTitle"),
      text: t("create.replaceText"),
      action: t("create.replace"),
      run: action,
    });
  };
  const reuse = (info: MediaInfo) => {
    const model = clipModel(info, usable);
    if (!model) return say(t("create.reuseNoModel", { name: info.model }));
    replacing(info.prompt, () =>
      run(async () => {
        const [gone, suggestion] = await Promise.all([
          api.missingFiles(clipFiles(info)),
          api.suggest(model.id),
        ]);
        const { params, missing } = restore(info, model, models, suggestion, gone);
        await api.setParams(model.id, params);
        select(model.id);
        const used = usedReference(info);
        setDraft((d) => ({
          ...d,
          prompt: info.prompt,
          choice:
            used === undefined
              ? d.choice
              : {
                  images: used?.images.filter((path) => !gone.includes(path)) ?? [],
                  mode: used?.mode ?? d.choice.mode,
                  strength: used?.strength ?? d.choice.strength,
                },
        }));
        const notes = [t("create.reuseDone")];
        if (!info.parts) notes.push(t("video.reuseOld"));
        if (missing.length > 0) {
          notes.push(t("create.reuseMissing", { files: missing.join(", ") }));
        }
        say(notes.join("\n"));
      }),
    );
  };

  /** Nimmt das letzte Bild als Startbild. Die übrigen Einstellungen bleiben, wie sie sind. */
  const extend = (item: MediaItem) => {
    const prompt = item.info?.prompt;
    const action = () =>
      void run(async () => {
        const data = await api.readVideo(item.path);
        let frame: Uint8Array;
        try {
          frame = lastFrame(data);
        } catch (e) {
          throw { code: "frame_unreadable", detail: String(e) };
        }
        const path = await api.saveFrame(item.path, frame);
        setDraft((d) => ({
          ...d,
          prompt: prompt ?? d.prompt,
          choice: { ...d.choice, images: [path] },
        }));
        say(t(prompt ? "video.continued" : "video.continuedNoPrompt"));
      });
    if (prompt) replacing(prompt, action);
    else action();
  };

  const continuable = kind === "video" && input ? extend : null;
  const pickVideo = () =>
    void run(async () => {
      const path = await api.pickFile("Videos", ["avi"], await api.mediaFolder("video"));
      if (path) extend(await api.videoItem(path));
    });

  const hide = (names: string[]) => {
    // Nur Namen behalten, zu denen es noch eine Datei gibt.
    const next = all.map((v) => v.name).filter((n) => names.includes(n));
    void run(async () => {
      await api.setSetting(hiddenKey, next);
      setHidden(next);
    });
  };
  const clear = () =>
    ask({
      title: t(`${kind}.clearTitle`),
      text: t(`${kind}.clearText`, { count: items.length }),
      action: t("create.clear"),
      run: () => hide(all.map((v) => v.name)),
    });
  const changeChoice = (change: Partial<Choice>) =>
    setDraft((d) => ({ ...d, choice: { ...d.choice, ...change } }));
  const refer =
    kind === "image" && input
      ? (path: string) => {
          changeChoice({ images: addImage(draft.choice.images, path, input.max) });
          say(t("image.referred"));
        }
      : null;

  const items = hidden ? all.filter((v) => !hidden.includes(v.name)) : [];
  const hiddenCount = hidden ? all.length - items.length : 0;
  // Das letzte Ergebnis bleibt stehen, bis das nächste fertig ist.
  const picked = draft.shown?.after === status.file ? draft.shown?.name : null;
  const shown = items.find((v) => v.name === picked) ?? items.find((v) => v.name === status.file);
  const ended = status.phase === "stopped" || status.phase === "failed";
  const report = running || (ended && draft.dismissed !== status.started);

  const params =
    adapter?.params.filter(
      (p) => p.scope === "generate" && (p.kinds.length === 0 || p.kinds.includes(kind)),
    ) ?? [];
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
          <label htmlFor="create-model">{t("chat.model")}</label>
          <select
            id="create-model"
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
        <SettingsDialog
          title={t("common.expert")}
          note={t("create.expertNote", { name: current.name })}
        >
          {expert.length > 0 && form(expert)}
          {inputs.length > 0 && <InputSwitches kind={kind} model={current} inputs={inputs} />}
          {openFolder}
        </SettingsDialog>
      </header>

      <div className="chat-body">
        <div className="chat-main">
          <div className="turns">
            <div className="stage">
              {report && (
                <Progress
                  kind={kind}
                  status={status}
                  small={shown !== undefined}
                  dismiss={() => setDraft((d) => ({ ...d, dismissed: status.started }))}
                  restorePrompt={() =>
                    replacing(status.prompt, () =>
                      setDraft((d) => ({ ...d, prompt: status.prompt })),
                    )
                  }
                />
              )}
              {shown && (
                <Result
                  key={shown.name}
                  kind={kind}
                  item={shown}
                  sound={draft.sound}
                  setSound={(change) => setDraft((d) => ({ ...d, sound: change(d.sound) }))}
                  reuse={reuse}
                  animate={animate}
                  refer={refer}
                  extend={continuable}
                  enlarge={() => setFullscreen(shown.name)}
                />
              )}
              {!report && !shown && (
                <div className="stage-empty">
                  <h1>{t(`${kind}.start`)}</h1>
                  <p>{t(`${kind}.startText`)}</p>
                </div>
              )}
            </div>
            {(items.length > 0 || hiddenCount > 0) && (
              <section className="stage">
                <div className="row between">
                  <h2>{t(`${kind}.list`)}</h2>
                  <div className="row">
                    {hiddenCount > 0 && (
                      <button type="button" className="link" onClick={() => hide([])}>
                        {t("create.unhide", { count: hiddenCount })}
                      </button>
                    )}
                    {items.length > 0 && (
                      <button type="button" className="link" onClick={clear}>
                        {t("create.clear")}
                      </button>
                    )}
                  </div>
                </div>
                {items.map((v) => (
                  <div key={v.name} className="row">
                    <button
                      type="button"
                      className="video-row"
                      aria-pressed={shown?.name === v.name}
                      onClick={() =>
                        setDraft((d) => ({ ...d, shown: { name: v.name, after: status.file } }))
                      }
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
                    {continuable && (
                      <button
                        type="button"
                        className="icon"
                        aria-label={t("video.continue")}
                        title={`${t("video.continue")}. ${t("video.continueHelp")}`}
                        onClick={() => continuable(v)}
                      >
                        <StepForward size={14} />
                      </button>
                    )}
                    {refer && (
                      <button
                        type="button"
                        className="icon"
                        aria-label={t("image.refer")}
                        title={t("image.refer")}
                        onClick={() => refer(v.path)}
                      >
                        <Images size={14} />
                      </button>
                    )}
                    <button
                      type="button"
                      className="icon"
                      aria-label={t("create.hide")}
                      title={t("create.hide")}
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
              <p>{t(`${kind}.noEngine`)}</p>
              <button type="button" onClick={() => go("settings")}>
                {t("models.setupEngine")}
              </button>
            </div>
          )}
          {busy && (
            <p className="hint composer-hint" role="status">
              {t(`${kind}.otherRunning`)}
            </p>
          )}
          {missing.length > 0 && (
            <p className="hint composer-hint">
              {t("create.partsMissing", {
                parts: missing.map((p) => partName(p)).join(", "),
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
              aria-label={t(`${kind}.prompt`)}
              placeholder={t(`${kind}.prompt`)}
              onChange={(e) => setDraft((d) => ({ ...d, prompt: e.target.value }))}
            />
            <SavePrompt kind={kind} text={draft.prompt} />
            {running ? (
              <button type="button" onClick={() => run(api.stopMedia)}>
                <Square size={14} aria-hidden />
                {t("chat.stop")}
              </button>
            ) : (
              <button
                type="submit"
                className="primary"
                disabled={!ready || busy || !draft.prompt.trim()}
              >
                {kind === "image" ? (
                  <ImagePlus size={16} aria-hidden />
                ) : (
                  <Clapperboard size={16} aria-hidden />
                )}
                {t("create.create")}
              </button>
            )}
          </form>
        </div>

        <aside className="panel">
          <ReferenceField
            kind={kind}
            inputs={inputs}
            choice={draft.choice}
            change={changeChoice}
            pickVideo={continuable && pickVideo}
          />
          <h2>{t("chat.panelTitle")}</h2>
          {form(params.filter((p) => !p.expert))}
          {suggestion && <Parts kind={kind} model={current} parts={parts} />}
        </aside>
      </div>
      {fullscreen && (
        <Viewer
          items={items.map((v) => ({ name: v.name, label: v.info?.prompt ?? v.name }))}
          start={fullscreen}
          close={() => setFullscreen(null)}
        />
      )}
    </div>
  );
}

interface ResultProps {
  kind: MediaKind;
  item: MediaItem;
  sound: Sound;
  setSound: (change: (sound: Sound) => Sound) => void;
  reuse: (info: MediaInfo) => void;
  animate: (path: string) => void;
  /** Nimmt das Bild als Referenz. Fehlt, wenn das Modell keine annimmt. */
  refer: ((path: string) => void) | null;
  /** Setzt das Video mit einem neuen Clip fort. Fehlt, wenn das Modell kein Startbild annimmt. */
  extend: ((item: MediaItem) => void) | null;
  enlarge: () => void;
}

/** Aus welchen Bildern etwas entstanden ist. */
function Sources({ reference }: { reference: Reference | null | undefined }) {
  if (!reference) return null;
  return (
    <div className="sources">
      <span className="muted small">{t(`used.${reference.mode}`)}</span>
      {reference.images.map((path) => (
        <span key={path} title={path}>
          <Picture source={path} label={fileName(path)} failed={t("input.gone")} limit={160} />
        </span>
      ))}
    </div>
  );
}

function Result({
  kind,
  item,
  sound,
  setSound,
  reuse,
  animate,
  refer,
  extend,
  enlarge,
}: ResultProps) {
  const { run } = useStore();
  const info = item.info;
  return (
    <>
      {kind === "image" ? (
        <button
          type="button"
          className="player enlarge"
          title={t("image.enlarge")}
          onClick={enlarge}
        >
          <Picture
            source={item.name}
            created
            label={info?.prompt ?? item.name}
            failed={t("image.unreadable")}
          />
        </button>
      ) : (
        <VideoPlayer name={item.name} sound={sound} setSound={setSound} />
      )}
      {info && (
        <p className="muted small">
          {t("create.facts", {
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
            {t("create.reuse")}
          </button>
        )}
        {extend && (
          <button type="button" title={t("video.continueHelp")} onClick={() => extend(item)}>
            <StepForward size={16} aria-hidden />
            {t("video.continue")}
          </button>
        )}
        {kind === "image" && (
          <>
            <button type="button" onClick={enlarge}>
              <Maximize2 size={16} aria-hidden />
              {t("image.fullscreen")}
            </button>
            {refer && (
              <button type="button" onClick={() => refer(item.path)}>
                <Images size={16} aria-hidden />
                {t("image.refer")}
              </button>
            )}
            <button type="button" onClick={() => animate(item.path)}>
              <Clapperboard size={16} aria-hidden />
              {t("image.animate")}
            </button>
          </>
        )}
        <button type="button" onClick={() => run(() => api.showMedia(kind, item.name))}>
          <FolderOpen size={16} aria-hidden />
          {t("create.folder")}
        </button>
      </div>
      {info && <p className="pre">{info.prompt}</p>}
      {info && <Sources reference={usedReference(info)} />}
    </>
  );
}

interface ProgressProps {
  kind: MediaKind;
  status: MediaStatus;
  /** Darunter steht noch das letzte Ergebnis. */
  small: boolean;
  restorePrompt: () => void;
  dismiss: () => void;
}

/** Laufender Auftrag, oder warum der letzte nichts ergeben hat. */
function Progress({ kind, status, small, restorePrompt, dismiss }: ProgressProps) {
  const [now, setNow] = useState(Date.now);
  const running = status.phase === "running";
  const box = small ? "stage-empty stage-small" : "stage-empty";

  useEffect(() => {
    if (!running) return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, [running]);

  if (running) {
    const { step, steps } = status;
    return (
      <div className={box}>
        <h1>{t(`${kind}.running`)}</h1>
        <p className="clamp" title={status.prompt}>
          {status.prompt}
        </p>
        {steps > 0 ? <progress max={steps} value={step} /> : <progress />}
        <p>
          {steps === 0
            ? t("create.loading")
            : step < steps
              ? t("create.step", { step, steps })
              : t(`${kind}.finishing`)}
        </p>
        <p className="muted">
          {t("create.elapsed", { time: clock(Math.max(0, (now - status.started) / 1000)) })}
        </p>
        <Sources reference={status.reference} />
      </div>
    );
  }
  const failed = status.phase === "failed";
  return (
    <div className={box} role={failed ? "alert" : undefined}>
      <div className="row between">
        <h1>{t(failed ? `${kind}.failed` : "create.stopped")}</h1>
        <button
          type="button"
          className="icon"
          aria-label={t("common.close")}
          title={t("common.close")}
          onClick={dismiss}
        >
          <X size={16} />
        </button>
      </div>
      {status.error && <p>{errorText(status.error)}</p>}
      {status.error?.detail && <p className="path">{status.error.detail}</p>}
      {/* Das Eingabefeld ist schon geleert, der Prompt soll nicht verloren sein. */}
      {status.prompt && (
        <>
          <p className="clamp" title={status.prompt}>
            {status.prompt}
          </p>
          <button type="button" onClick={restorePrompt}>
            <RotateCcw size={16} aria-hidden />
            {t("create.promptBack")}
          </button>
        </>
      )}
    </div>
  );
}
