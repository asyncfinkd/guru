import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const [source, order] = await Promise.all([
  readFile(new URL("../gpt-fill.js", import.meta.url), "utf8"),
  readFile(new URL("../gate-order.js", import.meta.url), "utf8"),
]);
const find = runInNewContext(order + source.slice(source.indexOf("function guruAiFieldBlockedGateV1("),
  source.indexOf("function guruAiFieldSelectProductV1(")) + "\nguruAiFieldBlockedGateV1");
const gates = [5, 3, 0, 2, 4, 1].map(index => ({ id: "gate-" + index }));
const complete = { total: 2, done: 2 };
const incomplete = { total: 3, done: 2 };
assert.equal(find(gates, "gate-1", () => incomplete), "gate-0");
assert.equal(find(gates, "gate-1", () => complete), "");
assert.equal(find(gates, "gate-4", gate => gate.id === "gate-2" ? incomplete : complete), "gate-2");
assert.equal(find(gates, "gate-4", gate => gate.id === "gate-3" ? incomplete : complete), "");
assert.equal(find(gates, "gate-3", gate => gate.id === "gate-5" ? incomplete : complete), "gate-5");
assert.equal(find(gates.filter(gate => gate.id !== "gate-4"), "gate-5", () => complete), "gate-4");
assert.equal(find(gates, "gate-4", gate => gate.id === "gate-1" ? { total: 0, done: 0 } : complete), "gate-1");
console.log("PASS common gate order and empty readiness");

if (process.env.GURU_CATEGORY_AI_FILL_BROWSER === "1") {
  const { browserTest } = await import("./gate1-legal-structure-smoke.mjs");
  await browserTest(async ({ run, evaluate, waitFor, query, article, click, openTab, closeTab }) => {
    const fixture = await run(() => {
      const nativeFetch = window.fetch.bind(window);
      window.categoryAiCalls = [];
      window.fetch = (resource, init) => {
        if (String(resource) !== "/__guru-gpt-fill" || init?.method !== "POST") return nativeFetch(resource, init);
        const body = JSON.parse(init.body);
        if (body.cancel_job) return Promise.resolve(Response.json({ cancelled: true }));
        if (body.mode !== "product_card" || body.phase !== "draft") throw Error("Unexpected request");
        categoryAiCalls.push(body);
        return new Promise(resolve => {
          window.releaseCategoryAi = (grounded = true) => {
            delete window.releaseCategoryAi;
            const [field] = body.targets;
            resolve(Response.json({ ok: true, mode: body.mode, draft: true, fields: [{
              id: field.id, value: "Акварельный портрет для личного подарка.", needs_confirmation: !grounded,
              quality: { passed: Boolean(grounded) }, evidence: grounded ? [{
                source_id: grounded === "draft-source" ? "strategy.product" : "verified.product.confirmed", quote: "Акварельный портрет",
              }] : [],
              missing: grounded ? [] : ["Подтвердите материал товара"],
            }] }));
          };
        });
      };
      const category = guruV189CreateCategory("Подарки", state);
      const items = guruV189CatalogItems(state);
      for (const [id, name] of [["portrait", "Портрет"], ["painting", "Картина"]]) {
        items.push({ id, name, continuum: "product" });
        megaPlatformSetProductCategoryIds(id, [category.id], state);
      }
      const stamp = new Date().toISOString();
      (state.project.gate0ScopedValuesV194 ||= []).push(
        ...["portrait", "painting"].map(id => ({
          id: id + "-usp", project_id: activeProjectId, scope: "product", product_id: id, field: "usp",
          value: "Акварельный портрет", confirmation_status: "confirmed", source: { type: "manual" },
          created_at: stamp, updated_at: stamp,
        })),
        { id: "draft-claim", project_id: activeProjectId, scope: "product", product_id: "portrait", field: "offers",
          value: "Неподтверждённая скидка 90%", confirmation_status: "draft", source: { type: "manual" },
          created_at: stamp, updated_at: stamp },
      );
      guruAiStore(true).facts = [
        { question: "Факт о компании", answer: "Общая акция компании", product_id: "" },
        { question: "Факт о другом товаре", answer: "Рама другого товара", product_id: "painting" },
      ];
      megaPlatformSetUrl("categories", category.id, "/gifts", state);
      guruCategoryAuditRowsV491(state);
      flashSaving();
      return { categoryId: category.id };
    });
    async function show() {
      await run(id => openAuditPageCard("card-22", { categoryId: id, focus: '[data-v22-site-section="catalog_filters"]' }), fixture.categoryId);
      await waitFor(query(article("card-22") + " [data-guru-ai-field]"));
    }
    const dialog = "dialog[data-guru-ai-field-dialog]";
    const open = productId => click(`[data-guru-ai-field="category-description"][data-guru-ai-product="${productId}"]`);
    const action = name => `${dialog} [data-guru-ai-field-action="${name}"]`;
    const draft = dialog + " [data-guru-ai-field-draft]";
    const stored = productId => run((categoryId, productId) => findCard("card-22").pageRows.find(row => row.categoryId === categoryId)
      .contextFields.catalogProductCardsV516?.[productId]?.description || "", fixture.categoryId, productId);
    const release = async grounded => {
      await waitFor("typeof releaseCategoryAi === 'function'");
      await run(grounded => releaseCategoryAi(grounded), grounded);
    };
    await show();
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    await run(() => { window.gateBeforeCategoryAi = structuredClone(state.gates.find(gate => gate.id === "gate-0")); });
    const diffOutsideGate = () => run(() => {
      const diff = (before, after, at = "") => {
        if (JSON.stringify(before) === JSON.stringify(after)) return [];
        if (before && after && typeof before === "object" && typeof after === "object") {
          return [...new Set([...Object.keys(before), ...Object.keys(after)])]
            .flatMap(key => diff(before[key], after[key], at + "." + key));
        }
        return [at];
      };
      return diff(gateBeforeCategoryAi, state.gates.find(gate => gate.id === "gate-0"));
    });
    await open("portrait");
    await waitFor(query(action("test")));
    assert.equal(await evaluate(query(action("generate")) + " === null"), true);
    assert.match(await evaluate(query(dialog) + ".textContent"), /Gate 0/);
    assert.equal(await evaluate("categoryAiCalls.length"), 0);
    await click(action("test"));
    await release(false);
    await waitFor(query(dialog + " [role=alert]"));
    assert.match(await evaluate(query(dialog) + ".textContent"), /Подтвердите материал/);
    assert.equal(await evaluate(query(action("apply")) + " === null"), true);
    assert.equal(await stored("portrait"), "");

    await click(action("test"));
    await release("draft-source");
    await waitFor(query(dialog + " [role=alert]"));
    assert.equal(await evaluate(query(action("apply")) + " === null"), true);

    await click(action("test"));
    await release(true);
    await waitFor(query(draft));
    assert.equal(await stored("portrait"), "");
    assert.deepEqual(await diffOutsideGate(), []);
    const body = await evaluate("categoryAiCalls.at(-1)");
    assert.deepEqual(body.targets.map(target => target.id), ["category-product-description"]);
    assert.equal(body.product.id, "portrait");
    assert.match(body.instruction, /Котлер.*Джобс.*Юнг.*Бернейс/);
    assert.equal(body.fulfilment.sources[0].source, "verified.product.confirmed");
    assert.match(body.fulfilment.sources[0].value, /Акварельный портрет/);
    assert.doesNotMatch(JSON.stringify(body), /Неподтверждённая скидка|Общая акция компании|Рама другого товара/);
    await click(action("apply"));
    await waitFor(query(dialog) + " === null");
    assert.equal(await stored("portrait"), "Акварельный портрет для личного подарка.");
    assert.equal(await stored("painting"), "");
    assert.equal(await evaluate('megaPlatformUrl("products", "portrait", state)'), "");
    assert.deepEqual(await diffOutsideGate(), []);

    await run(() => {
      const prior = guruGateBlockStatuses;
      guruGateBlockStatuses = gate => gate.id === "gate-0" ? ["ready", "not_required"] : prior(gate);
    });
    await open("painting");
    await waitFor(query(action("generate")));
    assert.equal(await evaluate(query(action("test")) + " === null"), true);
    await click(action("generate"));
    await release(true);
    await waitFor(query(draft));
    await run(() => {
      const input = document.querySelector('[data-guru-category-card-product-v516="painting"][data-guru-category-card-field-v516="description"]');
      input.value = "Ручное описание";
      input.dispatchEvent(new Event("input", { bubbles: true }));
      input.dispatchEvent(new Event("change", { bubbles: true }));
    });
    await click(action("apply"));
    await waitFor(query(dialog + " [role=alert]"));
    assert.equal(await stored("painting"), "Ручное описание");
    await click(action("close"));
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    assert.deepEqual(await evaluate("legalAuditErrors"), []);

    closeTab();
    await openTab();
    assert.equal(await run(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      return await openProject("gate1-legal-synthetic");
    }), true);
    await run(() => guruNavigateToGate("gate-1", { immediate: true }));
    await waitFor(query(article("card-22")));
    assert.equal(await stored("portrait"), "Акварельный портрет для личного подарка.");
    assert.equal(await stored("painting"), "Ручное описание");
    assert.deepEqual(await evaluate("legalAuditErrors"), []);
    console.log("PASS browser field AI: blocked normal gate, explicit pilot, grounded draft and durable isolated apply");
  });
}
