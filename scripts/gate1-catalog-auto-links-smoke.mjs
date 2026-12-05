import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const app = await readFile(new URL("../app.js", import.meta.url), "utf8");
const modelCode = app.slice(app.indexOf("function guruCatalogDestinationV6("), app.indexOf("function guruCatalogIncomingV3("));
const workspace = {
  project: { catalogItemsV189: [{ id: "shared" }] },
  gates: [{ id: "gate-0", cards: [{ id: "card-7", megaMarketing: { platformV2: {
    relationsV1: { categoryIdsByProduct: { shared: ["gifts", "paint", "paint"] } },
  } } }] }],
};
const page = (id, url, overrides) => ({
  id, key: "categories:" + id, group: "categories", type: "Категории", url, ...overrides,
});
const sources = [
  page("gifts", "/gifts"),
  page("self-alias", "https://example.test/gifts/?utm_campaign=one"),
  page("different-host", "https://gallery.test/gifts"),
  page("case-sensitive", "/Gifts"),
  page("home", "/home"),
  page("table", "/table?use=table"),
  page("table-alias", "/table?utm_source=x&use=table#demo"),
  page("paint", "/paint"),
  page("different-query", "/table?use=seasonal"),
  page("missing", ""),
  page("order", "/order", { type: "На заказ" }),
  { key: "fixed:about", group: "fixed", type: "Страницы компании", url: "/about" },
  { key: "fixed:home", group: "fixed", type: "Страницы компании", url: "https://example.test/" },
].map((source, index) => ({ ...source, index }));
const { model, refs } = runInNewContext(modelCode + "\n({ model: guruCatalogLinksModelV6, refs: guruCatalogCollectionRefsV6 })", {
  URL, GURU_CATALOG_LINK_REFS_V3: "catalogRelatedPageRefsV3",
  GURU_CATALOG_LINK_EXCLUSIONS_V6: "catalogRelatedPageExclusionsV6",
  megaPlatformRelationDistinctIds: ids => [...new Set(ids || [])],
  isMegaMarketingCard: card => card.id === "card-7",
  guruCatalogPageSourcesV3: () => sources,
  guruPageLinkTargetV1: value => value || "",
  guruCatalogUrlPathV3(value) {
    if (!value) return "";
    const url = new URL(value, "https://example.test/");
    return (url.pathname.replace(/\/+$/, "") || "/") + url.search + url.hash;
  },
});
const saved = [
  { pageKey: "fixed:about" }, { pageKey: "fixed:about" }, { legacyIndex: 0 },
  { pageKey: "categories:gifts" }, { pageKey: "categories:removed" },
];
const row = { categoryId: "gifts", contextFields: { catalogRelatedPageRefsV3: saved } };
const keys = row => Array.from(refs(row, model(workspace)), ref => ref.pageKey);
const before = JSON.stringify([row, workspace]);
assert.deepEqual(keys(row), ["fixed:about", "categories:paint", "categories:different-host", "categories:case-sensitive",
  "categories:home", "categories:table", "categories:different-query"]);
assert.equal(JSON.stringify([row, workspace]), before);
const exclude = "catalogRelatedPageExclusionsV6";
row.contextFields[exclude] = ["categories:table"];
assert(!keys(row).includes("categories:table-alias"));
assert(keys(row).includes("categories:different-query"));
console.log("PASS automatic collection refs: product overlap, valid destinations, no self or URL duplicates, saved refs untouched");

if (process.env.GURU_CATALOG_AUTO_LINKS_BROWSER === "1") {
  const { browserTest } = await import("./gate1-legal-structure-smoke.mjs");
  await browserTest(async ({ run, evaluate, waitFor, query, article, pointerClick, openCard, openTab, closeTab }) => {
    const fixture = await run(() => {
      const names = ["Новогодние подарки 2027", "Для дома и уюта", "Сервировка и кухня", "Живопись и графика", "На заказ", "Дубль", "Без адреса"];
      const ids = names.map(name => guruV189CreateCategory(name, state).id);
      const paths = ["/gifts", "/home-and-cozy", "/table", "/paint", "/order", "/table/?utm_source=test", ""];
      ids.forEach((id, index) => megaPlatformSetUrl("categories", id, paths[index], state));
      megaPlatformUrlStore(state).onOrderCategoryId = ids[4];
      const products = guruV189CatalogItems(state);
      for (let index = 0; index < 7; index += 1) {
        const product = { id: "gifts-synthetic-" + index, name: "Товар " + (index + 1), continuum: "product" };
        products.push(product);
        megaPlatformSetProductCategoryIds(product.id, index ? [ids[0]] : [ids[0], ids[3]], state);
      }
      guruCategoryAuditRowsV491(state);
      const card = findCard("card-22");
      const saved = card.pageRows.find(row => row.categoryId === ids[0]);
      const fresh = card.pageRows.find(row => row.categoryId === ids[1]);
      saved.contextFields.catalogRelated = "Старая страница -> /old";
      saved.contextFields.catalogRelatedPageRefsV3 = [{ legacyIndex: 0 }, { pageKey: "categories:" + ids[2] }];
      fresh.contextFields.catalogRelated = "";
      fresh.contextFields.catalogRelatedPageRefsV3 = [];
      flashSaving();
      return { ids, savedId: saved.id, freshId: fresh.id,
        tableId: card.pageRows.find(row => row.categoryId === ids[2]).id };
    });
    const [gifts, home, table, paint, order, alias] = fixture.ids;
    const collection = id => article("card-22") + ` [data-guru-category-page-row-id-v495="${id}"]`;
    const pagination = id => collection(id) + " [data-guru-catalog-pagination-section-v3]";
    const read = async selector => run(selector => {
      const node = document.querySelector(selector);
      return { status: node.querySelector(".v22-section-status").textContent,
        keys: [...node.querySelectorAll("[data-guru-catalog-remove-page]")].map(button => button.dataset.guruCatalogRemovePage),
        links: [...node.querySelectorAll(".guru-catalog-site-link-v4")].map(item => item.textContent),
        approval: Boolean(node.querySelector("[data-guru-catalog-approve-v5]")),
        pagination: node.querySelector(".guru-catalog-pagination-v3 small")?.textContent,
        text: node.textContent };
    }, selector);
    const openCollection = async (categoryId, rowId) => {
      await run(categoryId => openAuditPageCard("card-22", { categoryId }), categoryId);
      const section = pagination(rowId);
      await waitFor(query(section));
      if (!await evaluate(query(section) + ".open")) await pointerClick(section + " > summary");
      return section;
    };

    await openCard("card-22", query(article("card-22")));
    let section = await openCollection(gifts, fixture.savedId);
    const main = await read(section);
    assert.equal(main.status, "Готово");
    assert.deepEqual(main.keys, [table, paint, home].map(id => "categories:" + id));
    assert.match(main.text, /Связанные страницы: 3/);
    assert.match(main.pagination, /Товары 1-7 из 7 · пагинация не нужна/);
    assert(!main.approval);
    assert.doesNotMatch(main.text, /не сопоставлено|Страница недоступна/);
    const fresh = await read(await openCollection(home, fixture.freshId));
    assert(fresh.keys.includes("categories:" + gifts));
    assert.equal(fresh.status, "Готово");

    const tableSection = await openCollection(table, fixture.tableId);
    const incoming = tableSection + " .guru-catalog-incoming-v3";
    assert.match(await evaluate(query(incoming) + ".textContent"), /Новогодние подарки 2027/);
    section = await openCollection(gifts, fixture.savedId);
    await pointerClick(section + ` [data-guru-catalog-remove-page="categories:${table}"]`);
    assert.doesNotMatch(await evaluate(query(incoming) + ".textContent"), /Новогодние подарки 2027/);
    const after = await read(section);
    assert(!after.keys.includes("categories:" + table));
    assert(!after.keys.includes("categories:" + alias));
    assert.equal(after.status, "Готово");
    await pointerClick(section + ' [data-guru-catalog-picker-open-v4="add"]');
    const choices = await run(selector => [...document.querySelectorAll(selector + " [data-guru-catalog-pick-v4]")]
      .map(button => button.dataset.guruCatalogPickV4), section);
    assert(choices.includes("categories:" + table));
    assert(!choices.includes("categories:" + gifts) && !choices.includes("categories:" + paint));
    await pointerClick(section + ` [data-guru-catalog-pick-v4="categories:${table}"]`);
    await pointerClick(section + " [data-guru-catalog-confirm-v4]");
    assert((await read(section)).keys.includes("categories:" + table));
    await pointerClick(section + ` [data-guru-catalog-remove-page="categories:${table}"]`);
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
    section = await openCollection(gifts, fixture.savedId);
    assert.deepEqual((await read(section)).keys, [paint, home].map(id => "categories:" + id));
    assert.deepEqual(await run(gifts => {
      const ctx = findCard("card-22").pageRows.find(row => row.categoryId === gifts).contextFields;
      return [ctx.catalogRelated, ctx.catalogRelatedPageRefsV3, ctx.catalogRelatedPageExclusionsV6];
    }, gifts), ["Старая страница -> /old", [{ legacyIndex: 0 }], ["categories:" + table]]);

    await run((paint, order) => {
      guruV185Registry(state).find(category => category.id === paint).name = "Новое название живописи";
      megaPlatformSetUrl("categories", paint, "/new-paint", state);
      megaPlatformUrlStore(state).onOrderCategoryId = order;
      return true;
    }, paint, order);
    section = await openCollection(gifts, fixture.savedId);
    const updated = await read(section);
    assert.match(updated.text, /Новое название живописи/);
    assert.match(updated.text, /\/new-paint/);
    assert(!updated.keys.includes("categories:" + order));
    assert.deepEqual(await evaluate("legalAuditErrors"), []);
    console.log("PASS browser automatic collections: fresh and legacy data, source updates, manual exclusions and durable reopen");
  });
}
