import { ArrowUp, ImagePlus, StepForward, X } from "lucide-react";
import { api } from "../api";
import { fileName } from "../format";
import { t } from "../i18n";
import { activeInput, addImage, type Choice } from "../reference";
import type { Input, MediaKind } from "../types";
import { Picture } from "./Picture";

interface Props {
  kind: MediaKind;
  inputs: Input[];
  choice: Choice;
  change: (choice: Partial<Choice>) => void;
  /** Nimmt das letzte Bild eines Videos. Nur auf der Video-Seite. */
  pickVideo: (() => void) | null;
}

/** Bilder vorgeben: beim Video das Startbild, beim Bild eine oder mehrere Referenzen. */
export function ReferenceField({ kind, inputs, choice, change, pickVideo }: Props) {
  const usable = inputs.filter((i) => i.enabled);
  const { images, mode, strength } = choice;
  if (usable.length === 0 && images.length === 0) return null;

  const active = activeInput(inputs, mode);
  const max = active?.max ?? 0;
  const used = images.slice(0, max);
  const add = async () => {
    const path = await api.pickFile("Bilder", ["png", "jpg", "jpeg"]);
    if (path) change({ images: addImage(images, path, max) });
  };
  const up = (index: number) => {
    const next = [...images];
    const [image] = next.splice(index, 1);
    if (image) next.splice(index - 1, 0, image);
    change({ images: next });
  };
  /** Bei der Person zählt die Reihenfolge: Ein zusätzlicher Ort steht vor ihr. */
  const name = (index: number) => {
    if (index >= max) return t("input.unused");
    if (active?.mode === "person")
      return t(index === used.length - 1 ? "input.subject" : "input.scene");
    return max > 1 ? t("input.number", { number: index + 1 }) : null;
  };

  return (
    <div className="field">
      <span>{t(`${kind}.input`)}</span>
      {usable.length > 1 && (
        <fieldset className="modes">
          <legend className="muted small">{t("input.question")}</legend>
          {usable.map((i) => (
            <button
              key={i.mode}
              type="button"
              aria-pressed={active?.mode === i.mode}
              onClick={() => change({ mode: i.mode })}
            >
              {t(`mode.${i.mode}`)}
            </button>
          ))}
        </fieldset>
      )}
      {images.length > 0 && !active && (
        <p className="hint">
          {usable.length === 0 || !mode
            ? t("input.notUsable")
            : t("input.modeMissing", { mode: t(`mode.${mode}`) })}
        </p>
      )}
      {images.map((path, index) => {
        const label = name(index);
        return (
          <div key={path} className="reference" data-unused={index >= max}>
            <Picture source={path} label={fileName(path)} failed={t("input.gone")} limit={240} />
            <div className="grow">
              {label && <strong className="small">{label}</strong>}
              <span className="model-name small" title={path}>
                {fileName(path)}
              </span>
            </div>
            {index > 0 && (
              <button
                type="button"
                className="icon"
                aria-label={t("input.up")}
                title={t("input.up")}
                onClick={() => up(index)}
              >
                <ArrowUp size={14} />
              </button>
            )}
            <button
              type="button"
              className="icon"
              aria-label={`${fileName(path)}: ${t("common.remove")}`}
              title={t("common.remove")}
              onClick={() => change({ images: images.filter((i) => i !== path) })}
            >
              <X size={14} />
            </button>
          </div>
        );
      })}
      {active && images.length < max && (
        <button type="button" onClick={add}>
          <ImagePlus size={16} aria-hidden />
          {t(images.length > 0 ? "input.more" : "input.pick")}
        </button>
      )}
      {pickVideo && (
        <button type="button" title={t("video.fromVideoHelp")} onClick={pickVideo}>
          <StepForward size={16} aria-hidden />
          {t("video.fromVideo")}
        </button>
      )}
      {active?.mode === "layout" && images.length > 0 && (
        <label className="change">
          <span className="row between">
            {t("input.strength")}
            <span className="muted">{Math.round(strength * 100)} %</span>
          </span>
          <input
            type="range"
            min={0.05}
            max={1}
            step={0.05}
            value={strength}
            onChange={(e) => change({ strength: Number(e.target.value) })}
          />
        </label>
      )}
      {active && <p className="help">{t(`modeHelp.${active.mode}`)}</p>}
    </div>
  );
}
