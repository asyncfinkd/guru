/* Gate 1 product comparison: one aligned question table. Existing competitors
   and their v539 answers stay in the same product-scoped records. */
function g1ComparisonTableMigrateV540(entry) {
  g1CompetitorMigrateV539(entry);
  entry.archivedCompetitorsV540 = Array.isArray(entry.archivedCompetitorsV540)
    ? entry.archivedCompetitorsV540 : [];
  // v539 stored classified non-direct competitors outside the visible list.
  // Reuse each object and ID; retain the old array as a compatibility mirror.
  entry.candidatesV539.forEach((candidate, index) => {
    const existing = entry.competitors.find((row) => row.id === candidate.id);
    if (existing) entry.candidatesV539[index] = existing;
    else entry.competitors.push(candidate);
  });
  entry.competitors.forEach((competitor) => {
    if (typeof competitor.domain !== "string")
      competitor.domain = projectComparisonProductDomainV538(competitor.siteDomainV538 || "");
    if (!competitor.siteDomainV538 && competitor.domain)
      competitor.siteDomainV538 = projectComparisonProductDomainV538(competitor.domain);
    if (!competitor.visibilityByPhraseV540 || typeof competitor.visibilityByPhraseV540 !== "object")
      competitor.visibilityByPhraseV540 = {};
  });
  return entry;
}

function g1ComparisonDomainV540(competitor) {
  return projectComparisonProductDomainV538(competitor.domain || competitor.siteDomainV538 || "");
}

function g1ComparisonFieldV540(competitor, step, key, label, mode = "textarea") {
  const value = competitor.stepsV539?.[step]?.[key] || "";
  const attrs = `data-g1ct-field-v540="${escapeAttr(key)}" data-g1ct-step-v540="${step}" data-g1ct-competitor-v540="${escapeAttr(competitor.id)}"`;
  const control = mode === "date"
    ? `<input type="date" value="${escapeAttr(value)}" ${attrs}>`
    : mode === "price"
      ? `<input type="text" inputmode="decimal" value="${escapeAttr(value)}" ${attrs}>`
      : mode === "url"
        ? `<input type="url" value="${escapeAttr(value)}" ${attrs}>`
        : `<textarea rows="2" ${attrs}>${escapeHtml(value)}</textarea>`;
  return `<label class="g1ct-field-v540"><span>${escapeHtml(label)}</span>${control}</label>`;
}

function g1ComparisonFieldsV540(competitor, step, fields) {
  return `<div class="g1ct-fields-v540">${fields.map(([key, label, mode]) =>
    g1ComparisonFieldV540(competitor, step, key, label, mode)).join("")}</div>`;
}

function g1ComparisonChoiceV540(competitor, key, choices, selected) {
  return `<div class="g1ct-choices-v540" role="group">${choices.map(([value, label]) =>
    `<label><input type="radio" name="g1ct-${escapeAttr(competitor.id)}-${escapeAttr(key)}" value="${escapeAttr(value)}" data-g1ct-choice-v540="${escapeAttr(key)}" data-g1ct-competitor-v540="${escapeAttr(competitor.id)}" ${selected === value ? "checked" : ""}>${escapeHtml(label)}</label>`).join("")}</div>`;
}

function g1ComparisonOwnV540(value, target, empty = false) {
  if (empty) return '<span class="g1ct-muted-v540">—</span>';
  const text = String(value || "").trim();
  return text ? `<div class="g1ct-source-v540">${escapeHtml(text)}</div>`
    : `<div class="g1ct-missing-v540">Не заполнено в источнике${g1CompetitorSourceLinkV539(target)}</div>`;
}

function g1ComparisonOwnPartsV540(parts) {
  return `<div class="g1ct-own-parts-v540">${parts.map(([label, value, target]) =>
    `<div><b>${escapeHtml(label)}</b>${g1ComparisonOwnV540(value, target)}</div>`).join("")}</div>`;
}

function g1ComparisonQueriesV540(competitor, values, label = "Вставить в поиск") {
  const domain = g1ComparisonDomainV540(competitor);
  if (!domain) return '<p class="g1ct-muted-v540">Укажите домен конкурента</p>';
  return `<div class="g1ct-queries-v540"><small>${escapeHtml(label)}</small>${g1CompetitorCopyRowsV539(values.map((value) => value.replaceAll("<домен>", domain)))}</div>`;
}

function g1ComparisonPhraseChoicesV540(competitor, ctx) {
  const selected = new Set(competitor.foundPhraseKeysV539 || []);
  const visibleCount = ctx.phrases.ranked.filter((row) => selected.has(row.key)).length;
  if (!ctx.phrases.ranked.length) return '<span class="g1ct-muted-v540">Нет фраз с частотностью</span>';
  return `<details class="g1ct-phrase-picker-v540"><summary>Выбрать фразы · ${visibleCount}</summary><div>${ctx.phrases.ranked.map((row) =>
    `<label><input type="checkbox" value="${escapeAttr(row.key)}" data-g1ct-phrase-v540="${escapeAttr(competitor.id)}" ${selected.has(row.key) ? "checked" : ""}>${escapeHtml(row.value)}</label>`).join("")}</div></details>`;
}

function g1ComparisonPhrasesV540(ctx, count = 15, quoted = false) {
  const phrases = ctx.phrases.ranked.slice(0, count);
  if (!phrases.length) return `<div class="g1ct-missing-v540">${ctx.phrases.confirmed.length ? "Нет частотности у подтверждённых фраз" : "Нет подтверждённых фраз"}${g1CompetitorSourceLinkV539({ gateId: "gate-1", kind: "gate1-keywords", productId: ctx.product.id })}</div>`;
  const values = phrases.map((row) => quoted ? `"${row.value}"` : row.value);
  const note = quoted ? "" : `Регион: ${ctx.geography || `не указан в ${guruGateLabel("gate-0")}`} · ${ctx.phrases.source}${ctx.phrases.file ? ` · ${ctx.phrases.file}` : ""}${ctx.phrases.archived ? " · часть метрик из архива категории" : ""}`;
  return `<div class="g1ct-phrases-v540 ${phrases.length > 3 ? "is-long" : ""}" tabindex="0" aria-label="${phrases.length} фраз для поиска">${note ? `<small>${escapeHtml(note)}</small>` : ""}${phrases.map((row, index) =>
    `<div class="g1ct-phrase-v540"><code>${escapeHtml(values[index])}</code>${quoted ? "" : `<small>${escapeHtml(String(row.frequency))} запросов</small>`}<button type="button" class="small-btn" data-g1-competitor-copy-v539="${escapeAttr(values[index])}">Копировать</button></div>`).join("")}</div>`;
}

function g1ComparisonVisibilityV540(competitor, ctx) {
  const choices = [["organic", "Органика"], ["ads", "Реклама"], ["none", "Нет"]];
  const rows = ctx.phrases.ranked.slice(0, 3).map((row) => {
    const selected = competitor.visibilityByPhraseV540?.[row.key] || "";
    return `<div class="g1ct-visibility-row-v540"><code>${escapeHtml(row.value)}</code><div>${choices.map(([value, label]) =>
      `<label><input type="radio" name="g1ct-vis-${escapeAttr(competitor.id)}-${escapeAttr(row.key)}" value="${value}" data-g1ct-visibility-v540="${escapeAttr(competitor.id)}" data-g1ct-phrase-key-v540="${escapeAttr(row.key)}" ${selected === value ? "checked" : ""}>${label}</label>`).join("")}</div></div>`;
  }).join("");
  const old = [competitor.stepsV539?.[8]?.organicPhrases && `Органика: ${competitor.stepsV539[8].organicPhrases}`,
    competitor.stepsV539?.[8]?.adPhrases && `Реклама: ${competitor.stepsV539[8].adPhrases}`].filter(Boolean).join("\n");
  return `${rows || '<span class="g1ct-muted-v540">Нет подтверждённых фраз</span>'}${old ? `<small class="g1ct-legacy-v540">Сохранённые фразы: ${escapeHtml(old)}</small>` : ""}`;
}

function g1ComparisonRowsV540(ctx) {
  const productId = ctx.product.id;
  const snapshot = ctx.snapshot;
  const page = snapshot.page.row || {};
  const gate0 = (field) => ({ gateId: "gate-0", kind: "gate0-scoped", productId, field });
  const gate1Page = { gateId: "gate-1", kind: "gate1-page", cardId: snapshot.page.card?.id || "", rowId: page.id || "" };
  const gate4 = { gateId: "gate-4", productId };
  const f = (c, step, fields) => g1ComparisonFieldsV540(c, step, fields);
  const saved = (c, step, ...keys) => keys.some((key) => String(c.stepsV539?.[step]?.[key] || "").trim());
  const excludedChannels = new Set((g3Gate0Marketing().channels || []).flatMap((channel, index) =>
    ["not_needed", "not_required"].includes(guruCanonStatus(channel.status))
      ? [g4LaunchChannelKey(channel, index)] : []));
  const campaigns = (snapshot.campaigns || []).filter((row) =>
    row.source === `${guruGateLabel("gate-4")}` && !["not_needed", "not_required"].includes(guruCanonStatus(row.status)) &&
    !excludedChannels.has(row.channelKey))
    .map((row) => row.name).join("\n");
  const platformUrl = megaPlatformProductUrl(ctx.product, state);
  const ownUrl = platformUrl || page.url || "";
  const ownUrlTarget = platformUrl
    ? { gateId: "gate-0", kind: "gate0-landing", productId }
    : gate1Page;
  const query = (c, terms, label) => g1ComparisonQueriesV540(c, terms, label);
  return [
    { step: 1, title: "Поиск", question: "Какие фразы вставить в Яндекс?", own: () => g1ComparisonPhrasesV540(ctx), competitor: () => '<span class="g1ct-muted-v540">—</span>' },
    { step: 1, title: "Поиск", question: "По каким фразам найден?", own: () => '—', competitor: (c) => g1ComparisonPhraseChoicesV540(c, ctx), complete: (c) => ctx.phrases.ranked.some((row) => (c.foundPhraseKeysV539 || []).includes(row.key)) },
    { step: 1, title: "Поиск", question: "Сколько фраз совпало?", own: () => '—', competitor: (c) => `<strong>${ctx.phrases.ranked.filter((row) => (c.foundPhraseKeysV539 || []).includes(row.key)).length}</strong>` },
    { step: 1, title: "Поиск", question: "Где показан?", own: () => '—', competitor: (c) => g1ComparisonChoiceV540(c, "placement", [["organic", "Органика"], ["ads", "Реклама"], ["both", "Оба"]], c.organicV539 && c.adsV539 ? "both" : c.organicV539 ? "organic" : c.adsV539 ? "ads" : ""), complete: (c) => c.organicV539 || c.adsV539 },
    { step: 2, title: "Классификация", question: "Тот же JTBD, сегмент, цена и география?", own: () => g1ComparisonOwnPartsV540([["JTBD", snapshot.jtbd, gate0("jtbd")], ["Сегмент", snapshot.segment, gate0("segments")], ["Цена", ctx.price.raw && `${ctx.price.raw} ₽`, gate1Page], ["География", ctx.geography, { gateId: "gate-0" }]]), competitor: (c) => g1ComparisonChoiceV540(c, "sameMarket", [["yes", "Да"], ["no", "Нет"]], c.classificationV539?.sameMarket), complete: (c) => !!c.classificationV539?.sameMarket },
    { step: 2, title: "Классификация", question: "Тот же тип бизнеса?", own: () => g1ComparisonOwnV540(state.project?.niche || state.project?.type, { gateId: "gate-0" }), competitor: (c) => g1ComparisonChoiceV540(c, "sameBusiness", [["yes", "Да"], ["no", "Нет"]], c.classificationV539?.sameBusiness), complete: (c) => !!c.classificationV539?.sameBusiness },
    { step: 2, title: "Классификация", question: "Какой тип конкурента?", own: () => '—', competitor: (c) => `<strong>${escapeHtml(G1_COMPETITOR_TYPES_V539[g1CompetitorTypeV539(c)])}</strong>` },
    { step: 3, title: "Продукт", question: "Какой ближайший аналог?", own: () => g1ComparisonOwnPartsV540([["Название", ctx.product.name, { gateId: "gate-0", productId }], [platformUrl ? "URL · Платформа" : `URL · карточка ${guruGateLabel("gate-1")}`, ownUrl, ownUrlTarget]]), competitor: (c) => `${f(c, 3, [["analogName", "Название аналога"], ["analogUrl", "URL аналога", "url"]])}${query(c, [`site:<домен> ${ctx.mainWord}`, ctx.secondPhrase && `site:<домен> ${ctx.secondPhrase}`].filter(Boolean))}`, complete: (c) => saved(c, 3, "analogName", "analogUrl") },
    { step: 3, title: "Продукт", question: "Какие характеристики?", own: () => g1ComparisonOwnV540(snapshot.cardSummary, gate1Page), competitor: (c) => f(c, 3, [["characteristics", "Характеристики"]]), complete: (c) => saved(c, 3, "characteristics") },
    { step: 4, title: "Цена", question: "Сколько стоит?", own: () => g1ComparisonOwnV540(ctx.price.raw && `${ctx.price.raw} ₽`, gate1Page), competitor: (c) => f(c, 4, [["priceAnalog", "Цена аналога, ₽", "price"]]), complete: (c) => saved(c, 4, "priceAnalog") },
    { step: 4, title: "Цена", question: "Какой разброс цен?", own: () => '—', competitor: (c) => f(c, 4, [["priceMin", "Минимальная, ₽", "price"], ["priceMax", "Максимальная, ₽", "price"]]), complete: (c) => saved(c, 4, "priceMin", "priceMax") },
    { step: 4, title: "Цена", question: "Дешевле или дороже нас?", own: () => '—', competitor: (c) => `<strong>${escapeHtml(g1CompetitorPriceSegmentV539(c, ctx))}</strong>` },
    { step: 5, title: "JTBD и сегмент", question: "Какую задачу решает?", own: () => g1ComparisonOwnV540(snapshot.jtbd, gate0("jtbd")), competitor: (c) => f(c, 5, [["jtbdFunctional", "Функциональная"], ["jtbdSocial", "Социальная"], ["jtbdEmotional", "Эмоциональная"]]), complete: (c) => saved(c, 5, "jtbdFunctional", "jtbdSocial", "jtbdEmotional") },
    { step: 5, title: "JTBD и сегмент", question: "Для кого?", own: () => g1ComparisonOwnV540(snapshot.segment, gate0("segments")), competitor: (c) => f(c, 5, [["segment", "Сегмент"]]), complete: (c) => saved(c, 5, "segment") },
    { step: 6, title: "Позиционирование", question: "Как он себя называет одной фразой?", own: () => g1ComparisonOwnV540(snapshot.positioning, gate0("positioning")), competitor: (c) => `${f(c, 6, [["positioning", "Позиционирование"]])}${query(c, ["site:<домен>"])}`, complete: (c) => saved(c, 6, "positioning") },
    { step: 6, title: "Позиционирование", question: "Что написано в title и H1?", own: () => g1ComparisonOwnPartsV540([["title", page.title, gate1Page], ["H1", page.h1, gate1Page]]), competitor: (c) => `${f(c, 6, [["quote", "Цитата title / H1"]])}${query(c, ctx.mainWord ? [`title:${ctx.mainWord} site:<домен>`] : [])}`, complete: (c) => saved(c, 6, "quote") },
    { step: 7, title: "Паритет и отличия", question: "Что есть у обоих и обязательно для категории?", own: () => '—', competitor: (c) => f(c, 7, [["parity", "Паритет"]]), complete: (c) => saved(c, 7, "parity") },
    { step: 7, title: "Паритет и отличия", question: "Чем отличается?", own: () => g1ComparisonOwnPartsV540([["УТП", snapshot.usp, gate0("usp")], ["Доверие", snapshot.trust, gate1Page]]), competitor: (c) => f(c, 7, [["competitorDifferences", "Отличия конкурента"], ["ourDifferences", "Наши отличия"]]), complete: (c) => saved(c, 7, "competitorDifferences", "ourDifferences") },
    { step: 8, title: "Ключевые слова и реклама", question: "Показывается ли по нашим главным фразам?", own: () => g1ComparisonPhrasesV540(ctx, 3, true), competitor: (c) => g1ComparisonVisibilityV540(c, ctx), complete: (c) => Object.values(c.visibilityByPhraseV540 || {}).some(Boolean) || saved(c, 8, "organicPhrases", "adPhrases") },
    { step: 8, title: "Ключевые слова и реклама", question: "Что написано в его объявлениях?", own: () => '—', competitor: (c) => f(c, 8, [["adTexts", "Тексты"], ["offers", "Офферы"], ["triggers", "Триггеры"]]), complete: (c) => saved(c, 8, "adTexts", "offers", "triggers") },
    { step: 9, title: "Как продаёт", question: "Как устроены посадочная, CTA, каналы?", own: () => g1ComparisonOwnPartsV540([["Посадочная", snapshot.landing, gate1Page], ["CTA", snapshot.cta, gate1Page], [`Каналы ${guruGateLabel("gate-4")}`, campaigns, gate4]]), competitor: (c) => `${f(c, 9, [["landingStructure", "Посадочная"], ["cta", "CTA"], ["payment", "Оплата"], ["channels", "Каналы"], ["trafficSources", "Источники трафика"]])}${query(c, ["<домен>"], "Вставить в Similarweb")}`, complete: (c) => saved(c, 9, "landingStructure", "cta", "payment", "channels", "trafficSources") },
    { step: 10, title: "География и доставка", question: "Куда, за сколько и в какие сроки доставляет?", own: () => g1ComparisonOwnV540(ctx.geography, { gateId: "gate-0" }), competitor: (c) => `${f(c, 10, [["regions", "Регионы"], ["deliveryTime", "Сроки"], ["deliveryCost", "Стоимость"], ["pickup", "Самовывоз"]])}${query(c, ["site:<домен> доставка"])}`, complete: (c) => saved(c, 10, "regions", "deliveryTime", "deliveryCost", "pickup") },
    { step: 11, title: "Доверие", question: "Какой рейтинг и что пишут в отзывах?", own: () => '—', competitor: (c) => `${f(c, 11, [["rating", "Рейтинг"], ["reviewCount", "Число отзывов"], ["praise", "Похвалы"], ["complaints", "Жалобы"]])}${query(c, ["<домен> отзывы"])}`, complete: (c) => saved(c, 11, "rating", "reviewCount", "praise", "complaints") },
    { step: 12, title: "Вывод", question: "3 сильные и 3 слабые стороны?", own: () => '—', competitor: (c) => `${f(c, 12, [["strength1", "Сильная 1"], ["strength2", "Сильная 2"], ["strength3", "Сильная 3"], ["weakness1", "Слабая 1"], ["weakness2", "Слабая 2"], ["weakness3", "Слабая 3"]])}${c.stepsV539?.[12]?.legacySummary ? f(c, 12, [["legacySummary", "Перенесённый вывод"]]) : ""}`, complete: (c) => saved(c, 12, "strength1", "strength2", "strength3", "weakness1", "weakness2", "weakness3", "legacySummary") },
    { step: 12, title: "Вывод", question: "Что нам взять и чем отличаться?", own: () => '—', competitor: (c) => f(c, 12, [["takeaway", "Вывод для нас"]]), complete: (c) => saved(c, 12, "takeaway") },
    { step: 12, title: "Вывод", question: "Когда зафиксировано, где доказательства?", own: () => '—', competitor: (c) => f(c, 12, [["fixedDate", "Дата", "date"], ["evidence", "URL / скриншоты"]]), complete: (c) => saved(c, 12, "fixedDate", "evidence") },
  ];
}

function g1ComparisonTableStatusV540(entry, ctx) {
  const direct = entry.competitors.filter((row) => g1CompetitorTypeV539(row) === "direct");
  const questions = g1ComparisonRowsV540(ctx).filter((row) => row.complete);
  const total = direct.length * questions.length;
  const filled = direct.reduce((count, competitor) => count + questions.filter((row) => row.complete(competitor)).length, 0);
  return { status: !filled ? "not_started" : filled === total ? "ready" : "in_progress", filled, total };
}

function g1ComparisonTableHtmlV540(entry, ctx) {
  const rows = g1ComparisonRowsV540(ctx);
  const columns = entry.competitors.length + 2;
  let currentStep = 0;
  const body = rows.map((row) => {
    const heading = row.step !== currentStep
      ? `<tr class="g1ct-step-heading-v540"><th colspan="${columns}" scope="colgroup">${row.step}. ${escapeHtml(row.title)}</th></tr>` : "";
    currentStep = row.step;
    const own = `<td class="g1ct-own-v540"><div class="g1ct-question-v540">${escapeHtml(row.question)}</div><div class="g1ct-answer-v540">${row.own()}</div></td>`;
    const competitors = entry.competitors.map((competitor) => {
      const direct = g1CompetitorTypeV539(competitor) === "direct";
      return `<td class="g1ct-competitor-v540 ${!direct && row.step >= 3 ? "g1ct-not-required-v540" : ""}" data-g1ct-cell-v540="${escapeAttr(competitor.id)}:${row.step}"><div class="g1ct-question-v540">${escapeHtml(row.question)}</div><div class="g1ct-answer-v540">${direct || row.step <= 2 ? row.competitor(competitor) : '<span>Не требуется</span>'}</div></td>`;
    }).join("");
    return `${heading}<tr data-g1ct-question-v540="${row.step}:${escapeAttr(row.question)}">${own}${competitors}<td class="g1ct-add-cell-v540"></td></tr>`;
  }).join("");
  return `<div class="g1ct-scroll-v540" tabindex="0" aria-label="Сравнение выбранного продукта"><table class="g1ct-table-v540" style="--comparison-columns:${entry.competitors.length}"><thead><tr><th class="g1ct-own-v540" scope="col"><span class="project-comparison-own-label">${ownName} (авто)</span><strong>${escapeHtml(ctx.product.name)}</strong></th>${entry.competitors.map((competitor, index) => {
    const domain = competitor.domain || competitor.siteDomainV538 || "";
    return `<th class="g1ct-competitor-head-v540" scope="col" data-g1ct-head-v540="${escapeAttr(competitor.id)}"><label><span>Конкурент ${index + 1} · название</span><input value="${escapeAttr(competitor.name || "")}" data-g1ct-name-v540="${escapeAttr(competitor.id)}"></label><label><span>Домен</span><input inputmode="url" value="${escapeAttr(domain)}" data-g1ct-domain-v540="${escapeAttr(competitor.id)}"><small aria-live="polite"></small></label><div><span>Тип: <b>${escapeHtml(G1_COMPETITOR_TYPES_V539[g1CompetitorTypeV539(competitor)])}</b></span><button type="button" data-g1ct-delete-v540="${escapeAttr(competitor.id)}">Удалить</button></div></th>`;
  }).join("")}<th class="g1ct-add-head-v540" scope="col"><button type="button" class="small-btn" data-g1ct-add-v540>+ Конкурент</button></th></tr></thead><tbody>${body}</tbody></table></div>`;
}

function g1ComparisonFindV540(target) {
  const productId = target.closest("[data-g1ct-product-v540]")?.dataset.g1ctProductV540;
  if (!productId) return {};
  const entry = g1ComparisonTableMigrateV540(ensureProjectComparisonProduct(productId));
  const id = target.dataset.g1ctCompetitorV540 || target.dataset.g1ctNameV540 || target.dataset.g1ctDomainV540 || target.dataset.g1ctPhraseV540 || target.dataset.g1ctVisibilityV540 || target.dataset.g1ctDeleteV540;
  return { entry, productId, competitor: entry.competitors.find((row) => row.id === id) };
}

function g1ComparisonSaveV540(rerender = false) {
  flashSaving();
  if (rerender) renderGate();
}

document.addEventListener("input", (event) => {
  const target = event.target;
  if (!target.closest?.("[data-g1ct-product-v540]")) return;
  const { competitor } = g1ComparisonFindV540(target);
  if (!competitor) return;
  if (target.dataset.g1ctNameV540) competitor.name = target.value;
  else if (target.dataset.g1ctDomainV540) {
    const normalized = projectComparisonProductDomainV538(target.value);
    if (!normalized) return;
    competitor.domain = normalized;
    competitor.siteDomainV538 = normalized;
  }
  else if (target.dataset.g1ctFieldV540) {
    const step = target.dataset.g1ctStepV540;
    competitor.stepsV539[step] = competitor.stepsV539[step] || {};
    competitor.stepsV539[step][target.dataset.g1ctFieldV540] = target.value;
  } else return;
  g1ComparisonSaveV540();
});

document.addEventListener("change", (event) => {
  const target = event.target;
  if (!target.closest?.("[data-g1ct-product-v540]")) return;
  const { competitor } = g1ComparisonFindV540(target);
  if (!competitor) return;
  if (target.dataset.g1ctDomainV540) {
    const normalized = projectComparisonProductDomainV538(target.value);
    const error = target.closest("label")?.querySelector("small");
    if (target.value.trim() && !normalized) {
      if (error) error.textContent = "Введите домен или URL сайта.";
      return;
    }
    competitor.domain = normalized;
    competitor.siteDomainV538 = normalized;
  } else if (target.dataset.g1ctPhraseV540) {
    const keys = new Set(competitor.foundPhraseKeysV539 || []);
    if (target.checked) keys.add(target.value);
    else keys.delete(target.value);
    competitor.foundPhraseKeysV539 = [...keys];
  } else if (target.dataset.g1ctChoiceV540 === "placement") {
    competitor.organicV539 = target.value === "organic" || target.value === "both";
    competitor.adsV539 = target.value === "ads" || target.value === "both";
  } else if (["sameMarket", "sameBusiness"].includes(target.dataset.g1ctChoiceV540)) {
    competitor.classificationV539[target.dataset.g1ctChoiceV540] = target.value;
    competitor.typeV539 = g1CompetitorTypeV539(competitor);
  } else if (target.dataset.g1ctVisibilityV540) {
    competitor.visibilityByPhraseV540[target.dataset.g1ctPhraseKeyV540] = target.value;
  } else if (target.dataset.g1ctNameV540 || target.dataset.g1ctFieldV540) {
    // The input handler already persisted the value. Re-render derived cells.
  } else return;
  g1ComparisonSaveV540(true);
});

document.addEventListener("click", (event) => {
  const add = event.target.closest?.("[data-g1ct-add-v540]");
  const remove = event.target.closest?.("[data-g1ct-delete-v540]");
  if (!add && !remove) return;
  const { entry, competitor } = g1ComparisonFindV540(add || remove);
  if (!entry) return;
  if (add) {
    entry.competitors.push({ id: makeId("comparison-product-competitor"), name: "", domain: "", siteDomainV538: "", typeV539: "unclassified", classificationV539: { sameMarket: "", sameBusiness: "" }, foundPhraseKeysV539: [], stepsV539: {}, visibilityByPhraseV540: {} });
  } else {
    if (!competitor || !window.confirm(`Удалить «${competitor.name || competitor.domain || "конкурента"}» из сравнения? Сохранённые данные останутся в архиве.`)) return;
    entry.archivedCompetitorsV540.push(competitor);
    entry.competitors = entry.competitors.filter((row) => row.id !== competitor.id);
    entry.candidatesV539 = entry.candidatesV539.filter((row) => row.id !== competitor.id);
  }
  g1ComparisonSaveV540(true);
});

/* v543 · Compact Bergen–Peteraf comparison. The v539/v540 records remain intact. */
// A render already resolves all product phrases. Reuse that snapshot for edits
// in the rendered table instead of scanning Gate 1 demand rows on every click
// and every character typed into a competitor field.
let g1BergenRenderContextV552 = null;

const G1_BERGEN_FIELDS_V543 = [
  "marketSegment", "marketGeography", "businessType", "made", "salesChannels",
  "similarity", "product", "price", "landingUrl", "advertisements",
  "positioning", "parity", "offerCta",
  "adsKeywords", "delivery", "trust", "taskClosure", "strengths", "weaknesses",
  "takeaway", "differentiate", "fixedDate", "evidence",
];
function g1BergenRequiredFieldsV543(jtbds) {
  return jtbds.some((group) => group.company)
    ? ["advertisements"]
    : G1_BERGEN_FIELDS_V543;
}

function g1BergenJtbdsV543(product) {
  // Category moves can archive the fully populated Gate 1 row while leaving a
  // small active row. Both still belong to the same product_id.
  const maps = state.painV130?.productMaps || [];
  const active = maps.map((map) => map.items?.[product.id]);
  const archived = maps.flatMap((map) => Object.values(map.legacyPageItemsV237 || {})
    .filter((archive) => archive?.mapped_product_id === product.id)
    .map((archive) => archive.data));
  const records = [...active, ...archived].filter((row) => row && typeof row === "object");
  const main = String(guruGate1ResolvedMainJtbdV259(product.id).value || "").trim();
  const additional = [...new Map(records.flatMap((row) =>
    Array.isArray(row.semL4Model?.additionalJtbds) ? row.semL4Model.additionalJtbds : [])
    .filter((row) => row?.id).map((row) => [String(row.id), row])).values()];
  const jtbds = [
    ...(main ? [{ id: `primary:${product.id}`, text: main }] : []),
    ...additional.map((row) => ({
      id: String(row?.id || ""),
      text: String(guruV194JtbdSentence(row) || guruGate1AdditionalJtbdTextV268(row) || "").trim(),
    })).filter((row) => row.id && row.text),
  ];
  const frequencyFallback = new Map(g1CompetitorPhrasesV539(product).ranked
    .map((row) => [row.key, row.frequency]));
  const rankedRecords = [...records].sort((a, b) => (b.demandRows?.length || 0) - (a.demandRows?.length || 0) ||
    Object.keys(b.jtbdKeywordAssignmentsV274 || {}).length - Object.keys(a.jtbdKeywordAssignmentsV274 || {}).length);
  return jtbds.map((jtbd, index) => {
    const scope = jtbd.id === `primary:${product.id}` ? "primary" : "additional";
    const entries = rankedRecords.map((itemData) => guruGate1GroupFinalEntriesV279(
      scope, scope === "primary" ? "" : jtbd.id, product.id, itemData,
    )).find((rows) => rows.length) || [];
    const seen = new Set();
    const phrases = entries.flatMap(({ demandRow }) => {
      const value = String(demandRow?.kw || "").trim();
      const key = guruV247KeywordNormalize(value);
      const frequency = pv181DemandQueryNumberV262(demandRow?.queryCount) ??
        frequencyFallback.get(key) ?? null;
      if (!key || seen.has(key)) return [];
      seen.add(key);
      return [{ key, value, frequency }];
    }).sort((a, b) => (b.frequency ?? -1) - (a.frequency ?? -1) || a.value.localeCompare(b.value, "ru"));
    return { id: jtbd.id, text: jtbd.text, primary: index === 0, phrases };
  });
}

function g1BergenMigrateV543(entry, product) {
  g1ComparisonTableMigrateV540(entry);
  guruGate1KeywordRelevanceMapV553(entry, true);
  const jtbds = g1BergenJtbdsV543(product);
  if (!entry.selectedKeywordKeysByJtbdV550 || typeof entry.selectedKeywordKeysByJtbdV550 !== "object" || Array.isArray(entry.selectedKeywordKeysByJtbdV550)) {
    const found = new Set(entry.competitors.flatMap((competitor) => competitor.foundPhraseKeysV539 || []));
    entry.selectedKeywordKeysByJtbdV550 = Object.fromEntries(jtbds.map((jtbd) =>
      [jtbd.id, jtbd.phrases.filter((phrase) => found.has(phrase.key)).map((phrase) => phrase.key)]));
  }
  entry.competitors.forEach((competitor) => {
    const data = competitor.bergenV543 && typeof competitor.bergenV543 === "object"
      ? competitor.bergenV543 : {};
    const steps = competitor.stepsV539 || {};
    const old = (step, key) => String(steps[step]?.[key] || "").trim();
    // The introductory rows also need values for records migrated before this
    // layout existed. Read legacy answers once; never overwrite user edits.
    if (!competitor.bergenIntroMigratedV567) {
      const oldCta = String(data.offerCta || "").match(/^CTA:\s*(.+)$/im)?.[1] || "";
      if (!String(data.cta || "").trim()) data.cta = old(9, "cta") || oldCta;
      if (!String(data.landingUrl || "").trim()) {
        const url = old(3, "analogUrl");
        if (/^https?:\/\//i.test(url)) data.landingUrl = url;
      }
      if (!String(data.advertisements || "").trim()) data.advertisements = old(8, "adTexts");
      competitor.bergenIntroMigratedV567 = true;
    }
    competitor.bergenV543 = data;
    g1BergenConsolidateSearchCopyV571(data);
    if (competitor.bergenMigratedV543) return;
    const merge = (...parts) => parts.filter((part) => String(part || "").trim()).join("\n");
    const line = (label, value) => value ? `${label}: ${value}` : "";
    const put = (key, value) => {
      if (!String(data[key] || "").trim() && String(value || "").trim()) data[key] = value;
    };
    put("similarity", competitor.classificationV539?.sameBusiness);
    put("marketSegment", old(5, "segment"));
    put("marketGeography", old(10, "regions"));
    put("product", merge(line("Аналог", old(3, "analogName")), line("URL", old(3, "analogUrl")), old(3, "characteristics")));
    const price = old(4, "priceAnalog");
    const parsedPrice = price.replace(/[\s\u00a0₽]/g, "").replace(",", ".");
    if (parsedPrice && /^\d+(?:\.\d+)?$/.test(parsedPrice)) put("price", parsedPrice);
    put("positioning", merge(old(6, "positioning"), line("Цитата", old(6, "quote"))));
    put("parity", old(7, "parity"));
    put("salesChannels", merge(line("Каналы", old(9, "channels")), line("Источники трафика", old(9, "trafficSources"))));
    put("offerCta", merge(line("Оффер", old(8, "offers")), line("CTA", old(9, "cta")),
      line("Как продаёт", old(9, "landingStructure")), line("Оплата", old(9, "payment"))));
    const visibility = Object.entries(competitor.visibilityByPhraseV540 || {})
      .filter(([, value]) => value).map(([key, value]) => `${key}: ${value}`).join("\n");
    const placement = typeof competitor.organicV539 === "boolean" || typeof competitor.adsV539 === "boolean"
      ? [competitor.organicV539 && "Органика", competitor.adsV539 && "Реклама"].filter(Boolean).join(" и ") || "Не показан"
      : "";
    put("adsKeywords", merge(line("Органика", old(8, "organicPhrases")), line("Реклама", old(8, "adPhrases")),
      old(8, "adTexts"), line("Триггеры", old(8, "triggers")), line("Где показан", placement), visibility));
    put("delivery", merge(line("Сроки", old(10, "deliveryTime")), line("Стоимость", old(10, "deliveryCost")), line("Самовывоз", old(10, "pickup"))));
    put("trust", merge(line("Рейтинг", old(11, "rating")), line("Отзывов", old(11, "reviewCount")),
      line("Хвалят", old(11, "praise")), line("Жалуются", old(11, "complaints"))));
    put("strengths", merge(...[1, 2, 3].map((n) => old(12, `strength${n}`)),
      line("Отличия конкурента", old(7, "competitorDifferences")),
      line("Прежний вывод", old(12, "legacySummary"))));
    put("weaknesses", merge(...[1, 2, 3].map((n) => old(12, `weakness${n}`))));
    put("takeaway", old(12, "takeaway"));
    put("differentiate", old(7, "ourDifferences"));
    const date = old(12, "fixedDate");
    const russianDate = date.match(/^(\d{2})\.(\d{2})\.(\d{4})$/);
    put("fixedDate", russianDate ? `${russianDate[3]}-${russianDate[2]}-${russianDate[1]}` : date);
    put("evidence", old(12, "evidence"));
    competitor.bergenV543 = data;
    competitor.bergenMigratedV543 = true;
  });
  return { entry, jtbds };
}

function g1BergenTypeV543(competitor, jtbds) {
  const data = competitor.bergenV543 || {};
  if (jtbds.some((group) => group.company)) {
    const classification = competitor.classificationV539 || {};
    if (classification.sameMarket === "no") return "unrelated";
    if (classification.sameMarket === "yes" && classification.sameBusiness === "yes") return "direct";
    if (classification.sameMarket === "yes" && classification.sameBusiness === "no") return "substitute";
  }
  if (["direct", "substitute"].includes(data.comparisonTypeV603)) return data.comparisonTypeV603;
  const market = g1BergenMatchedJtbdCountV581(competitor, jtbds) > 0;
  if (!["yes", "no"].includes(data.similarity)) return "unclassified";
  return market ? data.similarity === "yes" ? "direct" : "substitute"
    : data.similarity === "yes" ? "potential" : "unrelated";
}

function g1BergenTypeLabelV543(competitor, jtbds) {
  const type = g1BergenTypeV543(competitor, jtbds);
  if (jtbds.some((group) => group.company))
    return { direct: "Близкий конкурент", substitute: "Дальний конкурент", unrelated: "Сосед по выдаче" }[type]
      || G1_COMPETITOR_TYPES_V539[type];
  return G1_COMPETITOR_TYPES_V539[type];
}

function g1BergenAnalyzedCompetitorV543(competitor, jtbds) {
  const type = g1BergenTypeV543(competitor, jtbds);
  return type === "direct" || (jtbds.some((group) => group.company) && type === "substitute");
}

function g1BergenMatchedJtbdCountV581(competitor, jtbds) {
  const found = new Set(competitor.foundPhraseKeysV539 || []);
  return jtbds.filter((jtbd) => jtbd.phrases.some((phrase) => found.has(phrase.key))).length;
}

const G1_BERGEN_SEARCH_OPEN_V548 = new Set();
const G1_BERGEN_RELEVANCE_V549 = [["high", "Высокая"], ["medium", "Средняя"], ["low", "Низкая"]];
const G1_BERGEN_RELEVANCE_RANK_V551 = { high: 0, medium: 1, low: 3 };

function g1BergenSortedPhrasesV551(entry, jtbd) {
  const ratings = entry.keywordRelevanceByPhraseV549 || {};
  return [...jtbd.phrases].sort((a, b) =>
    (G1_BERGEN_RELEVANCE_RANK_V551[ratings[a.key]] ?? 2) -
      (G1_BERGEN_RELEVANCE_RANK_V551[ratings[b.key]] ?? 2) ||
    (b.frequency ?? -1) - (a.frequency ?? -1) || a.value.localeCompare(b.value, "ru"));
}

function g1BergenSelectedKeywordKeysV550(entry, jtbd) {
  const valid = new Set(jtbd.phrases.map((phrase) => phrase.key));
  const saved = entry.selectedKeywordKeysByJtbdV550?.[jtbd.id];
  return new Set((Array.isArray(saved) ? saved : [])
    .filter((key) => valid.has(key)));
}

function g1BergenCompetitorKeywordsV550(entry, competitor, jtbd) {
  const selected = g1BergenSelectedKeywordKeysV550(entry, jtbd);
  const found = new Set(competitor.foundPhraseKeysV539 || []);
  // Company search results must stay visible even when a phrase was not
  // separately selected for the comparison columns.
  if (jtbd.company) for (const key of found) selected.add(key);
  const phrases = g1BergenSortedPhrasesV551(entry, jtbd).filter((phrase) => selected.has(phrase.key));
  if (!phrases.length) return '<small class="g1bp-keyword-hint-v550">Нажмите фразу слева, чтобы показать её у конкурентов.</small>';
  return `<div class="g1bp-keyword-list-v550"><small>Ключевые фразы · ${phrases.length}</small>${phrases.map((phrase) =>
    `<label><input type="checkbox" data-g1bp-found-keyword-v550="${escapeAttr(competitor.id)}" data-g1bp-keyword-jtbd-v550="${escapeAttr(jtbd.id)}" value="${escapeAttr(phrase.key)}"${found.has(phrase.key) ? " checked" : ""}><code>${escapeHtml(phrase.value)}</code><span>Найдено</span></label>`).join("")}</div>`;
}

function g1BergenRelevanceFieldV549(entry, jtbd, phrase) {
  const value = entry.keywordRelevanceByPhraseV549?.[phrase.key] || "";
  const searchPending = jtbd.company && typeof g1CompanySearchSession === "function" &&
    !g1CompanySearchSession(entry, phrase).finished;
  return `<label class="g1bp-phrase-relevance-v549"><span>Релевантность</span><select data-g1bp-relevance-v549="${escapeAttr(jtbd.id)}" data-g1bp-phrase-v549="${escapeAttr(phrase.key)}" aria-label="Релевантность фразы ${escapeAttr(phrase.value)}"${searchPending ? ' disabled title="Сначала завершите поиск по запросу"' : ""}>
    <option value=""${!value ? " selected" : ""}>Не оценено</option>${G1_BERGEN_RELEVANCE_V549.map(([key, label]) => `<option value="${key}"${value === key ? " selected" : ""}>${label}</option>`).join("")}</select></label>`;
}

function g1BergenJtbdSearchV548(ctx, jtbd, index, entry, options = {}) {
  const target = ctx.scope === "company" ? { gateId: "gate-0", kind: "gate0-company-keyword-foundation" }
    : { gateId: "gate-1", kind: "gate1-keywords", productId: ctx.product.id };
  const key = `${ctx.scope === "company" ? `company:${state.project?.id}` : ctx.product.id}:${jtbd.id}`;
  const selected = g1BergenSelectedKeywordKeysV550(entry, jtbd);
  const rated = jtbd.phrases.filter((phrase) => G1_BERGEN_RELEVANCE_V549.some(([value]) =>
    entry.keywordRelevanceByPhraseV549?.[phrase.key] === value)).length;
  return `<div class="g1bp-jtbd-search-v548">${options.companyComparison ? "" : `<div class="g1bp-jtbd-text-v548">${jtbd.company ? "Релевантность по ключевым словам" : `№${index + 1}${jtbd.primary ? " · основной" : ""} — ${escapeHtml(jtbd.text)}`}</div>`}
    ${index === 0 ? `<small class="g1bp-search-region-v548">Регион: ${ctx.geography ? escapeHtml(ctx.geography) : `Не заполнено в ${guruGateLabel("gate-0")} ${g1CompetitorSourceLinkV539({ gateId: "gate-0" })}`}</small>` : ""}
    <details class="g1bp-search-details-v548" data-g1bp-search-key-v548="${escapeAttr(key)}"${G1_BERGEN_SEARCH_OPEN_V548.has(key) ? " open" : ""}>
      <summary><strong>Что вставить в Яндекс</strong><span>Фраз: ${jtbd.phrases.length} · оценено: ${rated} · выбрано: ${selected.size}</span></summary>
      ${jtbd.phrases.length ? `<div class="g1bp-phrase-list-v548" tabindex="0" aria-label="${jtbd.company ? "Ключевые слова компании" : `Все ${jtbd.phrases.length} фраз JTBD №${index + 1}`}">${g1BergenSortedPhrasesV551(entry, jtbd).map((phrase) => `<div class="g1bp-phrase-v543"><button type="button" class="g1bp-phrase-pick-v550" data-g1bp-select-keyword-v550="${escapeAttr(jtbd.id)}" data-g1bp-keyword-key-v550="${escapeAttr(phrase.key)}" aria-pressed="${selected.has(phrase.key)}" title="${selected.has(phrase.key) ? "Убрать фразу из колонок конкурентов" : "Показать фразу у конкурентов"}"><code>${escapeHtml(phrase.value)}</code></button><small>${phrase.frequency === null ? "Частотность не указана" : `${Number(phrase.frequency).toLocaleString("ru-RU")} запросов`}</small><button type="button" class="small-btn" data-g1-competitor-copy-v539="${escapeAttr(phrase.value)}">Копировать</button>${g1BergenRelevanceFieldV549(entry, jtbd, phrase)}</div>`).join("")}</div>` : `<div class="g1ct-missing-v540">${jtbd.company ? "Добавьте ключевые слова компании в блоке «Спрос»." : "Нет ключевых слов в этом JTBD"} ${g1CompetitorSourceLinkV539(target)}</div>`}
    </details>
  </div>`;
}

function g1BergenFieldV543(competitor, key, mode = "text") {
  const value = String(competitor.bergenV543?.[key] || "");
  const attrs = `data-g1bp-field-v543="${escapeAttr(key)}" data-g1bp-competitor-v543="${escapeAttr(competitor.id)}"`;
  if (mode === "price") return `<span class="g1bp-price-shell-v579"><span class="g1bp-price-measure-v579" aria-hidden="true">${escapeHtml(value || "—")}</span><input type="text" inputmode="decimal" pattern="[0-9]+([.,][0-9]+)?" maxlength="32" value="${escapeAttr(value)}" placeholder="—" ${attrs} aria-label="Цена конкурента, ₽"></span>`;
  if (mode === "date") return `<input type="${!value || /^\d{4}-\d{2}-\d{2}$/.test(value) ? "date" : "text"}" value="${escapeAttr(value)}" ${attrs} aria-label="Дата фиксации">`;
  return `<span class="g1bp-field-grow-v574" data-replicated-value="${escapeAttr(value || "Впишите ответ")}"><textarea rows="2" data-autosize="off" ${attrs} aria-label="${escapeAttr(key)}" placeholder="Впишите ответ">${escapeHtml(value)}</textarea></span>`;
}

function g1BergenCleanPriceV579(value) {
  const numeric = String(value || "").replace(/[^\d.,]/g, "");
  const decimal = numeric.search(/[.,]/);
  return decimal < 0 ? numeric :
    numeric.slice(0, decimal + 1) + numeric.slice(decimal + 1).replace(/[.,]/g, "");
}

function g1BergenChoicesV543(competitor, key, choices) {
  const selected = competitor.bergenV543?.[key] || "";
  return `<div class="g1bp-choices-v543" role="group">${choices.map(([value, label]) => `<label><input type="radio" name="g1bp-${escapeAttr(competitor.id)}-${escapeAttr(key)}" value="${escapeAttr(value)}" data-g1bp-choice-v543="${escapeAttr(key)}" data-g1bp-competitor-v543="${escapeAttr(competitor.id)}" ${selected === value ? "checked" : ""}>${escapeHtml(label)}</label>`).join("")}</div>`;
}

function g1BergenJtbdReferenceV581(competitor, jtbds, oneIndex = null, entry = null) {
  return jtbds.length ? `<div class="g1bp-jtbd-reference-v581">${jtbds.map((jtbd, index) => ({ jtbd, index })).filter(({ index }) => oneIndex === null || index === oneIndex).map(({ jtbd, index }) => `<div class="g1bp-jtbd-text-v548">${jtbd.company ? "Релевантность по ключевым словам" : `№${index + 1}${jtbd.primary ? " · основной" : ""} — ${escapeHtml(jtbd.text)}`}</div>${entry ? `<div data-g1bp-keywords-for-v550="${escapeAttr(competitor.id)}">${g1BergenCompetitorKeywordsV550(entry, competitor, jtbd)}</div>` : ""}`).join("")}</div>`
    : `<span class="g1ct-muted-v540">Сначала добавьте JTBD продукта в ${guruGateLabel("gate-0")}.</span>`;
}

function g1BergenChannelsV543(snapshot) {
  const excluded = new Set((g3Gate0Marketing().channels || []).flatMap((channel, index) =>
    ["not_needed", "not_required"].includes(guruCanonStatus(channel.status))
      ? [g4LaunchChannelKey(channel, index)] : []));
  return (snapshot.campaigns || []).filter((row) => row.source === `${guruGateLabel("gate-4")}` &&
    !["not_needed", "not_required"].includes(guruCanonStatus(row.status)) &&
    !excluded.has(row.channelKey)).map((row) => row.name).join("\n");
}

function g1BergenOwnAdvertisementsV568(product, searchOnly = false) {
  const key = normalizeAspectKey(product.id);
  const search = state.gate4SearchBuild?.[key];
  const rows = [];
  (search?.groupRows || []).forEach((group, index) => {
    const pools = g4sbV439SavedPools(group, search.adsRows?.[index] || []);
    const count = Math.max(pools.headlines.length, pools.texts.length);
    for (let adIndex = 0; adIndex < count; adIndex++) {
      const headline = g4sbV443PrimaryVariant(pools.headlines[adIndex], G4SB_V443_HEADLINE_VARIANT_MAX, 56);
      const body = g4sbV443PrimaryVariant(pools.texts[adIndex], G4SB_V443_TEXT_VARIANT_MAX, 81);
      if (headline || body) rows.push([headline, body].filter(Boolean).join(" — "));
    }
  });
  if (searchOnly) return rows[0] || "";
  (state.gate4Rsya?.[key]?.groups || []).forEach((group) =>
    (group.ads || []).forEach((ad) => {
      const headline = (ad.headings || []).map((item) => String(item?.value || "").trim()).find(Boolean) || "";
      const body = (ad.texts || []).map((item) => String(item?.value || "").trim()).find(Boolean) || "";
      if (headline || body) rows.push([headline, body].filter(Boolean).join(" — "));
    }));
  return rows.slice(0, 3).join("\n") + (rows.length > 3 ? `\nИ ещё ${rows.length - 3} объявлений в ${guruGateLabel("gate-4")}` : "");
}

function g1BergenSearchUrlV569(value) {
  try {
    const raw = String(value || "").trim();
    const url = new URL(/^https?:\/\//i.test(raw) ? raw : `https://${raw}`);
    return /^https?:$/.test(url.protocol) ? `${url.hostname}${decodeURI(url.pathname).replace(/\/$/, "")}` : "";
  } catch { return ""; }
}

function g1BergenSearchAdV570(value) {
  const first = String(value || "").split(/\r?\n/).map((line) => line.trim()).find(Boolean) || "";
  const separator = first.indexOf(" — ");
  return separator < 0 ? { title: first, description: "" } : {
    title: first.slice(0, separator).trim(),
    description: first.slice(separator + 3).trim(),
  };
}

function g1BergenSetSearchAdPartV572(value, part, next) {
  const lines = String(value || "").split(/\r?\n/);
  const first = g1BergenSearchAdV570(lines[0]);
  first[part] = next;
  lines[0] = first.title + (first.description ? ` — ${first.description}` : "");
  return lines.join("\n");
}

function g1BergenConsolidateSearchCopyV571(data) {
  const search = data.searchPreviewV569;
  if (!search || (search.title === undefined && search.description === undefined)) return;
  const lines = String(data.advertisements || "").split(/\r?\n/);
  const firstIndex = lines.findIndex((line) => line.trim());
  const current = g1BergenSearchAdV570(firstIndex < 0 ? "" : lines[firstIndex]);
  const title = String(search.title || "").trim() || current.title;
  const description = String(search.description || "").trim() || current.description;
  const merged = [title, description].filter(Boolean).join(" — ");
  if (merged && (firstIndex < 0 || lines[firstIndex].trim() !== merged)) {
    if (firstIndex < 0) data.advertisements = merged;
    else {
      lines.splice(firstIndex, 0, merged);
      data.advertisements = lines.join("\n");
    }
  }
  delete search.title;
  delete search.description;
}

function g1BergenSearchEditableTextV573(value, kind, placeholder, label, field, competitorId) {
  const text = String(value || "");
  return `<span class="g1bp-serp-grow-v573 g1bp-serp-grow-${kind}-v573" data-replicated-value="${escapeAttr(text || placeholder)}">
    <textarea class="g1bp-serp-${kind}-v569 g1bp-serp-inline-v572" rows="1" data-autosize="off" placeholder="${escapeAttr(placeholder)}" aria-label="${escapeAttr(label)}" ${field} data-g1bp-competitor-v543="${competitorId}">${escapeHtml(text)}</textarea>
  </span>`;
}

function g1BergenSearchCardV569(data, options = {}) {
  if (options.company) {
    const competitorId = options.competitorId ? escapeAttr(options.competitorId) : "";
    const editable = Boolean(competitorId);
    return `<div class="g1bp-serp-card-v569"><div class="g1bp-serp-copy-v569">
      ${editable ? g1BergenSearchEditableTextV573(data.title, "title", "Заголовок результата поиска", "Заголовок в выдаче", 'data-g1bp-ad-part-v572="title"', competitorId)
        : `<strong class="g1bp-serp-title-v569">${escapeHtml(data.title || "Заголовок результата поиска")}</strong>`}
      ${editable ? `<input class="g1bp-serp-url-v569 g1bp-serp-url-input-v574" type="url" inputmode="url" value="${escapeAttr(data.url || "")}" placeholder="Адрес посадочной страницы · https://" aria-label="Адрес посадочной страницы конкурента в выдаче" data-g1bp-field-v543="landingUrl" data-g1bp-competitor-v543="${competitorId}">`
        : `<span class="g1bp-serp-url-v569">${escapeHtml(g1BergenSearchUrlV569(data.url) || "Адрес посадочной страницы")}</span>`}
      ${editable ? g1BergenSearchEditableTextV573(data.description, "description", "Описание из поисковой выдачи", "Описание в выдаче", 'data-g1bp-ad-part-v572="description"', competitorId)
        : `<span class="g1bp-serp-description-v569">${escapeHtml(data.description || "Описание из поисковой выдачи")}</span>`}
    </div></div>`;
  }
  const image = /^data:image\/(?:jpeg|png|webp);base64,/i.test(data.image || "") ? data.image : "";
  const rating = String(data.rating || "").trim();
  const reviews = String(data.reviews || "").trim();
  const price = String(data.price || "").trim();
  const competitorId = options.competitorId ? escapeAttr(options.competitorId) : "";
  const editable = Boolean(competitorId);
  const photoInput = editable && !options.photoReadOnly
    ? `data-g1bp-search-photo-v569 data-g1bp-competitor-v543="${competitorId}"`
    : options.ownProductId ? `data-g1bp-own-search-photo-v569="${escapeAttr(options.ownProductId)}"` : "";
  const imageMarkup = image
    ? `<img class="g1bp-serp-image-v569" src="${escapeAttr(image)}" alt="${escapeAttr(data.title || "Фото продукта")}" loading="lazy">`
    : `<span class="g1bp-serp-image-empty-v569">${photoInput ? "Добавить фото" : "Фото продукта"}</span>`;
  const extraAds = editable ? String(options.advertisements || "").split(/\r?\n/).slice(1).join("\n") : "";
  return `<div class="g1bp-serp-card-v569">
    <div class="g1bp-serp-copy-v569">${editable
      ? g1BergenSearchEditableTextV573(data.title, "title", "Заголовок результата поиска", "Заголовок в выдаче", 'data-g1bp-ad-part-v572="title"', competitorId)
      : `<strong class="g1bp-serp-title-v569">${escapeHtml(data.title || "Заголовок результата поиска")}</strong>`}
      ${editable
        ? `<input class="g1bp-serp-url-v569 g1bp-serp-url-input-v574" type="url" inputmode="url" value="${escapeAttr(data.url || "")}" placeholder="Адрес посадочной страницы · https://" aria-label="Адрес посадочной страницы конкурента в выдаче" data-g1bp-field-v543="landingUrl" data-g1bp-competitor-v543="${competitorId}">`
        : `<span class="g1bp-serp-url-v569">${escapeHtml(g1BergenSearchUrlV569(data.url) || "Адрес посадочной страницы")}</span>`}
      ${editable
        ? `${g1BergenSearchEditableTextV573(data.description, "description", "Описание из поисковой выдачи", "Описание в выдаче", 'data-g1bp-ad-part-v572="description"', competitorId)}
          <span class="g1bp-serp-rating-v569 g1bp-serp-inline-row-v572">★ <input value="${escapeAttr(rating || "0")}" inputmode="decimal" aria-label="Рейтинг в выдаче" data-g1bp-search-field-v569="rating" data-g1bp-competitor-v543="${competitorId}"> · <input value="${escapeAttr(reviews || "0")}" inputmode="numeric" aria-label="Количество отзывов в выдаче" data-g1bp-search-field-v569="reviews" data-g1bp-competitor-v543="${competitorId}"> отзывов</span>
          ${g1BergenSearchEditableTextV573(data.details, "details", "Доставка / дополнительная строка", "Доставка и дополнительная строка в выдаче", 'data-g1bp-search-field-v569="details"', competitorId)}`
        : `<span class="g1bp-serp-description-v569">${escapeHtml(data.description || "Описание из поисковой выдачи")}</span>
          <span class="g1bp-serp-rating-v569">★ ${escapeHtml(rating || "0")} · ${escapeHtml(reviews || "0")} отзывов</span>
          ${data.details ? `<span class="g1bp-serp-details-v569">${escapeHtml(data.details)}</span>` : ""}`}
      ${editable ? `<strong class="g1bp-serp-price-v569" data-g1bp-serp-price-v574>${price ? `${escapeHtml(price)} ₽` : ""}</strong>` : price ? `<strong class="g1bp-serp-price-v569">${escapeHtml(price)} ₽</strong>` : ""}
    </div>
    ${photoInput ? `<div class="g1bp-serp-photo-v569"><label class="g1bp-serp-image-upload-v572" title="${image ? "Заменить фото" : "Загрузить фото"}">${imageMarkup}<input type="file" accept="image/jpeg,image/png,image/webp" ${photoInput} aria-label="${image ? "Заменить фото в выдаче" : "Загрузить фото в выдаче"}"></label>
      ${editable ? `<button type="button" class="g1bp-serp-image-remove-v572" data-g1bp-search-photo-remove-v569="${competitorId}" aria-label="Удалить фото из выдачи" ${image ? "" : "hidden"}>×</button>` : ""}
      <small role="status" data-g1bp-search-photo-status-v569></small></div>` : imageMarkup}
    ${extraAds ? `<details class="g1bp-serp-more-v572"><summary>Ещё объявления: ${extraAds.split("\n").filter((line) => line.trim()).length}</summary><textarea rows="3" data-autosize="off" aria-label="Остальные объявления конкурента" data-g1bp-ad-extra-v572 data-g1bp-competitor-v543="${competitorId}">${escapeHtml(extraAds)}</textarea></details>` : ""}
  </div>`;
}

function g1BergenOwnProductPreviewV602(ctx) {
  // Resolve the live product card by catalog ID on every render. The journey
  // snapshot also contains this row, but its scoped CTA and the ad copy are
  // separate Gate 0/4 sources and must not override filled card fields.
  const page = g3ProductJourneyPageSource(ctx.product).row || {};
  const photos = Array.isArray(page.productGalleryPhotos) ? page.productGalleryPhotos : [];
  const main = photos.find((photo) => photo.id === page.productGalleryMainPhotoId) || photos[0];
  const context = page.contextFields || {};
  const first = (...values) => values.map((value) => String(value || "").trim()).find(Boolean) || "";
  const ad = g1BergenSearchAdV570(g1BergenOwnAdvertisementsV568(ctx.product, true));
  const ctas = first(context.productButtons, ctx.snapshot.cta)
    .split(/\s*(?:\r?\n|[•;])\s*/u).map((value) => value.trim()).filter(Boolean);
  return {
    title: first(page.title, page.h1, ctx.product.name, ad.title),
    description: first(page.description, context.productHeroShortDescriptionV254,
      context.productMeaningV253, ad.description),
    name: first(page.h1, ctx.product.name),
    about: first(context.productMeaningV253, context.productHeroShortDescriptionV254,
      page.description),
    price: first(context.productPrice, ctx.price.raw),
    ctas,
    image: main?.dataUrl || "",
    url: ctx.snapshot.landing,
    rating: first(context.productRating),
    reviews: (Array.isArray(context.productReviewsV514) ? context.productReviewsV514 : [])
      .filter((review) => String(review?.text || "").trim()).length,
    details: first(context.productDeliveryGuaranteeV253),
  };
}

function g1BergenOwnSearchV569(ctx, options = {}) {
  const preview = g1BergenOwnProductPreviewV602(ctx);
  return `<div class="g1bp-serp-v569">${options.hideNote ? "" : `<small>Заголовок и текст — из объявлений ${guruGateLabel("gate-4")}; фото и сведения о товаре — из ${guruGateLabel("gate-1")}. Фактический вид в поиске может отличаться.</small>`}
    ${g1BergenSearchCardV569(preview, options.readOnlyPhoto ? {} : { ownProductId: ctx.product.id })}</div>`;
}

function g1BergenCompetitorSearchDataV569(competitor) {
  const data = competitor.bergenV543 || {};
  const ad = g1BergenSearchAdV570(data.advertisements);
  const search = data.searchPreviewV569 || {};
  return { title: ad.title, url: data.landingUrl,
    description: ad.description, rating: search.rating, reviews: search.reviews,
    details: search.details, price: data.price, image: search.image };
}

function g1BergenCompetitorSearchV569(competitor, options = {}) {
  const id = escapeAttr(competitor.id);
  return `<div class="g1bp-serp-v569" data-g1bp-serp-v569="${id}"${options.readOnly ? " data-g1bp-serp-readonly-v569" : ""}${options.photoReadOnly ? " data-g1bp-serp-photo-readonly-v569" : ""}>
    <small>Предпросмотр по введённым данным · фактический вид в поиске может отличаться</small>
    <div data-g1bp-serp-card-v569>${g1BergenSearchCardV569(g1BergenCompetitorSearchDataV569(competitor), options.readOnly ? {} : { competitorId: competitor.id, advertisements: competitor.bergenV543?.advertisements, photoReadOnly: options.photoReadOnly })}</div></div>`;
}

function g1BergenLandingPhotoV575(value, title, options = {}) {
  const image = /^data:image\/(?:jpeg|png|webp);base64,/i.test(value || "") ? value : "";
  const input = options.competitorId
    ? `data-g1bp-search-photo-v569 data-g1bp-competitor-v543="${escapeAttr(options.competitorId)}"`
    : options.ownProductId ? `data-g1bp-own-search-photo-v569="${escapeAttr(options.ownProductId)}"`
      : options.draft ? `${options.draftPhotoName === false ? "" : 'name="photo"'} data-g1pc-draft-photo` : "";
  const content = image
    ? `<img src="${escapeAttr(image)}" alt="${escapeAttr(title || "Фото продукта")}" loading="lazy">`
    : `<span>${input ? "Загрузить фото продукта" : "Фото продукта"}</span>`;
  return input ? `<label class="g1bp-landing-photo-upload-v575" title="${image ? "Заменить фото" : "Загрузить фото"}">${content}<input type="file" accept="image/jpeg,image/png,image/webp" ${input} aria-label="${image ? "Заменить" : "Загрузить"} фото продукта"></label><small role="status" data-g1bp-search-photo-status-v569></small>` : content;
}

function g1BergenOwnLandingV575(ctx, options = {}) {
  const preview = g1BergenOwnProductPreviewV602(ctx);
  let website = megaPlatformUrl("fixed", "home", state);
  if (!website && ctx.snapshot.landing) {
    try { website = `${new URL(ctx.snapshot.landing).origin}/`; } catch { /* Адрес ещё не задан. */ }
  }
  return `<div class="g1bp-landing-v575 g1pc-landing-preview" data-g1bp-landing-v575="own" data-g1pc-landing-layout="media-left">
    <div class="g1bp-landing-browser-v575"><span aria-hidden="true">● ● ●</span><span>${escapeHtml(preview.url || "Адрес посадочной страницы")}</span></div>
    <div class="g1bp-landing-hero-v575">
      <div class="g1bp-landing-photo-v575" data-g1bp-landing-photo-v575="own">${g1BergenLandingPhotoV575(preview.image, preview.name, options.readOnlyPhoto ? {} : { ownProductId: ctx.product.id })}</div>
      <div class="g1bp-landing-content-v575">
        <div><small>Наименование продукта/услуги</small><h4>${escapeHtml(preview.name)}</h4></div>
        <div><small>О продукте</small><p>${escapeHtml(preview.about || "Не указано")}</p></div>
        <div><small>CTA</small>${preview.ctas.length ? `<div class="g1bp-landing-cta-buttons-v576">${preview.ctas.map((cta) => `<span class="g1bp-landing-cta-v575">${escapeHtml(cta)}</span>`).join("")}</div>` : `<p>Не указано</p>`}</div>
        <div><small>Цена</small><strong class="g1bp-landing-price-v575">${escapeHtml(preview.price ? `${preview.price} ₽` : "Цена не указана")}</strong></div>
      </div>
    </div>
    <div class="g1bp-landing-site-v575"><small>Ссылка на сайт целиком</small><span>${escapeHtml(website || "Не указана")}</span></div>
  </div>`;
}

function g1BergenCompetitorCtasV576(competitor) {
  const values = g1BergenCompetitorCtaValuesV576(competitor);
  const id = escapeAttr(competitor.id);
  return `<div class="g1bp-landing-cta-section-v576" data-g1bp-cta-list-v576="${id}">
    <small>CTA</small>
    <div class="g1bp-landing-cta-buttons-v576">${values.map((value, index) =>
      `<div class="g1bp-landing-cta-row-v576"><span class="g1bp-field-grow-v574" data-replicated-value="${escapeAttr(value || "Текст кнопки")}"><textarea rows="1" data-autosize="off" class="g1bp-landing-cta-input-v576" data-g1bp-cta-index-v576="${index}" data-g1bp-competitor-v543="${id}" aria-label="CTA ${index + 1}" placeholder="Текст кнопки">${escapeHtml(value)}</textarea></span><button type="button" data-g1bp-cta-remove-v576="${index}" data-g1bp-competitor-v543="${id}" aria-label="Удалить CTA ${index + 1}">×</button></div>`).join("")}</div>
    <button type="button" class="g1bp-landing-cta-add-v576" data-g1bp-cta-add-v576 data-g1bp-competitor-v543="${id}">+ Добавить CTA</button>
  </div>`;
}

function g1BergenCompetitorCtaValuesV576(competitor) {
  const data = competitor.bergenV543 || {};
  const extras = Array.isArray(data.additionalCtasV576) ? data.additionalCtasV576 : [];
  return data.ctaVisibleV576 || String(data.cta || "").trim() || extras.length
    ? [String(data.cta || ""), ...extras.map((value) => String(value || ""))] : [];
}

function g1BergenCompetitorLandingReadOnlyValuesV575(competitor) {
  const data = competitor.bergenV543 || {};
  const name = /^конкурент продукта\s+\d+$/i.test(String(competitor.name || "").trim()) ? "" : competitor.name || "";
  const domain = projectComparisonProductDomainV538(competitor.domain || competitor.siteDomainV538 || "");
  return {
    name: name || "Название товара или услуги",
    about: String(data.product || "").trim() || "Не указано",
    price: String(data.price || "").trim(),
    address: String(data.landingUrl || "").trim() || (domain ? `https://${domain}` : "Адрес посадочной страницы"),
    ctas: g1BergenCompetitorCtaValuesV576(competitor).map((value) => value.trim()).filter(Boolean),
    image: data.searchPreviewV569?.image || "",
  };
}

function g1BergenCompetitorReadOnlyCtasV575(ctas) {
  return ctas.length
    ? `<div class="g1bp-landing-cta-buttons-v576">${ctas.map((cta) => `<span class="g1bp-landing-cta-v575">${escapeHtml(cta)}</span>`).join("")}</div>`
    : "<p>Не указано</p>";
}

function g1BergenCompetitorLandingV575(competitor, options = {}) {
  const data = competitor.bergenV543 || {};
  const id = escapeAttr(competitor.id);
  const name = /^конкурент продукта\s+\d+$/i.test(String(competitor.name || "").trim()) ? "" : competitor.name || "";
  if (options.productComparison && options.readOnly) {
    const preview = g1BergenCompetitorLandingReadOnlyValuesV575(competitor);
    return `<div class="g1bp-landing-v575 g1pc-landing-preview" data-g1bp-landing-v575="${id}" data-g1bp-landing-readonly-v575 data-g1pc-landing-readonly data-g1pc-landing-layout="media-left">
      <div class="g1bp-landing-browser-v575"><span aria-hidden="true">● ● ●</span><span data-g1pc-landing-address>${escapeHtml(preview.address)}</span></div>
      <div class="g1bp-landing-hero-v575"><div class="g1bp-landing-photo-v575" data-g1bp-landing-photo-v575="${id}">${g1BergenLandingPhotoV575(preview.image, preview.name)}</div><div class="g1bp-landing-content-v575">
        <div><small>Наименование продукта/услуги</small><h4 data-g1pc-landing-name>${escapeHtml(preview.name)}</h4></div>
        <div><small>О продукте</small><p data-g1pc-landing-about>${escapeHtml(preview.about)}</p></div>
        <div><small>CTA</small><div data-g1pc-landing-ctas>${g1BergenCompetitorReadOnlyCtasV575(preview.ctas)}</div></div>
        <div><small>Цена</small><strong class="g1bp-landing-price-v575" data-g1pc-landing-price>${escapeHtml(preview.price ? `${preview.price} ₽` : "Цена не указана")}</strong></div>
      </div></div>
    </div>`;
  }
  if (options.productComparison) return `<div class="g1bp-landing-v575 g1pc-landing-preview" data-g1bp-landing-v575="${id}" data-g1pc-landing-layout="media-left">
    <div class="g1bp-landing-browser-v575"><span aria-hidden="true">● ● ●</span>${options.draft
      ? '<input name="landingUrl" type="url" inputmode="url" placeholder="Адрес посадочной страницы · https://">'
      : `<input type="url" inputmode="url" value="${escapeAttr(data.landingUrl || "")}" placeholder="Адрес посадочной страницы · https://" data-g1bp-field-v543="landingUrl" data-g1bp-competitor-v543="${id}" aria-label="Адрес посадочной страницы конкурента">`}</div>
    <div class="g1bp-landing-hero-v575"><div class="g1bp-landing-photo-v575" data-g1bp-landing-photo-v575="${id}">${g1BergenLandingPhotoV575(data.searchPreviewV569?.image, name, options.draft ? { draft: true, draftPhotoName: false } : { competitorId: competitor.id })}</div><div class="g1bp-landing-content-v575">
      <label><small>Наименование продукта/услуги</small><input value="${escapeAttr(name)}" placeholder="Название товара или услуги" ${options.draft ? 'name="name"' : `data-g1bp-name-v543="${id}"`} aria-label="Наименование продукта или услуги конкурента"></label>
      <label><small>О продукте</small>${options.draft
        ? '<textarea name="product" rows="2" data-autosize="off" placeholder="Описание продукта или услуги" aria-label="О продукте"></textarea>'
        : g1BergenFieldV543(competitor, "product")}</label>
      ${options.draft ? '<div class="g1bp-landing-cta-section-v576"><small>CTA</small><div class="g1bp-landing-cta-buttons-v576" data-g1pc-draft-cta-list><div class="g1bp-landing-cta-row-v576"><textarea name="cta" rows="1" data-autosize="off" class="g1bp-landing-cta-input-v576" placeholder="Текст кнопки" aria-label="CTA 1"></textarea></div></div><button type="button" class="g1bp-landing-cta-add-v576" data-g1pc-draft-cta-add>+ Добавить CTA</button></div>' : g1BergenCompetitorCtasV576(competitor)}
      <label><small>Цена</small><span class="g1bp-landing-price-edit-v575">${options.draft
        ? '<input data-g1pc-draft-price-mirror inputmode="decimal" placeholder="—" aria-label="Цена конкурента на посадочной странице, ₽">'
        : g1BergenFieldV543(competitor, "price", "price")}<b>₽</b></span></label>
    </div></div>
  </div>`;
  return `<div class="g1bp-landing-v575" data-g1bp-landing-v575="${id}"${options.readOnlyPhoto ? " data-g1bp-landing-readonly-v575" : ""}>
    <div class="g1bp-landing-browser-v575"><span aria-hidden="true">● ● ●</span>${options.draft
      ? '<input name="landingUrl" type="url" inputmode="url" placeholder="Адрес посадочной страницы · https://">'
      : `<span data-g1bp-landing-address-v575="${id}">${escapeHtml(data.landingUrl || "Адрес страницы — в предпросмотре поиска")}</span>`}</div>
    <div class="g1bp-landing-hero-v575">
      <div class="g1bp-landing-photo-v575" data-g1bp-landing-photo-v575="${id}">${g1BergenLandingPhotoV575(data.searchPreviewV569?.image, name, options.draft ? { draft: true } : options.readOnlyPhoto ? {} : { competitorId: competitor.id })}</div>
      <div class="g1bp-landing-content-v575">
        <div><small>Наименование продукта/услуги</small>${options.readOnlyName ? `<h4 data-g1bp-landing-name-v575="${id}">${escapeHtml(name || "Название товара или услуги")}</h4>` : `<input value="${escapeAttr(name)}" placeholder="Название товара или услуги" ${options.draft ? 'name="name"' : `data-g1bp-name-v543="${id}"`} aria-label="Наименование продукта или услуги конкурента">`}</div>
        <label><small>Цена</small><span class="g1bp-landing-price-edit-v575">${options.draft
          ? '<input name="price" inputmode="decimal" placeholder="—" aria-label="Цена конкурента, ₽">'
          : g1BergenFieldV543(competitor, "price", "price")}<b>₽</b></span></label>
        ${options.draft ? '<div class="g1bp-landing-cta-section-v576"><small>CTA</small><div class="g1bp-landing-cta-buttons-v576"><div class="g1bp-landing-cta-row-v576"><textarea name="cta" rows="1" class="g1bp-landing-cta-input-v576" placeholder="Текст кнопки" aria-label="CTA"></textarea></div></div></div>' : g1BergenCompetitorCtasV576(competitor)}
        <label><small>О продукте</small>${options.draft
          ? '<textarea name="product" rows="2" placeholder="Описание продукта или услуги" aria-label="О продукте"></textarea>'
          : g1BergenFieldV543(competitor, "product")}</label>
      </div>
    </div>
  </div>`;
}

function g1BergenRefreshSearchV569(section, competitor) {
  const company = section.hasAttribute("data-g1bp-company");
  // The product has a compact and a detailed view of the same saved record.
  // Refresh both previews after a photo or advertisement change.
  const containers = [...section.querySelectorAll("[data-g1bp-serp-v569]")]
    .filter((node) => node.dataset.g1bpSerpV569 === competitor.id);
  for (const container of containers) {
    const card = container.querySelector("[data-g1bp-serp-card-v569]");
    if (card) card.innerHTML = company
      ? g1CompanyComparisonSearchCardHtml(competitor)
      : container.hasAttribute("data-g1pc-search-edit")
        ? g1ProductComparisonSearchCardHtml(competitor)
      : g1BergenSearchCardV569(g1BergenCompetitorSearchDataV569(competitor),
        container.hasAttribute("data-g1bp-serp-readonly-v569") ? {} : { competitorId: competitor.id,
          advertisements: competitor.bergenV543?.advertisements,
          photoReadOnly: container.hasAttribute("data-g1bp-serp-photo-readonly-v569") });
  }
  if (company) return;
  section.querySelectorAll("[data-g1bp-landing-photo-v575]").forEach((photo) => {
    if (photo.dataset.g1bpLandingPhotoV575 !== competitor.id || photo.closest("[data-g1pc-search-edit]")) return;
    photo.innerHTML = g1BergenLandingPhotoV575(competitor.bergenV543?.searchPreviewV569?.image,
      competitor.name, photo.closest("[data-g1bp-landing-readonly-v575]") ? {} : { competitorId: competitor.id });
  });
}

function g1BergenSyncSearchGrowV573(field) {
  const grow = field.closest(".g1bp-serp-grow-v573, .g1bp-field-grow-v574");
  if (grow) grow.dataset.replicatedValue = field.value || field.placeholder || " ";
}

let g1BergenDerivedTimerV574 = 0;
function g1BergenScheduleDerivedV574(workspace) {
  clearTimeout(g1BergenDerivedTimerV574);
  g1BergenDerivedTimerV574 = setTimeout(() => {
    if (state === workspace && typeof guruScheduleDerivedRefresh === "function")
      guruScheduleDerivedRefresh();
  }, 1800);
}
function g1BergenScheduleSearchSaveV569(workspace, options = {}) {
  if (state !== workspace) return;
  // flashSaving already debounces the workspace write. Reset that timer on
  // every keystroke so an older snapshot cannot serialize during new input.
  flashSaving({ skipDerivedRefresh: true, ...options });
  g1BergenScheduleDerivedV574(workspace);
}

async function g1BergenPrepareSearchPhotoV569(file) {
  if (!file || !/^image\/(?:jpeg|png|webp)$/i.test(file.type))
    throw new Error("Выберите JPG, PNG или WebP.");
  if (file.size > 12 * 1024 * 1024) throw new Error("Фото должно быть не больше 12 МБ.");
  const image = await v22LoadProductPhoto(file);
  const scale = Math.min(1, 560 / Math.max(image.naturalWidth || 1, image.naturalHeight || 1));
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round((image.naturalWidth || 1) * scale));
  canvas.height = Math.max(1, Math.round((image.naturalHeight || 1) * scale));
  const context = canvas.getContext("2d");
  context.fillStyle = "#fff";
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  for (const quality of [0.78, 0.62, 0.45]) {
    const blob = await v22CanvasToBlob(canvas, quality);
    if (blob.size <= 180 * 1024) return v22ReadFileAsDataUrl(blob);
  }
  throw new Error("Не удалось уменьшить фото. Выберите файл меньшего размера.");
}

function g1BergenStatusV543(entry, ctx, jtbds) {
  const analyzed = entry.competitors.filter((competitor) => g1BergenAnalyzedCompetitorV543(competitor, jtbds));
  const fields = g1BergenRequiredFieldsV543(jtbds);
  const total = analyzed.length * fields.length;
  const filled = analyzed.reduce((sum, competitor) => {
    const data = competitor.bergenV543 || {};
    return sum + fields.filter((key) => String(data[key] || "").trim()).length;
  }, 0);
  return { status: !filled ? "not_started" : filled === total ? "ready" : "in_progress", filled, total };
}

function g1BergenCompetitorTitleV580(competitor, index, jtbds) {
  if (!jtbds.some((group) => group.company)) return `Конкурент ${index + 1}`;
  return String(competitor.name || competitor.siteDomainV538 || competitor.domain || "").trim() || `Конкурент ${index + 1}`;
}

function g1BergenScopeContext(subject) {
  return subject?.scope === "company" ? g1CompanyComparisonContext() : g1CompetitorContextV539(subject);
}

projectComparisonProductStatus = function (entry) {
  if (!entry?.product_id) return { status: "not_started", filled: 0, total: 0 };
  const product = guruV194Product(entry.product_id, state);
  if (!product) return { status: "not_started", filled: 0, total: 0 };
  const { jtbds } = g1BergenMigrateV543(entry, product);
  const legacy = g1BergenStatusV543(entry, null, jtbds);
  const hasNewAnswers = Boolean(Object.keys(entry.comparisonCriteriaV603?.own || {}).length ||
    entry.competitors.some(competitor => Object.keys(competitor.comparisonCriteriaV603?.answers || {}).length));
  if (!hasNewAnswers || typeof g1pcCriteriaStatsV603 !== "function" || legacy.status === "ready") return legacy;
  const ctx = g1BergenScopeContext(product);
  const criteria = g1pcCriteriaStatsV603(entry, entry.competitors, g1pcCriteriaSourcesV603(ctx, jtbds), jtbds);
  return { status: criteria.status, filled: criteria.answered, total: criteria.total };
};

function g1BergenFindV543(target) {
  if (target.closest?.("[data-g1bp-company]")) return g1CompanyComparisonFind(target);
  const section = target.closest?.("[data-g1bp-product-v543], [data-g1bp-company]");
  const productId = section?.dataset.g1bpProductV543;
  if (!productId) return {};
  let context = g1BergenRenderContextV552;
  if (!context || context.productId !== productId || context.workspace !== state) {
    const product = guruV194Product(productId, state);
    if (!product) return {};
    const entry = ensureProjectComparisonProduct(productId);
    const { jtbds } = g1BergenMigrateV543(entry, product);
    context = { productId, workspace: state, product, entry, jtbds };
    g1BergenRenderContextV552 = context;
  }
  const id = target.dataset.g1bpCompetitorV543 || target.dataset.g1bpNameV543 ||
    target.dataset.g1bpDomainV543 || target.dataset.g1bpDeleteV543 ||
    target.dataset.g1bpFoundKeywordV550 || target.dataset.g1bpSearchPhotoRemoveV569;
  return { section, ...context, competitor: context.entry.competitors.find((row) => row.id === id) };
}

function g1BergenRefreshStatusV543(section, entry, jtbds) {
  const status = section.hasAttribute("data-g1bp-company")
    ? g1BergenStatusV543(entry, null, jtbds) : projectComparisonProductStatus(entry);
  if (section.hasAttribute("data-g1bp-company")) {
    const header = section.querySelector(".project-comparison-heading-meta");
    const pill = header?.querySelector(".status-pill");
    if (status.total && !pill) header?.insertAdjacentHTML("afterbegin",
      g1CompetitorStatusPillV539(status.status).replace('class="status-pill', 'data-status-block="project-comparison" class="status-pill'));
    if (!status.total) pill?.remove();
    else {
      const current = header?.querySelector(".status-pill");
      if (current) { current.className = `status-pill status-${status.status}`; current.textContent = STATUS_LABELS[status.status] || status.status; }
    }
    const meta = section.querySelector("[data-g1bp-status-meta-v543]");
    if (meta) {
      meta.textContent = `${status.total ? `${status.filled}/${status.total} ответов близких и дальних конкурентов · ` : ""}${entry.competitors.length} колонок`;
      if (status.total) meta.setAttribute("data-status-block-meta", "project-comparison");
      else meta.removeAttribute("data-status-block-meta");
    }
    return;
  }
  const pill = section.querySelector(".project-comparison-heading .status-pill");
  if (pill) {
    pill.className = `status-pill status-${status.status}`;
    pill.textContent = STATUS_LABELS[status.status] || status.status;
  }
  const meta = section.querySelector("[data-g1bp-status-meta-v543]");
  if (meta) meta.textContent = `${status.filled}/${status.total} ответов · ${entry.competitors.length} конкурентов`;
}

function g1BergenRefreshClassificationV581(section, entry, competitor, product, jtbds, typeChanged) {
  if (section?.hasAttribute("data-g1bp-company"))
    return g1CompanyComparisonRefreshPage(section, entry, jtbds[0]);
  return false;
}

function g1BergenAppendCompetitorV580(section, entry, competitor, ctx, jtbds) {
  if (section?.hasAttribute("data-g1bp-company")) {
    g1CompanyComparisonFilters.set(state, "");
    g1CompanyComparisonPages.set(state, Math.floor((entry.competitors.length - 1) / G1_COMPANY_COMPARISON_PAGE_SIZE));
    return g1CompanyComparisonRefreshPage(section, entry, jtbds[0]);
  }
  return false;
}

function g1BergenRemoveCompetitorV580(section, entry, removedIndex) {
  if (section?.hasAttribute("data-g1bp-company"))
    return g1CompanyComparisonRefreshPage(section, entry, g1CompanyComparisonGroups()[0]);
  return false;
}

function g1BergenRefreshTableV580(section, entry, product, jtbds) {
  if (section?.hasAttribute("data-g1bp-company")) {
    return g1CompanyComparisonRefreshPage(section, entry, jtbds[0]);
  }
  if (section?.hasAttribute("data-g1pc-unified")) {
    const ctx = g1BergenScopeContext(product);
    g1pcCriteriaRefreshV603(section, entry, ctx, jtbds);
    return;
  }
  renderGate();
}

document.addEventListener("toggle", (event) => {
  const key = event.target?.dataset?.g1bpSearchKeyV548;
  if (!key) return;
  if (event.target.open) G1_BERGEN_SEARCH_OPEN_V548.add(key);
  else G1_BERGEN_SEARCH_OPEN_V548.delete(key);
}, true);

document.addEventListener("focusin", (event) => {
  const field = event.target;
  if (field?.value === "0" && field.matches?.(
    '[data-g1bp-search-field-v569="rating"], [data-g1bp-search-field-v569="reviews"]',
  )) field.select();
});

document.addEventListener("input", (event) => {
  const target = event.target;
  if (!target.closest?.("[data-g1bp-product-v543], [data-g1bp-company]")) return;
  // The company section also contains draft forms and read-only filters.
  // Resolve a persisted competitor only for fields owned by this table.
  if (!target.matches?.("[data-g1bp-cta-index-v576], [data-g1bp-ad-part-v572], [data-g1bp-ad-extra-v572], [data-g1bp-search-field-v569], [data-g1bp-name-v543], [data-g1bp-domain-v543], [data-g1bp-field-v543]")) return;
  const { section, entry, jtbds, competitor, workspace } = g1BergenFindV543(target);
  if (!competitor) return;
  // Product selectors evaluate every product in the gate. Their readiness
  // does not need to be rebuilt between keystrokes in a focused editor.
  const saveTextEdit = () => g1BergenScheduleSearchSaveV569(workspace,
    section.hasAttribute("data-g1bp-product-v543") ? { skipProductSelectorRefresh: true } : {});
  if (section.hasAttribute("data-g1bp-company") &&
      (target.dataset.g1bpCtaIndexV576 !== undefined || target.dataset.g1bpSearchFieldV569 ||
        target.dataset.g1bpFieldV543 === "price")) return;
  if (target.dataset.g1bpCtaIndexV576 !== undefined) {
    const index = Number(target.dataset.g1bpCtaIndexV576);
    const extras = competitor.bergenV543.additionalCtasV576;
    if (!Number.isInteger(index) || index < 0 || (index > 0 && (!Array.isArray(extras) || index > extras.length))) return;
    if (index === 0) competitor.bergenV543.cta = target.value;
    else extras[index - 1] = target.value;
    g1BergenSyncSearchGrowV573(target);
    g1BergenRefreshStatusV543(section, entry, jtbds);
    saveTextEdit();
    return;
  }
  if (target.dataset.g1bpAdPartV572) {
    const part = target.dataset.g1bpAdPartV572;
    if (part !== "title" && part !== "description") return;
    if (/\r|\n/.test(target.value))
      target.value = target.value.replace(/\s*\r?\n\s*/g, " ");
    g1BergenSyncSearchGrowV573(target);
    competitor.bergenV543.advertisements = g1BergenSetSearchAdPartV572(
      competitor.bergenV543.advertisements, part, target.value);
    g1BergenRefreshStatusV543(section, entry, jtbds);
    saveTextEdit();
    return;
  } else if (target.dataset.g1bpAdExtraV572 !== undefined) {
    const lines = String(competitor.bergenV543.advertisements || "").split(/\r?\n/);
    competitor.bergenV543.advertisements = [lines[0] || "", target.value].join("\n");
    g1BergenRefreshStatusV543(section, entry, jtbds);
    saveTextEdit();
    return;
  } else if (target.dataset.g1bpSearchFieldV569) {
    const key = target.dataset.g1bpSearchFieldV569;
    if (!["rating", "reviews", "details"].includes(key)) return;
    if (key === "details") {
      if (/\r|\n/.test(target.value)) target.value = target.value.replace(/\s*\r?\n\s*/g, " ");
      g1BergenSyncSearchGrowV573(target);
    }
    (competitor.bergenV543.searchPreviewV569 ||= {})[key] = target.value;
    saveTextEdit();
    return;
  } else if (target.dataset.g1bpNameV543) {
    competitor.name = target.value;
    if (section.hasAttribute("data-g1bp-company")) {
      const index = entry.competitors.indexOf(competitor);
      const title = section.querySelector(`[data-g1bp-head-v543="${CSS.escape(competitor.id)}"] .g1bp-head-actions-v543 strong`);
      const name = section.querySelector(`[data-company-competitor-name="${CSS.escape(competitor.id)}"]`);
      const label = g1BergenCompetitorTitleV580(competitor, index, [{ company: true }]);
      if (title) title.textContent = label;
      if (name) name.textContent = label;
    }
  } else if (target.dataset.g1bpDomainV543) {
    // A partial URL is expected while typing. Commit only after validation on
    // change so an invalid intermediate value never replaces the saved site.
    const error = target.closest("label")?.querySelector("[aria-live]");
    if (error) error.textContent = "";
    return;
  } else if (target.dataset.g1bpFieldV543) {
    const key = target.dataset.g1bpFieldV543;
    if (key === "price") {
      const cursor = target.selectionStart;
      const cleanedBeforeCursor = cursor === null ? null :
        g1BergenCleanPriceV579(target.value.slice(0, cursor)).length;
      target.value = g1BergenCleanPriceV579(target.value);
      if (cleanedBeforeCursor !== null) target.setSelectionRange(cleanedBeforeCursor, cleanedBeforeCursor);
    }
    competitor.bergenV543[key] = target.value;
    g1BergenSyncSearchGrowV573(target);
    if (key === "price") {
      const measure = target.closest(".g1bp-price-shell-v579")?.querySelector(".g1bp-price-measure-v579");
      if (measure) measure.textContent = target.value || "—";
      const price = section.querySelector(`[data-g1bp-serp-v569="${CSS.escape(competitor.id)}"] [data-g1bp-serp-price-v574]`);
      if (price) price.textContent = target.value ? `${target.value} ₽` : "";
    } else if (key === "landingUrl") {
      const address = [...section.querySelectorAll("[data-g1bp-landing-address-v575]")]
        .find((node) => node.dataset.g1bpLandingAddressV575 === competitor.id);
      if (address) address.textContent = target.value || "Адрес страницы — в предпросмотре поиска";
    } else if (key === "advertisements") {
      g1BergenRefreshSearchV569(section, competitor);
    }
  } else return;
  g1BergenRefreshStatusV543(section, entry, jtbds);
  saveTextEdit();
});

const G1_BERGEN_PENDING_REORDER_V554 = new WeakMap();
function g1BergenSchedulePhraseReorderV554(list, entry, group, phraseKey) {
  const pending = G1_BERGEN_PENDING_REORDER_V554.get(list);
  if (pending) { pending.add(phraseKey); return; }
  const changed = new Set([phraseKey]);
  G1_BERGEN_PENDING_REORDER_V554.set(list, changed);
  // Keep the selected native control attached until its change event ends.
  requestAnimationFrame(() => {
    G1_BERGEN_PENDING_REORDER_V554.delete(list);
    if (!list.isConnected) return;
    const scrollTop = list.scrollTop;
    const rows = new Map([...list.children].map((row) =>
      [row.querySelector("[data-g1bp-keyword-key-v550]")?.dataset.g1bpKeywordKeyV550, row]));
    const sorted = g1BergenSortedPhrasesV551(entry, group);
    const positions = new Map(sorted.map((phrase, index) => [phrase.key, index]));
    [...changed].sort((left, right) => positions.get(right) - positions.get(left))
      .forEach((key) => {
        const index = positions.get(key);
        if (index === undefined) return;
        const row = rows.get(key), next = rows.get(sorted[index + 1]?.key) || null;
        if (row && row.nextElementSibling !== next) list.insertBefore(row, next);
      });
    list.scrollTop = scrollTop;
  });
}

function g1BergenSyncRelevanceUiV554(productId, phraseKey, value, context = {}) {
  const section = context.section || [...document.querySelectorAll("[data-g1bp-product-v543]")]
    .find((node) => node.dataset.g1bpProductV543 === productId);
  if (!section) return;
  const entry = context.entry || state.projectComparison?.productsById?.[productId];
  const cached = g1BergenRenderContextV552;
  const jtbds = context.jtbds ||
    (cached?.workspace === state && cached.productId === productId && cached.entry === entry
      ? cached.jtbds : null) ||
    g1BergenJtbdsV543(context.product || guruV194Product(productId, state));
  if (!entry || !jtbds) return;
  const ratings = entry.keywordRelevanceByPhraseV549 || {};
  section.querySelectorAll("[data-g1bp-phrase-v549]").forEach((control) => {
    if (control.dataset.g1bpPhraseV549 === phraseKey) control.value = value;
  });
  section.querySelectorAll(".g1bp-search-details-v548").forEach((details) => {
    const id = details.querySelector("[data-g1bp-relevance-v549]")?.dataset.g1bpRelevanceV549;
    const group = jtbds.find((row) => row.id === id);
    if (!group?.phrases.some((phrase) => phrase.key === phraseKey)) return;
    const rated = group.phrases.filter((phrase) => G1_BERGEN_RELEVANCE_V549.some(([value]) => ratings[phrase.key] === value)).length;
    const count = details.querySelector("summary span");
    if (count) count.textContent = `Фраз: ${group.phrases.length} · оценено: ${rated} · выбрано: ${g1BergenSelectedKeywordKeysV550(entry, group).size}`;
    const list = details.querySelector(".g1bp-phrase-list-v548");
    if (list) g1BergenSchedulePhraseReorderV554(list, entry, group, phraseKey);
    if (g1BergenSelectedKeywordKeysV550(entry, group).has(phraseKey))
      details.closest("tr")?.querySelectorAll("[data-g1bp-keywords-for-v550]").forEach((slot) => {
        const rowCompetitor = entry.competitors.find((item) => item.id === slot.dataset.g1bpKeywordsForV550);
        if (rowCompetitor) slot.innerHTML = g1BergenCompetitorKeywordsV550(entry, rowCompetitor, group);
      });
  });
}

document.addEventListener("change", (event) => {
  const target = event.target;
  if (!target.closest?.("[data-g1bp-product-v543], [data-g1bp-company]")) return;
  // Unrelated controls inside Company (filters, paging) must never initialize
  // or migrate persisted competitor data merely because they changed.
  if (!["g1bpSearchFieldV569", "g1bpAdPartV572", "g1bpAdExtraV572",
    "g1bpRelevanceV549", "g1bpFoundKeywordV550", "g1bpDomainV543",
    "g1bpChoiceV543", "g1bpFieldV543", "g1bpNameV543"]
    .some(key => target.dataset[key] !== undefined)) return;
  const { section, entry, competitor, product, jtbds } = g1BergenFindV543(target);
  if (!entry || !jtbds) return;
  if (target.dataset.g1bpSearchFieldV569 || target.dataset.g1bpAdPartV572 || target.dataset.g1bpAdExtraV572 !== undefined) {
    if (["rating", "reviews"].includes(target.dataset.g1bpSearchFieldV569) && !target.value.trim())
      target.value = "0";
    g1BergenScheduleSearchSaveV569(state);
    return;
  }
  if (target.dataset.g1bpRelevanceV549 !== undefined) {
    const jtbdId = target.dataset.g1bpRelevanceV549;
    const phraseKey = target.dataset.g1bpPhraseV549;
    const jtbd = jtbds.find((row) => row.id === jtbdId);
    if (!jtbd?.phrases.some((phrase) => phrase.key === phraseKey) ||
        !["", ...G1_BERGEN_RELEVANCE_V549.map(([value]) => value)].includes(target.value)) return;
    entry.keywordRelevanceByPhraseV549[phraseKey] = target.value;
    if (!section.hasAttribute("data-g1bp-company"))
      guruGate1UpdateKeywordRelevanceUiV553(section.dataset.g1bpProductV543, phraseKey, target.value);
    g1BergenSyncRelevanceUiV554(section.dataset.g1bpProductV543, phraseKey, target.value,
      { section, entry, jtbds });
    target.focus({ preventScroll: true });
    flashSaving({ skipDerivedRefresh: true });
    return;
  }
  if (target.dataset.g1bpFoundKeywordV550 !== undefined) {
    const jtbd = jtbds.find((row) => row.id === target.dataset.g1bpKeywordJtbdV550);
    if (!competitor || !jtbd?.phrases.some((phrase) => phrase.key === target.value)) return;
    const beforeCount = g1BergenMatchedJtbdCountV581(competitor, jtbds);
    const beforeType = g1BergenTypeV543(competitor, jtbds);
    if (section.hasAttribute("data-g1bp-company") && typeof g1CompanySetFound === "function") {
      if (!g1CompanySetFound(entry, competitor, target.value, target.checked)) return;
    } else {
      const found = new Set(competitor.foundPhraseKeysV539 || []);
      if (target.checked) found.add(target.value);
      else found.delete(target.value);
      competitor.foundPhraseKeysV539 = [...found];
    }
    section.querySelectorAll("[data-g1bp-found-keyword-v550]").forEach((control) => {
      if (control.dataset.g1bpFoundKeywordV550 === competitor.id && control.value === target.value)
        control.checked = target.checked;
    });
    if (beforeCount !== g1BergenMatchedJtbdCountV581(competitor, jtbds) &&
        !g1BergenRefreshClassificationV581(section, entry, competitor, product, jtbds,
          beforeType !== g1BergenTypeV543(competitor, jtbds)))
      g1BergenRefreshTableV580(section, entry, product, jtbds);
    g1BergenRefreshStatusV543(section, entry, jtbds);
    if (section.hasAttribute("data-g1bp-company") && typeof g1CompanyFoundKeywordChanged === "function")
      g1CompanyFoundKeywordChanged(section, entry, competitor, jtbds[0], target.value);
    flashSaving({ skipDerivedRefresh: true });
    return;
  }
  if (!competitor) return;
  if (target.dataset.g1bpDomainV543) {
    const raw = target.value.trim();
    const domain = projectComparisonProductDomainV538(raw);
    const error = target.closest("label")?.querySelector("[aria-live]");
    if (raw && !domain) {
      if (error) error.textContent = "Введите домен или URL сайта либо магазина.";
      return;
    }
    if (error) error.textContent = "";
    competitor.domain = raw;
    competitor.siteDomainV538 = domain;
  } else if (target.dataset.g1bpChoiceV543) {
    const oldType = g1BergenTypeV543(competitor, jtbds);
    competitor.bergenV543[target.dataset.g1bpChoiceV543] = target.value;
    if (section.hasAttribute("data-g1bp-company") && target.dataset.g1bpChoiceV543 === "similarity" &&
        competitor.classificationV539?.sameMarket === "yes")
      competitor.classificationV539.sameBusiness = target.value;
    if (target.dataset.g1bpChoiceV543 === "similarity" &&
        !g1BergenRefreshClassificationV581(section, entry, competitor, product, jtbds,
          oldType !== g1BergenTypeV543(competitor, jtbds)))
      g1BergenRefreshTableV580(section, entry, product, jtbds);
  } else if (!target.dataset.g1bpFieldV543 && !target.dataset.g1bpNameV543) return;
  if (target.dataset.g1bpFieldV543 || target.dataset.g1bpNameV543) {
    g1BergenScheduleSearchSaveV569(state);
    g1BergenRefreshStatusV543(section, entry, jtbds);
    return;
  }
  g1BergenRefreshStatusV543(section, entry, jtbds);
  flashSaving({ skipDerivedRefresh: true });
});

document.addEventListener("change", async (event) => {
  const input = event.target?.closest?.("[data-g1bp-search-photo-v569]");
  if (!input?.closest("[data-g1bp-product-v543]")) return;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  const { section, entry, competitor, workspace } = g1BergenFindV543(input);
  if (!competitor) return;
  const status = input.closest(".g1bp-serp-photo-v569, .g1bp-landing-photo-v575")?.querySelector("[data-g1bp-search-photo-status-v569]");
  if (status) status.textContent = "Подготавливаю фото…";
  try {
    const image = await g1BergenPrepareSearchPhotoV569(file);
    if (state !== workspace || !entry.competitors.includes(competitor)) return;
    (competitor.bergenV543.searchPreviewV569 ||= {}).image = image;
    if (status?.isConnected) status.textContent = "Фото сохранено";
    const remove = input.closest(".g1bp-serp-photo-v569")?.querySelector("[data-g1bp-search-photo-remove-v569]");
    if (remove) remove.hidden = false;
    if (section?.isConnected) g1BergenRefreshSearchV569(section, competitor);
    flashSaving();
  } catch (error) {
    if (status?.isConnected) status.textContent = error?.message || "Не удалось загрузить фото.";
  }
});

document.addEventListener("change", async (event) => {
  const input = event.target?.closest?.("[data-g1bp-own-search-photo-v569]");
  if (!input) return;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  const workspace = state;
  const product = guruV194Product(input.dataset.g1bpOwnSearchPhotoV569, workspace);
  const page = product && g3ProductJourneyPageSource(product).row;
  const section = input.closest("[data-g1bp-product-v543]");
  const status = input.closest(".g1bp-serp-photo-v569, .g1bp-landing-photo-v575")?.querySelector("[data-g1bp-search-photo-status-v569]");
  if (!page) return;
  if (status) status.textContent = "Подготавливаю фото…";
  try {
    if (v22ProductGalleryPhotos(page).length >= V22_PRODUCT_GALLERY_MAX_PHOTOS)
      throw new Error(`Достигнут лимит фото в ${guruGateLabel("gate-1")}. Удалите лишнее фото в карточке товара.`);
    const photo = await v22PrepareProductPhoto(file);
    if (state !== workspace || !g3ProductJourneyPageSource(product).row ||
        g3ProductJourneyPageSource(product).row !== page) return;
    page.productGalleryPhotos.push(photo);
    page.productGalleryMainPhotoId = photo.id;
    if (section?.isConnected) {
      const context = g1BergenScopeContext(product);
      const preview = section.querySelector('tr[data-g1bp-row-v543="Как выглядит в поиске"] .g1bp-own-v543 .g1bp-serp-v569');
      if (preview) preview.outerHTML = g1BergenOwnSearchV569(context);
      const compactPreview = section.querySelector('.g1-company-compare-own .g1bp-serp-v569');
      if (compactPreview) compactPreview.outerHTML = g1BergenOwnSearchV569(context, { hideNote: section.hasAttribute("data-g1pc-unified") });
      const landingPhoto = section.querySelector('tr[data-g1bp-row-v543="Мини версия посадочной страницы"] .g1bp-own-v543 [data-g1bp-landing-photo-v575="own"]');
      if (landingPhoto) landingPhoto.innerHTML = g1BergenLandingPhotoV575(photo.dataUrl, product.name, { ownProductId: product.id });
      const compactLandingPhoto = section.querySelector('.g1-company-compare-own [data-g1bp-landing-photo-v575="own"]');
      if (compactLandingPhoto) compactLandingPhoto.innerHTML = g1BergenLandingPhotoV575(photo.dataUrl, product.name);
    }
    flashSaving();
  } catch (error) {
    if (status?.isConnected) status.textContent = error?.message || "Не удалось загрузить фото.";
  }
});

document.addEventListener("click", (event) => {
  const button = event.target?.closest?.("[data-g1bp-search-photo-remove-v569]");
  if (!button?.closest("[data-g1bp-product-v543]")) return;
  const { section, competitor } = g1BergenFindV543(button);
  if (!competitor?.bergenV543?.searchPreviewV569?.image) return;
  delete competitor.bergenV543.searchPreviewV569.image;
  button.hidden = true;
  const status = button.closest(".g1bp-serp-photo-v569")?.querySelector("[data-g1bp-search-photo-status-v569]");
  if (status) status.textContent = "Фото удалено";
  g1BergenRefreshSearchV569(section, competitor);
  flashSaving();
});

document.addEventListener("click", (event) => {
  const button = event.target?.closest?.("[data-g1bp-own-toggle-v577]");
  if (!button) return;
  const { section, entry } = g1BergenFindV543(button);
  const scroll = section?.querySelector(".g1bp-scroll-v543");
  const ownHeader = scroll?.querySelector("thead .g1bp-own-v543");
  if (!entry?.competitors.length || !scroll || !ownHeader) return;
  const previousWidth = ownHeader.getBoundingClientRect().width;
  const previousScroll = scroll.scrollLeft;
  entry.ownColumnCollapsedV577 = !entry.ownColumnCollapsedV577;
  scroll.classList.toggle("is-own-collapsed-v577", entry.ownColumnCollapsedV577);
  scroll.querySelectorAll("tbody .g1bp-own-v543").forEach((cell) => {
    if (entry.ownColumnCollapsedV577) cell.setAttribute("aria-hidden", "true");
    else cell.removeAttribute("aria-hidden");
  });
  button.setAttribute("aria-expanded", String(!entry.ownColumnCollapsedV577));
  button.setAttribute("aria-label", `${entry.ownColumnCollapsedV577 ? "Развернуть" : "Свернуть"} ${section.hasAttribute("data-g1bp-company") ? "колонку нашей компании" : "колонку нашего продукта"}`);
  button.title = button.getAttribute("aria-label");
  button.querySelector("span").textContent = entry.ownColumnCollapsedV577 ? "▶" : "◀";
  scroll.scrollLeft = entry.ownColumnCollapsedV577
    ? Math.max(0, previousScroll + ownHeader.getBoundingClientRect().width - previousWidth) : 0;
  flashSaving({ skipDerivedRefresh: true });
});

document.addEventListener("click", (event) => {
  const button = event.target?.closest?.("[data-g1bp-cta-add-v576], [data-g1bp-cta-remove-v576]");
  if (!button?.closest("[data-g1bp-product-v543]")) return;
  const { section, entry, jtbds, competitor, workspace } = g1BergenFindV543(button);
  if (!competitor) return;
  const data = competitor.bergenV543;
  if (!Array.isArray(data.additionalCtasV576)) data.additionalCtasV576 = [];
  let focusIndex = -1;
  if (button.dataset.g1bpCtaAddV576 !== undefined) {
    if (!data.ctaVisibleV576 && !String(data.cta || "").trim() && !data.additionalCtasV576.length) {
      data.ctaVisibleV576 = true;
      focusIndex = 0;
    } else {
      data.additionalCtasV576.push("");
      focusIndex = data.additionalCtasV576.length;
    }
  } else {
    const index = Number(button.dataset.g1bpCtaRemoveV576);
    if (!Number.isInteger(index) || index < 0 || index > data.additionalCtasV576.length) return;
    if (index === 0) {
      data.ctaVisibleV576 = data.additionalCtasV576.length > 0;
      data.cta = data.additionalCtasV576.shift() || "";
    } else data.additionalCtasV576.splice(index - 1, 1);
  }
  const list = button.closest("[data-g1bp-cta-list-v576]");
  if (list) {
    list.outerHTML = g1BergenCompetitorCtasV576(competitor);
    if (focusIndex >= 0) {
      const current = [...section.querySelectorAll("[data-g1bp-cta-list-v576]")]
        .find((node) => node.dataset.g1bpCtaListV576 === competitor.id);
      current?.querySelector(`[data-g1bp-cta-index-v576="${focusIndex}"]`)?.focus();
    }
  }
  g1BergenRefreshStatusV543(section, entry, jtbds);
  g1BergenScheduleSearchSaveV569(workspace);
});

document.addEventListener("click", (event) => {
  const target = event.target.closest?.("[data-g1bp-select-keyword-v550], [data-g1bp-add-v543], [data-g1bp-delete-v543]");
  if (!target) return;
  const { section, entry, competitor, product, jtbds } = g1BergenFindV543(target);
  if (!entry) return;
  if (target.dataset.g1bpSelectKeywordV550 !== undefined) {
    const jtbd = jtbds.find((row) => row.id === target.dataset.g1bpSelectKeywordV550);
    const phraseKey = target.dataset.g1bpKeywordKeyV550;
    if (!jtbd?.phrases.some((phrase) => phrase.key === phraseKey)) return;
    const selected = g1BergenSelectedKeywordKeysV550(entry, jtbd);
    if (selected.has(phraseKey)) selected.delete(phraseKey);
    else selected.add(phraseKey);
    entry.selectedKeywordKeysByJtbdV550[jtbd.id] = jtbd.phrases
      .filter((phrase) => selected.has(phrase.key)).map((phrase) => phrase.key);
    target.setAttribute("aria-pressed", String(selected.has(phraseKey)));
    target.title = selected.has(phraseKey) ? "Убрать фразу из колонок конкурентов" : "Показать фразу у конкурентов";
    const row = target.closest("tr");
    const count = target.closest(".g1bp-jtbd-search-v548")?.querySelector(".g1bp-search-details-v548 summary span");
    if (count) {
      const rated = jtbd.phrases.filter((phrase) => G1_BERGEN_RELEVANCE_V549.some(([value]) =>
        entry.keywordRelevanceByPhraseV549?.[phrase.key] === value)).length;
      count.textContent = `Фраз: ${jtbd.phrases.length} · оценено: ${rated} · выбрано: ${selected.size}`;
    }
    row?.querySelectorAll("[data-g1bp-keywords-for-v550]").forEach((slot) => {
      const rowCompetitor = entry.competitors.find((item) => item.id === slot.dataset.g1bpKeywordsForV550);
      if (rowCompetitor) slot.innerHTML = g1BergenCompetitorKeywordsV550(entry, rowCompetitor, jtbd);
    });
    // This click changes saved data even though it emits no input/change event.
    if (typeof _guruTabDirty !== "undefined") _guruTabDirty = true;
    flashSaving();
    return;
  }
  if (target.dataset.g1bpAddV543 !== undefined) {
    const added = { id: makeId(product.scope === "company" ? "comparison-company-competitor" : "comparison-product-competitor"), name: "", domain: "",
      siteDomainV538: "", classificationV539: { sameMarket: "", sameBusiness: "" },
      foundPhraseKeysV539: [], stepsV539: {}, bergenV543: {}, bergenMigratedV543: true };
    entry.competitors.push(added);
    let updated = false;
    try {
      updated = g1BergenAppendCompetitorV580(section, entry, added, g1BergenScopeContext(product), jtbds);
    } catch (error) { console.warn("Не удалось добавить колонку без обновления таблицы", error); }
    if (!updated) g1BergenRefreshTableV580(section, entry, product, jtbds);
  } else {
    if (!competitor || (!target.hasAttribute("data-g1pc-inline-confirmed") && !window.confirm(`Удалить «${competitor.name || competitor.domain || "конкурента"}» из таблицы? Все его данные сохранятся в архиве.`))) return;
    const removedIndex = entry.competitors.indexOf(competitor);
    entry.archivedCompetitorsV540 = Array.isArray(entry.archivedCompetitorsV540) ? entry.archivedCompetitorsV540 : [];
    entry.archivedCompetitorsV540.push(competitor);
    entry.competitors = entry.competitors.filter((row) => row.id !== competitor.id);
    entry.candidatesV539 = (entry.candidatesV539 || []).filter((row) => row.id !== competitor.id);
    if (!g1BergenRemoveCompetitorV580(section, entry, removedIndex))
      g1BergenRefreshTableV580(section, entry, product, jtbds);
    if (section.hasAttribute("data-g1bp-company"))
      g1CompanyComparisonSuggestionRefresh(section, entry, jtbds[0]);
  }
  // A structural click must protect the in-memory deletion/addition from a
  // stale storage event in another tab until the queued save is committed.
  if (typeof _guruTabDirty !== "undefined") _guruTabDirty = true;
  g1BergenRefreshStatusV543(section, entry, jtbds);
  flashSaving({ skipDerivedRefresh: true });
});
