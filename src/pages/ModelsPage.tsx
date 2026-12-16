import { FilePlus, FolderPlus, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../api";
import { inputState } from "../components/InputSwitches";
import { ParamForm } from "../components/ParamForm";
import { bytes, count } from "../format";
import { errorText, t } from "../i18n";
import { useStore } from "../state";
import type { Kind, Model, ScanReport, Suggestion } from "../types";

const KINDS: Kind[] = ["text", "image", "video", "component", "unknown"];

function reportText(report: ScanReport): string {
  const lines = [t("models.found", { count: report.found })];
  if (report.unreadable.length > 0) {
    lines.push(`${t("models.unreadable", { count: report.unreadable.length })}:`);
    for (const u of report.unreadable) lines.push(`${u.path}: ${errorText(u.error)}`);
  }
  return lines.join("\n");
}

export function ModelsPage() {
  const { models, run, say, selected, select } = useStore();
  const [busy, setBusy] = useState(false);
  const model = models.find((m) => m.id === selected);

  const read = async (action: () => Promise<ScanReport>) => {
    setBusy(true);
    await run(async () => say(reportText(await action())));
    setBusy(false);
  };
  const addFolder = async () => {
    const path = await api.pickFolder();
    if (path) await read(() => api.addFolder(path));
  };
  const addFile = async () => {
    const path = await api.pickFile("Modelle", ["gguf", "safetensors"]);
    if (path) await run(async () => select(await api.addFile(path)));
  };

  const actions = (
    <div className="row">
      <button
        type="button"
        className={models.length ? "" : "primary"}
        disabled={busy}
        onClick={addFolder}
      >
        <FolderPlus size={16} aria-hidden />
        {t("models.addFolder")}
      </button>
      <button type="button" disabled={busy} onClick={addFile}>
        <FilePlus size={16} aria-hidden />
        {t("models.addFile")}
      </button>
      {models.length > 0 && (
        <button type="button" disabled={busy} onClick={() => read(api.scan)}>
          <RefreshCw size={16} aria-hidden />
          {t(busy ? "models.scanning" : "models.scan")}
        </button>
      )}
    </div>
  );

  if (models.length === 0) {
    return (
      <div className="empty">
        <h1>{t(busy ? "models.scanning" : "models.empty")}</h1>
        <p>{t("models.emptyText")}</p>
        {actions}
      </div>
    );
  }

  return (
    <div className="page models">
      <header className="row between">
        <h1>{t("nav.models")}</h1>
        {actions}
      </header>
      <div className="split">
        <div className="list">
          {KINDS.map((kind) => {
            const group = models.filter((m) => m.kind === kind);
            if (group.length === 0) return null;
            return (
              <section key={kind}>
                <h2>{t(`kind.${kind}`)}</h2>
                {group.map((m) => (
                  <ModelRow key={m.id} model={m} />
                ))}
              </section>
            );
          })}
        </div>
        <div className="details">
          {model ? (
            <ModelDetails key={model.id} model={model} />
          ) : (
            <p className="muted">{t("models.select")}</p>
          )}
        </div>
      </div>
    </div>
  );
}

function ModelRow({ model }: { model: Model }) {
  const { selected, select, status } = useStore();
  const phase = status.model_id === model.id ? status.phase : "idle";
  return (
    <button
      type="button"
      className="model"
      aria-pressed={selected === model.id}
      data-phase={phase}
      title={model.path}
      onClick={() => select(model.id)}
    >
      <span className="heat" aria-hidden />
      <span className="grow">
        <span className="model-name">{model.name}</span>
        <span className="muted small">
          {model.missing
            ? t("models.missing")
            : [bytes(model.size), model.info.precision, model.info.architecture]
                .filter(Boolean)
                .join(", ")}
        </span>
      </span>
    </button>
  );
}

function ModelDetails({ model }: { model: Model }) {
  const { info, engines, status, run, go, hardware } = useStore();
  const [suggestion, setSuggestion] = useState<Suggestion | null>(null);
  const active = status.model_id === model.id && status.phase !== "failed";

  // Neu berechnen, sobald sich Art, Hardware oder der belegte Speicher ändert.
  useEffect(() => {
    let current = true;
    api.suggest(model.id).then(
      (s) => current && setSuggestion(s),
      () => current && setSuggestion(null),
    );
    return () => {
      current = false;
    };
  }, [model, status.phase, hardware]);

  const forKind = info?.adapters.filter((a) => a.kinds.includes(model.kind)) ?? [];
  const adapter = forKind.find((a) => a.formats.includes(model.info.format));
  const engine = engines.find((e) => e.adapter === adapter?.id && e.active);

  let blocked: string | null = null;
  if (model.missing) blocked = t("models.missingText", { path: model.path });
  else if (model.kind === "component" || model.kind === "unknown")
    blocked = t(`models.noAdapter.${model.kind}`);
  else if (forKind.length === 0)
    blocked = t("models.noAdapter.kind", { kind: t(`kind.${model.kind}`) });
  else if (!adapter) blocked = t("models.noAdapter.format", { format: model.info.format });

  const target = model.kind === "image" ? "image" : "video";
  // Bei unbekannter Bauart weiß die App nicht, welche Teile fehlen. Dann hier nichts behaupten.
  const parts =
    suggestion?.parts.filter((p) => !p.optional || p.wants.length > 0 || p.candidates.length > 0) ??
    [];
  const running = adapter?.params
    .filter((p) => p.scope === "load" && status.params[p.key] != null)
    .map((p) => `${t(`param.${p.key}`)} ${status.params[p.key]}`)
    .join(", ");

  const facts: [string, string | null][] = [
    ["architecture", model.info.architecture],
    ["parameters", count(model.info.parameters)],
    ["precision", model.info.precision],
    ["size", bytes(model.size)],
    ["format", model.info.format],
    ["file", model.path],
  ];

  return (
    <>
      <header>
        <h2 className="title">{model.name}</h2>
        <p className="muted">
          {model.detection.label
            ? t("models.detected", { label: model.detection.label })
            : t("models.undetected")}
        </p>
      </header>

      <div className="field kind">
        <label htmlFor="kind">{t("models.kind")}</label>
        <select
          id="kind"
          value={model.kind_override ?? ""}
          disabled={active}
          onChange={(e) =>
            run(() => api.setKind(model.id, (e.target.value || null) as Kind | null))
          }
        >
          <option value="">
            {t("models.kindAuto", { kind: t(`kind.${model.detection.kind}`) })}
          </option>
          {KINDS.filter((k) => k !== "unknown").map((k) => (
            <option key={k} value={k}>
              {t(`kind.${k}`)}
            </option>
          ))}
        </select>
      </div>

      {suggestion && !active && !model.missing && model.kind !== "component" && (
        <section>
          <h3>{t("models.memory")}</h3>
          <p className={`fit fit-${suggestion.estimate.fit}`}>
            {t(`fit.${suggestion.estimate.fit}`)}
          </p>
          <p className="muted">
            {t("models.weights", { size: bytes(suggestion.estimate.weights) })}
            {suggestion.estimate.context !== null &&
              `, ${t("models.context", { size: bytes(suggestion.estimate.context) })}`}
          </p>
          {suggestion.parts.length > 0 && <p className="muted">{t("models.withoutParts")}</p>}
          {suggestion.notes.map((n) => (
            <p key={n} className="muted">
              {t(`note.${n}`)}
            </p>
          ))}
        </section>
      )}

      {parts.length > 0 && (
        <section>
          <h3>{t("models.parts")}</h3>
          <dl>
            {parts.map((p) => (
              <div key={p.role} className="pair">
                <dt>{t(`role.${p.role}`)}</dt>
                <dd>
                  {p.candidates.length > 0
                    ? t("models.partFound", { names: p.candidates.map((c) => c.name).join(", ") })
                    : p.wants.length > 0
                      ? t("models.partWanted", { wants: p.wants.join(" / ") })
                      : t("models.partMissing")}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      )}

      {suggestion && suggestion.inputs.length > 0 && !model.missing && (
        <section>
          <h3>{t("models.inputs")}</h3>
          <dl>
            {suggestion.inputs.map((i) => (
              <div key={i.mode} className="pair">
                <dt>{t(`mode.${i.mode}`)}</dt>
                <dd>
                  {model.params[`input.${i.mode}`] != null
                    ? t(i.enabled ? "input.byHandOn" : "input.byHandOff")
                    : inputState(i, model)}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      )}

      {blocked && <p className="hint">{blocked}</p>}

      {adapter && !adapter.loads && !model.missing && (
        <div className="hint">
          <p>{t("models.onDemand")}</p>
          <button type="button" className="primary" onClick={() => go(target)}>
            {t(target === "image" ? "models.toImage" : "models.toVideo")}
          </button>
        </div>
      )}

      {adapter?.loads && !model.missing && (
        <section>
          <h3>{t("models.params")}</h3>
          {active && (
            <p className="muted">
              {running && t("models.running", { values: running })}
              {running && <br />}
              {t("models.paramsLoaded")}
            </p>
          )}
          <ParamForm
            params={adapter.params.filter((p) => p.scope === "load")}
            values={model.params}
            suggested={suggestion?.params}
            onChange={(params) => run(() => api.setParams(model.id, params))}
          />
          {engine ? (
            <div className="row">
              {active && status.phase === "ready" && (
                <button type="button" className="primary" onClick={() => go("chat")}>
                  {t("models.toChat")}
                </button>
              )}
              {status.model_id === model.id && status.phase === "loading" ? null : (
                <button
                  type="button"
                  className={active ? "" : "primary"}
                  onClick={() => run(() => api.load(model.id))}
                >
                  {t(active ? "models.reload" : "models.load")}
                </button>
              )}
              {active && (
                <button type="button" onClick={() => run(api.unload)}>
                  {t(status.phase === "loading" ? "models.cancelLoad" : "models.unload")}
                </button>
              )}
            </div>
          ) : (
            <div className="hint">
              <p>{t("models.noEngine")}</p>
              <button type="button" className="primary" onClick={() => go("settings")}>
                {t("models.setupEngine")}
              </button>
            </div>
          )}
        </section>
      )}

      <section>
        <dl>
          {facts.map(
            ([key, value]) =>
              value && (
                <div key={key} className="pair">
                  <dt>{t(`models.${key}`)}</dt>
                  <dd className={key === "file" ? "path" : undefined}>{value}</dd>
                </div>
              ),
          )}
        </dl>
        {Object.keys(model.info.metadata).length > 0 && (
          <details>
            <summary>{t("models.details")}</summary>
            <dl className="metadata">
              {Object.entries(model.info.metadata).map(([key, value]) => (
                <div key={key} className="pair">
                  <dt>{key}</dt>
                  <dd>{typeof value === "string" ? value : JSON.stringify(value)}</dd>
                </div>
              ))}
            </dl>
          </details>
        )}
        {(model.folder_id === null || model.missing) && (
          <button type="button" onClick={() => run(() => api.removeModel(model.id))}>
            {t("models.remove")}
          </button>
        )}
      </section>
    </>
  );
}
