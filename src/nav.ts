import type { Page } from "./state";

/** `gap` ist der freie Platz zwischen den oberen und den unteren Einträgen. */
export type NavItem = Page | "gap";

export const NAV_ORDER: NavItem[] = [
  "chat",
  "image",
  "video",
  "gallery",
  "prompts",
  "gap",
  "models",
  "info",
  "settings",
];

/** Gespeicherte Reihenfolge. Neue Seiten kommen hinter ihren üblichen Vorgänger, alte fallen weg. */
export function navOrder(saved: unknown): NavItem[] {
  const list = Array.isArray(saved) ? saved : [];
  const order = NAV_ORDER.filter((id) => list.includes(id)).sort(
    (a, b) => list.indexOf(a) - list.indexOf(b),
  );
  NAV_ORDER.forEach((id, i) => {
    const before = NAV_ORDER[i - 1];
    if (!order.includes(id)) order.splice(before ? order.indexOf(before) + 1 : 0, 0, id);
  });
  return order;
}

/** Setzt einen Eintrag an die Stelle `index`, gezählt ohne ihn selbst. */
export function moveItem(order: NavItem[], id: NavItem, index: number): NavItem[] {
  const rest = order.filter((other) => other !== id);
  rest.splice(Math.max(0, index), 0, id);
  return rest.every((item, i) => item === order[i]) ? order : rest;
}
