import { RotateCcw } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { has, t } from "../i18n";
import type { Param, Values } from "../types";

interface FieldProps {
  param: Param;
  own: string | number | null | undefined;
  suggested: string | number | null | undefined;
  save: (value: string | number | null) => void;
}

const label = (key: string) => (has(`param.${key}`) ? t(`param.${key}`) : key);
const clearText = (key: string) =>
  has(`param.${key}.clear`) ? `param.${key}.clear` : "param.clear";

function Field({ param, own, suggested, save }: FieldProps) {
  const id = useId();
  const isOwn = own !== undefined && own !== null;
  const shown = String((isOwn ? own : suggested) ?? "");
  const [text, setText] = useState(shown);
  useEffect(() => setText(shown), [shown]);

  const commit = () => {
    if (text === shown) return;
    const value = text.trim();
    if (value === "") return save(null);
    if (!param.number) return save(value);
    const n = Number(value);
    const ok = Number.isFinite(n) && n >= (param.min ?? -Infinity) && n <= (param.max ?? Infinity);
    if (ok) save(n);
    else setText(shown);
  };

  return (
    <div className="field">
      <div className="row between">
        <label htmlFor={id}>{label(param.key)}</label>
        {isOwn ? (
          <button type="button" className="link" onClick={() => save(null)}>
            <RotateCcw size={12} aria-hidden />
            {t(suggested != null ? "param.reset" : clearText(param.key))}
          </button>
        ) : (
          suggested != null && <span className="muted small">{t("param.suggested")}</span>
        )}
      </div>
      <input
        id={id}
        type={param.number ? "number" : "text"}
        min={param.min ?? undefined}
        max={param.max ?? undefined}
        step={param.step ?? undefined}
        value={text}
        placeholder={t("param.default")}
        spellCheck={false}
        aria-describedby={`${id}-help`}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => e.key === "Enter" && commit()}
      />
      <p id={`${id}-help`} className="help">
        {has(`param.${param.key}.help`) && t(`param.${param.key}.help`)}
      </p>
    </div>
  );
}

interface Props {
  params: Param[];
  values: Values;
  suggested?: Values;
  onChange: (values: Values) => void;
}

/** Baut die Felder aus der Beschreibung des Adapters. Gespeichert werden nur eigene Werte. */
export function ParamForm({ params, values, suggested = {}, onChange }: Props) {
  const field = (param: Param) => (
    <Field
      key={param.key}
      param={param}
      own={values[param.key]}
      suggested={suggested[param.key]}
      save={(value) => {
        const { [param.key]: _, ...rest } = values;
        onChange(value === null ? rest : { ...rest, [param.key]: value });
      }}
    />
  );
  const expert = params.filter((p) => p.expert);
  return (
    <div className="form">
      {params.filter((p) => !p.expert).map(field)}
      {expert.length > 0 && (
        <details>
          <summary>{t("common.expert")}</summary>
          <div className="form">{expert.map(field)}</div>
        </details>
      )}
    </div>
  );
}
