import { api } from "../api";
import { t } from "../i18n";
import { absentParts } from "../reference";
import { useStore } from "../state";
import type { Input, MediaKind, Model } from "../types";
import { partName } from "./Parts";

/** Was die App von sich aus täte, ohne eigene Wahl des Users. */
export function inputState(input: Input, model: Model): string {
  const missing = absentParts(input.parts, model.params);
  if (input.manual) return t("input.unsure");
  if (missing.length > 0) return t("input.missing", { parts: missing.map(partName).join(", ") });
  return t("input.ready");
}

/** Schaltet je Modell ein oder aus, welche Bilder man vorgeben kann. */
export function InputSwitches({
  kind,
  model,
  inputs,
}: {
  kind: MediaKind;
  model: Model;
  inputs: Input[];
}) {
  const { run } = useStore();
  const save = (key: string, value: string) => {
    const { [key]: _, ...rest } = model.params;
    void run(() => api.setParams(model.id, value ? { ...rest, [key]: value } : rest));
  };
  return (
    <section className="switches">
      <h3>{t(`${kind}.input`)}</h3>
      {inputs.map((input) => {
        const key = `input.${input.mode}`;
        const automatic = !input.manual && absentParts(input.parts, model.params).length === 0;
        return (
          <div key={key} className="field">
            <label htmlFor={key}>{t(`mode.${input.mode}`)}</label>
            <select
              id={key}
              value={model.params[key] ?? ""}
              onChange={(e) => save(key, e.target.value)}
            >
              <option value="">{t(automatic ? "input.autoOn" : "input.autoOff")}</option>
              <option value="on">{t("input.on")}</option>
              <option value="off">{t("input.off")}</option>
            </select>
            <p className="help">{inputState(input, model)}</p>
          </div>
        );
      })}
    </section>
  );
}
