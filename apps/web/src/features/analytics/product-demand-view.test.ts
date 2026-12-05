import { describe, expect, it } from "vitest";

import { DEFAULT_SORT, exportFileName, nextSort, sortPhrases, visiblePhrases } from "./product-demand-view";

const p = (key: string, q: string, bucket = "pending", relevance: "high" | "low" | null = null) => ({
  key,
  values: ["", q, "", "", "", ""],
  bucket,
  relevance,
});

describe("Семантика и спрос · Продукт/Услуга", () => {
  it("sorts by a column, empty last, stable ties", () => {
    const rows = [p("a", ""), p("b", "5"), p("c", "1 000"), p("d", "5")];
    expect(sortPhrases(rows, DEFAULT_SORT).map((r) => r.key)).toEqual(["c", "b", "d", "a"]);
    expect(sortPhrases(rows, { field: "query_count", direction: "asc" }).map((r) => r.key)).toEqual(["b", "d", "c", "a"]);
    const rated = [p("a", "", "pending", "low"), p("b", ""), p("c", "", "pending", "high")];
    expect(sortPhrases(rated, { field: "relevance", direction: "desc" }).map((r) => r.key)).toEqual(["c", "a", "b"]);
    expect(nextSort(DEFAULT_SORT, "query_count")).toEqual({ field: "query_count", direction: "asc" });
    expect(nextSort({ field: "query_count", direction: "asc" }, "query_count")).toEqual(DEFAULT_SORT);
    expect(nextSort(DEFAULT_SORT, "bid")).toEqual({ field: "bid", direction: "desc" });
  });

  it("filters by tab and search", () => {
    const rows = [p("пицца москва", "1", "primary"), p("пицца на дом", "1", "company"), p("суши", "1", "additional:x")];
    expect(visiblePhrases(rows, "outside", "").map((r) => r.key)).toEqual(["пицца на дом"]);
    expect(visiblePhrases(rows, "all", " Пицца ").length).toBe(2);
    expect(visiblePhrases(rows, "additional:x", "").map((r) => r.key)).toEqual(["суши"]);
  });

  it("names the export", () => {
    expect(exportFileName("Маргарита XL", "id", "all")).toBe("keyword-foundation-final-маргарита-xl.csv");
    expect(exportFileName("Маргарита", "id", "outside")).toBe("keyword-foundation-final-маргарита-outside-jtbd.csv");
    expect(exportFileName("Маргарита", "id", "primary")).toBe("keyword-foundation-final-маргарита-маргарита-primary-jtbd.csv");
    expect(exportFileName("!!", "id", "additional:0123456789abcdef")).toBe(
      "keyword-foundation-final-id-product-additional-jtbd-89abcdef.csv",
    );
  });
});
