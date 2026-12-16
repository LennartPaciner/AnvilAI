import { X } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../api";
import { type Lora, loraGroup, readLoras, writeLoras } from "../clip";
import { t } from "../i18n";
import { useStore } from "../state";
import type { MediaKind, Model, Part } from "../types";

/** Nennt, wenn möglich, die Datei selbst: „Text-Encoder“ allein hilft beim Suchen nicht. */
export const partName = ({ role, wants }: Part) => {
  const name = t(`role.${role}`);
  return wants.length > 0 ? `${name.replace(/ \(.*\)$/, "")} (${wants.join(" / ")})` : name;
};

/** Zusatzdateien wählen. Gespeichert wird nur eine eigene Wahl, als `part.<rolle>`. */
export function Parts({ kind, model, parts }: { kind: MediaKind; model: Model; parts: Part[] }) {
  const { models, run } = useStore();
  // Manche Bildmodelle nehmen ein gewöhnliches Textmodell als Text-Encoder.
  const files = models.filter(
    (m) =>
      (m.kind === "component" || m.kind === "text") &&
      !m.missing &&
      m.detection.role !== "unsupported",
  );
  const unsupported = models.find((m) => m.detection.role === "unsupported" && !m.missing);
  const loras = readLoras(model.params);
  const addable = files.filter(
    (m) => m.detection.role === "lora" && !loras.some((l) => l.id === m.id),
  );
  const groups = (["fitting", "other", "unknown"] as const).map(
    (group) => [group, addable.filter((m) => loraGroup(m, model, kind) === group)] as const,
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
    help: string | null,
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
          <optgroup label={t("create.otherFiles")}>
            {others.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
          </optgroup>
        )}
      </select>
      {help && <p className="help">{help}</p>}
    </div>
  );

  return (
    <>
      <h2>{t("create.parts")}</h2>
      {missesEncoder && unsupported && (
        <p className="hint">{t("create.unsupported", { name: unsupported.name })}</p>
      )}
      {parts.map(({ role, candidates, wants, optional }) => {
        const only = candidates.length === 1 ? candidates[0] : undefined;
        const empty = only
          ? t("create.partAuto", { name: only.name })
          : t(
              role === "audio_vae"
                ? "create.noSound"
                : optional
                  ? "create.none"
                  : "create.partChoose",
            );
        const others = files.filter(
          (m) =>
            (m.detection.role === "lora") === role.startsWith("lora_") &&
            (m.kind === "component" || role === "llm") &&
            !candidates.some((c) => c.id === m.id),
        );
        const help =
          candidates.length === 0 && wants.length > 0
            ? t("create.partWanted", { wants: wants.join(" / ") })
            : null;
        return field(role, empty, candidates, others, help);
      })}
      <div className="field">
        <label htmlFor="add-lora">{t("role.lora")}</label>
        {loras.map(({ id, strength }) => {
          const known = models.find((m) => m.id === id);
          const usable = known !== undefined && !known.missing;
          const others = loras.filter((l) => l.id !== id);
          const name = usable
            ? known.name
            : t("create.lostLora", { name: known?.name ?? `LoRA ${id}` });
          const group = usable && loraGroup(known, model, kind);
          return (
            <div key={id} className="lora">
              <span className={usable ? "model-name grow" : "model-name grow muted"} title={name}>
                {name}
                {(group === "other" || group === null) && (
                  <span className="muted small">
                    {" "}
                    {t("create.loraFor", { models: known?.detection.fits?.join(", ") ?? "" })}
                  </span>
                )}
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
        {(groups.some(([, list]) => list.length > 0) || loras.length === 0) && (
          <select
            id="add-lora"
            value=""
            disabled={groups.every(([, list]) => list.length === 0)}
            onChange={(e) => saveLoras([...loras, { id: Number(e.target.value), strength: 1 }])}
          >
            <option value="">
              {t(groups.some(([, list]) => list.length > 0) ? "create.addLora" : "create.noLora")}
            </option>
            {groups.map(([group, list]) => {
              const options = list.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ));
              if (group === "fitting") return options;
              return (
                options.length > 0 && (
                  <optgroup
                    key={group}
                    label={t(group === "unknown" ? "create.loraUnknown" : `${kind}.loraOther`)}
                  >
                    {options}
                  </optgroup>
                )
              );
            })}
          </select>
        )}
        <p className="help">{t("create.loraHelp")}</p>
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
      aria-label={t("create.strength", { name })}
      title={t("create.strength", { name })}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === "Enter" && commit()}
    />
  );
}
