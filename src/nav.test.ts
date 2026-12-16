import { describe, expect, it } from "vitest";
import { moveItem, NAV_ORDER, navOrder } from "./nav";

describe("Reihenfolge der Navigation", () => {
  it("nimmt ohne brauchbaren Wert die übliche", () => {
    expect(navOrder(null)).toEqual(NAV_ORDER);
    expect(navOrder("kaputt")).toEqual(NAV_ORDER);
  });

  it("behält die eigene und ergänzt fehlende Seiten", () => {
    const own = [...NAV_ORDER].reverse();
    expect(navOrder(own)).toEqual(own);
    const old = ["weg", "video", "chat", "chat", "image", "gallery", "gap", "settings", "info"];
    expect(navOrder(old)).toEqual([
      "video",
      "chat",
      "image",
      "gallery",
      "prompts",
      "gap",
      "models",
      "settings",
      "info",
    ]);
  });

  it("verschiebt einen Eintrag, auch über die Lücke", () => {
    expect(moveItem(NAV_ORDER, "video", 0).slice(0, 3)).toEqual(["video", "chat", "image"]);
    expect(moveItem(NAV_ORDER, "chat", 5).slice(4, 7)).toEqual(["gap", "chat", "models"]);
    expect(moveItem(NAV_ORDER, "video", 2)).toBe(NAV_ORDER);
    expect(moveItem(NAV_ORDER, "chat", -1)).toBe(NAV_ORDER);
  });
});
