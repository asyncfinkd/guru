import { describe, expect, it } from "vitest";

import { charCount, facts, firstOpen, joinFacts } from "./site-audit-view";

describe("Структура сайта — аудит · Главная «3 фактоида»", () => {
  it("splits three lines into three inputs", () => {
    expect(facts("")).toEqual(["", "", ""]);
    expect(facts("10 лет\n500 клиентов\n3 города")).toEqual(["10 лет", "500 клиентов", "3 города"]);
    expect(facts("одна строка")).toBeNull();
  });

  it("joins them back, empty when all are empty", () => {
    expect(joinFacts(["a", "", "c"])).toBe("a\n\nc");
    expect(joinFacts(["", " ", ""])).toBe("");
  });
});

describe("Структура сайта — аудит · view", () => {
  it("counts characters, not UTF-16 units", () => {
    expect(charCount("Пицца 🍕")).toBe(7);
  });

  it("opens the first section that is not ready", () => {
    expect(firstOpen(["ready", "in_progress", "not_started"])).toBe(1);
    expect(firstOpen(["ready"])).toBe(-1);
  });
});
