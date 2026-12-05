import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const app = await readFile(new URL("../app.js", import.meta.url), "utf8");
const urls = app.slice(app.indexOf("function guruPageLinkTargetV1("), app.indexOf("/* Один источник страниц для перелинковки"));
const readiness = app.slice(app.indexOf("function guruCategoryProductsAssessmentV6("), app.indexOf("function guruCategoryProductReadinessHtmlV6("));
const { assess, reasons } = runInNewContext(urls + readiness + "\n({ assess: guruCategoryProductsAssessmentV6, reasons: guruCategoryProductReasonsV6 })", {
  URL, CSS: { escape: value => value }, guruV185Text: value => String(value ?? "").trim(),
});
const complete = { id: "first", name: "Готовый товар", description: "Проверенное описание", url: "valid-slug" };
const missing = { id: "second", name: "Портрет Маша", description: " ", url: " " };
const invalid = { id: "third", name: "Другой товар", description: "Есть описание", url: "https://example.com/product" };
assert.equal(assess([]).status, "not_started");
assert.equal(assess([complete]).status, "ready");
const assessment = assess([complete, missing, invalid]);
assert.equal(assessment.status, "in_progress");
assert.deepEqual(Array.from(reasons({ id: "row", categoryId: "category" }, assessment), item => [item.reason, item.targetId || item.productUrlId]), [
  ["«Портрет Маша»: нет описания.", "catalog-description-row:second"],
  ["«Портрет Маша»: не указан URL.", "second"],
  ["«Другой товар»: указан некорректный URL.", "third"],
]);
console.log("PASS product list readiness: specific actions, valid slug, optional image and no legacy ghost products");

if (process.env.GURU_CATEGORY_PRODUCT_READINESS_BROWSER === "1") {
  const { browserTest } = await import("./gate1-legal-structure-smoke.mjs");
  await browserTest(async ({ run, evaluate, waitFor, query, article, click, pointerClick, openTab, closeTab }) => {
    const fixture = await run(() => {
      const collection = guruV189CreateCategory("Новогодние подарки", state);
      const empty = guruV189CreateCategory("Пустая коллекция", state);
      const products = guruV189CatalogItems(state);
      for (const [id, name] of [["ready-gift", "Готовый подарок"], ["portrait", "Портрет Маша"]]) {
        products.push({ id, name, continuum: "product" });
        megaPlatformSetProductCategoryIds(id, [collection.id], state);
      }
      const now = new Date().toISOString();
      (state.project.gate0ScopedValuesV194 ||= []).push({
        id: "ready-gift-approved", project_id: activeProjectId, scope: "product", product_id: "ready-gift",
        field: "product_description", value: "Утверждённое описание подарка", confirmation_status: "confirmed",
        source: { type: "manual" }, created_at: now, updated_at: now,
      });
      megaPlatformSetUrl("categories", collection.id, "/gifts", state);
      megaPlatformSetUrl("products", "ready-gift", "gift-slug", state);
      guruCategoryAuditRowsV491(state);
      const card = findCard("card-22");
      const row = card.pageRows.find(row => row.categoryId === collection.id);
      const emptyRow = card.pageRows.find(row => row.categoryId === empty.id);
      row.contextFields.catalogProductCardsV516 = { "ready-gift": { description: "  " } };
      emptyRow.contextFields.catalogCards = "Старая запись без товара";
      emptyRow.contextFields.catalogFilters = "Раньше был список";
      flashSaving();
      return { categoryId: collection.id, rowId: row.id, emptyId: empty.id, emptyRowId: emptyRow.id };
    });
    const details = rowId => article("card-22") + ` [data-guru-category-page-row-id-v495="${rowId}"] [data-v22-site-section="catalog_filters"]`;
    const open = async (categoryId, rowId) => {
      await run(id => openAuditPageCard("card-22", { categoryId: id }), categoryId);
      const section = details(rowId);
      await waitFor(query(section));
      const content = `${query(section)}.closest("[data-guru-category-page-content-v495]")`;
      if (await evaluate(content + ".hidden"))
        await run(selector => document.querySelector(selector).closest("[data-guru-category-page-row-id-v495]")
          .querySelector("[data-guru-category-page-toggle-v495]").click(), section);
      await waitFor(content + ".hidden === false");
      if (!await evaluate(query(section) + ".open")) await click(section + " > summary");
      await waitFor(query(section) + ".open");
      return section;
    };
    const section = await open(fixture.categoryId, fixture.rowId);
    const badge = section + " > summary .v22-section-status";
    const panel = section + " [data-guru-category-products-readiness]";
    const descriptionLink = panel + " [data-guru-category-description-target]";
    const descriptionInput = section + ' [data-guru-category-card-product-v516="portrait"][data-guru-category-card-field-v516="description"]';
    const urlLink = panel + ' [data-guru-product-source-url="portrait"]';
    const urlInput = 'input[data-mega-url-group="products"][data-mega-url-id="portrait"]';
    const write = async (input, value, event) => run((selector, value, type) => {
      const node = document.querySelector(selector);
      node.value = value;
      node.dispatchEvent(new Event(type, { bubbles: true }));
      return true;
    }, input, value, event);

    assert.equal(await evaluate(query(badge) + ".textContent"), "В работе");
    assert.match(await evaluate(query(panel) + ".textContent"), /Портрет Маша.*нет описания.*Портрет Маша.*не указан URL/s);
    assert.doesNotMatch(await evaluate(query(panel) + ".textContent"), /Готовый подарок|Фото/);
    assert.match(await evaluate(query(section) + ".textContent"), /Утверждённое описание подарка/);
    await pointerClick(urlLink);
    await waitFor(query(urlInput) + " === document.activeElement");
    await write(urlInput, "/portrait", "change");
    await open(fixture.categoryId, fixture.rowId);
    assert.equal(await evaluate(query(urlLink) + " === null"), true);
    await pointerClick(descriptionLink);
    await waitFor(query(descriptionInput) + " === document.activeElement");
    assert.equal(await evaluate(query(descriptionInput) + ".closest('details').open"), true);
    await write(descriptionInput, "Ручное описание портрета", "input");
    assert.equal(await evaluate(query(badge) + ".textContent"), "Готово");
    assert.equal(await evaluate(query(panel) + ".hidden"), true);
    assert.equal(await evaluate(query(descriptionInput) + " === document.activeElement"), true);
    await write(descriptionInput, "", "input");
    assert.equal(await evaluate(query(badge) + ".textContent"), "В работе");
    assert.match(await evaluate(query(panel) + ".textContent"), /Портрет Маша.*нет описания/s);
    await write(descriptionInput, "Ручное описание портрета", "input");
    await write(descriptionInput, "Ручное описание портрета", "change");

    const empty = await open(fixture.emptyId, fixture.emptyRowId);
    assert.equal(await evaluate(query(empty + " > summary .v22-section-status") + ".textContent"), "Не начато");
    assert.match(await evaluate(query(empty + " [data-guru-category-products-readiness]") + ".textContent"), /нет товаров или услуг/);
    assert(await evaluate(query(empty + ' [data-g2-source-field="category-product"]')));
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
    await open(fixture.categoryId, fixture.rowId);
    assert.equal(await evaluate(query(badge) + ".textContent"), "Готово");
    assert.match(await evaluate(query(section) + ".textContent"), /Ручное описание портрета/);
    assert.equal(await evaluate(query(panel) + ".hidden"), true);
    assert.equal(await evaluate('megaPlatformUrl("products", "portrait", state)'), "/portrait");
    await run(categoryId => {
      const row = findCard("card-22").pageRows.find(row => row.categoryId === categoryId);
      row.contextFields.catalog_filters__mode = "not_needed";
      return true;
    }, fixture.categoryId);
    await open(fixture.categoryId, fixture.rowId);
    assert.equal(await evaluate(query(badge) + ".textContent"), "Не нужна");
    await write(descriptionInput, "", "input");
    assert.equal(await evaluate(query(badge) + ".textContent"), "Не нужна");
    assert.equal(await evaluate(query(panel) + ".hidden"), true);
    assert.deepEqual(await evaluate("legalAuditErrors"), []);
    console.log("PASS browser product list: exact field navigation, inherited description, immediate status and durable reopen");
  });
}
