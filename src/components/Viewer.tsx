import { type PointerEvent, useEffect, useRef, useState, type WheelEvent } from "react";
import { api } from "../api";
import { t } from "../i18n";
import { Picture } from "./Picture";

interface Props {
  items: { name: string; label: string }[];
  start: string;
  close: () => void;
}

const FIT = { scale: 1, x: 0, y: 0 };
const MAX_SCALE = 8;

/** Bild im Vollbild: Klick oder Esc schließt, Pfeiltasten blättern, das Mausrad zoomt. */
export function Viewer({ items, start, close }: Props) {
  const [name, setName] = useState(start);
  const [view, setView] = useState(FIT);
  const dialog = useRef<HTMLDialogElement>(null);
  const drag = useRef<{ x: number; y: number; moved: boolean } | null>(null);
  const index = items.findIndex((i) => i.name === name);
  const item = items[index];

  useEffect(() => {
    const target = dialog.current;
    target?.showModal();
    // Klappt das nicht, füllt das Bild wenigstens das Fenster.
    api.setFullscreen(true).catch(() => {});
    return () => {
      target?.close();
      api.setFullscreen(false).catch(() => {});
    };
  }, []);

  const turn = (by: number) => {
    const next = items[index + by];
    if (!next) return;
    setName(next.name);
    setView(FIT);
  };
  const zoom = (e: WheelEvent) => {
    // Der Punkt unter dem Mauszeiger bleibt, wo er ist.
    const x = e.clientX - innerWidth / 2;
    const y = e.clientY - innerHeight / 2;
    const factor = e.deltaY < 0 ? 1.25 : 0.8;
    setView((v) => {
      const scale = Math.min(MAX_SCALE, v.scale * factor);
      if (scale <= 1) return FIT;
      const by = scale / v.scale;
      return { scale, x: x - (x - v.x) * by, y: y - (y - v.y) * by };
    });
  };
  const move = (e: PointerEvent) => {
    const from = drag.current;
    if (!from) return;
    const dx = e.clientX - from.x;
    const dy = e.clientY - from.y;
    // Eine zittrige Hand beim Klicken ist noch kein Ziehen.
    if (!from.moved && Math.hypot(dx, dy) < 4) return;
    drag.current = { x: e.clientX, y: e.clientY, moved: true };
    setView((v) => (v.scale > 1 ? { ...v, x: v.x + dx, y: v.y + dy } : v));
  };
  const release = () => {
    const clicked = drag.current && !drag.current.moved;
    drag.current = null;
    if (clicked) close();
  };

  return (
    <dialog
      ref={dialog}
      className="viewer"
      aria-label={item?.label ?? name}
      title={t("image.viewerHelp")}
      data-zoomed={view.scale > 1}
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
      onKeyDown={(e) => {
        if (e.key === "ArrowLeft") turn(-1);
        if (e.key === "ArrowRight") turn(1);
      }}
      onWheel={zoom}
      onPointerDown={(e) => {
        if (e.button !== 0) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        drag.current = { x: e.clientX, y: e.clientY, moved: false };
      }}
      onPointerMove={move}
      onPointerUp={release}
      onPointerCancel={() => {
        drag.current = null;
      }}
    >
      <div style={{ transform: `translate(${view.x}px, ${view.y}px) scale(${view.scale})` }}>
        <Picture
          key={name}
          source={name}
          created
          label={item?.label ?? name}
          failed={t("image.unreadable")}
        />
      </div>
    </dialog>
  );
}
