import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { bytes, count } from "./format";
import { errorText, has, t, toError } from "./i18n";

function rustSources(): string {
  return readdirSync("src-tauri/src", { recursive: true, encoding: "utf8" })
    .filter((f) => f.endsWith(".rs"))
    .map((f) => readFileSync(`src-tauri/src/${f}`, "utf8"))
    .join("\n");
}

describe("Texte", () => {
  it("übersetzt jeden Fehlercode aus dem Rust-Kern", () => {
    const codes = [...rustSources().matchAll(/(?:AppError|Self)::new\(\s*"(\w+)"/g)].map(
      (m) => m[1],
    );
    expect(codes.length).toBeGreaterThan(10);
    expect(codes.filter((c) => !has(`error.${c}`))).toEqual([]);
  });

  it("setzt Werte ein und zeigt unbekannte Schlüssel an", () => {
    expect(t("chat.speed", { speed: 5 })).toBe("5 Token/s");
    expect(t("gibt.es.nicht")).toBe("gibt.es.nicht");
  });

  it("macht aus jedem Fehler eine lesbare Meldung", () => {
    expect(errorText(toError("kaputt"))).toBe(t("error.unknown"));
    expect(errorText({ code: "no_engine", detail: "" })).toBe(t("error.no_engine"));
  });
});

it("formatiert Größen", () => {
  expect(bytes(12 * 1024 ** 3)).toBe("12 GB");
  expect(bytes(1.5 * 1024 ** 2)).toBe("1,5 MB");
  expect(count(7_200_000_000)).toBe("7,2 Mrd.");
});
