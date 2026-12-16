import { useEffect, useRef, useState } from "react";
import { api } from "../api";
import { bytes } from "../format";
import { errorText, t } from "../i18n";
import { useStore } from "../state";
import { ErrorBoundary } from "./ErrorBoundary";

function Gauge({ label, total, free }: { label: string; total: number; free: number | null }) {
  const text =
    free === null
      ? t("memory.total", { total: bytes(total) })
      : t("memory.free", { free: bytes(free), total: bytes(total) });
  return (
    <div className="gauge">
      <span>{label}</span>
      {free !== null && <meter min={0} max={total} value={total - free} aria-label={label} />}
      <span className="muted">{text}</span>
    </div>
  );
}

function Log({ close }: { close: () => void }) {
  const [lines, setLines] = useState<string[]>([]);
  const end = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const read = () => api.log().then(setLines, () => {});
    void read();
    const timer = setInterval(read, 1000);
    return () => clearInterval(timer);
  }, []);

  // In Klammern: scrollIntoView liefert in neuen Browsern einen Wert, den React sonst als
  // Aufräumfunktion aufrufen würde.
  useEffect(() => {
    end.current?.scrollIntoView();
  }, [lines]);

  return (
    <section className="log" aria-label={t("engine.log")}>
      <header className="row between">
        <h2>{t("engine.log")}</h2>
        <button type="button" onClick={close}>
          {t("common.close")}
        </button>
      </header>
      <pre>
        {lines.join("\n") || t("engine.logEmpty")}
        <div ref={end} />
      </pre>
    </section>
  );
}

/** Immer sichtbar: Was ist geladen, und wie viel Speicher ist noch frei? */
export function StatusBar() {
  const { status, media, models, memory } = useStore();
  const [log, setLog] = useState(false);
  const nameOf = (id: number | null) => models.find((m) => m.id === id)?.name ?? "";
  const job = Object.values(media).find((m) => m.phase === "running");
  const name = nameOf(job ? job.model_id : status.model_id);
  const phase = job ? (job.steps > 0 ? "ready" : "loading") : status.phase;
  const text = job
    ? t(job.steps > 0 ? `engine.${job.kind}` : "engine.loading", {
        name,
        step: job.step,
        steps: job.steps,
      })
    : t(`engine.${status.phase}`, { name }) + (status.error ? `. ${errorText(status.error)}` : "");

  return (
    <>
      {log && (
        <ErrorBoundary>
          <Log close={() => setLog(false)} />
        </ErrorBoundary>
      )}
      <footer className="status" data-phase={phase}>
        <span className="heat" aria-hidden />
        <span className="status-text" role="status" title={name}>
          {text}
        </span>
        <button type="button" className="link" onClick={() => setLog(!log)}>
          {t("engine.log")}
        </button>
        <span className="spacer" />
        {memory && memory.vram_total > 0 && (
          <Gauge label={t("memory.vram")} total={memory.vram_total} free={memory.vram_free} />
        )}
        {memory && (
          <Gauge label={t("memory.ram")} total={memory.ram_total} free={memory.ram_free} />
        )}
      </footer>
    </>
  );
}
