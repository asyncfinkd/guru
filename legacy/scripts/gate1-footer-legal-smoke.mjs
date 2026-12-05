import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const app = await readFile(new URL("../app.js", import.meta.url), "utf8");
const legal = app.slice(app.indexOf("const GURU_LEGAL_YES_NO"), app.indexOf("function guruLegalPrivacyAuditRequired"));
const footerCode = app.slice(app.indexOf("function guruSiteChromeContactValueV499"), app.indexOf("function guruSiteChromeFooterV499("));
const footerId = "card-site-footer-v497";
const fixed = { delivery: "/delivery", contacts: "/contacts", offer: "/offer", returns: "/returns",
  privacy: "/privacy", data_consent: "/consent", user_agreement: "/rules" };
const year = new Intl.DateTimeFormat("ru-RU", { year: "numeric", timeZone: "Europe/Moscow" }).format(new Date());
const contactsFields = {
  contactsLegal: "ООО «Синтетика»\nИНН 1234567890; ОГРН 1234567890123",
  contactsAddress: "Москва, Тестовая улица, 1", contactsPhone: "+7 000 123-45-67", contactsEmail: "hello@example.test",
};
const sellerText = `© ${year} ООО «Синтетика». ИНН 1234567890, ОГРН 1234567890123, Москва, Тестовая улица, 1`;
const b2c = { legalAudienceV1: "b2c", legalSaleTypeV1: "shipped_goods", legalDistanceGoodsV1: true,
  legalProcessesPersonalDataV1: true, legalDataBasisV1: "contract", legalContractV1: "public",
  legalTrackingConsentV1: false, legalSiteFunctionsV1: "own_shop" };
const withConsent = { legalDataBasisV1: "consent", legalTrackingConsentV1: true,
  legalSiteFunctionsV1: "digital_platform", legalSiteRulesPlacementV1: "page" };
const b2b = { legalAudienceV1: "b2b", legalSaleTypeV1: "services", legalProcessesPersonalDataV1: false,
  legalTrackingConsentV1: false, legalContractV1: "individual", legalSiteFunctionsV1: "informational" };
const requiredLegal = ["legal:company_details", "legal:privacy", "legal:offer", "legal:returns"];
const consentLegal = [...requiredLegal, "legal:data_consent", "legal:cookie_policy", "legal:cookie_settings", "legal:user_agreement"];
const url = (group, key, workspace) => workspace.gates[0].cards[0].megaMarketing.platformV2.urlsV1[group][key] || "";
const fixture = (profile, fields = contactsFields) => ({
  gates: [
    { id: "gate-0", cards: [{ id: "card-7", megaMarketing: { platformV2: { ...profile, urlsV1: { fixed: { ...fixed } } } } }] },
    { id: "gate-1", cards: [
      { id: "card-27", pageRows: [{ contextFields: { ...fields } }] },
      ...["card-29", "card-37", "card-legal-offer", "card-legal-returns"].map(id => ({ id, siteAuditDecisionV631: "implemented" })),
      { id: "card-35" },
    ] },
  ],
});
const { proposal, status, seller, assessment, reasons } = runInNewContext(legal + footerCode + `
  ({ proposal: guruSiteChromeFooterProposalV499, status: guruSiteChromeStatusV497, seller: guruSiteChromeSellerV499,
     assessment: guruSiteChromeFooterAssessmentV499, reasons: guruFooterReasonsV499 })
`, {
  URL, isMegaMarketingCard: card => card.id === "card-7", GURU_LEGAL_CARD_TITLES: {},
  GURU_SITE_FOOTER_ID_V497: footerId, GURU_SITE_HEADER_ID_V497: "card-site-header-v497",
  GATE1_LEGAL_AUDIT_CARDS: { cookie_banner: "card-35" },
  guruSiteChromeCardsV497: workspace => workspace.gates[1].cards, pageStructureStatus: () => "not_started",
  megaPlatformUrl: url, cookieV130Docs: () => [{ name: "Политика cookie", url: "/cookie" }],
  cookieV130Plan: () => ({ approval: true, config: { text: { reopenLabel: "Настройки cookie" }, reopenUrl: "#cookie-settings" }, status: "ready" }),
  guruSiteChromeProposalV499: workspace => ["catalog", "on_order", "about", "blog", "contacts", "delivery"].map(key =>
    ({ key, name: key, status: "not_started", url: url("fixed", key, workspace) })),
});
const legalKeys = groups => Array.from(groups[2].entries, entry => entry.key);
const get = (groups, key) => groups.flatMap(group => group.entries).find(entry => entry.key === key);
const a = fixture(b2c);
const b = fixture({ ...b2c, ...withConsent });
const c = fixture({ ...b2c, ...b2b });
const d = fixture(b2c, {});
assert.deepEqual(legalKeys(proposal({}, a)), requiredLegal);
assert.deepEqual(legalKeys(proposal({}, b)), consentLegal);
assert.deepEqual(Array.from(proposal({}, a)[1].entries, row => [row.key, row.optional]), [["delivery", false]]);
const separate = fixture(b2c);
separate.gates[0].cards[0].megaMarketing.platformV2.urlsV1.fixed.payment = "/payment";
assert.deepEqual(Array.from(proposal({}, separate)[1].entries, row => [row.key, row.optional]), [["delivery", false], ["payment", false]]);
separate.gates[0].cards[0].megaMarketing.platformV2.urlsV1.fixed.payment = "";
assert.deepEqual(Array.from(proposal({}, separate)[1].entries, row => [row.key, row.optional, row.complete]),
  [["delivery", false, true], ["payment", false, false]]);
const noDelivery = fixture({ ...b2c, legalSaleTypeV1: "goods" });
delete noDelivery.gates[0].cards[0].megaMarketing.platformV2.urlsV1.fixed.delivery;
assert.deepEqual(Array.from(proposal({}, noDelivery)[1].entries, row => [row.key, row.optional]), [["payment", false]]);
for (const key of ["legal:company_details", "legal:seller_line", "legal:data_consent", "legal:cookie_policy", "legal:cookie_settings"])
  assert.equal(get(proposal({}, c), key), undefined, key);
assert(get(proposal({}, c), "contacts").optional);
assert(get(proposal({}, c), "legal:offer").optional);
assert.equal(get(proposal({}, a), "legal:seller_line").copyText, sellerText);
assert.equal(get(proposal({}, a), "contacts").copyText, "+7 000 123-45-67 · hello@example.test");
for (const key of ["contacts", "legal:seller_line"]) {
  assert(get(proposal({}, d), key).missingData);
  assert.equal(get(proposal({}, d), key).copyText, "");
}
const partial = seller({ legal: "ИНН 123456789012, ОГРНИП 123456789012345", address: "—" });
assert.equal(partial.text, "ИНН 123456789012, ОГРНИП 123456789012345");
assert.equal(partial.complete, false);
const individual = seller({ legal: "Реквизиты: ФИО ИП: Иванов Иван Иванович (ИНН: 123456789012, ОГРНИП №123456789012345)", address: "Москва" });
assert.equal(individual.text, `© ${year} Иванов Иван Иванович. ИНН 123456789012, ОГРНИП 123456789012345, Москва`);
assert(individual.complete);
const reversed = seller({ legal: "ИНН 123456789012\nОГРНИП 123456789012345\nФИО ИП: Иванов Иван Иванович", address: "Москва" });
assert.equal(reversed.text, individual.text);
assert(reversed.complete);
const blankName = seller({ legal: "Наименование: …\nИНН 1234567890\nОГРН 1234567890123", address: "..." });
assert.equal(blankName.text, "ИНН 1234567890, ОГРН 1234567890123");
assert.equal(blankName.complete, false);
const blankContacts = get(proposal({}, fixture(b2c, { contactsPhone: "—", contactsEmail: "нет данных" })), "contacts");
assert(blankContacts.missingData);
assert.equal(blankContacts.copyText, "");
const saved = { offerStatus: "ready", returnStatus: "ready", contactSocial: "Старая заметка", footerChecksV499: {} };
const card = { id: footerId, siteChromeV497: saved, siteAuditDecisionV631: "implemented" };
const unresolved = fixture(b2c);
delete unresolved.gates[0].cards[0].megaMarketing.platformV2.legalProcessesPersonalDataV1;
const choices = [["", "not_started"], ["legacy", "not_started"], ["implemented", "ready"], ["excluded", "not_required"]];
for (const workspace of [a, b, c, d, unresolved]) {
  const incomplete = { ...saved, footerChecksV499: { catalog: true } };
  const complete = { ...saved, footerChecksV499: Object.fromEntries(
    proposal(saved, workspace).flatMap(group => group.entries).flatMap(row => [row, ...(row.children || [])])
      .filter(row => !row.optional).map(row => [row.key, true])) };
  for (const siteChromeV497 of [saved, incomplete, complete]) {
    for (const [siteAuditDecisionV631, expected] of choices) {
      assert.equal(status({ ...card, status: "in_progress", siteAuditDecisionV631, siteChromeV497 }, workspace), expected);
    }
  }
}
for (const row of proposal(saved, a).flatMap(group => group.entries).filter(row => !row.optional))
  saved.footerChecksV499[row.key] = true;
const missingData = reasons(assessment(card, d));
assert.deepEqual(Array.from(missingData, issue => issue.selector).sort(), [
  '[data-page-context-key="contactsAddress"]', '[data-page-context-key="contactsEmail"]',
  '[data-page-context-key="contactsLegal"]', '[data-page-context-key="contactsPhone"]',
].sort());
assert(reasons(assessment(card, unresolved)).some(issue => issue.questionKey === "legalProcessesPersonalDataV1"));
assert.deepEqual(Array.from(reasons(assessment(card, a))), []);
const before = JSON.stringify([card, a, b, c, d]);
for (const workspace of [a, b, c, d]) { proposal(saved, workspace); status(card, workspace); }
assert.equal(JSON.stringify([card, a, b, c, d]), before);
console.log("PASS footer requirements, order, seller data and readiness in four synthetic profiles; no writes");

const decisionsCode = await readFile(new URL("../gate1-site-audit-decisions.js", import.meta.url), "utf8");
const decisions = runInNewContext(decisionsCode + "\n({ recalculateStatusForCard, cardUserFieldsHtml })", {
  state: a, GURU_SITE_FOOTER_ID_V497: footerId, GATE1_LEGAL_AUDIT_CARDS: {},
  GURU_LEGAL_ROWS: [], document: { addEventListener() {} },
  recalculateStatusForCard(card, workspace) { card.status = status(card, workspace); },
  cardUserFieldsHtml: () => "<section>Предложение для проекта</section>",
  escapeAttr: value => value, g1CardStatusLabel() {}, getSectionStatus() {}, getSectionProgressText() {}, g1PointUpdateBadge() {},
});
for (const [decision, workspace, expected] of [
  ["", d, "not_started"],
  ["implemented", d, "ready"],
  ["implemented", a, "ready"],
  ["excluded", a, "not_required"],
  ["", a, "not_started"],
]) {
  const fixture = { ...card, siteAuditDecisionV631: decision };
  decisions.recalculateStatusForCard(fixture, workspace);
  assert.equal(fixture.status, expected);
  const markup = decisions.cardUserFieldsHtml(fixture);
  assert.equal((markup.match(/data-g1-site-audit-decision-v631=/g) || []).length, 2);
  assert(markup.indexOf("Не учитывать") > markup.indexOf("Предложение для проекта"));
  if (decision) assert.match(markup, new RegExp(`data-g1-site-audit-decision-v631="${decision}" checked`));
}
assert.equal(JSON.stringify([card, a, b, c, d]), before, "manual status never alters footer checks or project data");
const editorSource = await readFile(new URL("../site-block-editor.js", import.meta.url), "utf8");
const footerTemplate = runInNewContext(
  editorSource.slice(editorSource.indexOf("const GATE1_LEGAL_CONTENT"), editorSource.indexOf("function guruGate1LegalSourcesHtml")) +
  '\nguruGate1LegalSections({ id: "card-site-footer-v497" }, { sections: [] })',
  { GATE1_LEGAL_EDITOR: { footer: {} }, guruGate1LegalKind: () => "footer", ctxField: key => ({ key }) },
);
assert.deepEqual(Array.from(footerTemplate.flatMap(section => section.fields), field => field.key), ["legal_footer_intro"]);
console.log("PASS footer audit control placement, explicit decision and canonical section names");

if (process.env.GURU_FOOTER_LEGAL_BROWSER === "1") {
  const { browserTest } = await import("./gate1-legal-structure-smoke.mjs");
  await browserTest(async ({ run, evaluate, waitFor, query, article, pointerClick, openCard, openTab, setViewport, closeTab }) => {
    await setViewport(1920, 1000);
    const root = article(footerId);
    const guide = root + " .guru-footer-guide-v499";
    const box = key => guide + ` [data-guru-header-check="${key}"]`;
    const row = key => guide + ` li:has(> div > [data-guru-header-check="${key}"])`;
    const selector = key => query(box(key));
    const details = key => query(row(key));
    const controls = root + " [data-g1-site-audit-decisions-v631]";
    const control = choice => controls + ` [data-g1-site-audit-decision-v631="${choice}"]`;
    const auditReason = guide + " [data-footer-audit-checks]";
    const follow = async (link, target) => {
      await pointerClick(link);
      await waitFor(`${query(target)} === document.activeElement`);
    };
    const openContacts = guide + ' button[data-open-audit-page="card-27"]';
    const contactDisclosure = `.closest('[data-ui-keeper-key="footer-project-sources"]')`;
    const stateOf = () => evaluate(`findCard("${footerId}").status`);
    const assertDecision = async (choice, status, label) => {
      assert.equal(await stateOf(), status);
      assert.equal(await evaluate(query(root + " .status-pill") + ".textContent"), label);
      if (choice === "excluded") assert.equal(await evaluate(query(auditReason) + ".hidden"), true);
      for (const value of ["implemented", "excluded"])
        assert.equal(await evaluate(query(control(value)) + ".checked"), value === choice);
    };
    const setProfile = async (profile, fields, setup = false) => {
      await run((profile, fields, fixed, setup) => {
        const platform = findCard("card-7").megaMarketing.platformV2;
        Object.assign(platform, profile);
        if (setup) {
          for (const [key, path] of Object.entries(fixed)) megaPlatformSetUrl("fixed", key, "https://audit.example.test" + path, state);
          platform.extra = [...(platform.extra || []), { id: "footer-cookie-policy", name: "Политика cookie" }];
          megaPlatformSetUrl("custom", "footer-cookie-policy", "https://audit.example.test/cookie", state);
          const footer = findCard("card-site-footer-v497");
          footer.siteChromeV497 = { offerStatus: "ready", returnStatus: "ready", contactSocial: "Старая заметка",
            footerChecksV499: { catalog: true, "legal:privacy": true, social: true } };
          footer.siteAuditDecisionV631 = "implemented";
          findCard("card-37").siteAuditDecisionV631 = "implemented";
          const category = guruV189CreateCategory("Категория для аудита", state);
          window.footerReasonCategory = category.id;
          megaPlatformSetUrl("categories", category.id, "https://audit.example.test/category", state);
          guruCategoryAuditRowsV491(state);
        }
        const context = findCard("card-27").pageRows[0].contextFields;
        for (const key of ["contactsLegal", "contactsAddress", "contactsPhone", "contactsEmail"]) context[key] = fields[key] || "";
        if (profile.legalTrackingConsentV1) {
          const cookie = findCard("card-35");
          const cfg = (cookie.cookieV130.planV1 ||= {});
          const preview = cookieV130Plan(cookie);
          if (!preview.config) throw Error("Тестовой конфигурации T972 нет");
          cfg.widgetAlwaysV1 = "";
          for (const [key, value] of Object.entries(preview.config.text))
            cookie.pageRows[0].contextFields["legal_cookie_banner_" + key] = value || "Тест";
          cfg.categoriesV1 = { analytics: "yes" };
          cfg.approval = { key: cookieV130Plan(cookie).key, at: "2026-11-26T10:00:00Z" };
          const approved = cookieV130Plan(cookie);
          if (!approved.approval) throw Error(approved.reason);
        }
        g1RefreshLegalAuditReadiness(state);
        guruSiteChromeRefreshV497();
        gate1ScheduleDurablePersist();
        return true;
      }, profile, fields, fixed, setup);
      await openCard(footerId, query(guide));
    };

    await setProfile(b2c, contactsFields, true);
    await assertDecision("implemented", "ready", "Готово");
    assert.equal(await evaluate(query(auditReason) + ".hidden"), false);
    assert.match(await evaluate(query(auditReason) + ".textContent"), /Нет отметки.*поставьте отметку/s);
    const aboutBox = box("about");
    const aboutLink = auditReason + ' a[href="#footer-check-about"]';
    await follow(aboutLink, aboutBox);
    assert.equal(await evaluate(query(aboutBox) + ".checked"), false);
    await pointerClick(aboutBox);
    assert.equal(await evaluate(query(aboutLink) + " === null"), true);
    const categoryKey = "category:" + await evaluate("footerReasonCategory");
    const categoryRow = row(categoryKey);
    const categoryId = await evaluate("findCard('card-22').pageRows.find(row => row.categoryId === footerReasonCategory).id");
    const categoryTarget = article("card-22") + ` [data-guru-category-page-row-id-v495="${categoryId}"]`;
    assert.match(await evaluate(query(categoryRow) + ".textContent"), /Страница: в работе/);
    const categoryAction = categoryRow + " [data-footer-page-reasons] > p a";
    const categorySelector = await evaluate(query(categoryAction) + ".dataset.auditFocus");
    assert(categorySelector, "category reason has an audit section target");
    await pointerClick(categoryAction);
    await waitFor(`${query(categoryTarget + " " + categorySelector)}?.open`);
    assert.equal(await evaluate(query(categoryTarget) + ".querySelector('[data-guru-category-page-content-v495]').hidden"), false);
    await openCard(footerId, query(guide));
    assert.equal(await evaluate(`Boolean(${query(guide)}.compareDocumentPosition(${query(controls)}) & Node.DOCUMENT_POSITION_FOLLOWING)`), true);
    for (const element of [controls, control("implemented"), control("excluded"), openContacts])
      assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(element)}).length`), 1);
    assert.equal(await evaluate(query(openContacts) + contactDisclosure + ".open"), false);
    await pointerClick(control("implemented"));
    await assertDecision("", "not_started", "Не начато");
    await run(() => {
      const item = nowGuideDisplayedPath.find(item => item.id === "card-site-footer-v497");
      nowGuideSelect(item, nowGuideDisplayedPath);
      return true;
    });
    const nowMissing = "#nowGuide .now-guide-unassigned[open] .now-guide-missing";
    await waitFor(query(nowMissing + " a"));
    assert.equal(await evaluate(query("#nowGuide [data-now-status]") + ".textContent"), "Не начато");
    assert.match(await evaluate(query(nowMissing) + ".textContent"), /Решение по футеру не выбрано/);
    await follow(nowMissing + " a", control("implemented"));
    await pointerClick(control("implemented"));
    await assertDecision("implemented", "ready", "Готово");
    assert.match(await evaluate(query(guide + " .guru-footer-example-v499") + ".textContent"), /Реквизиты продавца.*Публичная оферта/s);
    assert.match(await evaluate(details("contacts") + ".textContent"), /\+7 000 123-45-67 · hello@example.test/);
    assert.equal(await evaluate(selector("legal:data_consent") + " === null"), true);
    const copy = row("legal:seller_line") + " .guru-header-proposal-note-v499 [data-guru-footer-copy]";
    await pointerClick(copy);
    assert.equal(await evaluate("footerClipboard.at(-1)"), sellerText);
    assert.equal(await evaluate(selector("legal:seller_line") + ".checked"), false);
    const required = await evaluate(`guruSiteChromeFooterProposalV499(findCard("${footerId}").siteChromeV497)
      .flatMap(group => group.entries).flatMap(entry => [entry, ...(entry.children || [])])
      .filter(entry => !entry.optional).map(entry => entry.key)`);
    for (const key of required) {
      if (!await evaluate(selector(key) + ".checked")) await pointerClick(box(key));
    }
    await assertDecision("implemented", "ready", "Готово");
    await run(() => {
      megaPlatformSetUrl("fixed", "privacy", "", state);
      guruSiteChromeRefreshV497();
      return true;
    });
    await assertDecision("implemented", "ready", "Готово");
    const url = 'input[data-mega-url-group="fixed"][data-mega-url-id="privacy"]';
    await follow(auditReason + ' a[data-g2-source-field="url"][data-g2-source-item="privacy"]', url);
    await run(selector => {
      const field = document.querySelector(selector);
      field.value = "https://audit.example.test/privacy";
      field.dispatchEvent(new Event("change", { bubbles: true }));
      return true;
    }, url);
    await openCard(footerId, query(guide));
    await assertDecision("implemented", "ready", "Готово");
    await setProfile({ ...b2c, legalProcessesPersonalDataV1: "" }, contactsFields);
    await assertDecision("implemented", "ready", "Готово");
    const answer = 'select[data-mega-legal-answer="legalProcessesPersonalDataV1"]';
    const questionLink = auditReason + ' a[data-g2-source-item="legalProcessesPersonalDataV1"]';
    await follow(questionLink, answer);
    await setProfile(b2c, contactsFields);
    await assertDecision("implemented", "ready", "Готово");
    const progress = '[data-g1-company-block-v299="site-structure-audit"] > .g1-section-header .g1-section-progress';
    const beforeExclusion = await evaluate(query(progress) + ".textContent");
    await pointerClick(control("excluded"));
    await assertDecision("excluded", "not_required", "Не учитывается");
    assert.notEqual(await evaluate(query(progress) + ".textContent"), beforeExclusion);
    assert.equal(await evaluate(selector("legal:seller_line") + ".checked"), true);
    await pointerClick(control("excluded"));
    await assertDecision("", "not_started", "Не начато");
    assert.notEqual(await evaluate(query(progress) + ".textContent"), beforeExclusion);
    await pointerClick(control("excluded"));
    await pointerClick(control("implemented"));
    await assertDecision("implemented", "ready", "Готово");
    assert.equal(await evaluate(query(progress) + ".textContent"), beforeExclusion);

    await setProfile({ ...b2c, ...withConsent }, contactsFields);
    const visible = await run(el => [...document.querySelectorAll(el + " .guru-footer-proposal-group-v499")]
      .find(group => group.querySelector("h5").textContent === "Юридическая информация")
      .querySelectorAll("[data-guru-header-check]").values().toArray().map(input => input.dataset.guruHeaderCheck), guide);
    assert.deepEqual(visible, consentLegal);
    await assertDecision("implemented", "ready", "Готово");
    await pointerClick(box("legal:data_consent"));
    assert.equal(await stateOf(), "ready", "checking a footer item leaves the manual decision in force");

    await setProfile({ ...b2c, ...b2b }, contactsFields);
    for (const key of ["legal:company_details", "legal:seller_line", "legal:data_consent", "legal:cookie_policy"])
      assert.equal(await evaluate(selector(key) + " === null"), true, key);

    await setProfile(b2c, {});
    assert.match(await evaluate(query(auditReason) + ".textContent"), /ИНН.*ОГРН.*Адрес продавца не указан/s);
    const contactsAddress = '[data-page-context-key="contactsAddress"]';
    await follow(auditReason + ' a[data-audit-focus*="contactsAddress"]', article("card-27") + " " + contactsAddress);
    await openCard(footerId, query(guide));
    for (const key of ["contacts", "legal:seller_line"]) {
      assert.match(await evaluate(details(key) + ".textContent"), /Не хватает данных/);
      assert.equal(await evaluate(details(key) + ".querySelector('.guru-header-proposal-note-v499')"), null);
    }
    await assertDecision("implemented", "ready", "Готово");
    assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(openContacts)}).length`), 1);
    assert.equal(await evaluate(query(openContacts) + contactDisclosure + " === null"), true);
    await waitFor("!_saveTimer && !guruWorkspaceSaveJobs.size && !guruWorkspaceIdbWrites.size");
    assert.deepEqual(await evaluate("legalAuditErrors"), []);
    closeTab();
    await openTab();
    assert.equal(await run(async () => {
      rememberAccessUnlocked(); setAccessState(true); bootstrapAppOnce();
      return await openProject("gate1-legal-synthetic");
    }), true);
    await run(() => guruNavigateToGate("gate-1", { immediate: true }));
    await waitFor(query(root));
    await openCard(footerId, query(guide));
    await assertDecision("implemented", "ready", "Готово");
    assert.deepEqual(await run(id => {
      const card = findCard(id);
      const { offerStatus, returnStatus, contactSocial, footerChecksV499: checks } = card.siteChromeV497;
      return [card.siteAuditDecisionV631, offerStatus, returnStatus, contactSocial,
        checks.catalog, checks["legal:privacy"], checks.social, checks["legal:seller_line"], checks["legal:data_consent"]];
    }, footerId), ["implemented", "ready", "ready", "Старая заметка", true, true, true, true, true]);
    assert.match(await evaluate(details("legal:seller_line") + ".textContent"), /Не хватает данных/);
    assert.equal(await evaluate(`document.querySelectorAll(${JSON.stringify(controls)}).length`), 1);
    assert.deepEqual(await evaluate("legalAuditErrors"), []);
    console.log("PASS browser footer: manual status, exact reasons, routes to checks, categories, Gate 0 and Contacts, four profiles, durable reopen");
  });
}
