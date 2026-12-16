import {
  Bookmark,
  Box,
  Film,
  Image as ImageIcon,
  Images,
  Info,
  type LucideIcon,
  MessageSquare,
  Settings,
} from "lucide-react";
import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from "react";
import { api } from "../api";
import { t } from "../i18n";
import { moveItem, NAV_ORDER, type NavItem, navOrder } from "../nav";
import { type Page, useStore } from "../state";

const ICONS: Record<Page, LucideIcon> = {
  chat: MessageSquare,
  image: ImageIcon,
  video: Film,
  gallery: Images,
  prompts: Bookmark,
  models: Box,
  info: Info,
  settings: Settings,
};

/** So weit muss sich die Maus bewegen, damit ein Klick als Ziehen zählt. */
const DRAG_FROM = 6;

export function Nav() {
  const { page, go, run } = useStore();
  const [order, setOrder] = useState<NavItem[]>(NAV_ORDER);
  const [dragging, setDragging] = useState<Page | null>(null);
  const nav = useRef<HTMLElement>(null);
  const moved = useRef(false);
  const stop = useRef<() => void>(undefined);

  useEffect(() => {
    api.getSetting("nav_order").then(
      (saved) => setOrder(navOrder(saved)),
      () => {},
    );
    return () => stop.current?.();
  }, []);

  const save = (next: NavItem[]) => void run(() => api.setSetting("nav_order", next));

  // Mit Zeiger-Ereignissen, weil Tauri das Ziehen des Browsers unter Windows abfängt. Am Fenster
  // statt am Knopf, weil der Knopf beim Umsortieren seinen Platz im Dokument wechselt.
  const press = (e: PointerEvent, id: Page) => {
    if (e.button !== 0) return;
    stop.current?.();
    moved.current = false;
    const from = e.clientY;
    let next = order;

    const move = (event: globalThis.PointerEvent) => {
      if (!moved.current && Math.abs(event.clientY - from) < DRAG_FROM) return;
      moved.current = true;
      setDragging(id);
      const others = [...(nav.current?.querySelectorAll<HTMLElement>("[data-nav]") ?? [])].filter(
        (el) => el.dataset.nav !== id,
      );
      const above = others.filter((el) => {
        const box = el.getBoundingClientRect();
        return box.top + box.height / 2 < event.clientY;
      });
      next = moveItem(next, id, above.length);
      setOrder(next);
    };
    const end = (keep: boolean) => {
      stop.current?.();
      if (keep && next !== order) save(next);
      if (!keep) setOrder(order);
    };
    const up = () => end(true);
    const cancel = () => end(false);
    const key = (event: globalThis.KeyboardEvent) => event.key === "Escape" && cancel();
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", cancel);
    window.addEventListener("blur", cancel);
    window.addEventListener("keydown", key);
    stop.current = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", cancel);
      window.removeEventListener("blur", cancel);
      window.removeEventListener("keydown", key);
      stop.current = undefined;
      setDragging(null);
    };
  };

  const step = (e: KeyboardEvent, id: Page) => {
    const by = e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : 0;
    if (!e.altKey || !by) return;
    e.preventDefault();
    const next = moveItem(order, id, order.indexOf(id) + by);
    if (next === order) return;
    const button = e.currentTarget as HTMLElement;
    setOrder(next);
    save(next);
    requestAnimationFrame(() => button.focus());
  };

  return (
    <nav className={dragging ? "nav nav-sorting" : "nav"} ref={nav}>
      <div className="brand">AnvilAI</div>
      {order.map((id) => {
        if (id === "gap") return <div key={id} data-nav={id} className="nav-gap" />;
        const Icon = ICONS[id];
        return (
          <button
            key={id}
            type="button"
            data-nav={id}
            className={dragging === id ? "nav-item nav-dragged" : "nav-item"}
            aria-current={page === id ? "page" : undefined}
            aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
            onPointerDown={(e) => press(e, id)}
            onKeyDown={(e) => step(e, id)}
            onClick={(e) => {
              // Das Loslassen nach dem Ziehen ist kein Klick. `detail` ist 0 bei der Tastatur.
              if (moved.current && e.detail > 0) return;
              go(id);
            }}
          >
            <Icon size={18} aria-hidden />
            {t(`nav.${id}`)}
          </button>
        );
      })}
    </nav>
  );
}
