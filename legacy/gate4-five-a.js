/* Gate 4 only: company and product presentations. Source records and shared
   Gate 3 definitions keep their original identities and payloads. */
const G4_FIVE_A_VERSION_V523 = "gate4-five-a-v523";
const G4_FIVE_A_STAGES_V523 = Object.freeze([
  { key: "aware", title: "Узнал (Aware)" },
  { key: "appeal", title: "Понравился (Appeal)" },
  { key: "ask", title: "Изучает (Ask)" },
  { key: "act", title: "Покупает (Act)" },
  { key: "advocate", title: "Рекомендует (Advocate)" },
]);

const G4_FIVE_A_COMPANY_V523 = Object.freeze({
  aware: [{ id: "pr_publications", title: "PR-публикации", service: "Сервис требует выбора", chooseService: true, channel: /(?:^|\s)pr(?:\s|$)|pr-публикац|пиар/i }],
  appeal: [{ id: "articles_cases", title: "Статьи / кейсы", service: "Tilda Потоки" }],
  ask: [
    { id: "yandex_organization", title: "Карточка организации", service: "Яндекс Бизнес / Яндекс Карты", channel: /яндекс.*(?:бизнес|карты)|yandex.*(?:business|maps)/i },
    { id: "google_organization", title: "Карточка организации", service: "Google Business Profile", channel: /google.*business/i },
    { id: "online_chat", title: "Онлайн-чат", service: "JivoChat (виджет Tilda)" },
  ],
  act: [
    { id: "online_payment", title: "Онлайн-оплата", service: "ЮKassa / CloudPayments / Т-Банк / Робокасса", note: "Платёжные системы Tilda" },
    { id: "abandoned_cart", title: "Письма о брошенной корзине", service: "Внешний сервис — требует выбора", note: "Tilda не умеет отправлять письма о брошенной корзине", chooseService: true },
  ],
  advocate: [
    { id: "email_crm", title: "Email-рассылки", service: "Unisender", channel: /email|e-mail|unisender|рассылк/i },
    { id: "review_collection", title: "Сбор отзывов", service: "Яндекс Отзывы и Яндекс Карты", channel: /яндекс.*(?:карты|отзывы)/i },
    { id: "referral", title: "Реферальная программа", service: "Промокоды Tilda", instanceId: "g3-5a-advocate-referral" },
    { id: "loyalty", title: "Программа лояльности", service: "Внешний сервис — требует выбора", note: "В Tilda нет программы лояльности", chooseService: true },
  ],
});

const G4_PRODUCT_PLAN_CAMPAIGNS = Object.freeze({
  rsya: { id: "rsya", title: "Яндекс Директ / РСЯ", service: "Яндекс Директ / РСЯ", protected: true, matches: (channel) => g4IsYandexRsyaChannel(channel) },
  master: { id: "master_campaign", title: "Яндекс Директ / Мастер кампаний", service: "Яндекс Директ / Мастер кампаний", matches: (channel) => /яндекс.*директ.*мастер кампаний/i.test(g4FiveChannelTextV523(channel)) },
  vk: { id: "vk_target", title: "Таргет · VK Реклама", service: "VK Реклама", matches: (channel) => /(?:vk|вк|вконтакте).*?(?:ads|таргет|реклама)/i.test(g4FiveChannelTextV523(channel)) && !/контент/i.test(g4FiveChannelTextV523(channel)) },
  search: { id: "yandex_search", title: "Яндекс Директ / Поиск", service: "Яндекс Директ / Поиск", protected: true, matches: (channel) => g4IsYandexSearchChannel(channel) },
});

const __g4FivePrevProductionHtmlV523 = gate4ProductionHtml;
const __g4FivePrevLaunchHtmlV523 = g4CampaignLaunchCenterHtml;

function g4FiveTextV523(value) {
  return String(value ?? "").replace(/Банне\uFFFD+ы/gi, "Баннеры");
}

function g4FiveChannelTextV523(channel) {
  return [channel?.channel, channel?.platform, channel?.type].filter(Boolean).join(" ");
}

function g4FiveChannelExcludedV523(channel) {
  return /^(?:not_required|not_needed|not_applicable|excluded|не требуется)$/i
    .test(String(channel?.status || "").trim());
}

function g4FiveServiceRequiredV523(channels, matches) {
  const rows = channels.filter(matches);
  return !rows.length || rows.some((channel) => !g4FiveChannelExcludedV523(channel));
}

/* Legacy renderers contain ensure helpers for other Gates. Their read view
   runs on a private copy; input handlers still address the original stores. */
function g4FiveReadViewV523(render) {
  if (!state) return render();
  const original = state;
  state = structuredClone(original);
  try { return render(); }
  finally { state = original; }
}

/* Disclosure clicks keep the existing Gate 4 DOM. Render an individual body
   only on its first opening; closing and reopening reuse that body. */
function g4FiveCampaignElementV546(button) {
  const key = button?.dataset.g4campToggle;
  if (!key) return null;
  const html = g4FiveReadViewV523(() => {
    const channels = g4LaunchChannels();
    const campaigns = g4EnsureLaunchCampaigns();
    const selected = g4ProductPickSelected(state);
    const products = [...new Set([selected?.id, selected?.name,
      campaigns[key]?.product, ...g4LaunchProducts()].filter(Boolean))];
    for (const product of products) {
      const channel = channels.find((item) => g4CampaignStateKey(product, item.key) === key);
      if (!channel) continue;
      const index = channels.filter((item) => item.launchType === channel.launchType).indexOf(channel);
      return g4CampaignRowHtml(channel, campaigns[key] || {}, index, product);
    }
    return "";
  });
  if (!html) return null;
  const template = document.createElement("template");
  template.innerHTML = html;
  return template.content.firstElementChild;
}

function g4FiveDirectBodyV546(card) {
  return [...(card?.children || [])].find((node) =>
    node.matches?.(".g1-card-body, .g4-campaign-row")) || null;
}

function g4FiveSetBodyOpenV546(card, body, open, button, marker) {
  card.classList.toggle("is-open", open);
  if (body) body.style.display = open ? "" : "none";
  button?.setAttribute("aria-expanded", String(open));
  if (marker) marker.textContent = open ? "свернуть ▾" : "развернуть ▸";
}

function g4FiveFastCampaignToggleV546(button, open) {
  if (!button?.closest(".g4five-map-v523, [data-g4-product-tool-slot-v1]")) return false;
  const card = button.closest(".g1-card, .g4-campaign-shell");
  if (!card) return false;
  let body = g4FiveDirectBodyV546(card);
  if (open && !body) {
    const rendered = g4FiveCampaignElementV546(button);
    body = g4FiveDirectBodyV546(rendered);
    if (!body) return false;
    [...rendered.attributes].filter((attr) => attr.name.startsWith("data-")).forEach((attr) =>
      card.setAttribute(attr.name, attr.value));
    card.insertBefore(body, card.querySelector(":scope > .g4-aware-banners-v522"));
  }
  g4FiveSetBodyOpenV546(card, body, open, button);
  const mark = button.querySelector(".g4-toggle-mark");
  if (mark) mark.textContent = open ? "Свернуть" : "Открыть";
  return true;
}

function g4FiveFastCampaignStepToggleV546(button, open) {
  if (!button?.closest(".g4five-map-v523, [data-g4-product-tool-slot-v1]")) return false;
  const card = button.closest(".g1-card");
  if (!card) return false;
  let body = g4FiveDirectBodyV546(card);
  if (open && !body) {
    const campaignCard = card.parentElement?.closest(".g1-card, .g4-campaign-shell");
    const campaignButton = campaignCard?.querySelector(":scope > [data-g4camp-toggle]");
    const rendered = g4FiveCampaignElementV546(campaignButton);
    const attr = button.hasAttribute("data-g4sb-step") ? "data-g4sb-step" : "data-g4rsya-v453-step";
    const key = button.getAttribute(attr);
    const renderedButton = [...(rendered?.querySelectorAll(`[${attr}]`) || [])]
      .find((node) => node.getAttribute(attr) === key);
    body = g4FiveDirectBodyV546(renderedButton?.closest(".g1-card"));
    if (!body) return false;
    card.append(body);
  }
  g4FiveSetBodyOpenV546(card, body, open, button,
    button.lastElementChild?.lastElementChild);
  return true;
}

function g4FiveFastSearchUnitToggleV546(button, open) {
  if (!button?.closest(".g4five-map-v523, [data-g4-product-tool-slot-v1]")) return false;
  const card = button.closest(".g1-card");
  if (!card) return false;
  let body = g4FiveDirectBodyV546(card);
  if (open && !body) {
    const product = button.dataset.g4sbProduct;
    const id = button.dataset.g4sbUnitToggle;
    const html = g4FiveReadViewV523(() => {
      const build = ensureGate4SearchBuild(product);
      const index = build.groupRows.findIndex((row) => row.clusterId === id);
      if (index < 0) return "";
      return g4sbGroupCardHtml(product, build.groupRows[index], index,
        build.groupRows, (build.adsRows || {})[index] || [{}]);
    });
    const template = document.createElement("template");
    template.innerHTML = html;
    body = g4FiveDirectBodyV546(template.content.firstElementChild);
    if (!body) return false;
    card.append(body);
  }
  g4FiveSetBodyOpenV546(card, body, open, button,
    button.lastElementChild?.lastElementChild);
  return true;
}

function g4FiveFastSectionToggleV546(button, open) {
  const section = button?.closest(".g4-campaign-section, .g1-section");
  if (!section?.closest(".g4five-map-v523, [data-g4-product-tool-slot-v1]")) return false;
  const body = [...section.children].find((node) =>
    node.matches?.(".g4-campaign-list, .g1-section-body"));
  if (open && !body) return false;
  section.classList.toggle("is-open", open);
  if (body) body.style.display = open ? "" : "none";
  button.setAttribute("aria-expanded", String(open));
  return true;
}

function g4FiveLegacyItemsV523(productId = "") {
  const models = state?.gate3Gate4StructureV290?.byProduct || {};
  const selected = productId ? [models[productId]].filter(Boolean) : Object.values(models);
  return selected.flatMap((model) => [
    ...Object.values(model?.stages || {}).flatMap((stage) =>
      (stage?.groups || []).flatMap((group) => group?.items || [])),
    ...(model?.outside || []),
  ]);
}

function g4FiveLegacyItemV523(id, stageKey, productId = "") {
  const item = g4FiveLegacyItemsV523(productId).find((row) =>
    row?.toolId === id || row?.id === id || row?.instanceId === `g3-5a-${stageKey}-${id}`);
  const definition = (GATE3_EXECUTION_ITEMS_V282[stageKey] || []).find((row) => row.id === id);
  return { ...(definition || { id, resolver: "none" }), ...(item || {}),
    instanceId: item?.instanceId || `g3-5a-${stageKey}-${id}` };
}

function g4FiveServiceHtmlV523(service, note = "") {
  return `<span class="g4five-service-v523">${escapeHtml(g4FiveTextV523(service))}</span>${note ? `<span class="g4five-note-v523">${escapeHtml(note)}</span>` : ""}`;
}

function g4FiveSavedImplementationsV523(id, productId = "", instanceId = "") {
  const ids = new Set(g4FiveLegacyItemsV523(productId)
    .filter((item) => item?.id === id || item?.toolId === id || (instanceId && item?.instanceId === instanceId))
    .map((item) => item.implementationId).filter(Boolean));
  return (state?.gate4?.implementations || []).filter((row) => ids.has(row.id));
}

function g4FiveToolCardHtmlV523(tool, stageKey, productId = "", renderedImplementations = null) {
  if (!guruMarketingToolVisible(tool.id)) return "";
  let serviceChannels = [];
  if (tool.channel) {
    serviceChannels = g4LaunchChannels().filter((channel) => tool.channel.test(g4FiveChannelTextV523(channel)));
  }
  const item = g4FiveLegacyItemV523(tool.id, stageKey, productId);
  const stored = productId
    ? state?.gate4FiveAV523?.byProduct?.[productId]?.[tool.id]
    : state?.gate4FiveAV523?.company?.[tool.id];
  const service = stored?.service || tool.service;
  const legacyInstance = tool.savedOnly ? g3Gate4BuiltinInstanceIdV290(stageKey, tool.id) : "";
  const implementations = [];
  for (const implementation of g4FiveSavedImplementationsV523(tool.id, productId, legacyInstance)) {
    if (renderedImplementations?.has(implementation.id)) continue;
    renderedImplementations?.add(implementation.id);
    implementations.push(implementation);
  }
  if (tool.savedOnly && !implementations.length) return "";
  const channelRecords = !productId && /_organization$/.test(tool.id)
    ? serviceChannels.filter((channel) => !g4FiveChannelExcludedV523(channel)).flatMap((channel) =>
      Object.entries(state?.gate4Production?.campaigns || {}).filter(([key, campaign]) =>
        campaign?.product && key === g4CampaignStateKey(campaign.product, channel.key) &&
        ["decision", "campaignName", "objective", "landing", "budget", "utm", "creative", "launchStatus", "notes"]
          .some((field) => String(campaign[field] || "").trim())).map(([key, campaign]) => ({ key, channel, campaign })))
    : [];
  const source = tool.id === "articles_cases"
    ? g3ExecutionGate0ExtraResultV282("Портфолио / кейсы", `${guruGateLabel("gate-0")} · Портфолио / кейсы`)
    : null;
  const status = serviceChannels.length && serviceChannels.every(g4FiveChannelExcludedV523)
    ? "not_needed"
    : implementations.length ? g4ImplItemStatus(implementations[0]) : channelRecords.length ? "ready" : source?.target ? source.status : "no_implementation";
  const title = tool.fullTitle ? tool.title : `${tool.title} · ${service}`;
  return `<article class="g1-card g4five-card-v523" data-g4five-tool-v523="${escapeAttr(tool.id)}" data-g4five-scope-v523="${productId ? "product" : "company"}" data-g4five-instance-v523="${escapeAttr(tool.instanceId || item.instanceId)}"${legacyInstance ? ` data-g4-map-instance-v290="${escapeAttr(item.instanceId)}"` : ""} ${productId ? `data-product-id="${escapeAttr(productId)}"` : ""}>
    <div class="g1-card-header-static"><span class="g1-section-left"><span class="g1-card-title">${escapeHtml(title)}</span>${g4FiveServiceHtmlV523(service, tool.note)}</span><span class="status-pill status-${escapeAttr(status)}">${escapeHtml(status === "not_needed" ? "Не требуется" : STATUS_LABELS[status] || g3ExecutionStatusLabelV282(status))}</span></div>
    ${source?.target || implementations.length || channelRecords.length || tool.chooseService ? `<div class="g4five-card-body-v523">
      ${source?.target ? g4Gate3MapTargetLinkV290(source.target) : ""}
      ${tool.chooseService ? `<label class="g1-field"><span>Сервис</span><input class="g1-input ${stored?.service ? "is-filled" : "is-empty"}" value="${escapeAttr(stored?.service || "")}" placeholder="Название выбранного сервиса" data-g4five-service-input-v523="${escapeAttr(tool.id)}" /></label>` : ""}
      ${implementations.map((implementation) => g4Gate3MapImplementationCardV290({ ...item, label: title }, implementation, { embedded: true })).join("")}
      ${channelRecords.map(({ channel, campaign }, index) => `<details class="g4five-company-saved-v523"><summary>Сохранённая запись · ${escapeHtml(g4ProductIdDisplayNameV224(campaign.product))}</summary>${g4CampaignRowHtml(channel, campaign, index, campaign.product)}</details>`).join("")}
    </div>` : ""}
  </article>`;
}

function g4FiveDisplayCampaignHtmlV523(html, tool) {
  if (tool.protected) return html;
  const template = document.createElement("template");
  template.innerHTML = html;
  const title = template.content.querySelector(".g1-card-title");
  if (title) title.textContent = tool.title;
  const caption = template.content.querySelector(".g1-section-progress");
  if (caption) {
    caption.textContent = tool.service;
    caption.classList.add("g4five-service-v523");
  }
  const card = template.content.firstElementChild;
  card?.classList.add("g4five-card-v523");
  if (card) card.dataset.g4fiveToolV523 = tool.id;
  return template.innerHTML;
}

function g4FiveCampaignHtmlV523(context, tool) {
  const allMatches = context.channels.filter(tool.matches);
  const channels = allMatches.filter((channel) => !g4FiveChannelExcludedV523(channel));
  if (!channels.length) {
    const html = g4FiveToolCardHtmlV523({ ...tool, fullTitle: true }, "aware", context.productId);
    if (!allMatches.length) return html;
    const template = document.createElement("template");
    template.innerHTML = html;
    const card = template.content.firstElementChild;
    const pill = card?.querySelector(".status-pill");
    if (pill) {
      pill.className = "status-pill status-not_needed";
      pill.textContent = "Не требуется";
    }
    return template.innerHTML;
  }
  return channels.map((channel, index) => {
    const key = g4CampaignStateKey(context.productId, channel.key);
    context.renderedCampaigns.add(key);
    const html = g4CampaignRowHtml(channel, context.campaigns[key], index, context.productId);
    return `<div class="g4five-campaign-host-v523${tool.protected ? " g4five-protected-v523" : ""}" data-g4five-channel-v523="${escapeAttr(channel.key)}" data-g4five-tool-v523="${escapeAttr(tool.id)}">${g4FiveDisplayCampaignHtmlV523(html, tool)}</div>`;
  }).join("");
}

function g4FivePillStatusV545(pills, fallback = "idle") {
  const statuses = [...pills].map((pill) =>
    [...pill.classList].find((name) => name.startsWith("status-") && name !== "status-pill")?.slice(7) || "");
  if (!statuses.length) return fallback;
  if (statuses.every((status) => status === "not_needed")) return "unavailable";
  if (statuses.every((status) => status === "ready")) return "ready";
  if (statuses.some((status) => ["ready", "in_progress", "working", "done"].includes(status))) return "active";
  return fallback;
}

function g4FiveRowStatusV545(content, fallback = "idle") {
  const template = document.createElement("template");
  template.innerHTML = content;
  return g4FivePillStatusV545(template.content.querySelectorAll(".status-pill"), fallback);
}

function g4FivePaidPlatformStatusV545(product, platform) {
  const bucket = g4PaidSmmStoreV1(product.id);
  const config = bucket?.platforms?.[platform];
  if (config?.legalUnavailable) return "unavailable";
  if (config && g4PaidSmmCanReadyV1(platform, config, bucket)) return "ready";
  if (config && (Object.values(config.fields || {}).some((value) => value !== "" && value !== false) ||
      (bucket.creativeCards || []).some((card) => card.platform === platform))) return "active";
  return "idle";
}

function g4FivePaidRowStatusV545(product, platform, campaignStatus, knownWorkspaceStatus = "") {
  const workspaceStatus = knownWorkspaceStatus || g4FivePaidPlatformStatusV545(product, platform);
  if (workspaceStatus === "unavailable") return "unavailable";
  if (workspaceStatus === "ready") return "ready";
  if (workspaceStatus === "active" || ["active", "ready"].includes(campaignStatus)) return "active";
  return campaignStatus === "unavailable" ? "unavailable" : "idle";
}

function g4FiveNavSyncPaidV545(node, knownWorkspaceStatus = "") {
  const row = node?.closest?.("[data-g4five-nav-row-v545]");
  const platform = node?.closest?.("[data-g4-paid-platform-v1]")?.dataset.g4PaidPlatformV1 ||
    node?.querySelector?.("[data-g4-paid-platform-v1]")?.dataset.g4PaidPlatformV1;
  const productId = row?.dataset.productId;
  const product = productId && g4SmmProductReadOnlyV299(productId);
  if (!row || !platform || !product) return;
  const campaignStatus = g4FivePillStatusV545(row.querySelectorAll(".g4five-nav-body-v545 .status-pill"));
  const status = g4FivePaidRowStatusV545(product, platform, campaignStatus, knownWorkspaceStatus);
  const pill = row.querySelector(".g4five-nav-status-v545");
  if (pill) {
    pill.className = "g4five-nav-status-v545 status-pill " + g4FiveNavStatusClassV545(status);
    pill.textContent = g4FiveNavStatusLabelV545(status);
  }
  row.classList.toggle("is-unavailable-v545", status === "unavailable");
}

function g4FiveNavStatusClassV545(status) {
  return status === "ready" ? "status-ready" : status === "active" ? "status-in_progress"
    : status === "unavailable" ? "status-not_needed" : "status-not_started";
}

function g4FiveNavStatusLabelV545(status) {
  return status === "ready" ? "Готово" : status === "active" ? "В работе"
    : status === "unavailable" ? "Недоступно" : "Не начато";
}

function g4FiveRowHtmlV545(product, id, name, destination, format, content, status = "idle", foundation = false) {
  const openRows = state?.gate4FiveAV523?.byProduct?.[product.id]?.openRowsV545 || [];
  const open = Array.isArray(openRows) && openRows.includes(id);
  return `<details class="g4five-nav-row-v545${foundation ? " is-foundation-v545" : ""}${status === "unavailable" ? " is-unavailable-v545" : ""}" data-g4five-nav-row-v545="${escapeAttr(id)}"${open ? " open" : ""}>
    <summary data-g4five-nav-summary-v545><strong>${escapeHtml(name)}</strong><span>${escapeHtml(destination)}</span><span>${escapeHtml(format)}</span>${foundation ? "" : `<span class="g4five-nav-status-v545 status-pill ${g4FiveNavStatusClassV545(status)}">${g4FiveNavStatusLabelV545(status)}</span>`}<span class="g4five-nav-chevron-v545" aria-hidden="true">${foundation ? '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="4.5" y="10.5" width="15" height="10" rx="2"/><path d="M8 10.5V7a4 4 0 0 1 8 0v3.5"/><circle cx="12" cy="15.5" r="1"/></svg>' : "›"}</span></summary>
    <div class="g4five-nav-body-v545">${content}</div>
  </details>`;
}

function g4ProductPlanToolEntriesV1(product) {
  const productId = product.id;
  const channels = g4LaunchChannels();
  const context = { productId, channels, campaigns: g4EnsureLaunchCampaigns(), renderedCampaigns: new Set() };
  const campaign = key => g4FiveCampaignHtmlV523(context, G4_PRODUCT_PLAN_CAMPAIGNS[key]);
  const rsya = campaign("rsya");
  const vk = g4PaidSmmPlatformRootHtmlV1(product, "vk") + campaign("vk");
  const html = [
    campaign("search"),
    g4FiveRowHtmlV545(product, "media_yandex", "Яндекс Директ", "РСЯ", "Баннер, видео",
      rsya + campaign("master"), g4FiveRowStatusV545(rsya)),
    g4FiveRowHtmlV545(product, "paid_vk", "VK Реклама", "Лента, клипы", "Карусель, баннер, видео",
      vk, g4FivePaidRowStatusV545(product, "vk", g4FiveRowStatusV545(vk))),
    g4FiveToolCardHtmlV523({ id: "retargeting", title: "Ретаргетинг", service: "Яндекс Директ",
      note: "Сегменты «Брошенные корзины», «Смотрели товары, но не купили»", savedOnly: true }, "advocate", productId),
    g4FiveServiceRequiredV523(channels, G4_PRODUCT_PLAN_CAMPAIGNS.vk.matches)
      ? g4FiveToolCardHtmlV523({ id: "vk_retargeting", title: "Ретаргетинг", service: "VK Реклама",
        note: "Пиксель VK, динамический ретаргетинг" }, "act", productId) : "",
  ].join("");
  const entries = [...g4FiveCleanUnprotectedControlsV523(html).content.children];
  for (const entry of entries) {
    entry.dataset.g4fiveStageScopeV523 = "product";
    entry.dataset.productId = productId;
  }
  return entries;
}

function g4FiveStageHtmlV523(stage, index, content) {
  return `<section class="g4-map-stage-v290 g4-funnel-stage-v294 g4five-stage-v523" data-g4-map-stage-v290="${escapeAttr(stage.key)}" data-g4five-stage-scope-v523="company">
    <header><span>${index + 1}</span><h3>${escapeHtml(stage.title)}</h3></header>
    ${g3ProductJourneyStageExplanationHtmlV296(stage.key, "gate4")}
    <div class="g4five-tool-list-v523">${content}</div>
  </section>`;
}

function g4FiveCompanyHtmlV523(progress) {
  return `<div class="g4five-map-v523" data-g4five-company-v523><h3 class="g4five-map-title-v523">5А Компании</h3>${G4_FIVE_A_STAGES_V523.map((stage, index) => {
    const strategy = stage.key === "aware" ? g4SmmStrategyHtmlV298(null, true, progress) : "";
    const tools = (G4_FIVE_A_COMPANY_V523[stage.key] || []).map((tool) =>
      g4FiveToolCardHtmlV523(tool, stage.key)).join("");
    return g4FiveStageHtmlV523(stage, index, strategy + tools);
  }).join("")}</div>`;
}

function g4FiveProductHtmlV523(product, messageModel, workspace = state) {
  if (!product) return '<div class="g1-empty">Добавьте продукт или услугу в каталог.</div>';
  const { plan, visualization } = g4ProductPlanRenderV1(product);
  if (!plan) return "";
  const template = document.createElement("template");
  template.innerHTML = g4ProductPlanSectionHtmlV1(product, plan, messageModel || g4MessageModel("product", product));
  const entries = g4ProductPlanToolEntriesV1(product);
  for (const entry of entries) {
    const row = G4_PRODUCT_PROMOTION_TOOLS_V1.get(entry.dataset.g4fiveNavRowV545 || entry.dataset.g4fiveToolV523);
    const slot = row && template.content.querySelector(`[data-g4-product-tool-slot-v1="${row}"]`);
    slot?.append(entry);
  }
  g4FiveAddCalendarPlans(entries, product.id, workspace);
  const planBody = template.content.querySelector("[data-g4-smm-company-period]");
  g4PlanWithProductV1(product.id, () => g4CompanyPromotionSyncPaidTools(planBody, state), { pure: true });
  return template.innerHTML + visualization;
}

function g4ProductPlanSectionHtmlV1(product, plan, model) {
  const productId = escapeAttr(product.id);
  const preference = `g4:platform:${state?.project?.id || ""}:product:${product.id}:smm`;
  const open = state?.ui?.disclosureOpenV512?.[`gate-4||data-ui-keeper-key:${preference}`] === true;
  return `<details class="g4-platform-v1 g2sb-block g2u-block" data-g4-platform-v1="smm" data-g4-platform-scope-v1="product"
    data-product-id="${productId}" data-ui-keeper-key="${escapeAttr(preference)}"${open ? " open" : ""}>
    <summary class="g2sb-header"><strong class="g2sb-title">Контент-план</strong><span class="g2sb-progress">Единый план продвижения</span></summary>
    <div class="g4-platform-body-v1 g2sb-body">${g4MessageChannelHtml(model)}${plan}</div>
  </details>`;
}

function g4FiveCleanUnprotectedControlsV523(html) {
  const template = document.createElement("template");
  template.innerHTML = g4FiveTextV523(html);
  template.content.querySelectorAll(".g4five-card-v523 select, .g4five-linked-tool-v523 select").forEach((select) => {
    if (select.closest(".g4five-protected-v523")) return;
    select.querySelectorAll("option").forEach((option) => {
      if (!option.value && /выбрать|выберите/i.test(option.textContent)) option.textContent = "Не задано";
    });
  });
  return template;
}


// Gate 3 is a platform presentation of the existing implementation DOM.
// Source renderers, 5A metadata, fields and delegated action IDs stay intact.
const G4_PLATFORM_GROUPS_V1 = Object.freeze([
  ["yandex", "Яндекс"], ["google", "Google"], ["vk", "ВКонтакте"],
  ["email", "Email-рассылка"], ["telegram", "Telegram"],
  ["meta", "Meta"],
  ["site", "Сайт и контент"], ["smm", "Контент-план"],
  ["pr", "PR и публикации"], ["crm", "Удержание и рекомендации"],
  ["other", "Другие платформы и направления"],
]);
const G4_PLATFORM_TOOLS_V1 = Object.freeze({
  pr_publications: "pr", articles_cases: "site", yandex_organization: "yandex",
  google_organization: "google", online_chat: "site", online_payment: "site",
  abandoned_cart: "email", email_crm: "email", review_collection: "yandex",
  referral: "crm", loyalty: "crm",
});
function g4PlatformClassifyV1(node) {
  const id = node.dataset.g4fiveNavRowV545 || node.dataset.g4fiveToolV523;
  if (G4_PLATFORM_TOOLS_V1[id]) return G4_PLATFORM_TOOLS_V1[id];
  if (node.matches("[data-g4-smm-strategy-v298], .g4-smm-strategy-v298")) return "smm";
  if (node.matches("[data-gate4-blog-scope]")) return "site";
  // Unknown saved tools are kept accessible, with no guessed platform.
  return "other";
}
// Calendar tools map to exact existing rows. Broad names such as “site” or
// “Yandex Direct” have no unique implementation destination.
const G4_CALENDAR_TOOLS = {
  company: { pr: "pr_publications", articles_cases: "articles_cases", online_chat: "online_chat",
    online_payment: "online_payment", abandoned_cart: "abandoned_cart", email: "email_crm",
    yandex_business: "yandex_organization", google_business: "google_organization", review_collection: "review_collection",
    referral: "referral", loyalty: "loyalty" },
  product: { vk_ads: "paid_vk", yandex_rsya: "media_yandex", yandex_search: "yandex_search" },
};

function g4FiveCalendarTool(tool, productId) {
  const map = G4_CALENDAR_TOOLS[productId ? "product" : "company"];
  return Object.hasOwn(map, tool) ? map[tool] : "";
}

function g4FiveAddCalendarPlans(entries, productId, workspace, linked = g6CalendarLinkedItems(workspace, productId)) {
  const groups = new Map();
  for (const item of linked) {
    const tool = item.row.tool;
    if (!g4FiveCalendarTool(tool, productId)) continue;
    if (!groups.has(tool)) groups.set(tool, []);
    groups.get(tool).push(item);
  }
  for (const [tool, items] of groups) {
    const id = g4FiveCalendarTool(tool, productId);
    const matches = entries.filter((node) => (node.dataset.g4fiveNavRowV545 || node.dataset.g4fiveToolV523) === id);
    if (!matches.length) continue;
    const list = document.createElement("details");
    list.className = "g6-linked-panel";
    list.dataset.g4CalendarTool = tool;
    list.dataset.productId = productId;
    list.dataset.uiKeeperKey = JSON.stringify(["gate4-calendar", productId, tool]);
    list.innerHTML = `<summary>Действия из календаря · ${items.length}</summary>
      <ul class="g6-linked-list">${g6CalendarLinkedHtml(items, productId, true)}</ul>`;
    // Several campaign blocks may represent one tool. Use one tool-level
    // list in that case, with no attribution to an arbitrary campaign.
    if (matches.length === 1) matches[0].append(list);
    else matches.at(-1).after(list);
  }
}

// Product content plan: the company plan code and handlers run against one
// product's SMM store. Saves and full renders requested meanwhile are replayed
// after the company fields are restored, so a snapshot never mixes the levels.
let g4PlanProductIdV1 = "";
let g4PlanEventTokenV1 = null;
const G4_PRODUCT_PROMOTION_ROWS_V1 = new Set(["paidReach", "paidSearch", "retarget"]);
// Paid rows of a product plan open the product's own campaign editors.
const G4_PRODUCT_PROMOTION_TOOLS_V1 = new Map([["yandex_search", "paidSearch"], ["media_yandex", "paidReach"],
  ["paid_vk", "paidReach"], ["retargeting", "retarget"], ["vk_retargeting", "retarget"]]);
const G4_PLAN_DEFERRED_V1 = ["guruQueueWorkspaceSave", "guruPersistStateFast", "saveProjects", "saveState", "flashSaving", "renderGate"];
const G4_PLAN_EVENTS_V1 = ["click", "input", "change", "submit", "keydown", "dragstart", "dragover", "dragleave", "drop", "dragend"];
function g4PlanKeyV1() {
  return g4PlanProductIdV1 ? JSON.stringify([activeProjectId, g4PlanProductIdV1]) : activeProjectId;
}
function g4PlanOwnsV1(item) {
  // Every record of a product store belongs to that product; new ones are tagged when the scope ends.
  return g4PlanProductIdV1 ? !item?.productId || item.productId === g4PlanProductIdV1 : !item?.productId;
}
function g4PlanCalendarRowV1(row) {
  return g4PlanProductIdV1 ? Boolean(row.productIds?.includes(g4PlanProductIdV1)) : !row.productIds?.length;
}
function g4PromotionExcludedV1(id) {
  if (!guruMarketingToolVisible(id === "cart" ? "abandoned_cart" : id)) return true;
  if (id === "paidSearch" && !guruMarketingToolVisible("yandex_search") && !guruMarketingToolVisible("yandex_rsya")) return true;
  return g4PlanProductIdV1 ? G4_COMPANY_PROMOTION_BY_ID.has(id) && !G4_PRODUCT_PROMOTION_ROWS_V1.has(id)
    : G4_COMPANY_PROMOTION_EXCLUDED.has(id);
}
function g4PlanMessageContextV1() {
  return g4PlanProductIdV1 ? { scope: "product", productId: g4PlanProductIdV1 } : { scope: "company" };
}
function g4PlanDomV1() {
  const area = els.contentArea;
  if (!area) return document;
  return (g4PlanProductIdV1
    ? area.querySelector(`[data-g4-product-plan-v1="${CSS.escape(g4PlanProductIdV1)}"]`)?.closest("[data-gate-scope]")
    : area.querySelector('[data-gate-scope="company"]')) || area;
}
function g4PlanOwnerV1(node) {
  const product = node?.closest?.("[data-g4-product-plan-v1]");
  if (product) return g4PlanProductIdV1 && product.dataset.g4ProductPlanV1 === g4PlanProductIdV1 ? product : null;
  return g4PlanProductIdV1 ? null : node?.closest?.('[data-gate-scope="company"]') || null;
}
function g4PlanBeginV1(productId, { render = false, pure = false } = {}) {
  if (g4PlanProductIdV1 || !productId || !state) return null;
  // DOM-only syncs read an existing store and never normalize or tag it.
  const existing = state.gate4ProductSmmV523?.byProduct?.[productId];
  const bucket = pure ? existing?.strategy && existing?.content ? existing : null : g4ProductSmmStoreV523(productId, state);
  if (!bucket) return null;
  const token = { productId, bucket, render: render || pure, pure, requests: new Set(), functions: {},
    strategy: state.gate4SmmStrategyV298, content: state.gate4SmmContentV299,
    ideaEditing: [...g4SmmIdeaEditingIdsV330], publicationEditing: [...g4SmmPublicationEditingIdsV328] };
  for (const name of G4_PLAN_DEFERRED_V1) {
    token.functions[name] = window[name];
    window[name] = () => {
      token.requests.add(name);
      return name === "guruQueueWorkspaceSave" ? Promise.resolve(true) : undefined;
    };
  }
  g4SmmIdeaEditingIdsV330.clear();
  g4ProductSmmIdeaEditingV523.forEach((id) => g4SmmIdeaEditingIdsV330.add(id));
  g4SmmPublicationEditingIdsV328.clear();
  g4ProductSmmPublicationEditingV523.forEach((id) => g4SmmPublicationEditingIdsV328.add(id));
  state.gate4SmmStrategyV298 = bucket.strategy;
  state.gate4SmmContentV299 = bucket.content;
  g4PlanProductIdV1 = productId;
  return token;
}
function g4PlanEndV1(token) {
  if (!token) return;
  const { bucket, productId } = token;
  if (!token.pure) {
    bucket.strategy = state.gate4SmmStrategyV298;
    bucket.content = state.gate4SmmContentV299;
    bucket.content?.ideas?.forEach((idea) => { idea.productId = productId; });
    bucket.content?.publications?.forEach((publication) => { publication.productId = productId; });
  }
  state.gate4SmmStrategyV298 = token.strategy;
  state.gate4SmmContentV299 = token.content;
  g4ProductSmmIdeaEditingV523.clear();
  g4SmmIdeaEditingIdsV330.forEach((id) => g4ProductSmmIdeaEditingV523.add(id));
  g4ProductSmmPublicationEditingV523.clear();
  g4SmmPublicationEditingIdsV328.forEach((id) => g4ProductSmmPublicationEditingV523.add(id));
  g4SmmIdeaEditingIdsV330.clear();
  token.ideaEditing.forEach((id) => g4SmmIdeaEditingIdsV330.add(id));
  g4SmmPublicationEditingIdsV328.clear();
  token.publicationEditing.forEach((id) => g4SmmPublicationEditingIdsV328.add(id));
  for (const [name, fn] of Object.entries(token.functions)) window[name] = fn;
  g4PlanProductIdV1 = "";
  if (token.render || !token.requests.size) return;
  const now = new Date().toISOString();
  bucket.updatedAt = now;
  if (bucket.content) bucket.content.updatedAt = now;
  if (token.requests.has("renderGate")) renderGate();
  else g4PlanWithProductV1(productId, () => g4CompanyPromotionRefreshProgress(), { render: true });
  if (token.requests.has("guruQueueWorkspaceSave"))
    guruQueueWorkspaceSave({ workspace: state, projectId: activeProjectId, durable: true });
  else if (["guruPersistStateFast", "saveProjects", "saveState", "flashSaving"].some((name) => token.requests.has(name)))
    flashSaving();
}
function g4PlanWithProductV1(productId, fn, options) {
  const token = g4PlanBeginV1(productId, options);
  if (!token) return null;
  try {
    return fn();
  } finally {
    g4PlanEndV1(token);
  }
}
function g4PlanEventEndV1() {
  const token = g4PlanEventTokenV1;
  g4PlanEventTokenV1 = null;
  g4PlanEndV1(token);
}
for (const type of G4_PLAN_EVENTS_V1) {
  window.addEventListener(type, (event) => {
    if (g4PlanEventTokenV1 || g4PlanProductIdV1 || activeGateId !== "gate-4") return;
    const root = event.target?.closest?.("[data-g4-product-plan-v1]");
    // Mounted product campaign editors keep their own handlers and product keys.
    if (!root || event.target.closest("[data-g4-product-tool-slot-v1]")) return;
    g4PlanEventTokenV1 = g4PlanBeginV1(root.dataset.g4ProductPlanV1);
    // Without the product store no shared handler may act on company data.
    if (!g4PlanEventTokenV1) {
      event.stopImmediatePropagation();
      return;
    }
    setTimeout(g4PlanEventEndV1, 0);
  }, true);
  window.addEventListener(type, g4PlanEventEndV1);
}
function g4ProductPlanRenderV1(product) {
  const productId = product?.id;
  if (!productId) return { plan: "", visualization: "" };
  return g4PlanWithProductV1(productId, () => {
    const strategy = g4SmmStrategyEnsureV298();
    const content = g4SmmContentEnsureV299();
    const promotion = g4CompanyPromotionCalendar(content, strategy, state);
    const progress = g4CompanyPromotionProgress(content, strategy, { ...promotion, workspace: state });
    const id = escapeAttr(productId);
    return {
      plan: `<div class="g4-product-plan-v1" data-g4-product-plan-v1="${id}">${g4SmmStrategyHtmlV298(product, true, progress)}</div>`,
      visualization: `<details class="g4-platform-v1 g2sb-block g2u-block" data-g4-smm-visualization-block data-g4-product-plan-v1="${id}" data-ui-keeper-key="${escapeAttr(`g4:smm-visualization:${state?.project?.id || ""}:${productId}`)}">
        <summary class="g2sb-header"><strong class="g2sb-title">${G4_COMPANY_PROMOTION_VISUALIZATION}</strong></summary>
        <div class="g4-platform-body-v1 g2sb-body">${g4SmmVisualizationHtml(content, strategy, true, promotion, progress)}</div>
      </details>`,
    };
  }, { render: true }) || { plan: "", visualization: "" };
}

const G4_COMPANY_PROMOTION_VISUALIZATION = "Визуализация идей контент-плана";
const G4_COMPANY_PROMOTION_ROWS = Object.freeze([
  { id: "pr", direction: "discover", label: "PR / публикации", task: "Охват, доверие", kind: "external", topic: "Инфоповод", plan: "По инфоповоду", platforms: "PR и публикации", tools: ["pr_publications"] },
  { id: "paidReach", direction: "discover", label: "Охватная реклама", task: "Дополнительный охват", kind: "paid", topic: "Видео / баннер", plan: "По медиаплану", platforms: "VK Реклама / РСЯ" },
  { id: "paidSearch", direction: "consider", label: "Перфоманс-реклама", task: "Привлечение клиентов, продажи", kind: "paid", topic: "Поисковое объявление", topics: ["Поисковое объявление", "Объявление в РСЯ"], plan: "По медиаплану", platforms: "Яндекс Директ" },
  { id: "retarget", direction: "consider", label: "Ретаргетинг", task: "Возврат заинтересованных", kind: "paid", topic: "Товар / кейс", plan: "По медиаплану", platforms: "Яндекс Директ / VK Реклама" },
  { id: "cards", direction: "consider", label: "Карточки организации", task: "Доступность, доверие", kind: "support", plan: "По необходимости", platforms: "Яндекс Бизнес · Google Business Profile", tools: ["yandex_organization", "google_organization"] },
  { id: "reviews", direction: "consider", label: "Сбор отзывов", task: "Подтверждение доверия", kind: "external", topic: "Запрос после покупки", plan: "По событию", platforms: "Яндекс Отзывы / Карты", tools: ["review_collection"] },
  { id: "cart", direction: "consider", label: "Брошенная корзина", task: "Возврат к покупке", kind: "owned", topic: "Триггерное письмо", plan: "По событию", platforms: "Внешний сервис", tools: ["abandoned_cart"] },
  { id: "site", direction: "consider", label: "Чат / онлайн-оплата", task: "Готовность к покупке", kind: "support", plan: "По необходимости", platforms: "JivoChat · платёжный сервис", tools: ["online_chat", "online_payment"] },
  { id: "email", direction: "return", label: "Email-рассылка", task: "Повторный контакт", kind: "owned", topic: "Полезное сообщение", plan: "По событию / стратегии", platforms: "Unisender", tools: ["email_crm"] },
  { id: "loyalty", direction: "return", label: "Лояльность / рекомендации", task: "Повторная покупка, рекомендация", kind: "owned", topic: "Предложение после покупки", plan: "По событию", platforms: "Промокоды Tilda · внешний сервис", tools: ["referral", "loyalty"] },
]);
const G4_COMPANY_PROMOTION_BY_ID = new Map(G4_COMPANY_PROMOTION_ROWS.map(row => [row.id, row]));
const G4_COMPANY_PROMOTION_EXCLUDED = new Set(["cards", "reviews", "site"]);
const [G4_PROMOTION_VIDEO, G4_PROMOTION_CASE, G4_PROMOTION_CAROUSEL, G4_COMPANY_PROMOTION_ARTICLE,
  G4_PROMOTION_STORIES, G4_PROMOTION_LONG_VIDEO] = G4_SMM_DEFAULT_FORMATS_V298.map(row => row.id);
const G4_COMPANY_BLOG_FORMAT = "Блог / SEO-статья";
const G4_COMPANY_BLOG_WEEKLY_TARGET = 3;
const G4_PROMOTION_VIDEO_WEEKLY_TARGET = 2;
const G4_PROMOTION_CHOICE_WEEKLY_TARGET = 1;
const G4_COMPANY_PROMOTION_ORDER = [G4_PROMOTION_VIDEO, "pr", "paidReach", G4_PROMOTION_CAROUSEL, G4_PROMOTION_CASE,
  G4_COMPANY_PROMOTION_ARTICLE, G4_PROMOTION_LONG_VIDEO, "paidSearch", "retarget", "cart", G4_PROMOTION_STORIES, "email", "loyalty"];
const G4_COMPANY_PROMOTION_PRIORITIES = {
  base: ["Обязательный минимум", `3 публикации других форматов и ${G4_COMPANY_BLOG_WEEKLY_TARGET} SEO-статьи в неделю. Одна кампания при готовности и бюджете.`],
  improve: ["Повышение эффективности", "Подключайте дополнительные форматы по цели и доступным ресурсам."],
  scale: ["Масштабирование", "Используйте подтверждённые результаты Gate 4 для оценки возможности масштабирования."],
  all: ["Все форматы", ""],
};
const G4_COMPANY_PROMOTION_PRIORITY_UI = new Map();
const G4_COMPANY_PROMOTION_TOOL_ROWS = new Map([
  ["articles_cases", G4_COMPANY_PROMOTION_ARTICLE], ["blog", G4_COMPANY_PROMOTION_ARTICLE],
  ...G4_COMPANY_PROMOTION_ROWS.flatMap(row => (row.tools || []).map(tool => [tool, row.id])),
]);
const G4_COMPANY_PROMOTION_KINDS = { owned: "Собственные", paid: "Платные", external: "Внешние", support: "Инфраструктура" };

function g4CompanyPromotionPaidImplementation(id, workspace = state) {
  if (g4PlanProductIdV1) return undefined;
  return (workspace.gate4?.implementations || []).find(item => item.mapInstanceId === `g4:company:promotion:${id}`);
}

function g4CompanyPromotionChoiceFormat(strategy) {
  const saved = strategy?.promotionBase?.format;
  const canUse = id => strategy?.formats?.some(format => format.id === id && g4SmmFormatPlatformsV299(format).length);
  return [G4_PROMOTION_CASE, G4_PROMOTION_CAROUSEL].includes(saved) ? saved :
    !canUse(G4_PROMOTION_CASE) && canUse(G4_PROMOTION_CAROUSEL) ? G4_PROMOTION_CAROUSEL : G4_PROMOTION_CASE;
}

function g4CompanyPromotionPriority(strategy, workspace = state) {
  const format = g4CompanyPromotionChoiceFormat(strategy);
  const saved = strategy?.promotionBase || {};
  const hasBudget = implementation => {
    const amount = String(implementation?.budget || "").replace(/\s/g, "").replace(/(?:₽|руб\.?)$/i, "").replace(",", ".");
    return /^\d+(?:\.\d+)?$/.test(amount) && Number(amount) > 0 && Number.isFinite(Number(amount));
  };
  const searchPlan = g4CompanyPromotionPaidImplementation("paidSearch", workspace);
  const searchChannel = String(searchPlan?.channel || "");
  const reachPlan = g4CompanyPromotionPaidImplementation("paidReach", workspace);
  const reachChannel = String(reachPlan?.channel || "");
  const directChannel = /^(?:яндекс\s*директ|yandex\s*direct)(?:\s*[·:/-]?\s*(?:поиск|search|медийная реклама|рся|охват))?$/i;
  const searchBudget = hasBudget(searchPlan) && directChannel.test(searchChannel.trim()) && !/рся|медийная|охват/i.test(searchChannel);
  const reachYandex = hasBudget(reachPlan) && (/^рся$/i.test(reachChannel.trim()) ||
    directChannel.test(reachChannel.trim()) && !/поиск|search/i.test(reachChannel));
  const reachVk = hasBudget(reachPlan) && /^(?:vk\s*(?:реклама|ads)|вк\s*реклама|реклама\s*вконтакте)$/i.test(reachChannel.trim());
  const direct = (searchBudget || reachYandex) &&
    g2ServiceBlockStatus(G2_SERVICE_BLOCK_CONFIGS.get("company-yandex-direct"), "", workspace) === "ready";
  const paid = { paidSearch: direct && searchBudget, paidReach: direct && reachYandex || reachVk && g2VkAdsStatus(workspace) === "ready" };
  const channels = (g2c2Marketing(workspace).channels || []).filter(row => !g4FiveChannelExcludedV523(row));
  const search = channels.some(row => /яндекс|yandex/i.test(g4FiveChannelTextV523(row)) && /поиск|search/i.test(g4FiveChannelTextV523(row))) ||
    (workspace.painV130?.companySemanticsV264?.demandRows || []).some(row => Number(row.queryCount) > 0);
  const reachPlanned = channels.some(row => /(?:медийн|охват|таргет|рся)/i.test(g4FiveChannelTextV523(row)));
  const goals = (workspace.project?.companyGoalsV360 || []).filter(goal => !goal.archived_at);
  const goal = goals.find(item => item.is_primary) || goals[0] || workspace.project;
  const reachGoal = /охват|узнаваемост|знани[ея]\s+бренд/i.test(String(goal?.goalDescription || ""));
  const ad = ["paidSearch", "paidReach", "none"].includes(saved.ad) ? saved.ad :
    paid.paidSearch && !paid.paidReach ? "paidSearch" : paid.paidReach && !paid.paidSearch ? "paidReach" :
      reachPlanned && (reachGoal || !search) ? "paidReach" : "paidSearch";
  return { mode: G4_COMPANY_PROMOTION_PRIORITY_UI.get(g4PlanKeyV1()) || "base", format, ad, paid };
}

function g4CompanyPromotionIsBase(id, priority) {
  return id === G4_PROMOTION_VIDEO || id === G4_COMPANY_PROMOTION_ARTICLE || id === priority.format || id === priority.ad ||
    (priority.mode === "base" && id === "paidReach");
}

function g4CompanyPromotionFormatLabel(format) {
  return format.id === G4_COMPANY_PROMOTION_ARTICLE ? G4_COMPANY_BLOG_FORMAT : format.format;
}

function g4MarketingContentTool(platform) {
  return platform === "telegram" || platform === "vk" ? platform + "_content" : platform;
}

function g4CompanyPromotionFormatPlatforms(format) {
  const disabled = guruMarketingVisibility();
  const platforms = g4SmmFormatPlatformsV299(format).filter((value) => guruMarketingToolVisible(g4MarketingContentTool(g4SmmPlatformIdV529(value)), state, disabled));
  return format.id === G4_COMPANY_PROMOTION_ARTICLE ? [...platforms, "Блог / Tilda Потоки"] : platforms;
}

function g4CompanyPromotionArticleTarget(weeks) {
  return Math.round(weeks * G4_COMPANY_BLOG_WEEKLY_TARGET);
}

function g4CompanyPromotionVisible(id, priority) {
  if (priority.mode === "scale") return false;
  const base = g4CompanyPromotionIsBase(id, priority);
  return priority.mode === "all" || (priority.mode === "base" ? base : !base || id === G4_PROMOTION_VIDEO || id === "paidReach");
}

function g4CompanyPromotionVolume(id, priority, weeks) {
  const periods = (count, unit = "") => `${Math.round(weeks * count)}${unit} за период`;
  if (id === G4_PROMOTION_VIDEO) return priority.mode === "improve"
    ? [periods(G4_PROMOTION_VIDEO_WEEKLY_TARGET + 1), "+1 в неделю при недостаточном охвате"]
    : [periods(G4_PROMOTION_VIDEO_WEEKLY_TARGET), `${G4_PROMOTION_VIDEO_WEEKLY_TARGET} в неделю`];
  if (id === G4_COMPANY_PROMOTION_ARTICLE) return [`${G4_COMPANY_BLOG_WEEKLY_TARGET} статьи в неделю`, `${g4CompanyPromotionArticleTarget(weeks)} за период`];
  if (id === priority.format) return [periods(G4_PROMOTION_CHOICE_WEEKLY_TARGET), `${G4_PROMOTION_CHOICE_WEEKLY_TARGET} в неделю`];
  if (id === priority.ad) return priority.paid[id]
    ? ["1 тестовая кампания", "Готовность и бюджет подтверждены"] : ["При готовности и бюджете", "Доступен черновик"];
  const notes = {
    [G4_PROMOTION_CASE]: [`До ${periods(1)}`, "При необходимости"],
    [G4_PROMOTION_CAROUSEL]: [`До ${periods(1)}`, "При необходимости"],
    [G4_PROMOTION_LONG_VIDEO]: ["1 в месяц", "При необходимости"],
    [G4_PROMOTION_STORIES]: [periods(3, " активных дней"), "3 активных дня в неделю"],
    email: ["1–2 в месяц", "При наличии согласий"],
    paidReach: ["По медиаплану", "Яндекс: от 14 дней для оплаты за просмотры"],
    paidSearch: ["По медиаплану", "ЕПК: контроль через 14–21 день"],
    retarget: ["По медиаплану", "При подходящей аудитории"],
  };
  return notes[id] || [G4_COMPANY_PROMOTION_BY_ID.get(id)?.plan || "Согласовать в стратегии", ""];
}

function g4CompanyPromotionLevelHtml(id, priority) {
  const base = g4CompanyPromotionIsBase(id, priority);
  return `<small class="g4-promotion-level${base ? " is-base" : ""}" data-g4-promotion-level>${base ? "Базовый план" : "Дополнительно"}</small>`;
}

function g4CompanyPromotionScaleHtml() {
  const latest = new Map();
  for (const observation of g7ReportObs()) {
    if (g7ReportCampaignProduct(observation.campaign) !== g4PlanProductIdV1 || G5_EVAL_TOOLS[observation.tool]?.[2] !== "paid") continue;
    const key = JSON.stringify([observation.campaign.id, observation.tool]);
    if (!latest.has(key) || latest.get(key).periodEnd < observation.periodEnd) latest.set(key, observation);
  }
  const supported = [...latest.values()].filter(item => {
    const finance = g7ReportFacts([item]);
    return Boolean(item.currency && item.definition) && item.metrics.spend > 0 && finance.orders > 0 && finance.romi > 0 &&
      !["Остановлена", "Архив", "Откатить"].includes(item.campaign.status);
  });
  return `${supported.length ? `<h4>К оценке масштабирования</h4><ul>${supported.map(item =>
    `<li><strong>${escapeHtml(item.campaign.name || G5_EVAL_TOOLS[item.tool][0])}</strong> · ${escapeHtml(item.periodStart)} – ${escapeHtml(item.periodEnd)}. Сравните результат с целью и проверьте устойчивость перед изменением объёма.</li>`).join("")}</ul>` :
    '<h4>Масштабирование пока не рекомендовано</h4><p>Для компании пока нет подтверждённого прибыльного результата кампании в Gate 4.</p>'}
    <button type="button" class="small-btn" data-g4-promotion-evaluation>К оценке эффективности</button>
    <button type="button" class="small-btn" data-g4-promotion-priority="all">Открыть все форматы</button>`;
}

function g4CompanyPromotionPriorityHtml(priority) {
  return `<div class="g4-promotion-priority">
    <strong>Приоритеты продвижения</strong>
    <div class="g4-promotion-priority-tabs" role="group" aria-label="Уровень приоритетности">${Object.entries(G4_COMPANY_PROMOTION_PRIORITIES).map(([id, [label]]) =>
      `<button type="button" class="small-btn" data-g4-promotion-priority="${id}" aria-pressed="${id === priority.mode}">${label}</button>`).join("")}</div>
    <div class="g4-promotion-priority-meta"><small data-g4-promotion-priority-hint>${G4_COMPANY_PROMOTION_PRIORITIES[priority.mode][1]}</small>
      <button type="button" class="small-btn" data-g4-promotion-visualization>К плану и календарю ↓</button></div>
    <details data-ui-keeper-key="g4:company:promotion-base">
      <summary>Состав базового плана</summary>
      <div class="g4-promotion-priority-config">
        <label class="g1-field"><span>Формат для этапа «Выбор»</span><select class="g1-input" data-g4-promotion-base="format">${[[G4_PROMOTION_CASE, "Фото / кейс"], [G4_PROMOTION_CAROUSEL, "Карусель / подборка"]].map(([id, label]) => `<option value="${id}"${id === priority.format ? " selected" : ""}>${label}</option>`).join("")}</select></label>
        <label class="g1-field"><span>Основная реклама</span><select class="g1-input" data-g4-promotion-base="ad">${[["paidSearch", "Перфоманс-реклама"], ["paidReach", "Охватная реклама"], ["none", "Без платного запуска"]].map(([id, label]) => `<option value="${id}"${id === priority.ad ? " selected" : ""}>${label}</option>`).join("")}</select></label>
      </div>
      <small>Ориентиры зависят от спроса, бюджета и ресурсов проекта.</small> <button type="button" class="small-btn" data-g4-promotion-readiness>Готовность к трафику · Gate 2</button>
    </details>
  </div>`;
}

function g4CompanyPromotionPaidEditor(row) {
  const implementation = g4CompanyPromotionPaidImplementation(row.id);
  if (!implementation) return `<button type="button" class="small-btn" data-g4-promotion-paid-setup="${row.id}">Добавить настройки</button>`;
  const field = (key, label) => `<label class="g1-field"><span>${label}</span><input class="g1-input" data-g4-map-impl-v290="${escapeAttr(implementation.id)}" data-g4-map-impl-field-v290="${key}" value="${escapeAttr(implementation[key] || "")}"></label>`;
  return g4Gate3MapImplementationCardV290({ label: row.label, instanceId: implementation.mapInstanceId }, implementation, { embedded: true }) +
    field("objective", "Цель измерения") + (row.id === "retarget" ? field("audience", "Аудитория") : "");
}

function g4CompanyPromotionToolPoolHtml() {
  if (g4PlanProductIdV1) {
    // Product editors stay reachable without an activity; an open paid idea docks them like the company editor.
    const slots = G4_COMPANY_PROMOTION_ROWS.filter(row => row.kind === "paid").map(row =>
      `<div data-g4-promotion-tools="${row.id}" data-g4-promotion-inline-editor>
        <div class="g4-promotion-context" data-g4-promotion-context></div>
        <div class="g4-promotion-paid-editor" data-g4-product-tool-slot-v1="${row.id}"></div>
      </div>`).join("");
    return `<details class="g4-platform-guide-v1" data-ui-keeper-key="${escapeAttr(`g4:product:promotion-tools:${state?.project?.id || ""}:${g4PlanProductIdV1}`)}">
      <summary>Платные инструменты продукта · Поиск, РСЯ, ретаргетинг</summary><div data-g4-promotion-tool-pool>${slots}</div></details>
      <div data-g4-promotion-linked-tools></div>`;
  }
  const paid = G4_COMPANY_PROMOTION_ROWS.filter(row => row.kind === "paid").map(row =>
    `<div data-g4-promotion-tools="${row.id}" data-g4-promotion-inline-editor>
      <div class="g4-promotion-context" data-g4-promotion-context></div>
      <div class="g4-promotion-paid-editor">${g4CompanyPromotionPaidEditor(row)}</div>
    </div>`).join("");
  return `<div data-g4-promotion-tool-pool hidden>${paid}</div><div data-g4-promotion-linked-tools></div>`;
}

function g4CompanyPromotionIdeaToolHtml(idea) {
  const row = G4_COMPANY_PROMOTION_BY_ID.get(idea.promotionRowId);
  if (row?.kind === "paid") return "";
  const id = row?.tools ? row.id : idea.primaryTaskFormatId === G4_COMPANY_PROMOTION_ARTICLE
    ? G4_COMPANY_PROMOTION_ARTICLE : "";
  if (!id || !g4PlanOwnsV1(idea) || g4PromotionExcludedV1(id)) return "";
  const hidden = id === G4_COMPANY_PROMOTION_ARTICLE && !guruV185Text(idea.insight);
  return `<div data-g4-promotion-idea-tool="${escapeAttr(idea.id)}"${hidden ? " hidden" : ""}>
    <button type="button" class="small-btn" data-g4-promotion-tool="${escapeAttr(id)}" aria-expanded="false">Открыть инструмент</button>
  </div>`;
}

function g4CompanyPromotionToolDocks(target, id) {
  return [...target.querySelectorAll(`[data-g4-promotion-idea-tool]:not([hidden]) > [data-g4-promotion-tool="${CSS.escape(id)}"]`)]
    .map(button => button.parentElement);
}

function g4CompanyPromotionPlaceTool(tool, destination) {
  if (tool.parentElement === destination) return;
  tool.parentElement?.querySelector(":scope > [data-g4-promotion-tool]")?.setAttribute("aria-expanded", "false");
  destination.append(tool);
  destination.querySelector(":scope > [data-g4-promotion-tool]")?.setAttribute("aria-expanded", String(tool.open));
}

function g4CompanyPromotionShowTool(tool, destination) {
  const ui = state.ui ||= {};
  const placements = ui.g4PromotionToolIdeaV1 ||= {};
  const id = tool.dataset.g4PromotionTools;
  const ideaId = destination.dataset.g4PromotionIdeaTool ?? "";
  if (placements[id] !== ideaId) {
    placements[id] = ideaId;
    guruScheduleUiPreferenceSave();
  }
  guruSetDisclosurePreferenceV512(guruDisclosureKeyV512(tool), true);
  tool.open = true;
  g4CompanyPromotionPlaceTool(tool, destination);
}

function g4CompanyPromotionParkTool(dock) {
  const tool = dock?.querySelector(":scope > [data-g4-promotion-tools]");
  if (!tool) return;
  const pool = dock.closest("[data-g4-smm-company-period]").querySelector("[data-g4-promotion-tool-pool]");
  if (tool.matches("details")) {
    guruSetDisclosurePreferenceV512(guruDisclosureKeyV512(tool), false);
    tool.open = false;
  }
  g4CompanyPromotionPlaceTool(tool, pool);
}

function g4CompanyPromotionRestoreToolSlots(target, tools, workspace = state) {
  const pool = target.querySelector("[data-g4-promotion-tool-pool]");
  for (const [id, tool] of tools) {
    if (G4_COMPANY_PROMOTION_EXCLUDED.has(id)) continue;
    pool.querySelector(`[data-g4-promotion-tools="${CSS.escape(id)}"]`)?.remove();
    pool.append(tool);
    tools.delete(id);
  }
  g4CompanyPromotionSyncPaidTools(target, workspace);
  const placements = workspace.ui?.g4PromotionToolIdeaV1;
  for (const tool of [...pool.children]) {
    if (tool.hasAttribute("data-g4-promotion-inline-editor")) continue;
    const id = tool.dataset.g4PromotionTools;
    const docks = g4CompanyPromotionToolDocks(target, id);
    const previous = placements?.[id];
    const destination = !tool.open ? null : previous === "" ? target.querySelector("[data-g4-promotion-linked-tools]") :
      docks.find(dock => dock.dataset.g4PromotionIdeaTool === previous) || (docks.length === 1 ? docks[0] : null);
    if (destination) {
      tool.open = true;
      g4CompanyPromotionPlaceTool(tool, destination);
    } else {
      // A detached editor must not overwrite previously saved disclosure preferences.
      tool.dataset.guruDisclosureExpectedV512 = "0";
      tool.open = false;
    }
  }
}

function g4CompanyPromotionMountTools(map, plan, nodes, workspace, instructions) {
  const groups = new Map();
  const remaining = [];
  for (const node of nodes) {
    if (node === plan) continue;
    const id = G4_COMPANY_PROMOTION_TOOL_ROWS.get(node.hasAttribute("data-gate4-blog-scope") ? "blog" : node.dataset.g4fiveToolV523);
    if (!id) { remaining.push(node); continue; }
    if (!groups.has(id)) groups.set(id, []);
    groups.get(id).push(node);
  }
  const tools = new Map();
  for (const [id, members] of groups) {
    const detail = document.createElement("details");
    detail.dataset.g4PromotionTools = id;
    detail.dataset.uiKeeperKey = `g4:company:promotion-tool:${workspace?.project?.id || ""}:${id}`;
    const saved = workspace?.ui?.disclosureOpenV512 || {};
    const legacyPlatforms = new Set(members.filter(node => !node.hasAttribute("data-gate4-blog-scope")).map(g4PlatformClassifyV1));
    const legacyOpen = [...legacyPlatforms].some(platform => saved[`gate-4||data-ui-keeper-key:g4:platform:${workspace?.project?.id || ""}:company::${platform}`] === true);
    detail.toggleAttribute("data-g3ro-default-open", legacyOpen);
    detail.open = saved[`gate-4||data-ui-keeper-key:${detail.dataset.uiKeeperKey}`] ?? legacyOpen;
    const title = G4_COMPANY_PROMOTION_BY_ID.get(id)?.label || G4_COMPANY_BLOG_FORMAT;
    detail.innerHTML = `<summary>${escapeHtml(title)} · Инструменты реализации</summary><div class="g4-promotion-native-tools"></div>`;
    detail.lastElementChild.append(...members);
    tools.set(id, detail);
  }
  g4CompanyPromotionRestoreToolSlots(plan, tools, workspace);
  if (remaining.length || instructions.length || tools.size) {
    const guide = document.createElement("details");
    guide.className = "g4-platform-guide-v1";
    guide.dataset.g4CompanyToolExtra = "";
    guide.innerHTML = "<summary>Рекомендации по работе с инструментами</summary>";
    guide.append(...tools.values(), ...remaining, ...instructions);
    plan.append(guide);
  }
  map.replaceChildren(plan);
}

function g4CompanyPromotionTopics(row, workspace = state) {
  const topics = row.topics || [row.topic];
  if (row.id !== "paidSearch") return topics;
  const disabled = guruMarketingVisibility(workspace);
  return topics.filter((topic) =>
    guruMarketingToolVisible(topic === "Объявление в РСЯ" ? "yandex_rsya" : "yandex_search", workspace, disabled));
}

function g4CompanyPromotionSelectedTopic(row, workspace = state) {
  const ui = g4SmmCompanyIdeaUi(row.direction, workspace.project?.id || activeProjectId);
  const selected = ui.promotion?.get(row.id) ?? workspace.ui?.g4PromotionToolTopicsV1?.[row.id] ?? "";
  return row.id !== "paidSearch" || g4CompanyPromotionTopics(row, workspace).includes(selected) ? selected : "";
}

function g4CompanyPromotionRowState(row, content, message) {
  const active = g4CompanyPromotionSelectedTopic(row);
  const availableTopics = g4CompanyPromotionTopics(row);
  const items = content.ideas.filter(idea => g4PlanOwnsV1(idea) && idea.promotionRowId === row.id &&
    (row.id !== "paidSearch" || availableTopics.includes(idea.promotionTopic || row.topic)));
  const byTopic = new Map();
  for (const idea of items) {
    if (!message || !g4SmmIdeaMessageMatches(idea, message, g4SmmCompanyLiveMessage(row.direction))) continue;
    const topic = idea.promotionTopic || row.topic;
    if (!byTopic.has(topic)) byTopic.set(topic, idea);
  }
  return { active, items, byTopic, existing: byTopic.get(active) };
}

function g4CompanyPromotionRowsHtml(direction, content, message, priority, weeks) {
  return G4_COMPANY_PROMOTION_ROWS.filter(row => row.direction === direction && !g4PromotionExcludedV1(row.id)).map(row => {
    const { active, items, byTopic, existing } = g4CompanyPromotionRowState(row, content, message);
    const [volume, note] = g4CompanyPromotionVolume(row.id, priority, weeks);
    const paid = row.kind === "paid";
    const topics = g4CompanyPromotionTopics(row).map(topic =>
      `<span class="g4-smm-format-topic-row-v345"><button type="button" class="small-btn g4-smm-company-topic"
        data-g4-promotion-topic="${escapeAttr(topic)}" aria-pressed="${active === topic}">${escapeHtml(topic)}<span class="g4-smm-company-used"${byTopic.has(topic) ? "" : " hidden"}> ✓</span></button></span>`).join("");
    return `<tr data-g4-promotion-row="${row.id}"${g4CompanyPromotionVisibilityAttrs(row.id, priority)}>
      <td>${escapeHtml(row.task)}</td>
      <td>${escapeHtml(row.label)}${g4CompanyPromotionLevelHtml(row.id, priority)}<small class="g4-promotion-kind">${G4_COMPANY_PROMOTION_KINDS[row.kind]}</small></td>
      <td><span class="g4-smm-format-topics-v308">${topics}</span></td>
      <td><span class="g4-smm-company-message" data-g4-promotion-message>${escapeHtml(message || g4MessageStageStateV1(direction).label)}</span></td>
      <td><button type="button" class="small-btn" data-g4-promotion-plan${!active || !message ? " disabled" : ""}>${existing ? "Открыть активность" : "Запланировать"}</button>${paid ? '<small class="g4-promotion-kind">Черновик · запуск отдельно</small>' : ""}</td>
      <td><span class="g4-smm-format-volume-v305" data-g4-promotion-volume><b>${escapeHtml(volume)}</b><small>${escapeHtml(note)}</small></span></td><td data-g4-promotion-count>${items.length}</td><td>${escapeHtml(row.platforms.split(/\s+·\s+/u).filter((name) => guruMarketingToolVisible(name)).join(" · "))}</td>
    </tr>`;
  }).join("");
}

function g4CompanyPromotionIsNetworkIdea(row, idea) {
  return row.id === "paidSearch" && idea.promotionTopic === "Объявление в РСЯ";
}

function g4CompanyPromotionPaidContextHtml(row, idea, message, workspace = state) {
  const implementation = g4CompanyPromotionPaidImplementation(row.id, workspace);
  const channel = guruV185Text(implementation?.channel) || (row.id === "paidSearch" ? row.platforms : "");
  const vk = /^(?:vk\s*(?:реклама|ads)|вк\s*реклама|реклама\s*вконтакте)$/i.test(channel);
  const direct = /^(?:рся|яндекс\s*директ|yandex\s*direct)(?:$|\s|[·:/-])/i.test(channel);
  const readiness = vk ? g2VkAdsStatus(workspace) : direct ? g2ServiceBlockStatus(G2_SERVICE_BLOCK_CONFIGS.get("company-yandex-direct"), "", workspace) : "";
  const period = g4ProductSmmPeriodV2({}, workspace.gate4SmmStrategyV298).dateLabel;
  const status = readiness === "ready" ? "Готово" : STATUS_LABELS[readiness] || "Готовность не подтверждена";
  const current = g4SmmCompanyLiveMessage(row.direction)?.text || "";
  const historical = typeof idea.messageTextV1 === "string" && current !== message;
  return `<p>${escapeHtml([channel, period].filter(Boolean).join(" · "))}</p>
    <p><a href="#g4-${g4PlanProductIdV1 ? "product" : "company"}-message-${row.direction}" data-g4-smm-company-stage-link>Итоговое сообщение</a> · ${escapeHtml(current || g4MessageStageStateV1(row.direction).label)}</p>
    ${historical ? `<p><strong>Сообщение этой идеи</strong> · ${escapeHtml(message)}</p>` : ""}
    ${g4CompanyPromotionIsNetworkIdea(row, idea) ? '<p class="g4-message-muted">Подготовка РСЯ на уровне компании пока недоступна.</p>' : ""}
    ${readiness ? `<p><button type="button" class="small-btn" data-g4-promotion-readiness="${vk ? "vk" : "direct"}">Gate 2 · ${escapeHtml(status)}</button></p>` : ""}`;
}

function g4CompanyPromotionPaidDocks(plan, rowId) {
  return [...plan.querySelectorAll(`[data-g4-promotion-paid-dock="${CSS.escape(rowId)}"]`)];
}

function g4CompanyPromotionSyncPaidTools(plan, workspace = state) {
  const pool = plan?.querySelector("[data-g4-promotion-tool-pool]");
  if (!pool) return;
  const ideas = workspace.gate4SmmContentV299?.ideas || [];
  const cardOf = node => node.closest("[data-g4-promotion-card]");
  const ideaOf = node => ideas.find(idea => g4PlanOwnsV1(idea) && idea.id === cardOf(node)?.dataset.g4SmmIdeaCardV299);
  for (const tool of plan.querySelectorAll("[data-g4-promotion-inline-editor]")) {
    const row = G4_COMPANY_PROMOTION_BY_ID.get(tool.dataset.g4PromotionTools);
    const docks = g4CompanyPromotionPaidDocks(plan, row.id);
    // Each format reuses its single editor. Ideas of that format form a native disclosure group.
    const dock = docks.find(item => cardOf(item).open) || docks.find(item => item === tool.parentElement) ||
      docks.find(item => cardOf(item).dataset.g4SmmIdeaCardV299 === workspace.ui?.g4PromotionToolIdeaV1?.[row.id]) || docks[0];
    const idea = dock && ideaOf(dock);
    const destination = idea ? dock : pool;
    if (tool.parentElement !== destination) destination.append(tool);
    if (!idea) continue;
    const message = idea.messageTextV1 ?? g4SmmCompanyLiveMessage(row.direction)?.text;
    const channel = guruV185Text(g4CompanyPromotionPaidImplementation(row.id, workspace)?.channel);
    const vk = /^(?:vk\s*(?:реклама|ads)|вк\s*реклама|реклама\s*вконтакте)$/i.test(channel);
    tool.querySelector("[data-g4cs-root]")?.toggleAttribute("hidden", vk);
    const context = tool.querySelector("[data-g4-promotion-context]");
    const html = g4CompanyPromotionPaidContextHtml(row, idea, message, workspace);
    if (context.innerHTML !== html) context.innerHTML = html;
    if (row.id === "paidSearch" && tool.querySelector("[data-g4cs-root]")) {
      const implementation = g4CompanyPromotionPaidImplementation(row.id, workspace);
      if (implementation) g4csRefreshMeta(implementation);
    }
  }
  for (const context of plan.querySelectorAll("[data-g4-promotion-paid-network]")) {
    const row = G4_COMPANY_PROMOTION_BY_ID.get(context.dataset.g4PromotionPaidNetwork);
    const idea = ideaOf(context);
    if (!idea) continue;
    const message = idea.messageTextV1 ?? g4SmmCompanyLiveMessage(row.direction)?.text;
    const html = g4CompanyPromotionPaidContextHtml(row, idea, message, workspace);
    if (context.innerHTML !== html) context.innerHTML = html;
  }
}

function g4CompanyPromotionVisibilityAttrs(id, priority) {
  return ` data-g4-promotion-priority-row="${escapeAttr(id || "")}"${priority && !g4CompanyPromotionVisible(id, priority) ? " hidden" : ""}`;
}

function g4CompanyPromotionSyncPriority(mode, refreshSummary = true) {
  const plan = g4PlanDomV1().querySelector("[data-g4-smm-company-period]");
  const strategy = state.gate4SmmStrategyV298;
  if (!plan || !strategy) return;
  if (Object.hasOwn(G4_COMPANY_PROMOTION_PRIORITIES, mode)) G4_COMPANY_PROMOTION_PRIORITY_UI.set(g4PlanKeyV1(), mode);
  const priority = g4CompanyPromotionPriority(strategy);
  const weeks = g4SmmPeriodProjectionV304(strategy).weeks;
  plan.querySelectorAll(".g4-promotion-priority-tabs button").forEach(button =>
    button.setAttribute("aria-pressed", String(button.dataset.g4PromotionPriority === priority.mode)));
  plan.querySelector("[data-g4-promotion-priority-hint]").textContent = G4_COMPANY_PROMOTION_PRIORITIES[priority.mode][1];
  for (const field of plan.querySelectorAll("[data-g4-promotion-base]")) field.value = priority[field.dataset.g4PromotionBase];
  for (const section of plan.querySelectorAll("[data-g4-smm-company-direction], [data-g4-promotion-unclassified]")) {
    for (const row of section.querySelectorAll("[data-g4-promotion-priority-row]")) {
      const id = row.dataset.g4PromotionPriorityRow;
      row.hidden = !g4CompanyPromotionVisible(id, priority);
      const volume = row.querySelector(":scope > td [data-g4-promotion-volume]");
      if (volume) {
        const [value, note] = g4CompanyPromotionVolume(id, priority, weeks);
        volume.querySelector("b").textContent = value;
        volume.querySelector("small").textContent = note;
        const label = row.querySelector("[data-g4-promotion-level]");
        const base = g4CompanyPromotionIsBase(id, priority);
        label.textContent = base ? "Базовый план" : "Дополнительно";
        label.classList.toggle("is-base", base);
      }
    }
    g4CompanyPromotionUpdateEmpty(section.querySelector(":scope > .g4-promotion-stage-ideas"));
    section.hidden = !section.querySelector("tbody > [data-g4-promotion-priority-row]:not([hidden])");
  }
  g4CompanyPromotionSyncPaidTools(plan);
  const scale = plan.querySelector("[data-g4-promotion-scale]");
  scale.hidden = priority.mode !== "scale";
  if (!scale.hidden && mode === "scale") scale.innerHTML = g4CompanyPromotionScaleHtml();
  const summary = g4PlanDomV1().querySelector("[data-g4-smm-company-visualization] [data-g4-smm-action-summary-v299]");
  if (summary && refreshSummary) {
    const content = state.gate4SmmContentV299;
    g4SmmReplaceActionSummaryV299(summary, content, strategy, g4CompanyPromotionCalendar(content, strategy), priority);
  }
}

function g4CompanyPromotionUpdateEmpty(list) {
  const empty = list?.querySelector("[data-g4-smm-company-no-ideas]");
  if (empty) empty.hidden = Boolean(list.querySelector(":scope > [data-g4-promotion-priority-row]:not([hidden])"));
}

function g4CompanyPromotionEnsureVisible(node) {
  const productId = node?.closest("[data-g4-product-plan-v1]")?.dataset.g4ProductPlanV1;
  const withPlan = action => productId && g4PlanProductIdV1 !== productId
    ? g4PlanWithProductV1(productId, action, { pure: true }) : action();
  const tool = node?.closest("[data-g4-promotion-tools]");
  const target = tool?.closest("[data-g4-smm-company-period]");
  const article = node?.closest('[data-blog-model-v1]:is([data-blog-source-v1="planned"], [data-blog-source-v1="page"])');
  if (target && tool.hasAttribute("data-g4-promotion-inline-editor")) {
    const id = tool.dataset.g4PromotionTools;
    const docks = g4CompanyPromotionPaidDocks(target, id);
    const dock = docks.find(item => item === tool.parentElement) || docks[0];
    const card = dock?.closest("[data-g4-promotion-card]");
    if (card) {
      guruSetDisclosurePreferenceV512(guruDisclosureKeyV512(card), true);
      card.open = true;
      withPlan(() => {
        if (card.closest("[data-g4-promotion-priority-row][hidden]")) g4CompanyPromotionSyncPriority("all");
        g4CompanyPromotionSyncPaidTools(target);
      });
    } else if (!productId) {
      node = target.querySelector(`[data-g4-promotion-row="${CSS.escape(id)}"] [data-g4-promotion-topic]`);
    }
  } else if (target && (article || tool.parentElement.hasAttribute("data-g4-promotion-tool-pool"))) {
    const docks = g4CompanyPromotionToolDocks(target, tool.dataset.g4PromotionTools);
    const ideaId = article && guruBlogResolveV1(article.dataset.blogSourceV1, article.dataset.blogIdV1)?.data.sourceIdeaId;
    const dock = article ? docks.find(item => item.dataset.g4PromotionIdeaTool === ideaId) :
      docks.find(item => !item.closest("[data-g4-promotion-priority-row][hidden]")) || docks[0];
    g4CompanyPromotionShowTool(tool, dock || target.querySelector("[data-g4-promotion-linked-tools]"));
  }
  if (node?.closest("[data-g4-promotion-priority-row][hidden], [data-g4-smm-company-direction][hidden]"))
    withPlan(() => g4CompanyPromotionSyncPriority("all"));
  return node;
}

const g4PromotionPreviousRevealSource = g3ProductJourneyRevealSource;
g3ProductJourneyRevealSource = function (node) {
  return g4PromotionPreviousRevealSource.call(this, g4CompanyPromotionEnsureVisible(node));
};

function g4CompanyPromotionSync(section, message) {
  const content = state.gate4SmmContentV299;
  for (const tr of section.querySelectorAll("[data-g4-promotion-row]")) {
    const action = tr.querySelector("[data-g4-promotion-plan]");
    if (!action) continue;
    const row = G4_COMPANY_PROMOTION_BY_ID.get(tr.dataset.g4PromotionRow);
    const { active, items, byTopic, existing } = g4CompanyPromotionRowState(row, content, message);
    for (const topic of tr.querySelectorAll("[data-g4-promotion-topic]")) {
      topic.setAttribute("aria-pressed", String(active === topic.dataset.g4PromotionTopic));
      topic.lastElementChild.hidden = !byTopic.has(topic.dataset.g4PromotionTopic);
    }
    tr.querySelector("[data-g4-promotion-count]").textContent = items.length;
    const label = tr.querySelector("[data-g4-promotion-message]");
    label.textContent = message || g4MessageStageStateV1(row.direction).label;
    label.classList.toggle("g4-message-muted", !message);
    action.disabled = !active || !message;
    action.textContent = existing ? "Открыть активность" : "Запланировать";
  }
  g4CompanyPromotionSyncPaidTools(section.closest("[data-g4-smm-company-period]"));
}

function g4CompanyPromotionSources(idea, content, strategy) {
  return content.ideas.filter(item => !item.promotionRowId && g4PlanOwnsV1(item) && guruV185Text(item.insight) &&
    (item.id === idea.promotionSourceIdeaId ||
      g4SmmCompanyIdeaDirection(item, strategy) === idea.messageStageV1 &&
      (item.messageRefV1 && idea.messageRefV1 ? item.messageRefV1 === idea.messageRefV1 :
        guruV185Text(item.messageTextV1) === guruV185Text(idea.messageTextV1))));
}

function g4CompanyPromotionSourceOptions(idea, sources, content) {
  return '<option value="">Без привязки</option>' + sources.map(item =>
    `<option value="${escapeAttr(item.id)}"${item.id === idea.promotionSourceIdeaId ? " selected" : ""}>${escapeHtml(g4SmmIdeaNameV332(item, content.ideas.indexOf(item)))}</option>`).join("");
}

function g4CompanyPromotionCardHtml(idea, index, content, strategy, priority) {
  const configured = G4_COMPANY_PROMOTION_BY_ID.get(idea.promotionRowId);
  if (configured && (!guruMarketingToolVisible(configured.id === "cart" ? "abandoned_cart" : configured.id) ||
      (configured.id === "paidSearch" && !g4CompanyPromotionTopics(configured).includes(idea.promotionTopic || configured.topic)))) return "";
  const row = G4_COMPANY_PROMOTION_BY_ID.get(idea.promotionRowId);
  const id = escapeAttr(idea.id);
  const sources = row?.kind === "paid" ? g4CompanyPromotionSources(idea, content, strategy) : null;
  const source = sources?.find(item => item.id === idea.promotionSourceIdeaId);
  const network = sources && g4CompanyPromotionIsNetworkIdea(row, idea);
  const sharedEditor = sources && !network;
  return `<div class="g4-smm-idea-workflow-v324" data-g4-smm-idea-workflow-v324="${id}"${g4CompanyPromotionVisibilityAttrs(idea.promotionRowId, priority)}>
    <details class="g2sb-block g4-promotion-card" data-g4-smm-company-idea-card data-g4-smm-idea-card-v299="${id}" data-g4-promotion-card data-ui-keeper-key="g4-smm-idea-workflow-${id}"${sharedEditor ? ` name="g4-promotion-ideas-${row.id}"` : ""}>
      <summary class="g2sb-header"><span><strong class="g1-card-title" data-g4-smm-idea-card-title-v332>${escapeHtml(g4SmmIdeaNameV332(idea, index))}</strong>
        <span class="g4-message-muted" data-g4-smm-idea-meta>${escapeHtml(g4SmmIdeaMetadata(idea, index, strategy, true))}</span>
        <span class="g4-smm-company-combination" data-g4-smm-company-combination>✓ <strong>${escapeHtml(idea.promotionTopic || row?.topic || "Активность")}</strong> → ${escapeHtml(idea.messageTextV1)}</span></span>
        <button type="button" class="small-btn" data-g4-smm-company-delete-idea="${id}">Удалить активность</button></summary>
      <div class="g2sb-body"><p>${escapeHtml([row?.label, row?.platforms].filter(Boolean).join(" · "))} · <span data-g4-promotion-status>${idea.scheduledDate ? "Запланировано" : "Черновик"}</span></p>
        <label class="g1-field"><span>Дата планирования</span><input type="date" class="g1-input" data-g4-promotion-date="${id}" value="${escapeAttr(idea.scheduledDate)}"></label>
        ${sources ? `<p class="g1-task">Подтвердите готовность кампании и бюджет в рекламном кабинете. Планирование не запускает рекламу.</p>
          <label class="g1-field"><span>Связанный органический материал</span><select class="g1-input" data-g4-promotion-source="${id}">${g4CompanyPromotionSourceOptions(idea, sources, content)}</select></label>
          <button type="button" class="small-btn" data-g4-promotion-source-link data-g4-promotion-open="${escapeAttr(source?.id || "")}"${source ? "" : " hidden"}>Открыть материал</button>` : ""}
        ${sharedEditor ? `<div data-g4-promotion-paid-dock="${row.id}"></div>` :
          network ? `<div class="g4-promotion-context" data-g4-promotion-paid-network="${row.id}"></div>` : ""}
      </div>
    </details>${g4CompanyPromotionIdeaToolHtml(idea)}</div>`;
}

function g4CompanyPromotionReveal(id) {
  const card = g4PlanDomV1().querySelector(`[data-g4-smm-idea-card-v299="${CSS.escape(id)}"]`);
  if (!card) return;
  g4CompanyPromotionEnsureVisible(card);
  for (let parent = card.parentElement.closest("details"); parent; parent = parent.parentElement.closest("details")) parent.open = true;
  if (card.matches("details")) {
    card.open = true;
    g4CompanyPromotionSyncPaidTools(card.closest("[data-g4-smm-company-period]"));
    card.scrollIntoView({ block: "nearest" });
    card.querySelector("summary").focus({ preventScroll: true });
  } else {
    const header = card.querySelector(":scope > [data-g1-collapse]");
    if (card.classList.contains("is-collapsed")) header?.click();
    (header || card).scrollIntoView({ block: "nearest" });
    header?.querySelector("[data-g4-smm-idea-toggle]")?.focus({ preventScroll: true });
  }
}

function g4CompanyPromotionOpenVisualization() {
  nowGuideOpen({ gateId: "gate-4", scope: "company",
    selector: "[data-g4-smm-visualization-block] [data-g4-smm-action-summary-v299]" });
}

function g4CompanyPromotionSave(idea) {
  const now = new Date().toISOString();
  if (idea) idea.updatedAt = now;
  state.gate4SmmContentV299.updatedAt = now;
  nowGuideMarkWorkspaceChanged();
  guruQueueWorkspaceSave({ workspace: state, projectId: activeProjectId, durable: true });
}

function g4CompanyPromotionBlogArticle(ideaId, workspace = state) {
  return workspace.gate1BlogV304?.articles?.find(article => article.sourceIdeaId === ideaId);
}

function g4CompanyPromotionBlogPublished(entry) {
  if (entry.data.status === "published") return true;
  const content = state.gate4SmmContentV299;
  return Boolean(content && g4CompanyPromotionBlogCalendar(content, g4SmmPublishedV299(content), state)
    .publishedEntries.has(JSON.stringify([entry.kind, entry.id])));
}

function g4CompanyPromotionOpenBlog(kind, id) {
  const model = els.contentArea.querySelector(
    `[data-gate4-blog-scope="company"] [data-blog-source-v1="${CSS.escape(kind)}"][data-blog-id-v1="${CSS.escape(id)}"]`,
  );
  if (!model) return;
  nowGuideOpenAncestors(model);
  model.scrollIntoView({ block: "start" });
  model.querySelector("button")?.focus({ preventScroll: true });
}

function g4CompanyPromotionPrepareBlog(control) {
  if (megaPlatformDeleteWritesLockedV1.has(activeProjectId)) return;
  const id = control.dataset.g4PromotionPrepareBlog;
  const idea = state.gate4SmmContentV299?.ideas.find(item => item.id === id && !item.productId &&
    item.primaryTaskFormatId === G4_COMPANY_PROMOTION_ARTICLE && guruV185Text(item.insight));
  if (!idea) return;
  let article = g4CompanyPromotionBlogArticle(id);
  if (!article) {
    article = gate1BlogNewArticleV304();
    article.sourceIdeaId = id;
    article.title = idea.name;
    const text = guruV185Text(idea.platformOverrides?.tilda?.text || idea.base?.text);
    if (text) article.body = text;
    article.promotionScheduledDate = idea.scheduledDate;
    idea.scheduledDate = "";
    gate1BlogStoreV304(state).articles.push(article);
    g4SmmContentTouchV299(idea);
    guruBlogSaveV1(guruBlogResolveV1("planned", article.id));
    gate1BlogRefreshV304();
    g4SmmPlanningRefreshV322();
    control.textContent = "Открыть статью";
  }
  g4CompanyPromotionOpenBlog("planned", article.id);
}

document.addEventListener("click", event => {
  const control = event.target.closest?.("[data-g4-promotion-prepare-blog], [data-g4-promotion-open-blog], [data-g4-promotion-priority], [data-g4-promotion-visualization], [data-g4-promotion-evaluation], [data-g4-promotion-readiness], [data-g4-promotion-tool], [data-g4-promotion-topic], [data-g4-promotion-plan], [data-g4-promotion-open], [data-g4-promotion-filter], [data-g4-promotion-calendar-link], [data-g4-promotion-paid-setup]");
  if (activeGateId !== "gate-4" || !g4PlanOwnerV1(control) || control.disabled) return;
  if (control.hasAttribute("data-g4-promotion-prepare-blog")) {
    g4CompanyPromotionPrepareBlog(control);
    return;
  }
  if (control.hasAttribute("data-g4-promotion-open-blog")) {
    g4CompanyPromotionOpenBlog(...JSON.parse(control.dataset.g4PromotionOpenBlog));
    return;
  }
  if (control.hasAttribute("data-g4-promotion-priority")) {
    g4CompanyPromotionSyncPriority(control.dataset.g4PromotionPriority);
    return;
  }
  if (control.hasAttribute("data-g4-promotion-visualization")) {
    g4CompanyPromotionOpenVisualization();
    return;
  }
  if (control.hasAttribute("data-g4-promotion-evaluation") || control.hasAttribute("data-g4-promotion-readiness")) {
    const readiness = control.dataset.g4PromotionReadiness;
    if (readiness) {
      const selector = readiness === "vk" ? '[data-g2vk-subservice="ads"]' : '[data-g2sb-id="company-yandex-direct"]';
      guruNavigateToGate("gate-2", { immediate: true });
      const target = els.contentArea.querySelector(selector);
      if (target) {
        target.open = true;
        g3ProductJourneyRevealSource(target);
      }
    } else {
      guruNavigateToGate(control.hasAttribute("data-g4-promotion-evaluation") ? "gate-5" : "gate-2");
    }
    return;
  }
  if (control.hasAttribute("data-g4-promotion-open")) {
    g4CompanyPromotionReveal(control.dataset.g4PromotionOpen);
    return;
  }
  if (control.hasAttribute("data-g4-promotion-calendar-link")) {
    g6CalendarOpenEvent(...JSON.parse(control.dataset.g4PromotionCalendarLink));
    return;
  }
  if (control.hasAttribute("data-g4-promotion-filter")) {
    g4CompanyPromotionSetFilter(control.dataset.g4PromotionFilter);
    return;
  }
  if (control.hasAttribute("data-g4-promotion-paid-setup")) {
    if (g4PlanProductIdV1) return;
    const row = G4_COMPANY_PROMOTION_BY_ID.get(control.dataset.g4PromotionPaidSetup);
    const editor = control.closest("[data-g4-promotion-inline-editor]");
    if (row?.kind !== "paid" || editor?.dataset.g4PromotionTools !== row.id ||
        !control.closest("[data-g4-promotion-card][open]") || control.closest("[hidden]") ||
        megaPlatformDeleteWritesLockedV1.has(activeProjectId) || g4CompanyPromotionPaidImplementation(row.id)) return;
    const implementation = g3Gate4CreateImplementationV290({ instanceId: `g4:company:promotion:${row.id}`, label: "" });
    implementation.type = { paidReach: "media_campaign", paidSearch: "search_campaign", retarget: "retargeting" }[row.id];
    nowGuideMarkWorkspaceChanged();
    guruQueueWorkspaceSave({ workspace: state, projectId: activeProjectId, durable: true });
    control.parentElement.innerHTML = g4CompanyPromotionPaidEditor(row);
    g4CompanyPromotionSyncPaidTools(editor.closest("[data-g4-smm-company-period]"));
    return;
  }
  const section = control.closest("[data-g4-smm-company-direction]");
  if (!section) return;
  if (control.hasAttribute("data-g4-promotion-tool")) {
    const dock = control.closest("[data-g4-promotion-idea-tool]");
    const target = dock?.closest("[data-g4-smm-company-period]");
    const tool = target?.querySelector(`[data-g4-promotion-tools="${CSS.escape(control.dataset.g4PromotionTool)}"]`);
    if (tool?.parentElement === dock && tool.open) g4CompanyPromotionParkTool(dock);
    else if (tool) g4CompanyPromotionShowTool(tool, dock);
    return;
  }
  if (megaPlatformDeleteWritesLockedV1.has(activeProjectId)) return;
  const row = G4_COMPANY_PROMOTION_BY_ID.get(control.closest("[data-g4-promotion-row]")?.dataset.g4PromotionRow);
  if (!row?.topic || g4PromotionExcludedV1(row.id)) return;
  const ui = g4SmmCompanyIdeaUi(row.direction);
  const choice = g4SmmCompanyLiveMessage(row.direction);
  const message = guruV185Text(choice?.text);
  if (control.hasAttribute("data-g4-promotion-topic")) {
    ui.promotion ||= new Map();
    const topic = control.dataset.g4PromotionTopic;
    if (!g4CompanyPromotionTopics(row).includes(topic)) return;
    ui.promotion.set(row.id, g4CompanyPromotionSelectedTopic(row) === topic ? "" : topic);
    g4CompanyPromotionSync(section, message);
    return;
  }
  if (!message) return;
  const { active, existing } = g4CompanyPromotionRowState(row, state.gate4SmmContentV299, message);
  if (!active) return;
  if (existing) {
    g4CompanyPromotionReveal(existing.id);
    return;
  }
  if (choice?.sourceBindingV1) {
    const product = g4PlanProductIdV1 ? guruV194Product(g4PlanProductIdV1, state) : null;
    const model = g4MessageModel(product ? "product" : "company", product);
    if (g4MessageLineStale(choice, model)) {
      const stage = document.getElementById(`g4-${model.context.scope}-message-${row.direction}`);
      if (stage) g3ProductJourneyRevealSource(stage);
      return;
    }
  }
  const content = state.gate4SmmContentV299;
  const idea = g4SmmNewIdeaV299("", { promotionRowId: row.id, promotionTopic: active,
    messageStageV1: row.direction, messageTextV1: message, messageRefV1: choice?.messageRefV1 }, state.gate4SmmStrategyV298);
  content.ideas.push(idea);
  const list = section.querySelector(":scope > .g4-smm-idea-list-v299");
  list.querySelector("[data-g4-smm-company-no-ideas]").hidden = true;
  list.insertAdjacentHTML("beforeend", g4CompanyPromotionCardHtml(idea, content.ideas.length - 1, content, state.gate4SmmStrategyV298));
  const card = list.lastElementChild.querySelector("details");
  guruSetDisclosurePreferenceV512(guruDisclosureKeyV512(card), true, { save: false });
  card.open = true;
  window.GuruBlockTitles?.refresh(card);
  g4CompanyPromotionSave(idea);
  g4CompanyPromotionSync(section, message);
  g4SmmPlanningRefreshV322();
});

document.addEventListener("toggle", event => {
  const tool = event.target;
  if (!els.contentArea.contains(tool)) return;
  if (tool.matches?.("[data-g4-promotion-card][open]") && tool.querySelector("[data-g4-promotion-paid-dock]")) {
    const plan = tool.closest("[data-g4-smm-company-period]");
    const productId = tool.closest("[data-g4-product-plan-v1]")?.dataset.g4ProductPlanV1;
    if (productId) g4PlanWithProductV1(productId, () => g4CompanyPromotionSyncPaidTools(plan), { pure: true });
    else g4CompanyPromotionSyncPaidTools(plan);
  }
  if (!tool.matches?.("[data-g4-promotion-tools]")) return;
  const dock = tool.parentElement;
  dock?.querySelector(":scope > [data-g4-promotion-tool]")?.setAttribute("aria-expanded", String(tool.open));
}, true);

document.addEventListener("change", event => {
  const blogDay = event.target.closest?.("[data-g4-promotion-blog-date]");
  if (activeGateId === "gate-4" && blogDay?.closest("[data-g4-smm-company-visualization]")) {
    if (megaPlatformDeleteWritesLockedV1.has(activeProjectId)) return;
    const [kind, id] = JSON.parse(blogDay.dataset.g4PromotionBlogDate);
    const entry = guruBlogResolveV1(kind, id);
    if (!entry) return;
    if (g4CompanyPromotionBlogPublished(entry)) return;
    entry.data.promotionScheduledDate = blogDay.value;
    guruBlogSaveV1(entry);
    g4SmmPlanningRefreshV322();
    return;
  }
  const setting = event.target.closest?.("[data-g4-promotion-base], [data-g4-promotion-tools] [data-g4-map-impl-field-v290='budget'], [data-g4-promotion-tools] [data-g4-map-impl-field-v290='channel']");
  if (activeGateId === "gate-4" && g4PlanOwnerV1(setting)) {
    if (setting.hasAttribute("data-g4-promotion-base") && !megaPlatformDeleteWritesLockedV1.has(activeProjectId)) {
      (state.gate4SmmStrategyV298.promotionBase ||= {})[setting.dataset.g4PromotionBase] = setting.value;
      nowGuideMarkWorkspaceChanged();
      guruQueueWorkspaceSave({ workspace: state, projectId: activeProjectId, durable: true });
    }
    g4CompanyPromotionSyncPriority();
    return;
  }
  const field = event.target.closest?.("[data-g4-promotion-source], [data-g4-promotion-date], [data-g4-promotion-week], [data-g4-promotion-calendar-date]");
  if (activeGateId !== "gate-4" || !g4PlanOwnerV1(field) || megaPlatformDeleteWritesLockedV1.has(activeProjectId)) return;
  const content = g4SmmContentEnsureV299();
  if (field.hasAttribute("data-g4-promotion-week")) {
    if (!g4SmmDateValueV299(field.value)) return;
    content.calendarWeekStart = g4SmmWeekStartIsoV322(field.value);
    g4CompanyPromotionSave();
    g4SmmPlanningRefreshV322();
    return;
  }
  const calendarDate = field.dataset.g4PromotionCalendarDate;
  const id = calendarDate || field.dataset.g4PromotionDate || field.dataset.g4PromotionSource;
  const idea = content.ideas.find(item => item.id === id && (calendarDate || item.promotionRowId));
  if (!idea) return;
  if (calendarDate || field.hasAttribute("data-g4-promotion-date")) {
    if (field.value && !g4SmmDateValueV299(field.value)) return;
    idea.scheduledDate = field.value;
  } else {
    if (G4_COMPANY_PROMOTION_BY_ID.get(idea.promotionRowId)?.kind !== "paid" ||
        field.value && !g4CompanyPromotionSources(idea, content, state.gate4SmmStrategyV298).some(item => item.id === field.value)) return;
    idea.promotionSourceIdeaId = field.value;
  }
  g4CompanyPromotionSave(idea);
  g4SmmPlanningRefreshV322();
});

const G4_COMPANY_PROMOTION_CALENDAR_TOOLS = new Map([
  ...Object.entries(G4_CALENDAR_TOOLS.company).map(([tool, native]) => [tool, G4_COMPANY_PROMOTION_TOOL_ROWS.get(native)]),
  ...["vk_ads", "meta_ads", "telegram_ads", "telegram_seeding", "yandex_rsya", "google_display", "youtube_video"].map(id => [id, "paidReach"]),
  ["yandex_search", "paidSearch"], ["google_search", "paidSearch"], ["retargeting", "retarget"],
]);

function g4CompanyPromotionMatchBlogPublication(url, linked, byUrl) {
  return byUrl.get(url) || (linked && (!linked.url || !url || linked.url === url) ? linked : null);
}

function g4CompanyPromotionIsArticle(publication, strategy) {
  if (publication.formatId) return publication.formatId === G4_COMPANY_PROMOTION_ARTICLE;
  const label = guruV185Text(publication.formatLabel).toLocaleLowerCase("ru-RU");
  const formatLabel = formats => formats?.find(format => format.id === G4_COMPANY_PROMOTION_ARTICLE)?.format;
  return Boolean(label && [G4_COMPANY_BLOG_FORMAT, formatLabel(strategy?.formats), formatLabel(G4_SMM_DEFAULT_FORMATS_V298)]
    .some(value => value?.toLocaleLowerCase("ru-RU") === label));
}

function g4CompanyPromotionBlogCalendar(content, published, workspace) {
  // SEO articles belong to the company blog; a product plan counts its own publications.
  if (g4PlanProductIdV1) return { items: [], representedIdeas: new Set(), representedPublications: new Set(), publishedEntries: [], materials: [] };
  const ideas = new Map(content.ideas.filter(idea => !idea.productId && idea.primaryTaskFormatId === G4_COMPANY_PROMOTION_ARTICLE)
    .map(idea => [idea.id, idea]));
  const dates = value => {
    const text = guruV185Text(value);
    const date = g4SmmDateValueV299(text);
    return date && g4SmmIsoDateV322(date) === text ? text : "";
  };
  const sources = guruReadinessInspect(workspace, view => {
    const card = view.gates?.find(gate => gate.id === "gate-1")?.cards?.find(entry => entry.id === "card-25");
    return guruBlogHubSourcesV2(card, view);
  }).status || [];
  const byUrl = new Map(sources.filter(source => source.url).map(source => [source.url, source]));
  const byIdea = new Map();
  const byPublication = new Map();
  for (const source of sources) {
    for (const ref of source.references) {
      if (ideas.has(ref.data.sourceIdeaId)) byIdea.set(ref.data.sourceIdeaId, source);
      if (ref.data.sourcePublicationId) byPublication.set(ref.data.sourcePublicationId, source);
    }
  }
  const byReverseId = new Map([...ideas.values()].filter(idea => idea.publicationId)
    .map(idea => [idea.publicationId, idea.id]));
  const facts = new Map();
  const representedIdeas = new Set();
  const representedPublications = new Set();
  const absorbed = new Set();
  for (const publication of published) {
    if (publication.productId) continue;
    const ideaId = publication.sourceIdeaId || byReverseId.get(publication.id);
    if (!g4CompanyPromotionIsArticle(publication, workspace.gate4SmmStrategyV298) && !ideas.has(ideaId) && !byPublication.has(publication.id)) continue;
    const linked = byPublication.get(publication.id) || byIdea.get(ideaId);
    const url = guruBlogSafeLinkV1(publication.link);
    const exact = byUrl.get(url);
    let target = g4CompanyPromotionMatchBlogPublication(url, linked, byUrl);
    if (exact && linked && exact !== linked && !linked.url && !absorbed.has(linked) &&
        !exact.references.some(ref => byIdea.has(ref.data.sourceIdeaId) || ref.data.sourcePublicationId)) {
      linked.references.push(...exact.references);
      linked.url = exact.url;
      byUrl.set(linked.url, linked);
      absorbed.add(exact);
      const previousFacts = facts.get(exact);
      if (previousFacts) facts.set(linked, [...(facts.get(linked) || []), ...previousFacts]);
      target = linked;
    }
    if (!target) continue;
    if (!facts.has(target)) facts.set(target, []);
    facts.get(target).push(publication);
    representedPublications.add(publication.id);
    if (ideas.has(ideaId)) representedIdeas.add(ideaId);
  }
  const items = [];
  const publishedEntries = new Set();
  const materials = [];
  for (const source of sources) {
    if (absorbed.has(source)) continue;
    const idea = source.references.map(ref => ideas.get(ref.data.sourceIdeaId)).find(Boolean);
    const confirmed = source.references.find(ref => ref.data.status === "published");
    const related = facts.get(source) || [];
    const done = Boolean(confirmed || related.length);
    const editor = source.references.find(ref => Object.hasOwn(ref.data, "promotionScheduledDate")) ||
      source.references.find(ref => dates(ref.date)) || source;
    const plannedDate = Object.hasOwn(editor.data, "promotionScheduledDate") ? dates(editor.data.promotionScheduledDate) :
      done ? "" : dates(editor.date);
    if (!idea && !source.title && !source.summary && !source.url && !plannedDate && !done) continue;
    const factual = related.find(publication => dates(publication.date));
    materials.push({ source, idea, publicationIds: related.map(publication => publication.id),
      plannedDate, confirmedDate: dates(factual?.date) || dates(confirmed?.date), confirmed: Boolean(confirmed) });
    if (idea) representedIdeas.add(idea.id);
    if (done) for (const ref of source.references) publishedEntries.add(JSON.stringify([ref.kind, ref.id]));
    items.push({ id: source.id, rowId: G4_COMPANY_PROMOTION_ARTICLE, kind: "owned", label: G4_COMPANY_BLOG_FORMAT,
      title: idea ? g4SmmIdeaNameV332(idea, content.ideas.indexOf(idea)) : source.title || "Статья без названия",
      date: done ? dates(factual?.date) || dates(confirmed?.date) : plannedDate, plannedDate,
      status: done ? "done" : "", blog: [editor.kind, editor.id] });
  }
  return { items, representedIdeas, representedPublications, publishedEntries, materials };
}

function g4CompanyPromotionCalendar(content, strategy, workspace = state, linked = g6CalendarLinkedItems(workspace, g4PlanProductIdV1)) {
  const formats = new Map(strategy.formats.map(format => [format.id, format]));
  const period = g4ProductSmmPeriodV2({}, strategy);
  const published = g4SmmPublishedV299(content);
  const blog = g4CompanyPromotionBlogCalendar(content, published, workspace);
  const { items, representedIdeas, representedPublications } = blog;
  const publicationIds = new Map(published.map(item => [item.id, item]));
  const sources = new Map();
  for (const item of published) {
    if (item.sourceIdeaId && (!sources.has(item.sourceIdeaId) || !sources.get(item.sourceIdeaId).date))
      sources.set(item.sourceIdeaId, item);
  }
  content.ideas.forEach((idea, index) => {
    if (representedIdeas.has(idea.id) || !idea.promotionRowId && !guruV185Text(idea.insight)) return;
    const row = G4_COMPANY_PROMOTION_BY_ID.get(idea.promotionRowId);
    const format = formats.get(idea.primaryTaskFormatId);
    const publication = publicationIds.get(idea.publicationId) || sources.get(idea.id);
    const actualDate = g4SmmDateValueV299(publication?.date) ? publication.date : "";
    items.push({ id: idea.id, rowId: idea.promotionRowId || idea.primaryTaskFormatId,
      title: g4SmmIdeaNameV332(idea, index), kind: row?.kind || "owned",
      label: row?.label || (format && g4CompanyPromotionFormatLabel(format)) || "Бренд", date: actualDate || idea.scheduledDate,
      status: publication ? "done" : "", idea });
  });
  const seen = new Set();
  const week = g4SmmCalendarDaysV322(content);
  const from = [week[0].value, period.start].sort()[0];
  const to = [week.at(-1).value, period.end].sort().at(-1);
  const recurring = g6CalendarOccurrences(g6CalendarEntries(workspace)
    .filter(row => g4PlanCalendarRowV1(row) && row.repeat === "yearly"), from, to);
  const known = g6CalendarSourceEntries(workspace, g4PlanProductIdV1)
    .map(row => ({ row, date: row.date, status: row.status }));
  for (const item of [...linked, ...recurring, ...known]) {
    const { row, date, status } = item;
    const rowId = G4_COMPANY_PROMOTION_CALENDAR_TOOLS.get(row.tool);
    if (!rowId && !["campaign", "content", "external", "review"].includes(row.type)) continue;
    const key = JSON.stringify([row.id, date]);
    if (seen.has(key)) continue;
    seen.add(key);
    const rule = G4_COMPANY_PROMOTION_BY_ID.get(rowId);
    const nativeKind = Object.hasOwn(G5_EVAL_TOOLS, row.tool) ? G5_EVAL_TOOLS[row.tool][2] : "";
    const knownKind = { paid: "paid", owned: "owned", organic: "owned", earned: "external" }[nativeKind];
    const kind = rule?.kind === "support" ? "owned" : rule?.kind || knownKind ||
      (row.type === "content" ? "owned" : row.type === "external" ? "external" : "");
    items.push({ id: row.id, rowId, title: row.title, kind, label: [rule?.label || row.format, G6_CAL_STATUS[status]].filter(Boolean).join(" · "),
      date, status, linked: JSON.stringify([row.id, date, ""]) });
  }
  return { period, items, representedPublications, blogMaterials: blog.materials };
}

function g4CompanyPromotionInPeriod(date, period) {
  return Boolean(date && date >= period.start && date <= period.end);
}

function g4CompanyPromotionReadyBlogPages(workspace) {
  // The legacy page status can initialise CWV fields. Run it in the existing
  // read-only view with the same URL registry and page object identities.
  return guruReadinessInspect(workspace, view => {
    const previous = state;
    state = view;
    try {
      const card = view.gates?.find(gate => gate.id === "gate-1")?.cards?.find(entry => entry.id === "card-25");
      return new Set((card?.pageRows || []).slice(1)
        .filter(row => pageStructureStatus(row) === "ready").map(row => row.id));
    } finally {
      state = previous;
    }
  }).status || new Set();
}

function g4CompanyPromotionProgress(content, strategy, {
  workspace = state, period = g4ProductSmmPeriodV2({}, strategy),
  blogMaterials = g4CompanyPromotionBlogCalendar(content, g4SmmPublishedV299(content), workspace).materials,
} = {}) {
  const targets = new Map([
    [G4_PROMOTION_VIDEO, Math.round(period.weeks * G4_PROMOTION_VIDEO_WEEKLY_TARGET)],
    [g4CompanyPromotionChoiceFormat(strategy), Math.round(period.weeks * G4_PROMOTION_CHOICE_WEEKLY_TARGET)],
    [G4_COMPANY_PROMOTION_ARTICLE, g4CompanyPromotionArticleTarget(period.weeks)],
  ]);
  const total = [...targets.values()].reduce((sum, target) => sum + target, 0);
  const companyPlan = g4PlanProductIdV1 ? 0 : Math.round(total * 0.4);
  const metrics = {
    company: { plan: companyPlan, created: 0, published: 0 },
    product: { plan: total - companyPlan, created: 0, published: 0 },
  };
  const today = g4SmmTodayV299();
  const dateValue = value => {
    const date = g4SmmDateValueV299(value);
    return date && g4SmmIsoDateV322(date) === value ? value : "";
  };
  const dateOf = (...values) => values.map(dateValue).find(Boolean) || "";
  const creationDay = entry => typeof entry?.createdAt === "string" ? entry.createdAt.slice(0, 10) : "";
  const materials = new Map();
  const record = (key, scope, date, confirmedDate = "") => {
    const published = Boolean(confirmedDate && confirmedDate <= today);
    const previous = materials.get(key);
    if (!previous || published && !previous.published || !previous.date && date && !previous.published)
      materials.set(key, { scope, date, published });
  };
  const articleByIdea = new Map();
  const articleByPublication = new Map();
  const articleByUrl = new Map();
  const resolvedFacts = new Map();
  let readyPages;
  for (const { source, idea, publicationIds, plannedDate, confirmedDate, confirmed } of blogMaterials) {
    const key = JSON.stringify(["blog", source.kind, source.id]);
    const article = { key, url: source.url };
    if (source.url) articleByUrl.set(source.url, article);
    for (const id of publicationIds) resolvedFacts.set(id, article);
    for (const ref of source.references) {
      if (ref.data.sourceIdeaId) articleByIdea.set(ref.data.sourceIdeaId, article);
      if (ref.data.sourcePublicationId) articleByPublication.set(ref.data.sourcePublicationId, article);
    }
    const ready = source.references.find(ref => ref.kind === "planned" ? gate1BlogArticleReadyV304(ref.data)
      : (readyPages ||= g4CompanyPromotionReadyBlogPages(workspace)).has(ref.id));
    if (confirmed || ready)
      record(key, "company", dateOf(confirmedDate, plannedDate, ready?.date, source.date, idea?.scheduledDate,
        creationDay(ready?.data), creationDay(idea)), confirmedDate);
  }
  const addPublications = (bucket, productId = "") => {
    const scope = productId ? "product" : "company";
    const ideas = new Map((bucket?.ideas || []).map(idea => [idea.id, idea]));
    const reverse = new Map();
    for (const idea of ideas.values()) {
      if (idea.publicationId) reverse.set(idea.publicationId, reverse.has(idea.publicationId) ? null : idea);
    }
    for (const publication of bucket?.publications || []) {
      if (!publication.id || publication.status === "cancelled") continue;
      const idea = publication.sourceIdeaId ? ideas.get(publication.sourceIdeaId) : reverse.get(publication.id);
      if (G4_COMPANY_PROMOTION_BY_ID.has(idea?.promotionRowId || publication.formatId)) continue;
      const confirmed = publication.status === "published";
      if (!confirmed && publication.status !== "ready" && !(idea && g4SmmIdeaReadinessV529(idea).complete)) continue;
      const directArticle = articleByPublication.get(publication.id);
      const seo = g4CompanyPromotionIsArticle(publication, strategy) || idea?.primaryTaskFormatId === G4_COMPANY_PROMOTION_ARTICLE;
      const article = !productId && (resolvedFacts.get(publication.id) || (seo || directArticle
        ? g4CompanyPromotionMatchBlogPublication(guruBlogSafeLinkV1(publication.link),
          directArticle || articleByIdea.get(idea?.id), articleByUrl) : null));
      const date = dateOf(publication.date, idea?.scheduledDate, idea?.planningPeriodStart, creationDay(publication));
      record(article?.key || JSON.stringify(["smm", productId, publication.id]), scope, date, confirmed ? dateValue(publication.date) : "");
    }
  };
  // Historical references to products in the company store are context, not ownership.
  if (!g4PlanProductIdV1) addPublications(content);
  for (const [productId, bucket] of Object.entries(workspace.gate4ProductSmmV523?.byProduct || {}))
    if (productId && (!g4PlanProductIdV1 || productId === g4PlanProductIdV1)) addPublications(bucket?.content, productId);

  for (const { scope, date, published } of materials.values()) {
    if (!g4CompanyPromotionInPeriod(date, period)) continue;
    metrics[scope].created++;
    if (published) metrics[scope].published++;
  }
  for (const row of Object.values(metrics)) {
    row.percent = row.plan ? Math.round(row.created * 100 / row.plan) : 100;
    row.remaining = Math.max(0, row.plan - row.created);
  }
  return { total, targets, ...metrics, productPlan: Boolean(g4PlanProductIdV1) };
}

function g4CompanyPromotionProgressBody({ total, company, product, productPlan }) {
  const row = (label, share, { plan, created, published, percent, remaining }) =>
    `<div><strong>${label} · ${share}%</strong><span>План <b>${plan}</b></span><span>Создано <b>${created}</b></span>
      <span>Выполнено <b>${percent}%</b></span><span>Осталось <b>${remaining}</b></span><span>Опубликовано <b>${published}</b></span></div>`;
  return `<strong data-g4-smm-total-v298>Базовая норма: ${total} публикаций за период</strong>
    ${productPlan ? row("Продукт / Услуга", 100, product) : `${row("Компания", 40, company)}
    ${row("Продукт / Услуга · всего", 60, product)}`}`;
}

function g4CompanyPromotionProgressHtml(progress) {
  return `<div class="g4-promotion-progress" data-g4-promotion-progress aria-label="Выполнение плана публикаций" role="group">${g4CompanyPromotionProgressBody(progress)}</div>`;
}

function g4CompanyPromotionRefreshProgress(progress) {
  const nodes = g4PlanDomV1().querySelectorAll("[data-g4-promotion-progress]");
  if (!nodes.length) return;
  const html = g4CompanyPromotionProgressBody(progress ||
    g4CompanyPromotionProgress(state.gate4SmmContentV299, state.gate4SmmStrategyV298));
  for (const node of nodes) if (node.innerHTML !== html) node.innerHTML = html;
}

let g4CompanyPromotionProgressFrame = 0;
function g4CompanyPromotionScheduleProgress() {
  if (activeGateId !== "gate-4" || g4CompanyPromotionProgressFrame) return;
  g4CompanyPromotionProgressFrame = requestAnimationFrame(() => {
    g4CompanyPromotionProgressFrame = 0;
    if (activeGateId === "gate-4") g4CompanyPromotionRefreshProgress();
  });
}

function g4CompanyPromotionInBank(item, period) {
  if (item.blog && item.status === "done") return false;
  return Boolean((item.idea || item.blog) && (!item.date || item.status !== "done" && !g4CompanyPromotionInPeriod(item.date, period)));
}

function g4CompanyPromotionAlignWeek(strategy) {
  const content = state.gate4SmmContentV299;
  const period = g4ProductSmmPeriodV2({}, strategy);
  const days = g4SmmCalendarDaysV322(content);
  if (days[0].value > period.end || days.at(-1).value < period.start)
    content.calendarWeekStart = g4SmmWeekStartIsoV322(period.start);
}

function g4CompanyPromotionWeekControl(content, plan) {
  const current = g4SmmIsoDateV322(g4SmmCalendarWeekStartV322(content));
  const first = g4SmmStartOfWeekV299(g4SmmDateValueV299(plan.period.start));
  const options = [];
  for (let index = 0; index < 53; index += 1) {
    const date = new Date(first);
    date.setDate(first.getDate() + index * 7);
    const value = g4SmmIsoDateV322(date);
    if (value > plan.period.end) break;
    if (index === 52) return `<label>Неделя <input class="g1-input" type="date" data-g4-promotion-week value="${current}"></label>`;
    options.push(value);
  }
  if (!options.includes(current)) options.push(current);
  return `<label>Неделя <select class="g1-input" data-g4-promotion-week>${options.sort().map(date =>
    `<option value="${date}"${date === current ? " selected" : ""}>${escapeHtml(g4SmmCalendarWeekLabelV322({ calendarWeekStart: date }))}</option>`).join("")}</select></label>`;
}

let g4CompanyPromotionFilter = { projectId: "", kind: "" };

function g4CompanyPromotionCurrentFilter() {
  return g4CompanyPromotionFilter.projectId === g4PlanKeyV1() ? g4CompanyPromotionFilter.kind : "";
}

function g4CompanyPromotionSetFilter(kind) {
  if (kind && !["owned", "paid", "external"].includes(kind)) return;
  g4CompanyPromotionFilter = { projectId: g4PlanKeyV1(), kind };
  const calendar = g4PlanDomV1().querySelector("[data-g4-smm-company-visualization] [data-g4-smm-week-calendar-v322]");
  if (!calendar) return;
  calendar.querySelectorAll("[data-g4-promotion-filter]").forEach(button =>
    button.setAttribute("aria-pressed", String(button.dataset.g4PromotionFilter === kind)));
  for (const day of calendar.querySelectorAll("[data-g4-smm-calendar-drop-v339]")) {
    let visible = 0;
    day.querySelectorAll("[data-g4-promotion-calendar-item]").forEach(item => {
      item.hidden = Boolean(kind && item.dataset.g4PromotionCalendarItem !== kind);
      if (!item.hidden) visible += 1;
    });
    const count = day.querySelector("[data-g4-promotion-visible-count]");
    if (count) count.textContent = g4CompanyPromotionCountLabel(visible, day.dataset.g4SmmCalendarDropV339 === "bank");
    const empty = day.querySelector("[data-g4-promotion-empty]");
    if (empty) empty.hidden = visible > 0;
  }
}

function g4CompanyPromotionCountLabel(count, inBank) {
  return count ? g4SmmIdeaCountLabelV322(count) : inBank ? "Банк пуст" : "Нет активностей";
}

function g4CompanyPromotionDateOptions(days, period) {
  const dates = new Set(days.map(day => day.value));
  for (let day = g4SmmDateValueV299(period.start); g4SmmIsoDateV322(day) <= period.end && dates.size <= 35; day.setDate(day.getDate() + 1))
    dates.add(g4SmmIsoDateV322(day));
  return [...dates].sort();
}

function g4CompanyPromotionCalendarCard(item, inBank, dates, period, filter) {
  const hidden = filter && filter !== item.kind;
  const options = item.date && !dates.includes(item.date) ? [...dates, item.date].sort() : dates;
  const movable = item.idea && item.status !== "done";
  const blog = item.blog && escapeAttr(JSON.stringify(item.blog));
  const open = blog ? `data-g4-promotion-open-blog="${blog}"` : item.idea
    ? `data-g4-promotion-open="${escapeAttr(item.id)}"` : `data-g4-promotion-calendar-link="${escapeAttr(item.linked)}"`;
  return `<article class="g4-smm-calendar-idea-v322${inBank ? " is-in-bank-v339" : ""}" data-g4-promotion-calendar-item="${item.kind}"${hidden ? " hidden" : ""}${item.idea
    ? ` data-g4-smm-calendar-idea-v322="${escapeAttr(item.id)}"${movable ? ` draggable="true" data-g4-smm-calendar-drag-v339="${escapeAttr(item.id)}"` : ""}`
    : ""}>
    <div><strong>${escapeHtml(item.title)}</strong><small>${escapeHtml([G4_COMPANY_PROMOTION_KINDS[item.kind], item.label, item.blog && item.status === "done" && "Опубликовано", item.idea && item.status === "done" && "Выполнено", inBank && item.date].filter(Boolean).join(" · "))}</small></div>
    <button type="button" class="small-btn" ${open}>Открыть</button>
    ${movable || blog && item.status !== "done" ? `<select class="g1-input" aria-label="День активности" ${blog ? `data-g4-promotion-blog-date="${blog}"` : `data-g4-promotion-calendar-date="${escapeAttr(item.id)}"`}><option value="">Банк идей</option>
      ${options.map(date => `<option value="${escapeAttr(date)}"${date === item.date ? " selected" : ""}>${escapeHtml(date)}${date < period.start || date > period.end ? " · вне периода" : ""}</option>`).join("")}</select>` : ""}
    ${movable && item.date ? `<button type="button" class="small-btn" data-g4-smm-calendar-unschedule-v322="${escapeAttr(item.id)}">В банк</button>` : ""}
  </article>`;
}

const G4_PROMOTION_YANDEX_CONVERSIONS = [
  ["Яндекс · Максимум конверсий", "https://yandex.ru/support/direct/ru/strategies/average-cpa"],
  ["Яндекс · недостаток конверсий", "https://yandex.ru/support/direct/ru/troubleshooting/conversions"],
  ["Яндекс · настройка ЕПК", "https://b2b.yandex.ru/adv/edu/materials/chto-takoe-epk-v-direct"],
  ["Яндекс · погрешность статистики", "https://yandex.ru/support/direct/ru/statistics/performance-stat-guide"],
  ["Яндекс · эксперименты", "https://yandex.ru/support/direct/ru/campaigns/experiments"],
];
const G4_PROMOTION_YANDEX_CONVERSION_NOTE = "Для «Максимума конверсий» на Поиске или в РСЯ Яндекс рекомендует первичную оценку через 7–14 дней. Ориентир для обучения — не менее 10 целевых конверсий в неделю. Для ЕПК планируйте проверку после 2–3 недель при достаточной статистике. При уровне 68% ориентировочная погрешность CPA составляет ±40% для 25 конверсий и ±20% для 100. Для A/B-теста проверьте минимум 10 конверсий в неделю на вариант, два полных бюджетных интервала и статистическую значимость. При недостатке данных продолжайте сбор. Для стратегии кликов эти условия обучения неприменимы.";
const G4_PROMOTION_CONTROL = {
  "g4-smm-format-v298-1": ["По динамике просмотров", "Сравнивайте охват и удержание на одной площадке за сопоставимые периоды. Проверяйте подачу при устойчивом снижении.",
    ["YouTube Analytics", "https://support.google.com/youtube/answer/12220281"], ["Meta Insights", "https://en-gb.facebook.com/business/learn/lessons/instagram-insights-course"]],
  "g4-smm-format-v298-2": ["Пока кейс достоверен", "Сравнивайте взаимодействия и актуализируйте материал при изменении фактов или предложения.",
    ["Meta Insights", "https://en-gb.facebook.com/business/learn/lessons/instagram-insights-course"], ["Google Search Central", "https://developers.google.com/search/docs/fundamentals/creating-helpful-content"]],
  "g4-smm-format-v298-3": ["По вовлечённости", "Сравнивайте сохранения, охват и репосты за одинаковые периоды на конкретной площадке.",
    ["Meta Insights", "https://en-gb.facebook.com/business/learn/lessons/instagram-insights-course"]],
  "g4-smm-format-v298-4": ["До изменения информации", "Обновляйте устаревшие факты. Эффект изменений в поиске может занять от нескольких дней до нескольких месяцев.",
    ["Google Search Central", "https://developers.google.com/search/docs/appearance/core-updates"]],
  "g4-smm-format-v298-5": ["Срок показа · 24 ч / 6–48 ч", "В Instagram история видна 24 часа, либо дольше в Highlights. В Telegram стандарт — 24 часа, Premium также позволяет 6, 12 и 48 часов. Для VK проверьте конкретный формат.",
    ["Meta · Instagram Stories", "https://business-auth.facebook.com/business/learn/lessons/instagram-stories"], ["Telegram Stories", "https://telegram.org/tour/stories?setln=en"]],
  "g4-smm-format-v298-6": ["По спросу и просмотрам", "Оценивайте удержание и интерес к теме. Опубликованное видео может снова набирать просмотры.",
    ["YouTube · рекомендации", "https://support.google.com/youtube/answer/141805?hl=en"]],
  pr: ["По инфоповоду и цели", "Сопоставляйте охват публикаций, реакцию аудитории и результат с целью кампании.",
    ["AMEC · Integrated Evaluation Framework", "https://amecorg.com/amecframework/"]],
  paidReach: ["По стратегии и цели", "Для исторической медийной стратегии Яндекса с оплатой за просмотры действовали ориентиры от 5 дней обучения и от 14 дней размещения. Проверьте доступность стратегии в кабинете. Для задачи знания Яндекс рекомендует от трёх контактов в неделю. Проверяйте охват, частоту, CPM и целевой результат. Для конверсионной ЕПК используйте отдельные условия. В VK ориентир дневного бюджета в 3–5 фактических CPL на группу относится к лид-формам. Универсального срока обучения охватной рекламы VK документация не задаёт.",
    ["Яндекс · стратегия оплаты за просмотры", "https://b2b.yandex.ru/adv/news/platite-za-prosmotry-s-vysokoy-zametnostyu-s-novoy-strategiey-dlya-mediynykh-kampaniy"],
    ["Яндекс · медийные кампании", "https://b2b.yandex.ru/adv/edu/materials/cheklist-po-nastrojke-medijnyh-kampanij-s-video-v-direkte"],
    ["VK Education · лид-формы", "https://object2-ac.vk-apps.com/vk-education-0554ff56-27eb-4093-a702-685722cef6d9/media/17/79179b3a82924862ad5a7fc78a2e61ef.pdf"], ...G4_PROMOTION_YANDEX_CONVERSIONS],
  paidSearch: ["ЕПК · контроль по стратегии", G4_PROMOTION_YANDEX_CONVERSION_NOTE, ...G4_PROMOTION_YANDEX_CONVERSIONS],
  retarget: ["По стратегии и циклу конверсии", G4_PROMOTION_YANDEX_CONVERSION_NOTE + " При изменении цели Google Search Smart Bidding дайте 1–2 цикла на стабилизацию, затем сравнивайте за 2 цикла или 2 недели, если этот срок дольше. Окно аудитории задаётся отдельно.",
    ...G4_PROMOTION_YANDEX_CONVERSIONS, ["Google · оценка Smart Bidding", "https://support.google.com/google-ads/answer/18864413?hl=en-GB"], ["Google · обучение", "https://support.google.com/google-ads/answer/13020501?hl=en-GB"]],
  cards: ["Яндекс · раз в три месяца", "Проверяйте данные Яндекс Бизнеса для сохранения знака. Google рекомендует поддерживать точность профиля. При изменениях обновляйте сразу.",
    ["Яндекс · синяя галочка", "https://business.yandex.ru/instructions/map-blue-checkmark/"], ["Google Business Profile", "https://support.google.com/business/answer/3039617?hl=en"]],
  reviews: ["По поступлению отзывов", "Следите за новыми отзывами и ответами. Фиксированный срок актуальности не установлен.",
    ["Яндекс · отзывы", "https://yandex.ru/support/business-priority/ru/reviews/reviews"]],
  cart: ["1–2 ч после события", "Ориентир Mailchimp для первого напоминания. Учитывайте согласие, сервис и фактические возвраты к покупке.",
    ["Mailchimp · брошенные корзины", "https://mailchimp.com/marketing-glossary/abandoned-cart/"]],
  site: ["После изменений", "Проверяйте виджет, получение сообщения и тестовую оплату после изменения настроек.",
    ["ЮKassa · тестирование", "https://yookassa.ru/developers/payment-acceptance/testing-and-going-live/testing"]],
  email: ["По доставляемости", "Проверяйте состояние базы и реакцию на рассылку: доставки, переходы, отписки и жалобы.",
    ["Mailchimp · доставляемость", "https://mailchimp.com/resources/reputation-repair-deliverability-issues/"],
    ["Unisender · работа с базой", "https://www.unisender.com/ru/support/how-to-make/keep-email-list-up-to-date/"]],
  loyalty: ["По условиям программы", "Проверяйте правила, сроки и ограничения промокодов, их использование и повторные продажи.",
    ["Tilda · промокоды", "https://help-ru.tilda.cc/online-store/promo-codes"]],
};

function g4CompanyPromotionScheduled(item, period) {
  return g4CompanyPromotionInPeriod(item.date, period) && !["done", "cancelled"].includes(item.status);
}

function g4CompanyPromotionCoverageHtml(calendar, priority, { total, targets }) {
  const count = id => calendar.items.filter(item => item.rowId === id && item.status !== "cancelled" &&
    g4CompanyPromotionInPeriod(item.plannedDate ?? (item.idea ? item.idea.scheduledDate : item.date), calendar.period)).length;
  const covered = [...targets].reduce((sum, [id, target]) => sum + Math.min(count(id), target), 0);
  const campaign = priority.ad === "none" ? "Без платного запуска" : !priority.paid[priority.ad] ?
    "Реклама: готовность и бюджет не подтверждены" : count(priority.ad) ?
      "Реклама: запланирована 1 из 1 кампаний" : "Реклама: запланировано 0 из 1 кампаний";
  return `<div class="g4-promotion-coverage">
    <div class="g4-promotion-priority-meta"><strong data-g4-promotion-coverage>Запланировано в базовом объёме: ${covered} из ${total} публикаций</strong>
      <small data-g4-promotion-campaign-coverage>${campaign}</small></div>
    <progress value="${covered}" max="${Math.max(1, total)}" aria-label="Покрытие обязательного плана публикаций"></progress>
    <small>Запланированные позиции по общим ориентирам форматов.</small>
  </div>`;
}

function g4CompanyPromotionSummaryRows(content, strategy, calendar, priority) {
  if (priority.mode === "scale")
    return '<tr><td colspan="6">Условия масштабирования показаны в контент-плане. Все существующие активности доступны в календаре.</td></tr>';
  const entries = [
    ...g4SmmFormatsOrderedBy5AV303(strategy.formats).map(({ format, stage }) => ({
      id: format.id, label: g4CompanyPromotionFormatLabel(format),
      direction: G4_SMM_COMPANY_DIRECTION_BY_5A_V1[stage],
    })),
    ...G4_COMPANY_PROMOTION_ROWS.filter(row => !G4_COMPANY_PROMOTION_EXCLUDED.has(row.id)),
  ];
  const inPeriod = date => g4CompanyPromotionInPeriod(date, calendar.period);
  const knownFormats = new Set(strategy.formats.map(format => format.id));
  const publishedByFormat = new Map();
  for (const publication of g4SmmPublishedV299(content)) {
    if (calendar.representedPublications.has(publication.id) || !inPeriod(publication.date)) continue;
    const label = guruV185Text(publication.formatLabel).toLocaleLowerCase("ru-RU");
    const matchingFormats = label ? strategy.formats.filter(format =>
      guruV185Text(format.format).toLocaleLowerCase("ru-RU") === label) : [];
    const source = content.ideas.find(idea =>
      publication.sourceIdeaId === idea.id || idea.publicationId === publication.id);
    const legacyFormat = { videos: "g4-smm-format-v298-1", cases: "g4-smm-format-v298-2",
      carousels: "g4-smm-format-v298-3" }[g4SmmPublicationKindV299(publication, strategy)];
    const formatId = [
      publication.formatId, matchingFormats.length === 1 ? matchingFormats[0].id : "",
      legacyFormat, source?.primaryTaskFormatId,
    ].find(id => knownFormats.has(id));
    if (formatId) {
      if (!publishedByFormat.has(formatId)) publishedByFormat.set(formatId, []);
      publishedByFormat.get(formatId).push(publication);
    }
  }
  const order = id => G4_COMPANY_PROMOTION_ORDER.includes(id) ? G4_COMPANY_PROMOTION_ORDER.indexOf(id) : G4_COMPANY_PROMOTION_ORDER.length;
  return entries.filter(row => g4CompanyPromotionVisible(row.id, priority)).sort((a, b) => order(a.id) - order(b.id)).map(row => {
    const records = calendar.items.filter(item => item.rowId === row.id);
    const bank = records.filter(item => g4CompanyPromotionInBank(item, calendar.period)).length;
    const planned = records.filter(item => g4CompanyPromotionScheduled(item, calendar.period));
    const fact = publishedByFormat.get(row.id) || [];
    const completed = records.filter(item => !item.idea && inPeriod(item.date) && item.status === "done").length;
    const stories = row.id === G4_PROMOTION_STORIES;
    const rule = G4_PROMOTION_CONTROL[row.id];
    const [plan] = g4CompanyPromotionVolume(row.id, priority, calendar.period.weeks);
    return `<tr class="g4-smm-summary-row-v346" data-g4-smm-summary-format-focus-v346="${escapeAttr(row.id)}">
      <td><button type="button" class="small-btn">${escapeHtml(row.label)}</button>${g4CompanyPromotionLevelHtml(row.id, priority)}</td><td>${escapeHtml(plan)}</td>
      <td>${bank}</td>
      <td>${stories ? new Set(planned.map(item => item.date)).size + " дн." : planned.length}</td>
      <td>${fact.length || completed ? (stories ? new Set(fact.map(item => item.date)).size + " дн." : fact.length + completed) : "Нет данных"}</td>
      <td>${rule ? `<details class="g4-promotion-control" data-ui-keeper-key="g4:promotion-control:${escapeAttr(row.id)}"><summary>${escapeHtml(rule[0])}</summary><p>${escapeHtml(rule[1])}</p>
        ${rule.slice(2).map(([label, url]) => `<a href="${escapeAttr(url)}" target="_blank" rel="noopener noreferrer">${escapeHtml(label)}</a>`).join("")}</details>` : "По данным площадки"}</td>
    </tr>`;
  }).join("");
}

function g4CompanyPromotionRefreshCards(content, strategy) {
  for (const card of g4PlanDomV1().querySelectorAll("[data-g4-promotion-card]")) {
    const idea = content.ideas.find(item => item.id === card.dataset.g4SmmIdeaCardV299);
    if (!idea) continue;
    card.querySelector("[data-g4-promotion-date]").value = idea.scheduledDate;
    card.querySelector("[data-g4-promotion-status]").textContent = idea.scheduledDate ? "Запланировано" : "Черновик";
    const source = card.querySelector("[data-g4-promotion-source]");
    if (!source) continue;
    const options = g4CompanyPromotionSources(idea, content, strategy);
    const html = g4CompanyPromotionSourceOptions(idea, options, content);
    if (source.dataset.options !== html) {
      source.innerHTML = html;
      source.dataset.options = html;
    }
    const link = card.querySelector("[data-g4-promotion-source-link]");
    link.hidden = !source.value;
    link.dataset.g4PromotionOpen = source.value;
  }
  const plan = els.contentArea.querySelector("[data-g4-smm-company-period]");
  g4CompanyPromotionSyncPaidTools(plan);
}

function g4PlatformOrganizeHtmlV1(source, workspace = state, communication = {}, companyCalendar) {
  const template = typeof source === "string" ? document.createElement("template") : source;
  if (typeof source === "string") template.innerHTML = source;
  for (const map of template.content.querySelectorAll("[data-g4five-company-v523]")) {
    const scope = "company";
    const entries = [], instructions = [];
    for (const stage of map.querySelectorAll(":scope > .g4five-stage-v523")) {
      for (const instruction of stage.querySelectorAll(":scope > [data-g4-stage-explanation-v297]")) instructions.push(instruction);
      for (const node of stage.querySelector(":scope > .g4five-tool-list-v523")?.children || []) {
        node.dataset.g4MapStageV290 = stage.dataset.g4MapStageV290;
        node.dataset.g4fiveStageScopeV523 = scope;
        entries.push(node);
      }
      stage.remove();
    }
    const container = map.closest('[data-gate-scope]');
    entries.push(...container?.querySelectorAll(':scope > [data-gate4-blog-scope]') || []);
    const companyPlan = entries.find(node => node.hasAttribute("data-g4-smm-strategy-v298"));
    if (companyPlan) {
      g4FiveAddCalendarPlans(entries, "", workspace, companyCalendar);
      g4CompanyPromotionMountTools(map, companyPlan, entries, workspace, instructions);
      const message = container?.querySelector(':scope > [data-g4-message-scope="company"]');
      if (message) message.after(map);
      const visualization = container?.querySelector(":scope > [data-g4-smm-visualization-block]");
      if (visualization) map.after(visualization);
    }
    for (const [id, label] of G4_PLATFORM_GROUPS_V1) {
      const nodes = companyPlan ? (id === "smm" ? [map] : []) : entries.filter(node => g4PlatformClassifyV1(node) === id);
      if (!nodes.length) continue;
      const platform = document.createElement("details");
      platform.className = "g4-platform-v1 g2sb-block g2u-block";
      platform.dataset.g4PlatformV1 = id;
      platform.dataset.g4PlatformScopeV1 = scope;
      platform.dataset.productId = "";
      platform.dataset.uiKeeperKey = `g4:platform:${state?.project?.id || ""}:${scope}::${id}`;
      const preferenceKey = `gate-4||data-ui-keeper-key:${platform.dataset.uiKeeperKey}`;
      platform.open = state?.ui?.disclosureOpenV512?.[preferenceKey] === true;
      const summary = document.createElement("summary");
      summary.className = "g2sb-header";
      const heading = document.createElement("strong");
      heading.className = "g2sb-title";
      heading.textContent = label;
      const count = document.createElement("span");
      count.className = "g2sb-progress";
      count.textContent = companyPlan ? "Единый план продвижения" : `${nodes.length} блоков`;
      summary.append(heading, count);
      const body = document.createElement("div");
      body.className = "g4-platform-body-v1 g2sb-body";
      if (communication[scope])
        body.innerHTML = g4MessageChannelHtml(communication[scope]);
      body.append(...nodes);
      platform.append(summary, body);
      // Each level's content plan follows that level's message, as in the company plan.
      const message = id === "smm"
        ? container?.querySelector(`:scope > [data-g4-message-scope="${scope}"]`)
        : null;
      if (message) message.after(platform);
      else if (companyPlan) container.prepend(platform);
      else map.append(platform);
      if (id === "smm") {
        const visualization = container?.querySelector(":scope > [data-g4-smm-visualization-block]");
        if (visualization) platform.after(visualization);
      }
    }
    if (!companyPlan) g4FiveAddCalendarPlans(entries, "", workspace, companyCalendar);
    if (!companyPlan && instructions.length) {
      const guide = document.createElement("details");
      guide.className = "g4-platform-guide-v1";
      const summary = document.createElement("summary");
      summary.textContent = "Рекомендации по работе с инструментами";
      guide.append(summary, ...instructions);
      map.append(guide);
    }
  }
  return template.innerHTML;
}

document.addEventListener("click", (event) => {
  const source = event.target?.closest?.('[data-g4-calendar-tool] [data-g7-report-target]');
  if (activeGateId === "gate-4" && source) {
    g6CalendarOpenEvent(...JSON.parse(source.dataset.g7ReportTarget));
    return;
  }
  const summary = event.target?.closest?.("[data-g4-platform-v1] > summary");
  const platform = summary?.parentElement;
  if (!platform || activeGateId !== "gate-4") return;
  // Use the existing disclosure registry; a second store would be overridden
  // by guruApplyDisclosureStateV512 during project reopening.
  guruSetDisclosurePreferenceV512(guruDisclosureKeyV512(platform), !platform.open);

});

gate4ProductionHtml = function () {
  const workspace = state;
  return g4FiveReadViewV523(() => {
    const product = g4ProductPickSelected(state);
    const communication = { company: g4MessageModel("company", null), product: product ? g4MessageModel("product", product) : null };
    const companyCalendar = g6CalendarLinkedItems(workspace, "");
    const strategy = g4SmmStrategyEnsureV298();
    const content = g4SmmContentEnsureV299();
    const promotion = g4CompanyPromotionCalendar(content, strategy, workspace, companyCalendar);
    const progress = g4CompanyPromotionProgress(content, strategy, { ...promotion, workspace });
    return g4PlatformOrganizeHtmlV1(g4FiveCleanUnprotectedControlsV523(`<div class="g1-route g4-launch-workspace guru-company-product-layout-v230 g4five-workspace-v523" data-g4-company-product-layout-v466 data-g4five-version-v523="${G4_FIVE_A_VERSION_V523}">
      <section class="guru-gate-scope-v230" data-gate-scope="company">
        ${gate0SectionHeadingHtml("Компания", "Общая стратегическая основа проекта — без привязки к конкретному продукту или кампании.")}
        ${g4MessageHtml(communication.company)}
        ${g4FiveCompanyHtmlV523(progress)}
        <details class="g4-platform-v1 g2sb-block g2u-block" data-g4-smm-visualization-block data-ui-keeper-key="g4:smm-visualization:${escapeAttr(state?.project?.id || "")}">
          <summary class="g2sb-header"><strong class="g2sb-title">${G4_COMPANY_PROMOTION_VISUALIZATION}</strong></summary>
          <div class="g4-platform-body-v1 g2sb-body">${g4SmmVisualizationHtml(content, strategy, true, promotion, progress)}</div>
        </details>
        ${gate4BlogHtmlV304("company")}
      </section>
      <section class="guru-gate-scope-v230" data-gate-scope="product">
        ${gate0SectionHeadingHtml("Продукт / Услуга", "Селектор и стратегическая основа относятся к выбранной позиции каталога.")}
        ${guruV194ProductSelectHtml("gate4-launch")}
        ${product ? g4MessageHtml(communication.product) : ""}
        ${g4FiveProductHtmlV523(product, communication.product, workspace)}
      </section>
    </div>`), workspace, communication, companyCalendar);
  });
};

g4CampaignLaunchCenterHtml = function (options = {}) {
  const workspace = state;
  return g4FiveReadViewV523(() => `${options.omitPicker ? "" : g4ProductPickPickerHtml(g4ProductPickProducts(), g4ProductPickSelected())}${g4FiveProductHtmlV523(g4ProductPickSelected(), null, workspace)}`);
};

document.addEventListener("input", (event) => {
  const input = event.target?.closest?.("[data-g4five-service-input-v523]");
  if (!input || activeGateId !== "gate-4") return;
  state.gate4FiveAV523 = state.gate4FiveAV523 || { version: G4_FIVE_A_VERSION_V523, company: {}, byProduct: {} };
  const root = state.gate4FiveAV523;
  root.company = root.company || {};
  const id = input.dataset.g4fiveServiceInputV523;
  root.company[id] = { ...(root.company[id] || {}), service: input.value };
  const tool = Object.values(G4_FIVE_A_COMPANY_V523).flat().find((item) => item.id === id);
  const card = input.closest("[data-g4five-tool-v523]");
  const service = input.value.trim() || tool?.service || "Сервис требует выбора";
  const title = card?.querySelector(".g1-card-title");
  const caption = card?.querySelector(".g4five-service-v523");
  if (title && tool) {
    title.textContent = `${tool.title} · ${service}`;
    window.GuruBlockTitles?.refresh(card);
  }
  if (caption) caption.textContent = service;
  input.classList.toggle("is-empty", !input.value.trim());
  input.classList.toggle("is-filled", Boolean(input.value.trim()));
  flashSaving();
});
document.addEventListener("click", (event) => {
  const summary = event.target?.closest?.("[data-g4five-nav-summary-v545]");
  const row = summary?.closest("[data-g4five-nav-row-v545]");
  const productId = row?.dataset.productId;
  if (!productId) return;
  const store = state.gate4FiveAV523 ||= { version: G4_FIVE_A_VERSION_V523, company: {}, byProduct: {} };
  store.byProduct ||= {};
  const bucket = store.byProduct[productId] ||= {};
  const open = new Set(Array.isArray(bucket.openRowsV545) ? bucket.openRowsV545 : []);
  if (row.open) open.delete(row.dataset.g4fiveNavRowV545);
  else open.add(row.dataset.g4fiveNavRowV545);
  bucket.openRowsV545 = [...open];
  guruScheduleUiPreferenceSave();
});
window.GURU_GATE4_FIVE_A_BUILD = new URL(document.currentScript?.src || "gate4-five-a.js", location.href).searchParams.get("v") || "dev";

// Gate 3 communications use the same workspace as the existing launch tools.
const G4_MESSAGE_TITLE = "Что мы доносим до клиента";
const G4_MESSAGE_STATES = {
  confirmed: "Подтверждено", hypothesis: "Гипотеза", missing: "Нет данных", conflict: "Противоречие",
};
const G4_MESSAGE_CLAIM_SOURCES = new Set(["offer", "brand", "benefit", "result", "difference", "usp", "proof", "description", "problem", "audience", "price"]);
const g4MessageReviews = new WeakMap();
const G4_MESSAGE_REVIEW = [
  ["Проблема клиента", ["problem"], "Потребность сформулирована как допущение. Сверьте её с наблюдаемой ситуацией клиента."],
  ["Идеальный клиент и ситуация выбора", ["audience", "problem", "demand"], "Сегмент или ситуация выбора пока не подтверждены. Сопоставьте их с фактическими запросами.",
    { company: ["intent"] }],
  ["Конечный результат для клиента", ["result"], "Конечный результат заявлен. Уточните, что клиент получает после покупки."],
  ["Выгода клиента", ["benefit"], "Выгода заявлена. Подкрепите её проверяемым примером."],
  ["Ценность с учётом издержек клиента", ["benefit", "price"], "Связь выгоды с издержками пока предположительная. Сверьте цену и условия покупки."],
  ["Конкурентное позиционирование", ["difference", "competitors"], "Отличие сформулировано. Проверьте его на предложениях из сравнения."],
  ["LTV", ["ltv"], "Модель LTV опирается на допущения. Сверьте чек, маржу, частоту и горизонт расчёта."],
  ["Маркетинговая гипотеза и измеримый результат", ["audience", "problem", "offer", "action", "metric"], "Связь сообщения с измеримым результатом пока гипотетическая. Проверьте целевое действие и показатель."],
  ["Повторные продажи", ["repeat"], "Период повторной покупки пока оценочный. Подтвердите причину и срок возврата клиента."],
  ["Прогнозируемые факторы", ["forecast"], "Прогноз опирается на допущения. Сопоставьте их с фактическими данными."],
];
// Reading order of the v8 source list, with additional live facts in their Gate.
const G4_MESSAGE_SOURCE_ORDER = [
  "problem", "audience", "audienceRefinement", "result", "benefit", "emotion",
  "difference", "positioning", "usp", "offer", "action", "brand", "proof", "description",
  "companyProfile", "companySegments", "companyOffers", "goal", "forecast", "metric", "intent", "demand", "observations",
  "siteOffer", "price", "competitors", "marketNotes", "customerEvidence", "ltv", "repeat", "route", "routeCheck", "leadCheck", "metricCheck",
];
const G4_MESSAGE_MISSING = {
  intent: "Поисковые намерения аудитории", price: "Цена или издержки клиента", ltv: "Данные для модели LTV", repeat: "Сценарий повторной покупки",
};

const G4_MESSAGE_STAGES = [
  { id: "discover", title: "Знакомство", purpose: "Первое касание · кто мы и какую ценность создаём",
    labels: ["Суть бренда или продукта", "Через эмоцию", "Через аудиторию"] },
  { id: "consider", title: "Выбор", purpose: "Помочь оценить предложение и перейти к действию",
    labels: ["От потребности", "Через аргумент", "Через действие"] },
  { id: "return", title: "Удержание", purpose: "Повторный контакт · напомнить о ценности",
    labels: ["Новый повод", "Через ценность", "Мягкое приглашение"] },
];
const G4_MESSAGE_COPY_MAX = 110;
const G4_MESSAGE_COPY_WORDS = 14;
const G4_MESSAGE_CONCLUSION_MAX = 160;
const G4_MESSAGE_COPY_CORE = ["offer", "benefit", "result", "description", "difference", "usp"];
const G4_AUDIT_STATUS = {
  ready: ["Готово", "ready"], partial: ["Частично", "in_progress"], unconfirmed: ["Не подтверждён", "not_started"],
  conflict: ["Противоречие", "problem"], stale: ["Требует пересмотра", "in_progress"],
};
const g4MessageAuditPending = new Map();
const g4MessageFlows = new WeakMap();

const g4MessageCopyPending = new Map();
const g4MessageVariantForms = new WeakMap();

function g4MessageGeneratedLine(record, stage, index) {
  return record?.generatedV1?.stages?.[stage.id]?.[index];
}
function g4MessageStageVariants(model, stage) {
  const saved = model.record?.stagesV8?.[stage.id]?.variants || [];
  return stage.labels.map((_, index) =>
    saved[index] || g4MessageGeneratedLine(model.record, stage, index) || { text: "", source: "" });
}
function g4MessageLineSources(line) {
  return line.sources?.length ? line.sources : [line.source];
}
function g4MessageFactsForBinding(model, snapshot) {
  if (!snapshot) return model.legacyFacts || model.facts;
  if (g4MessageSameBinding(model.binding, snapshot)) return model.facts;
  const binding = model.bindings.find(row => g4MessageSameBinding(row, snapshot));
  if (!binding) return null;
  model.boundFacts ||= new Map();
  if (!model.boundFacts.has(binding)) {
    const facts = g4MessageFacts(model.context.scope, model.product, binding);
    if (model.intent?.value) facts.intent = model.facts.intent;
    if (model.facts.performance) facts.performance = model.facts.performance;
    model.boundFacts.set(binding, facts);
  }
  return model.boundFacts.get(binding);
}

function g4MessageLineStale(line, model) {
  const snapshot = line.sourceBindingV1;
  const facts = g4MessageFactsForBinding(model, snapshot);
  if (!facts) return true;
  if (snapshot && Object.entries(snapshot.sources).some(([id, source]) =>
    source.revision !== g4MessageAuditVersion(facts, [id]))) return true;
  const versions = line.sourceVersionsV1 || line.versions;
  return Boolean(versions && (line.subject && line.subject !== model.copyName ||
    Object.entries(versions).some(([id, revision]) => revision !== g4MessageAuditVersion(facts, [id]))));
}
const G4_MESSAGE_ANALYSIS_STEPS = [
  ["audience", "Кому", "Котлер"],
  ["need", "Зачем", "Юнг"],
  ["demand", "Что ищут", "Котлер"],
  ["trust", "Почему поверят", "Бернейс"],
  ["expression", "Как сказать", "Apple / Джобс"],
];
const G4_MESSAGE_COPY_CLAIMS = new Set([...G4_MESSAGE_COPY_CORE, "audience", "audienceRefinement", "problem", "emotion", "action", "proof"]);

const G4_MESSAGE_BINDING_ROLES = { offerId: "offer", jtbdId: "problem", segmentId: "audience" };

function g4MessageBindingSnapshot(model) {
  if (!model.binding) return null;
  const entries = Object.entries(G4_MESSAGE_BINDING_ROLES).filter(([role]) => model.binding[role]);
  const sources = Object.fromEntries(entries.map(([role, id]) => [id, {
    recordId: model.binding[role],
    ...g4MessageEvidence(model.facts[id]),
    revision: g4MessageAuditVersion(model.facts, [id]),
  }]));
  return { ...model.binding, sources };
}

function g4MessageCopyInput(model, { automatic = false } = {}) {
  const { facts, context, record } = model;
  const sourceBinding = g4MessageBindingSnapshot(model);
  const ids = (automatic ? [...G4_MESSAGE_SOURCE_ORDER, "performance"] : G4_MESSAGE_SOURCE_ORDER).filter(id =>
    !["companyOffers", "companySegments"].includes(id) && facts[id]?.value &&
    !(id === "difference" && context.scope === "product" && (facts.usp?.value || facts.positioning?.value)));
  const passed = ids.map(id => {
    const fact = facts[id];
    const source = g4MessageAuditSource(fact, id, fact.label);
    const gate = fact.target?.gateId || "gate-0";
    const entityId = sourceBinding?.sources[id]?.recordId || fact.target?.reportRef?.id || fact.target?.recordId || fact.target?.rowId ||
      fact.target?.cardId || fact.target?.serviceId || fact.target?.itemId || id;
    const projectSource = context.scope === "company" || ["brand", "goal"].includes(id) ||
      fact.target?.kind === "gate0-company-segmentation";
    const use = G4_MESSAGE_COPY_CLAIMS.has(id) && ["confirmed", "hypothesis"].includes(source.status) &&
      (!["proof", "description"].includes(id) || source.status === "confirmed") ? "claim" : "context";
    return { id, label: source.label, gate,
      text: (id === "route" ? source.text.replace(/(^https?:\/\/)[^\s/@]+@/i, "$1").split(/[?#]/, 1)[0] : source.text).trim(),
      status: source.status, use, projectId: context.projectId, scope: projectSource ? "company" : context.scope,
      productId: projectSource ? "" : context.productId, entityId, revision: g4MessageAuditVersion(facts, [id]) };
  });
  const retained = new Set(passed.map(row => row.id));
  const draft = record?.draft;
  const draftApplies = draft?.sourceChoiceV1 ? g4MessageSameBinding(draft.sourceChoiceV1, model.binding) :
    !automatic || model.bindings.length === 1;
  const manual = (draftApplies ? draft?.lines || [] : []).filter(line => line.text).map(line => ({
    text: line.text.slice(0, 620), source_ids: retained.has(line.source) ? [line.source] : [],
  }));
  const variants = G4_MESSAGE_STAGES.flatMap(stage => g4MessageStageVariants(model, stage).flatMap((line, index) =>
    line.text && g4MessageSameBinding(line.sourceBindingV1, model.binding) && (!automatic || !line.decisionV3 || line.editedV3) ? [{
      stage: stage.id, slot: index + 1, text: line.text.slice(0, 240),
      source_ids: g4MessageLineSources(line).filter(id => retained.has(id)),
    }] : []));
  const review = model.review || g4MessageReview(facts, context.scope);
  const checks = g4MessageAuditRows({ ...model, review }).map((row, index) => ({
    id: "q" + (index + 1), label: row.label, verdict: row.verdict,
    conclusion: row.source_version && row.verdict !== "stale" ? [row.answer, row.reason].join(" · ").slice(0, 620) : "",
    source_ids: row.source_ids.filter(id => retained.has(id)),
  }));
  return { ...context, name: model.copyName || "", contextVersion: 2, facts: passed, checks,
    binding: sourceBinding ? Object.fromEntries(Object.keys(sourceBinding.sources).map(id => [id, sourceBinding.sources[id].recordId])) : {},
    stages: G4_MESSAGE_STAGES.map(({ id, purpose }) => ({ id, purpose })),
    formulation: G4_MESSAGE_FORMULATION.map(([id, , ids]) => ({ id, source_ids: ids.filter(id => retained.has(id)) })),
    manual, variants };
}

function g4MessageAutoInput(model) {
  const facts = [], indexes = new Map(), bindings = new Map();
  const candidates = model.bindings.flatMap(binding => {
    const currentFacts = g4MessageFactsForBinding(model, binding);
    const input = g4MessageCopyInput({ ...model, binding, facts: currentFacts, review: null,
      record: { ...model.record, generatedV1: undefined } }, { automatic: true });
    if (!input.binding.offer || !input.facts.some(fact => fact.id === "offer" && fact.use === "claim")) return [];
    if (Object.entries(input.binding).some(([id, entityId]) =>
      !input.facts.some(fact => fact.id === id && fact.entityId === entityId &&
        !["missing", "stale", "conflict"].includes(fact.status)))) return [];
    const id = "c" + bindings.size;
    bindings.set(id, { binding, facts: currentFacts, input });
    const factIndexes = input.facts.map(fact => {
      const key = JSON.stringify(fact);
      if (!indexes.has(key)) {
        indexes.set(key, facts.length);
        facts.push(fact);
      }
      return indexes.get(key);
    });
    const { checks, formulation, manual, variants } = input;
    return [{ id, binding: input.binding, factIndexes, checks, formulation, manual, variants }];
  });
  const primaryJtbdId = model.product ? guruGate1ResolvedMainJtbdV259(model.product.id).records[0]?.id || "" : "";
  return { bindings, input: { ...model.context, contextVersion: 3, name: model.copyName, facts, candidates,
    primaryJtbdId, stages: G4_MESSAGE_STAGES.map(({ id, purpose }) => ({ id, purpose })) } };
}

function g4MessageCopyVersion(input) {
  return g4MessageVersion(input);
}
function g4MessageCopyValidate(input, result, facts, version, stageDefinitions = G4_MESSAGE_STAGES) {
  if (result?.message_copy !== 1 || !Array.isArray(result.variants) ||
      result.variants.length !== stageDefinitions.reduce((count, stage) => count + stage.labels.length, 0) ||
      !Array.isArray(result.analysis) || result.analysis.length !== G4_MESSAGE_ANALYSIS_STEPS.length)
    throw Error("ИИ не вернул пять выводов и девять вариантов.");
  const known = new Set(input.facts.map(fact => fact.id));
  const allowed = new Set(input.facts.filter(fact => fact.use === "claim").map(fact => fact.id));
  const validIds = (ids, set, limit) =>
    Array.isArray(ids) && ids.length <= limit && new Set(ids).size === ids.length && ids.every(id => set.has(id));
  const analysis = G4_MESSAGE_ANALYSIS_STEPS.map(([id], index) => {
    const step = result.analysis[index];
    if (step?.id !== id || !validIds(step.source_ids, known, 6) || typeof step.conclusion !== "string" ||
        !step.conclusion.trim() || step.conclusion.length > G4_MESSAGE_CONCLUSION_MAX)
      throw Error("ИИ вернул неполный вывод или неизвестный источник анализа.");
    return { id, conclusion: step.conclusion.trim(), source_ids: step.source_ids };
  });
  const byStep = new Map(analysis.map(step => [step.id, step]));
  if (input.binding?.problem && !byStep.get("need").source_ids.includes("problem"))
    throw Error("Анализ не использует выбранную задачу клиента.");
  const cited = new Set(analysis.flatMap(step => step.source_ids));
  const gates = new Set(input.facts.filter(fact => cited.has(fact.id)).map(fact => fact.gate));
  if (input.facts.some(fact => fact.gate !== "gate-5" && !gates.has(fact.gate))) throw Error("ИИ пропустил один из Gate с доступными источниками.");
  const bySlot = new Map(result.variants.map(row => [row?.slot, row]));
  const seen = new Set();
  const stages = Object.fromEntries(stageDefinitions.map(stage => [stage.id, stage.labels.map((_, index) => {
    const row = bySlot.get(stage.id + "-" + (index + 1));
    const text = typeof row?.text === "string" ? row.text.trim() : "";
    const normalized = text.toLocaleLowerCase("ru").replace(/[^\p{L}\p{N}]+/gu, " ").trim();
    const sources = row?.source_ids;
    const basis = row?.basis;
    const withoutDecimalPoints = text.replace(/(\d)\.(?=\d)/g, "$1");
    const extraSentence = /[.!?…][»”"')\]]*\s*[«„"(\[]*[\p{L}\p{N}]/u.test(withoutDecimalPoints);
    const words = normalized ? normalized.split(" ").length : 0;
    if (text.length < 20 || text.length > G4_MESSAGE_COPY_MAX || words < 4 || words > G4_MESSAGE_COPY_WORDS ||
        extraSentence || /[;\n\r]/.test(text) || seen.has(normalized) ||
        !validIds(sources, allowed, 4) || !sources.some(id => G4_MESSAGE_COPY_CORE.includes(id)) ||
        (input.contextVersion === 2 && (!sources.includes("offer") || input.binding.problem && !basis?.includes?.("need"))) ||
        !validIds(basis, new Set(byStep.keys()), 5) || !basis.includes("expression") || basis.length < 2 ||
        !basis.some(id => id !== "expression" && byStep.get(id).source_ids.length) ||
        !sources.every(id => basis.some(step => byStep.get(step).source_ids.includes(id))))
      throw Error("Вариант не связан с выводами анализа или содержит неподтверждённую ссылку.");
    seen.add(normalized);
    return { text, source: sources.find(id => G4_MESSAGE_COPY_CORE.includes(id)), sources, subject: input.name, basis,
      basisSteps: basis.map(id => byStep.get(id)), analysisVersion: version, versions: Object.fromEntries(sources.map(id => [id, g4MessageAuditVersion(facts, [id])])) };
  })]));
  return { analysis, stages };
}
function g4MessageDraftChoices(record) {
  return G4_MESSAGE_STAGES.flatMap(stage => {
    const saved = record?.stagesV8?.[stage.id];
    const line = saved?.variants?.[saved.selected];
    return line?.text ? [{ stage: stage.id, index: saved.selected, ...line }] : [];
  });
}
function g4MessageChoiceWithoutRef({ messageRefV1, ...line }) {
  return line;
}
function g4MessageChoices(record) {
  const prior = record?.approved?.stageMessages ?? record?.legacyPublishedStagesV1 ?? [];
  const selected = g4MessageDraftChoices(record);
  let retained;
  return G4_MESSAGE_STAGES.flatMap(({ id }) => {
    const saved = prior.find(line => line.stage === id);
    const choice = selected.find(line => line.stage === id);
    if (!choice) return saved && !record.stagesV8?.[id]?.selectionClearedV1 ? [saved] : [];
    const exact = JSON.stringify(g4MessageChoiceWithoutRef(choice));
    const matches = line => line.stage === id && line.messageRefV1 && JSON.stringify(g4MessageChoiceWithoutRef(line)) === exact;
    if (saved && matches(saved)) return [saved];
    retained ||= g4MessageStoredVersions(record);
    return [retained.find(matches) || choice];
  });
}
function g4MessageStageStateForRecord(record, direction) {
  const has = line => line.stage === direction && guruV185Text(line.text);
  const line = g4MessageChoices(record).find(has) || null;
  const selected = g4MessageDraftChoices(record).find(has) || null;
  return { line, selected, label: line?.text || "Сообщение не выбрано" };
}
// The stage and its consumers read the same active choice.
function g4MessageStageStateV1(direction, context = g4PlanMessageContextV1()) {
  return g4MessageStageStateForRecord(g4MessageRecord(context), direction);
}
function g4MessagePatchStageLinkV1(link, direction, published) {
  if (!link) return;
  link.hidden = Boolean(published);
  link.setAttribute("aria-label", `Перейти к этапу «${G4_MESSAGE_STAGES.find(stage => stage.id === direction)?.title || ""}»`);
}
function g4MessageStoredVersions(record) {
  return [...(record?.approved?.stageMessages || []), ...(record?.legacyPublishedStagesV1 || []),
    ...(record?.history || []).flatMap(version => version.stageMessages || [])];
}
function g4MessageByRef(record, ref, context) {
  if (!ref) return null;
  const active = g4MessageChoices(record);
  const byRef = line => (line.messageRefV1 || (context && g4MessageStageRef(context, line))) === ref;
  const match = active.find(byRef) || g4MessageStoredVersions(record).find(byRef);
  return match ? { ...match, messageRefV1: ref } : null;
}
function g4MessageStageRef(context, line, version = "legacy") {
  return JSON.stringify([context.projectId, context.scope, context.productId || "", line.stage, line.index,
    version === "legacy" ? g4MessageVersion(line) : version]);
}
const G4_MESSAGE_STRATEGY = ["brand", "goal", "audience", "companySegments", "audienceRefinement", "positioning", "difference", "usp", "offer", "companyOffers", "action"];
const G4_MESSAGE_CONTEXT_SOURCES = [...G4_MESSAGE_STRATEGY, "problem", "demand", "intent", "observations", "benefit", "emotion", "proof", "result", "competitors", "marketNotes"];
function g4MessageContextVersions(facts, ids = G4_MESSAGE_CONTEXT_SOURCES) {
  return Object.fromEntries(ids.map(id => [id, g4MessageAuditVersion(facts, [id])]));
}
function g4MessageApprovalMatches(record, choices) {
  const versions = (record.approved.stageMessages || []).map(g4MessageChoiceWithoutRef);
  return JSON.stringify(versions) === JSON.stringify(choices.map(g4MessageChoiceWithoutRef));
}
function g4MessageAuditVersion(facts, ids) {
  return g4MessageVersion(ids.map(id => {
    const fact = facts[id];
    // The Passport link identifies the profile editor, not a new revision of the profile.
    const source = id === "companyProfile" && fact?.target?.kind === "passport-company" ? { ...fact, target: null } : fact;
    return [id, g4MessageEvidence(source), fact?.items];
  }));
}
function g4MessageVersion(value) {
  let hash = 2166136261;
  const serialized = JSON.stringify(value);
  for (let index = 0; index < serialized.length; index++) hash = Math.imul(hash ^ serialized.charCodeAt(index), 16777619);
  return (hash >>> 0).toString(16).padStart(8, "0");
}
function g4MessageAuditSource(fact, id, label) {
  const limit = 5200;
  let text = fact?.value || "";
  let truncated = text.length > limit;
  if (fact?.items) {
    const entries = [];
    let used = 0;
    for (const item of fact.items) {
      used += item.length + 3;
      if (used > limit - 70) break;
      entries.push(item);
    }
    truncated = entries.length < fact.items.length;
    text = entries.join(" · ");
    if (truncated) text += ` · Передано ${entries.length} из ${fact.items.length} записей`;
  }
  const status = fact?.requiresReview ? "stale" : fact?.status || "missing";
  return { id, label: fact?.label || G4_MESSAGE_MISSING[id] || label,
    text: text.slice(0, limit), status: truncated && status === "confirmed" ? "hypothesis" : status,
    field_id: fact?.target ? "field-" + id : "" };
}
function g4MessageAuditInput(model) {
  const { context, facts } = model;
  return { ...context, questions: G4_MESSAGE_REVIEW.map(([label], index) => {
    const ids = g4MessageReviewIds(index, context.scope);
    return { question_id: "q" + (index + 1), label, source_version: g4MessageAuditVersion(facts, ids),
      sources: ids.map(id => g4MessageAuditSource(facts[id], id, label)) };
  }) };
}
function g4MessageAuditValidate(input, result) {
  if (result?.marketing_audit !== 1 || !Array.isArray(result.questions) || result.questions.length !== 10)
    throw Error("ИИ вернул неполную сверку.");
  const received = new Map(result.questions.map(row => [row?.question_id, row]));
  return input.questions.map(question => {
    const row = received.get(question.question_id);
    const ids = new Set(question.sources.filter(source => source.text).map(source => source.id));
    const fields = new Set(question.sources.map(source => source.field_id).filter(Boolean));
    const valid = (list, set) => Array.isArray(list) && new Set(list).size === list.length && list.every(id => set.has(id));
    if (!row || row.source_version !== question.source_version || !["ready", "partial", "unconfirmed", "conflict"].includes(row.verdict) ||
        !valid(row.source_ids, ids) || !valid(row.target_field_ids, fields) ||
        !["answer", "reason", "needed"].every(key => typeof row[key] === "string" && row[key].trim() && row[key].length <= 700) ||
        (row.verdict === "ready" && (row.source_ids.length !== ids.size || !ids.size ||
          question.sources.some(source => source.status !== "confirmed" || !source.text))) ||
        (row.verdict === "partial" && !row.source_ids.length) ||
        (row.verdict === "conflict" && row.source_ids.length < 2 &&
          !question.sources.some(source => source.status === "conflict" && row.source_ids.includes(source.id))))
      throw Error("ИИ вернул неподтверждённый статус, неизвестное поле или устаревшую версию.");
    const { question_id, source_version, verdict, answer, reason, needed, source_ids, target_field_ids } = row;
    return { question_id, source_version, verdict, answer, reason, needed, source_ids, target_field_ids };
  });
}
function g4MessageAuditRows(model) {
  const saved = model.record?.auditV8?.rows || [];
  const { facts } = model;
  return model.review.map((item, index) => {
    const [label, , next] = G4_MESSAGE_REVIEW[index];
    const ids = g4MessageReviewIds(index, model.context?.scope);
    const row = saved.find(record => record.question_id === "q" + (index + 1));
    const filled = ids.filter(id => facts[id]?.value);
    const fields = ids.filter(id => facts[id]?.target);
    if (row) return { ...row, label, verdict: row.source_version === g4MessageAuditVersion(facts, ids) ? row.verdict : "stale",
      target_field_ids: [...new Set([...row.target_field_ids, ...fields.map(id => "field-" + id)])] };
    const verdict = { confirmed: "ready", hypothesis: "partial", missing: "unconfirmed", conflict: "conflict" }[item.status];
    return { label, verdict,
      answer: filled.slice(0, 2).map(id => `${facts[id].label} · ${g4MessageExcerpt(facts[id].value, 105)}`).join("\n") || "В источниках этого контекста нет ответа.",
      reason: item.reason, needed: verdict === "ready" ? "Сохраните актуальные подтверждения источников." : next,
      source_ids: filled, target_field_ids: fields.map(id => "field-" + id) };
  });
}

function g4MessageContext(scope, product) {
  return { projectId: guruV194ProjectId(state), scope, productId: product?.id || "" };
}

function g4MessageRecord({ scope, productId }, workspace = state) {
  const store = workspace?.gate4Production?.messagingV1;
  return scope === "company" ? store?.company : Object.hasOwn(store?.byProduct || {}, productId) ? store.byProduct[productId] : null;
}

function g4MessageFact(label, value, target, status = "hypothesis") {
  const text = Array.isArray(value) ? value.map(part => String(part ?? "").trim()).filter(Boolean).join(" · ")
    : String(value ?? "").trim();
  return { label, value: text, status: text ? status : "missing", target };
}

function g4MessageListFact(label, values, target, status, limit = values.length) {
  const fact = g4MessageFact(label, values.slice(0, limit), target, status);
  return { ...fact, items: values };
}

function g4MessageProjectGoalFact(company) {
  const goal = company.goalRows.find(row => row.primary) || company.goalRows[0];
  return g4MessageListFact("Цели компании", company.goalRows.filter(row => row.value)
    .map(row => [row.value, row.metric, row.targetValue, row.deadline, row.allowedCost].filter(Boolean).join(" · ")), goal?.target);
}
function g4MessageBindingOptions(scope, product, workspace, company) {
  const hasValue = row => row.id && guruV185Text(row.value);
  const links = (offerId, jtbdId = "", segmentId = "") => ({ offerId, jtbdId, segmentId });
  if (scope === "company") {
    const segments = company.segmentRows.filter(hasValue);
    return company.offerRows.filter(hasValue).flatMap(offer => {
      const owned = offer.segmentId ? segments.filter(row => row.id === offer.segmentId) : segments;
      if (offer.segmentId && !owned.length) return [];
      return owned.length ? owned.map(segment => links(offer.id, "", segment.id)) : [links(offer.id)];
    });
  }
  if (!product) return [];
  const records = field => guruV194ExactRecords(field, "product", product, workspace).filter(hasValue);
  const offers = records("offers"), jobs = records("jtbd");
  const segments = guruProductAudienceResolveV1(product, workspace).records
    .filter(row => row.productAudienceSourceId || hasValue(row));
  const segmentId = row => row.productAudienceSourceId || row.id;
  const analysis = workspace === state ? guruGate1FinalPainContextV259(product, false, { readOnly: true }) : null;
  const additional = analysis?.itemData?.semL4Model?.additionalJtbds || [];
  const offerId = row => guruV185Text(row.offer_record_id || row.offerRecordId || row.offer_id || row.offerId);
  const assignedOffers = job => new Set([offerId(job), ...additional.filter(row => row.gate0_record_id === job.id)
    .map(offerId)].filter(Boolean));
  const assignedSegment = row => guruV185Text(row?.segment_record_id || row?.segment_id || row?.segmentId);
  return offers.flatMap(offer => {
    const linked = jobs.map(job => ({ job, offerIds: assignedOffers(job) }));
    const explicit = linked.filter(row => row.offerIds.size === 1 && row.offerIds.has(offer.id));
    const candidates = (explicit.length ? explicit : linked.filter(row => !row.offerIds.size)).map(row => row.job);
    return (candidates.length ? candidates : [null]).flatMap(job => {
      const audience = [...new Set([assignedSegment(offer), assignedSegment(job)].filter(Boolean))];
      if (audience.length > 1) return [];
      const owned = audience.length ? segments.filter(row => segmentId(row) === audience[0]) : segments;
      if (audience.length && !owned.length) return [];
      return owned.length ? owned.map(segment => links(offer.id, job?.id || "", segmentId(segment))) : [links(offer.id, job?.id || "")];
    });
  });
}
function g4MessageSameBinding(a, b) {
  return Boolean(a && b && a.offerId === b.offerId && a.jtbdId === b.jtbdId && a.segmentId === b.segmentId);
}
function g4MessageCompanyFacts(workspace, company, binding) {
  const offer = binding === undefined ? company.offerRows[0] : company.offerRows.find(row => row.id === binding?.offerId);
  const segments = guruCompanySegmentsV360(workspace);
  const segment = binding === undefined ? segments.find(row => row.id === offer?.segmentId) || segments[0] :
    segments.find(row => row.id === binding?.segmentId);
  const audience = company.segmentRows.find(row => row.id === segment?.id) ||
    { ...company.fields.targetAudience, value: binding === undefined ? company.fields.targetAudience.value : "" };
  const parts = guruV194SegmentParts(segment || {});
  const lenses = guruV194OfferParts(offer?.offerRecord || {});
  const goal = company.goalRows.find(row => row.primary) || company.goalRows[0];
  const verifiedOffer = offer?.offerRecord?.offerVersionsV1?.at(-1)?.value === offer?.value && Boolean(offer?.value);
  const segmentTarget = field => ({ ...audience.target, field });
  const offerTarget = offer?.target || company.fields.companyOffer.target;
  const offerFact = (label, value, field) => g4MessageFact(label, value, { ...offerTarget, field });
  const approved = verifiedOffer ? "confirmed" : "hypothesis";
  const purpose = guruV349BrandPurposeParts(guruV349ProjectBrandPurposeRecord(workspace) || {});
  const segmentMatch = !offer?.segmentId || company.segmentRows.some(row => row.id === offer.segmentId);
  const demandRows = (workspace.painV130?.companySemanticsV264?.demandRows?.length ? gate1CompanyBrandDemandReconcileV345(workspace).rows : [])
    .filter(row => Number(row.queryCount) > 0 && row.kw);
  const demand = demandRows.map(row => `${row.kw} · ${row.queryCount}`);
  const home = g1CompanyComparisonHome(workspace);
  const hero = home.row?.contextFields || {};
  const siteTarget = home.row && { gateId: "gate-1", kind: "gate1-page", cardId: home.card.id, rowIndex: 0,
    rowId: home.row.id || "", contextKey: "heroOffer", sectionKey: "hero" };
  const passport = new Map(guruPassportCompanyFacts(workspace).map(({ key, value }) => [key, value]));
  const profile = ["niche", "description", "geography"].filter(key => passport.get(key)?.trim());
  return {
    companyProfile: g4MessageFact("Профиль компании", profile.map(key => passport.get(key)),
      profile.length ? { gateId: "gate-0", kind: "passport-company", field: profile[0] } : null),
    ...(company.segmentRows.length > 1 ? { companySegments: g4MessageListFact("Сегменты компании",
      company.segmentRows.map(row => row.value).filter(Boolean), company.fields.targetAudience.target) } : {}),
    ...(company.offerRows.length > 1 ? { companyOffers: g4MessageListFact("Офферы и действия по сегментам",
      company.offerRows.filter(row => row.value && (!row.segmentId || company.segmentRows.some(segment => segment.id === row.segmentId)))
        .map(row => [row.segmentId ? row.segmentLabel : "", row.value, row.cta].filter(Boolean).join(" · ")), company.fields.companyOffer.target) } : {}),
    goal: g4MessageProjectGoalFact(company),
    observations: g4MessageListFact("Наблюдения по спросу · Gate 1", demand, { gateId: "gate-1", companyDemand: true }, "confirmed"),
    siteOffer: g4MessageFact("Оффер и действие на главной странице", [hero.heroOffer, hero.heroSubtitle, hero.heroCta], siteTarget),
    brand: g4MessageFact("Цель бренда · Компания", company.fields.brandPurpose.value, company.fields.brandPurpose.target),
    audience: g4MessageFact("Сегмент компании", audience.value, audience.target, !segmentMatch ? "conflict" : g4MessageRecordStatus(segment)),
    problem: g4MessageFact("Потребность аудитории компании", parts.need_response, segmentTarget("need_response"), g4MessageRecordStatus(segment)),
    result: g4MessageFact("Практическая польза бренда", purpose.functional, { ...company.fields.brandPurpose.target, field: "functional" }),
    benefit: offerFact("Рациональный аргумент бренда", lenses.rational, "rational"),
    emotion: offerFact("Эмоциональный мотив · гипотеза", lenses.irrational, "irrational"),
    proof: offerFact("Социальное подтверждение · проверить", lenses.social, "social"),
    difference: g4MessageFact("Позиционирование компании", company.fields.positioning.value, company.fields.positioning.target),
    ...(company.fields.usp?.value ? { usp: g4MessageFact("УТП компании", company.fields.usp.value,
      company.fields.usp.target, company.fields.usp.complete ? "confirmed" : "hypothesis") } : {}),
    offer: g4MessageFact("Оффер компании", offer?.value, offerTarget,
      !segmentMatch ? "conflict" : approved),
    action: offerFact("Действие клиента", lenses.cta, "cta_primary"),
    demand: g4MessageListFact("Подтверждённые поисковые фразы компании", company.keywordFoundation.entries.map(row => row.value), company.keywordFoundation.target, "confirmed"),
    intent: g4MessageCompanyIntentFact([...company.keywordFoundation.entries.map(row => row.value), ...demandRows.map(row => row.kw)],
      company.keywordFoundation.target),
    metric: g4MessageFact("Показатель и целевое значение", goal?.metric && goal?.targetValue ? [goal.metric, goal.targetValue] : "", goal?.target && { ...goal.target, field: "goalTargetValue" }),
    forecast: g4MessageFact("Цель, срок и бюджет · допущения", goal?.budget && goal?.deadline ? [goal.value, goal.deadline, goal.budget] : "", goal?.target),
  };
}

// Company search intents are derived, never stored: the Platform query classifier
// reads confirmed Gate 0 phrases and observed Gate 1 company demand.
function g4MessageCompanyIntentFact(phrases, target) {
  const seen = new Set(), groups = new Map();
  for (const phrase of phrases) {
    const text = String(phrase ?? "").trim();
    const key = text.toLocaleLowerCase("ru").replace(/\s+/g, " ");
    if (!text || seen.has(key)) continue;
    seen.add(key);
    const intent = megaPlatformQueryIntentV1(text) || "";
    groups.set(intent, [...(groups.get(intent) || []), text]);
  }
  const items = [...MEGA_SEARCH_INTENT_KEYS_V1.filter(key => groups.has(key))
    .sort((a, b) => groups.get(b).length - groups.get(a).length), ...(groups.has("") ? [""] : [])]
    .map(key => [key ? MEGA_SEARCH_INTENTS_V1[key].label : "Без явного маркера намерения", groups.get(key).length,
      groups.get(key).slice(0, 3).join(", ")].join(" · "));
  return g4MessageListFact("Поисковые намерения аудитории компании", items, target,
    [...groups.keys()].some(Boolean) ? "confirmed" : "hypothesis");
}

function g4MessageRecordStatus(record) {
  return record?.confirmation_status === "confirmed" ? "confirmed" : "hypothesis";
}

function g4MessageJtbdDemandKeys(product, jtbd, analysis) {
  const itemData = analysis?.itemData;
  if (!itemData || !jtbd) return new Set();
  const primary = guruGate1ResolvedMainJtbdV259(product.id).records[0]?.id === jtbd.id;
  const additional = (itemData.semL4Model?.additionalJtbds || []).filter(entry => entry.gate0_record_id === jtbd.id);
  const additionalIds = new Set(additional.map(row => row.id));
  const grouped = (itemData.semL3Groups || []).filter(group => additionalIds.has(group.additionalJtbdIdV268) ||
    additional.some(row => row.linked_group_id && row.linked_group_id === group.id));
  const groupKeys = new Set(grouped.flatMap(group => [...guruGate1GroupPhraseKeysV274(group)]));
  const primaryKeys = primary ? guruGate1PrimaryJtbdMatchV267(product.id, itemData).phraseKeys : new Set();
  return new Set(guruGate1UniqueDemandV267(itemData).filter(entry => {
    const assignment = guruGate1JtbdAssignmentV274(itemData, entry.key);
    if (!assignment) return groupKeys.has(entry.key) || primaryKeys.has(entry.key);
    return assignment.target === "primary" && primary ||
      assignment.target === "additional" && additionalIds.has(assignment.additional_jtbd_id);
  }).map(entry => entry.key));
}

function g4MessageProductFacts(product, workspace, binding) {
  const record = (field, id) => {
    const rows = guruV194ExactRecords(field, "product", product, workspace);
    return id === undefined ? rows[0] : rows.find(row => row.id === id);
  };
  const target = (field, recordId = "", recordField = "") =>
    ({ gateId: "gate-0", kind: "gate0-scoped", productId: product.id, scope: "product", field, recordId, recordField });
  // An explicitly assigned company segment is a linked source. Generic inherited
  // product offers and category economics never substitute for an owned record.
  const audienceRows = guruProductAudienceResolveV1(product, workspace).records;
  const segment = binding === undefined ? audienceRows.find(row => row.product_id === product.id) || audienceRows.find(row => row.productAudienceSourceId) :
    audienceRows.find(row => (row.productAudienceSourceId || row.id) === binding?.segmentId);
  const segmentTarget = segment?.productAudienceSourceId
    ? { gateId: "gate-0", kind: "gate0-company-segmentation", cardId: GURU_GATE0_COMPANY_SEGMENTATION_CARD_ID_V309,
      recordId: segment.productAudienceSourceId, field: "unified" }
    : target("segments", segment?.id, "segment_unified");
  const jtbd = record("jtbd", binding === undefined ? undefined : binding?.jtbdId || "");
  const offer = record("offers", binding === undefined ? undefined : binding?.offerId || "");
  const positioning = record("positioning"), usp = record("usp");
  const lenses = guruV194OfferParts(offer || {});
  const description = guruProductDescriptionViewV1(product, workspace);
  const page = g3ProductJourneyPageSource(product);
  const row = page.row?.catalogItemIdV189 === product.id ? page.row : null;
  const pageTarget = field => row ? { gateId: "gate-1", kind: "gate1-page", cardId: page.card.id,
    rowIndex: page.card.pageRows.indexOf(row), rowId: row.id || "", contextKey: field,
    sectionKey: field === "productPrice" ? "productHeroV253" : field } : null;
  const productUnits = workspace.unitV130?.items || [];
  const itemIndex = productUnits.findIndex(item => item.product_id === product.id);
  const unit = productUnits[itemIndex]?.steps || {};
  const unitTarget = (step, field) => ({ gateId: "gate-1", kind: "gate1-unit", productId: product.id, itemIndex, step, field });
  const analysis = workspace === state ? guruGate1FinalPainContextV259(product, false, { readOnly: true }) : null;
  const demandKeys = binding?.jtbdId ? g4MessageJtbdDemandKeys(product, jtbd, analysis) : null;
  const inContext = phrase => !demandKeys || demandKeys.has(guruV247KeywordNormalize(phrase));
  const demand = guruV247KeywordFoundationStats(product, workspace);
  const confirmedDemand = (demand.record?.keywords || []).map(keyword => guruV247KeywordEntry(keyword))
    .filter(keyword => keyword.status === "confirmed" && guruKeywordOwnedByProductV1(guruV247KeywordText(keyword), product.id, workspace))
    .map(guruV247KeywordText).filter(inContext);
  const offerFact = (label, value, field) => g4MessageFact(label, value, target("offers", offer?.id, field));
  const scopedEvidence = analysis?.itemData?.map || analysis?.itemData || {};
  const customerEvidence = [scopedEvidence.clientLanguage, scopedEvidence.explicitProblem,
    scopedEvidence.deepProblem, scopedEvidence.choiceBarrier].filter(Boolean);
  const ltv = unit.ltv || {};
  const {marginPercent:margin, aov:check} = uv130CurrentEconomics(productUnits[itemIndex], workspace);
  const price = row?.contextFields?.productPrice;
  const analysisTarget = analysis ? { gateId: "gate-1", kind: "gate1-analysis", productId: product.id,
    mapIndex: analysis.mapIndex, itemId: product.id } : null;
  const observed = (analysis?.itemData?.demandRows || []).filter(row => row.originStage !== "gate4" && Number(row.vol) > 0 && inContext(row.kw));
  const observations = observed.map(row => row.kw).filter(Boolean);
  return {
    audience: g4MessageFact("Сегмент выбранной позиции", segment?.productAudienceSourceId
      ? guruCompanySegmentsV360(workspace).find(row => row.id === segment.productAudienceSourceId)?.value : segment?.value,
      segmentTarget, g4MessageRecordStatus(segment)),
    ...(segment?.productAudienceRefinement ? { audienceRefinement: g4MessageFact("Уточнение аудитории для позиции",
      segment.productAudienceRefinement, { ...target("segments"), refinementId: segment.productAudienceSourceId }) } : {}),
    problem: g4MessageFact("Задача клиента · JTBD", jtbd?.value, target("jtbd", jtbd?.id), g4MessageRecordStatus(jtbd)),
    result: g4MessageFact("Результат для клиента", row?.contextFields?.productMeaningV253, pageTarget("productMeaningV253")),
    benefit: offerFact("Рациональный аргумент продукта", lenses.rational, "offer_rational"),
    emotion: offerFact("Эмоциональный мотив · гипотеза", lenses.irrational, "offer_irrational"),
    proof: g4MessageFact("Условия, доставка и гарантии", row?.contextFields?.productDeliveryGuaranteeV253,
      pageTarget("productDeliveryGuaranteeV253")),
    description: { ...g4MessageFact("Описание позиции", description.approved, target("product_description", description.record?.id),
      description.status === "ready" ? "confirmed" : "hypothesis"),
      requiresReview: Boolean(description.approved && description.status !== "ready") },
    difference: g4MessageFact("Отличие продукта", usp?.value || positioning?.value, usp?.value
      ? target("usp", usp.id) : target("positioning", positioning?.id)),
    positioning: g4MessageFact("Позиционирование продукта", positioning?.value, target("positioning", positioning?.id), g4MessageRecordStatus(positioning)),
    ...(usp?.value ? { usp: g4MessageFact("УТП продукта", usp.value, target("usp", usp.id), g4MessageRecordStatus(usp)) } : {}),
    offer: g4MessageFact("Оффер продукта", offer?.value, target("offers", offer?.id, "offer_unified"), g4MessageRecordStatus(offer)),
    action: offerFact("Действие клиента", lenses.cta, "cta_primary"),
    price: g4MessageFact("Цена для клиента", price, pageTarget("productPrice")),
    demand: g4MessageListFact("Подтверждённые поисковые фразы позиции", confirmedDemand,
      target("keyword_foundation", demand.record?.id), "confirmed"),
    observations: g4MessageListFact("Наблюдения по спросу · Gate 1",
      binding === undefined ? observations : observed.map(row => `${row.kw} · ${row.vol}`).filter(Boolean), analysisTarget, "confirmed", 8),
    ...(binding !== undefined && customerEvidence.length ? { customerEvidence: g4MessageListFact(
      "Общие боли и барьеры продукта · Gate 1", customerEvidence, analysisTarget, "hypothesis") } : {}),
    ltv: g4MessageFact("LTV · модель продукта", ltv.ltv && ltv.avgPurchases && ltv.repeatPeriod && margin && check
      ? [`LTV ${ltv.ltv}`, `чек ${check}`, `покупок ${ltv.avgPurchases}`, `маржа ${margin}`, ltv.repeatPeriod, ltv.source] : "", unitTarget("ltv", "ltv")),
    repeat: g4MessageFact("Сценарий повторной покупки", ltv.repeatType && ltv.repeatPeriod
      ? [ltv.repeatType, ltv.repeatPeriod, ltv.source] : "", unitTarget("ltv", "repeatType")),
    metric: g4MessageFact("Целевой ориентир по стоимости действия", unit.adLimits?.allowedCpa, unitTarget("adLimits", "allowedCpa")),
    forecast: g4MessageFact("Конверсия заявки в продажу · вход прогноза", unit.adLimits?.leadToSale, unitTarget("adLimits", "leadToSale")),
  };
}

function g4MessageReadinessFact(label, wizardId, serviceId, productId, workspace) {
  const def = g2wDef(wizardId);
  const record = g2wRecord(def, productId, false, workspace);
  const config = G2_SERVICE_BLOCK_CONFIGS.get(serviceId);
  if (g2wApplicability(def, productId, workspace) === "not_needed" ||
      (config && g2ServiceBlockApplicability(config, productId, workspace) === "not_needed")) return null;
  const verification = record?.verification;
  const current = g2wVerificationCurrent(def, verification, productId, workspace);
  const status = def.reportChecklistOutcome ? g2wStatus(def, productId, workspace) : "";
  const result = def.reportChecklistOutcome ? status === "ready" ? "passed" : status === "problem" ? "failed" : ""
    : current ? verification?.result : "";
  const value = result === "passed" ? "Последняя проверка на текущих настройках пройдена." :
    result === "failed" ? "На текущих настройках проверка не пройдена." :
    verification && !current ? "После последней проверки настройки изменились." : "Тест пока не подтверждён.";
  return g4MessageFact(label, value, { gateId: "gate-2", serviceId, stepId: "receive", productId },
    result === "passed" ? "confirmed" : result === "failed" ? "conflict" : "hypothesis");
}

function g4MessageMetricFact(productId, workspace) {
  const def = g2wDef(productId ? "productGoal" : "goal");
  if (g2wApplicability(def, productId, workspace) === "not_needed") return null;
  const card = g2wCard(def, workspace);
  if (!card) return null;
  const status = productId ? g2MetrikaProductStatusV367(card, productId, workspace) : g2MetrikaCompanyStatusV374(card);
  const action = productId ? g2MetrikaProductRowV367(card, productId)?.mainAction :
    g2MetrikaCompanyDataV374("goals", workspace).primaryGoal?.name;
  const result = status === "ready" ? "Целевое действие проверено." :
    status === "problem" ? "Проверка выявила проблему цели." : "Работа целевого действия не подтверждена.";
  return g4MessageFact("Проверка целевого действия в аналитике", [action, result],
    { gateId: "gate-2", metric: true, productId }, status === "ready" ? "confirmed" : status === "problem" ? "conflict" : "hypothesis");
}

function g4MessagePerformanceFact(scope, product, workspace) {
  const productId = product?.id || "";
  if (!(workspace.gate5?.periodSnapshots?.length || workspace.gate5?.links?.length)) return null;
  const observed = g5EvalObservations(workspace, productId).filter(({ campaign, snapshot }) =>
    snapshot.id && snapshot.evaluation?.confirmed === true &&
    g7ReportCampaignProduct(campaign) === productId && !campaign.archived_at &&
    ["impressions", "clicks", "conversions"].some(key => Number.isFinite(snapshot[key])));
  const latestObservation = observed.sort((a, b) => String(b.periodEnd).localeCompare(String(a.periodEnd)) ||
    String(b.snapshot.createdAt || "").localeCompare(String(a.snapshot.createdAt || "")))[0];
  if (!latestObservation) return null;
  const { snapshot: latest, campaign } = latestObservation;
  const metrics = [["impressions", "Показы"], ["clicks", "Клики"], ["conversions", latest.evaluation.conversionDefinition || "Конверсии"]];
  const value = [`Кампания «${campaign.name || campaign.id}»`, `${latest.periodStart} — ${latest.periodEnd}`, ...metrics.flatMap(([key, label]) =>
    Number.isFinite(latest[key]) ? [`${label}: ${latest[key]}`] : [])];
  return g4MessageFact("Подтверждённый отчёт кампании", value, { gateId: "gate-5",
    reportRef: { kind: "fact", id: latest.id, campaignId: latest.campaignId,
      projectId: guruV194ProjectId(workspace), productId } }, "confirmed");
}

function g4MessageFacts(scope, product, binding, workspace = state) {
  const brand = g4MessageFact("Цель бренда · Компания", guruV349ProjectBrandPurposeRecord(workspace)?.value,
    { gateId: "gate-0", kind: "gate0-company-brand-purpose", cardId: GURU_GATE0_COMPANY_BRAND_PURPOSE_CARD_ID_V349, field: "unified" });
  const productId = product?.id || "";
  const landing = productId ? g2wDef("landing") : g2wDef("domain");
  const url = productId ? g2s4ProductUrl(productId, workspace) : g2wCompanyValue("homeUrl", workspace);
  const applicable = g2wApplicability(landing, productId, workspace) !== "not_needed";
  let result;
  if (productId) {
    const status = g2wStatus(landing, productId, workspace);
    result = status === "ready" ? "passed" : status === "problem" ? "failed" : "";
  } else {
    const record = g2wRecord(landing, "", false, workspace);
    const verified = record?.verification && record.verification.fingerprint === g2wInputs(landing, "", workspace);
    const autoResult = url && record?.auto?.source_url === url ? record.auto.result : "";
    result = autoResult === "failed" ? autoResult : verified ? record.verification.result : autoResult;
  }
  const compare = productId ? workspace.projectComparison?.productsById?.[productId] : workspace.projectComparison;
  const competitors = (compare?.competitors || []).filter(row => !row.archived_at);
  const domain = row => row.siteDomainV538 || row.domain || row.url;
  const marketNotes = competitors.flatMap(row => {
    const { positioning, strengths, weaknesses } = row.bergenV543 || {};
    return [positioning, strengths, weaknesses].some(Boolean)
      ? [[domain(row), positioning, strengths, weaknesses].filter(Boolean).join(" · ")] : [];
  });
  const route = { gateId: "gate-2", serviceId: productId ? "product-landing" : "company-domain", productId };
  const leadCheck = g4MessageReadinessFact("Проверка получения заявки", productId ? "lead" : "crm",
    productId ? "product-lead" : "company-leads", productId, workspace);
  const metricCheck = g4MessageMetricFact(productId, workspace);
  return {
    ...(productId ? { ...g4MessageProductFacts(product, workspace, binding), brand,
      goal: g4MessageProjectGoalFact(guruStrategicFoundationContextCompanyV310(workspace)) } :
      g4MessageCompanyFacts(workspace, guruStrategicFoundationContextCompanyV310(workspace), binding)),
    competitors: g4MessageListFact("Альтернативы в сравнении", competitors.map(domain).filter(Boolean), { gateId: "gate-1", comparison: scope }),
    marketNotes: g4MessageListFact("Наблюдения о предложениях конкурентов", marketNotes, { gateId: "gate-1", comparison: scope }),
    route: g4MessageFact(productId ? "Маршрут продукта" : "Сайт компании", url, route, result === "passed" ? "confirmed" : "hypothesis"),
    ...(applicable && url ? { routeCheck: g4MessageFact("Проверка маршрута клиента", result === "passed" ? "Маршрут проверен." :
      result === "failed" ? "Проверка выявила проблему маршрута." : productId ? "Проверка текущего маршрута не завершена." : "Доступность текущего маршрута не подтверждена.",
      route, result === "passed" ? "confirmed" : result === "failed" ? "conflict" : "hypothesis") } : {}),
    ...(leadCheck ? { leadCheck } : {}), ...(metricCheck ? { metricCheck } : {}),
  };
}

// Company choice situations include audience search intents. Product checks keep
// JTBD (problem) and confirmed phrases, so their saved versions stay unchanged.
function g4MessageReviewIds(index, scope) {
  const [, ids, , scoped] = G4_MESSAGE_REVIEW[index];
  return [...ids, ...(scoped?.[scope] || [])];
}
function g4MessageReview(facts, scope = "") {
  return G4_MESSAGE_REVIEW.map(([label, , next], index) => {
    const ids = g4MessageReviewIds(index, scope);
    const sources = ids.map(id => facts[id]).filter(Boolean);
    const statuses = sources.map(fact => fact.status);
    const status = statuses.includes("conflict") ? "conflict" :
      sources.length !== ids.length || statuses.includes("missing") ? "missing" :
      statuses.every(value => value === "confirmed") ? "confirmed" : "hypothesis";
    const gaps = ids.filter(id => !facts[id] || facts[id].status === "missing")
      .map(id => facts[id]?.label || G4_MESSAGE_MISSING[id] || label);
    const reason = status === "missing" ? `Нет исходных данных — ${gaps.join(", ")}.`
      : status === "conflict" ? "Выбранный оффер связан с неактуальным сегментом. Сверьте сегмент в исходном оффере."
      : status === "confirmed" ? "Все источники, необходимые для вопроса, подтверждены."
      : next;
    return { label, sources, status, reason };
  });
}

// Compare only the sources the owner actually cited, including the exact record
// identity. Historical wording and source values remain available in the revision.
function g4MessageEvidence(fact) {
  if (!fact) return null;
  const target = fact.target && { ...fact.target };
  if (target?.rowId) delete target.rowIndex;
  if (target?.kind === "gate1-unit" && target.productId) delete target.itemIndex;
  return { label: fact.label, value: fact.value, status: fact.status, requiresReview: Boolean(fact.requiresReview), target };
}
function g4MessageChanges(version, facts) {
  return Object.entries(version?.evidence || {}).filter(([id, evidence]) =>
    JSON.stringify(g4MessageEvidence(facts[id])) !== JSON.stringify(evidence)).map(([id, evidence]) =>
    ({ id, label: evidence.label }));
}
function g4MessageModel(scope, product) {
  const context = g4MessageContext(scope, product);
  const record = g4MessageRecord(context);
  const bindings = g4MessageBindingOptions(scope, product, state, scope === "company" ? guruStrategicFoundationContextCompanyV310(state) : null);
  const remembered = record?.draft?.sourceChoiceV1 || record?.generatedV1?.stages?.consider?.[0]?.sourceBindingV1 ||
    record?.sourceChoiceV1 || record?.approved?.reviewBindingV1;
  const binding = bindings.find(row => g4MessageSameBinding(row, remembered)) || (bindings.length === 1 ? bindings[0] : null);
  const facts = g4MessageFacts(scope, product, binding || null);
  const performance = g4MessagePerformanceFact(scope, product, state);
  if (performance) facts.performance = performance;
  const intent = product ? guruStrategicProductIntentFieldV1(product, state) : null;
  if (intent?.value) facts.intent = g4MessageFact("Основной поисковый интент", intent.value, intent.target);
  const copyName = String(product?.name || (scope === "company" ? state.project?.name : "") || "").trim().slice(0, 180);
  const approved = record?.approved;
  const model = { context, product, productName: product?.name || "", copyName, facts, intent, record,
    binding, bindings, changes: [], review: g4MessageReview(facts, scope) };
  const legacyFacts = () => {
    const legacy = g4MessageFacts(scope, product, undefined);
    if (intent?.value) legacy.intent = facts.intent;
    return legacy;
  };
  if ((approved && !approved.reviewBindingV1) || record?.generatedV1 && record.generatedV1.contextVersion !== 3 && !record.generatedV1.sourceBindingV1 ||
      Object.values(record?.stagesV8 || {}).some(stage => stage.variants?.some(line => line?.versions && !line.sourceBindingV1)))
    model.legacyFacts = legacyFacts();
  const reviewedFacts = g4MessageFactsForBinding(model, approved?.reviewBindingV1);
  model.changes = reviewedFacts ? g4MessageChanges(approved, reviewedFacts) : [{ id: "offer", label: "Связь с оффером, аудиторией или JTBD" }];
  const stageMessages = approved?.stageMessages || [];
  const covered = new Set(stageMessages.flatMap(line => Object.keys(line.sourceVersionsV1 || {})));
  for (const [id, revision] of Object.entries(approved?.contextVersionsV1 || {})) {
    if ((approved.reviewBindingV1 && covered.has(id)) || !reviewedFacts ||
      revision === g4MessageAuditVersion(reviewedFacts, [id]) || model.changes.some(change => change.id === id)) continue;
    model.changes.push({ id, label: reviewedFacts[id]?.label || approved.evidence?.[id]?.label || id });
  }
  for (const line of stageMessages) {
    if (!g4MessageLineStale(line, model)) continue;
    const label = G4_MESSAGE_STAGES.find(stage => stage.id === line.stage)?.title;
    if (label) model.changes.push({ id: "", label });
  }
  model.approvalIssue = g4MessageDecisionIssue(model);
  return model;
}
function g4MessageSeed(facts, scope) {
  const args = scope === "company" ? ["benefit", "usp", "difference", "brand", "proof"] : ["benefit", "result", "difference", "proof", "description"];
  const claims = ["offer", ...args.filter(id => facts[id]?.value).slice(0, 3)];
  return { lines: Array.from({ length: 4 }, (_, index) => {
    const source = claims[index] || "";
    return { text: facts[source]?.value || "", source };
  }) };
}
function g4MessageApproval(draft, facts) {
  const lines = draft?.lines?.filter(line => line.text) || [];
  if (!draft?.lines?.[0]?.text || lines.length < 3) return "Запишите главный тезис и два опорных сообщения.";
  if (new Set(lines.map(line => line.text)).size !== lines.length) return "У каждого опорного сообщения должен быть свой смысл.";
  if (!lines.every(line => g4MessageClaimSourceUsable(facts[line.source], line.source))) return "Укажите источник, который подтверждает смысл каждого сообщения.";
  return "";
}

function g4MessageDecisionIssue(model) {
  const { facts, record } = model;
  const lines = record?.draft?.lines || [];
  const choices = g4MessageChoices(record);
  const automatic = record?.generatedV1?.contextVersion === 3 && (!record.draft || choices.some(line => line.decisionV3));
  const gap = automatic ? (choices.length || record.approved ? "" : "Выберите вариант для сверки.") : g4MessageApproval(record?.draft, facts);
  if (gap) {
    const ids = lines.filter(line => line.text && !g4MessageClaimSourceUsable(facts[line.source], line.source)).map(line => line.source);
    return { gap, ids };
  }
  for (const line of choices) {
    const ids = g4MessageLineSources(line);
    const old = record?.approved?.stageMessages?.find(item => item.stage === line.stage);
    const unchangedLegacy = old && !old.sourceBindingV1 && old.index === line.index && old.text === line.text && old.source === line.source;
    const boundFacts = line.sourceBindingV1 ? g4MessageFactsForBinding(model, line.sourceBindingV1) : facts;
    if ((line.sourceBindingV1 || model.binding || unchangedLegacy) && !g4MessageLineStale(line, model) &&
        ids.every(id => g4MessageClaimSourceUsable(boundFacts?.[id], id, line.versions))) continue;
    const stage = G4_MESSAGE_STAGES.find(item => item.id === line.stage);
    return { gap: `Укажите актуальный источник и связку для варианта «${stage.title}».`, ids, stage: stage.id };
  }
  return { gap: "", ids: [] };
}

function g4MessageClaimSourceUsable(fact, id, versions = null) {
  return Boolean(fact?.value && !fact.requiresReview && fact.status !== "conflict" &&
    (fact.status === "confirmed" || id !== "proof" && (versions || G4_MESSAGE_CLAIM_SOURCES.has(id) || id === "action")));
}

function g4MessageDecisionGap(model) {
  return (model.approvalIssue || g4MessageDecisionIssue(model)).gap;
}

function g4MessageDecisionIssueHtml(model) {
  const { gap, ids, stage } = model.approvalIssue;
  const links = [...new Set(ids)].map(id => g4MessageSourceButton(model.facts[id])).join("");
  return escapeHtml(gap) + (links ? ` <span class="ui-actions">${links}</span>` : "") +
    (stage ? ` <a href="#g4-${model.context.scope}-message-${stage}" data-g4-smm-company-stage-link>Открыть вариант</a>` : "");
}

function g4MessageSourceButton(fact, shortLabel = "") {
  if (!fact?.target) return "";
  const destination = fact.target.kind === "gate1-unit" ? "Юнит-экономика этой позиции" : fact.label;
  const section = fact.target.kind === "passport-company" ? "Паспорт проекта" : guruGateLabel(fact.target.gateId);
  const label = `${section} · ${destination}`;
  return `<button type="button" class="small-btn" data-g4-message-source="${escapeAttr(JSON.stringify(fact.target))}"${shortLabel ? ` aria-label="${escapeAttr(`${shortLabel} · ${label}`)}"` : ""}>${escapeHtml(shortLabel || label)} ↗</button>`;
}

function g4MessageVersionHtml(version) {
  return `<p class="g4-message-thesis">${escapeHtml(version.lines[0]?.text || "")}</p>
    <ul>${version.lines.slice(1).filter(line => line.text).map(line => `<li>${escapeHtml(line.text)}</li>`).join("")}</ul>
    ${(version.stageMessages || []).map(line => {
      const stage = G4_MESSAGE_STAGES.find(item => item.id === line.stage);
      return stage ? `<p><strong>${escapeHtml(stage.title)}</strong> · ${escapeHtml(line.text)}</p>` : "";
    }).join("")}`;
}
function g4MessageChannelHtml(model) {
  const approved = model.record?.approved;
  if (!approved) return "";
  return `<details class="g4-message-channel g2u-guide"><summary>${model.context.scope === "company" ? "Брендовая основа" : "Основа сообщения продукта"}</summary>
    <div class="g2u-guide-content"><p class="g4-message-muted">Редакция на момент последней сверки.</p>
      ${model.changes.length ? '<p class="g4-message-muted">Источники этой редакции изменились.</p>' : ""}${g4MessageVersionHtml(approved)}
      ${["audience", "problem", "action"].filter(id => approved.evidence?.[id]?.value).map(id =>
        `<p><strong>${escapeHtml(approved.evidence[id].label)}</strong> · ${escapeHtml(approved.evidence[id].value)}</p>`).join("")}
      <p class="g4-message-muted">Адаптируйте формат, тон и призыв к действию под канал. Сохраните аудиторию, смысл и проверенные обещания.</p>
    </div></details>`;
}

function g4MessageEditorHtml(model, seed) {
  const value = seed || model.record?.draft || g4MessageSeed(model.facts, model.context.scope);
  const labels = [model.context.scope === "company" ? "Бренд-обещание" : "Оффер", "Опорное сообщение 1", "Опорное сообщение 2", "Опорное сообщение 3"];
  return `<form class="g4-message-editor" data-g4-message-editor>
    ${labels.map((label, index) => {
      const line = value.lines[index] || {};
      return `<div><label>${label}<textarea name="message${index}" rows="2" maxlength="1600" class="passport-v116-input">${escapeHtml(line.text || "")}</textarea></label>
      <label>Источник<select name="source${index}" class="passport-v116-input"><option value="">Нет подтверждения</option>
        ${Object.entries(model.facts).filter(([, fact]) => fact.value).map(([id, fact]) =>
          `<option value="${escapeAttr(id)}"${line.source === id ? " selected" : ""}>${escapeHtml(fact.label)}</option>`).join("")}
      </select></label></div>`;
    }).join("")}
    <div class="ui-actions"><small>Черновик сохраняется автоматически.</small>
    <button class="btn secondary" type="button" data-g4-message-action="cancel">Закрыть</button></div>
  </form>`;
}

function g4MessageReviewBasis(model) {
  const draft = model.record?.draft;
  if (model.record?.generatedV1?.contextVersion === 3 && g4MessageApproval(draft, model.facts)) {
    const approved = model.record?.approved;
    return { lines: approved?.lines || [], evidence: approved?.evidence || {},
      reviewBindingV1: approved?.reviewBindingV1 || null, contextVersionsV1: approved?.contextVersionsV1 || {}, retained: true };
  }
  const lines = draft?.lines || [];
  return { lines, evidence: g4MessageReviewEvidence(lines, model.facts), reviewBindingV1: g4MessageBindingSnapshot(model),
    contextVersionsV1: g4MessageContextVersions(model.facts), retained: false };
}

function g4MessageReviewHtml(model) {
  const basis = g4MessageReviewBasis(model);
  const lines = [...(basis.retained ? [] : basis.lines.filter(line => line.text)), ...g4MessageChoices(model.record)];
  return `<form class="g4-message-editor" data-g4-message-review>
    <p>Для каждого тезиса и варианта подтвердите аудиторию, задачу этапа, соответствие позиционированию, офферу и CTA. Сверьте аргументы с источниками. УТП и JTBD учитываются при наличии.</p>
    ${lines.map(line => {
      const facts = line.sourceBindingV1 ? g4MessageFactsForBinding(model, line.sourceBindingV1) : model.facts;
      const sources = g4MessageLineSources(line).map(id => facts?.[id]).filter(Boolean);
      const provenance = g4MessagePublishedSources(model, line, "review:" + (line.stage || line.source));
      const stage = G4_MESSAGE_STAGES.find(item => item.id === line.stage);
      return `<div class="g4-message-review-claim">${stage ? `<small>${escapeHtml(stage.title)}</small>` : ""}
        <strong>${escapeHtml(line.text)}</strong>
        ${sources.map(fact => `<p>${escapeHtml(fact.label)} · ${G4_MESSAGE_STATES[fact.status]}</p>
          <blockquote>${escapeHtml(fact.value)}</blockquote>${g4MessageSourceButton(fact)}`).join("")}
        ${provenance.links}${provenance.details}
        ${g4MessageBasisHtml(line, model)}
        <label><input type="checkbox" required> Сверено с источниками. Могу подтвердить формулировку.</label>
      </div>`;
    }).join("")}
    <div class="ui-actions"><button class="btn" type="submit">Подтвердить</button>
    <button class="btn secondary" type="button" data-g4-message-action="cancel">Отмена</button></div>
  </form>`;
}

function g4MessageReviewEvidence(lines, facts) {
  return Object.fromEntries(lines.filter(line => line.text).flatMap(line =>
    g4MessageLineSources(line).map(id => [id, g4MessageEvidence(facts[id])])));
}

function g4MessageStatus(model) {
  const { record } = model;
  const choices = g4MessageChoices(record);
  const reviewed = record?.approved && g4MessageApprovalMatches(record, choices);
  if ((reviewed && model.changes.length) || choices.some(line => g4MessageLineStale(line, model)))
    return ["in_progress", "Требует пересмотра"];
  if (reviewed) return ["ready", "Согласовано"];
  if (choices.length) return [choices.length === G4_MESSAGE_STAGES.length ? "ready" : "in_progress", "Выбрано"];
  return [record?.draft?.lines?.some(line => line.text) ? "in_progress" : "not_started", "Черновик"];
}

function g4MessageDisclosureKey(model, key) {
  const { context } = model;
  return `g4-message:${context.projectId}:${context.scope}:${context.productId}:${key}`;
}

function g4MessageDisclosure(model, title, key, body = null) {
  const disclosureKey = g4MessageDisclosureKey(model, key);
  return `<details class="g2u-guide" data-ui-keeper-key="${escapeAttr(disclosureKey)}"${body === null ? ` data-g4-message-lazy="${escapeAttr(key)}"` : ""}>
    <summary>${escapeHtml(title)}</summary><div class="g2u-guide-content">${body ?? ""}</div></details>`;
}

function g4MessageExcerpt(value, limit = 180) {
  const text = String(value || "").replace(/\s+/g, " ").trim();
  if (text.length <= limit) return text;
  const prefix = text.slice(0, limit);
  const boundary = prefix.lastIndexOf(" ");
  return (boundary > limit / 2 ? prefix.slice(0, boundary) : prefix) + "…";
}

function g4MessageText(model, key, value, limit) {
  const excerpt = g4MessageExcerpt(value, limit);
  return `<p>${escapeHtml(excerpt)}</p>${excerpt === String(value || "").replace(/\s+/g, " ").trim() ? ""
    : `<details class="g4-message-full" data-ui-keeper-key="${escapeAttr(g4MessageDisclosureKey(model, key))}"><summary>Полный текст</summary><p>${escapeHtml(value)}</p></details>`}`;
}

function g4MessageFactStatus(fact) {
  return fact.requiresReview ? "Требует пересмотра" : G4_MESSAGE_STATES[fact.status] || G4_MESSAGE_STATES.missing;
}

function g4MessageClaimHtml(model, line, version, limit, key) {
  const live = model.facts[line.source];
  const evidence = version?.evidence?.[line.source];
  const fact = evidence || live;
  const changed = evidence && g4MessageChanges({ evidence: { [line.source]: evidence } }, model.facts).length;
  const status = changed ? "Требует пересмотра" : fact?.value ? g4MessageFactStatus(fact) : G4_MESSAGE_STATES.missing;
  return `${g4MessageText(model, key, line.text, limit)}<div class="g4-message-citation">
    <span>Источник · ${escapeHtml(status)}</span>${g4MessageSourceButton(live, "Открыть источник")}</div>`;
}

function g4MessageSummaryHtml(model, visible) {
  const { facts, intent } = model;
  const audience = [facts.audience, facts.problem].filter(fact => fact?.value);
  const fallback = !visible && facts.offer?.value ? { text: facts.offer.value, source: "offer" } : null;
  const thesis = visible?.lines[0]?.text ? visible.lines[0] : fallback;
  const argumentsHtml = (visible?.lines || []).slice(1).filter(line => line.text)
    .map((line, index) => `<li>${g4MessageClaimHtml(model, line, visible, 165, `argument:${index}`)}</li>`).join("");
  const claimTexts = new Set((visible?.lines || []).map(line => line.text));
  const approved = visible && visible === model.record?.approved;
  const candidates = approved && visible.evidence?.description ? ["proof", "description"] : ["proof"];
  const outdated = new Set(g4MessageChanges(visible, facts).map(row => row.id));
  const proof = candidates.filter(id => !outdated.has(id)).map(id => facts[id]).filter(fact =>
    fact?.value && fact.status === "confirmed" && !fact.requiresReview);
  const item = (label, body, key) => `<section class="g4-message-summary-row" data-g4-message-summary-row="${key}"><h4>${label}</h4>${body}</section>`;
  return `<div class="g4-message-summary">
    ${item("Кому и в какой ситуации", audience.length
      ? audience.map((fact, index) => g4MessageText(model, `audience:${index}`, fact.value, 150)).join("") +
        (audience.length === 1 ? `<p class="g4-message-muted">${facts.audience?.value ? "Ситуация выбора не описана." : "Сегмент не указан."}</p>
          ${g4MessageSourceButton(facts.audience?.value ? facts.problem : facts.audience)}` : "")
      : `<p>Уточните сегмент и задачу клиента.</p>${g4MessageSourceButton(facts.audience)}`, "audience")}
    ${intent?.value ? `<p class="g4-message-muted">Основной поисковый интент · ${escapeHtml(intent.value)} · гипотеза</p>` : ""}
    ${item("Главное сообщение", thesis ? g4MessageClaimHtml(model, thesis, visible, 260, "thesis") +
      (fallback ? '<p class="g4-message-muted">Исходная формулировка</p>' : "")
      : `<p>Добавьте исходный оффер или соберите черновик.</p>${g4MessageSourceButton(facts.offer)}`, "thesis")}
    ${item("Почему это важно", argumentsHtml ? `<ul>${argumentsHtml}</ul>` :
      `<p>Добавьте опорные сообщения в черновик.</p>`, "arguments")}
    ${item("Почему нам можно верить", proof.length ? `<ul>${proof.map((fact, index) => `<li>${claimTexts.has(fact.value)
      ? `<p>${escapeHtml(fact.label)}</p>` : g4MessageText(model, `proof:${index}`, fact.value, 135)}
      ${g4MessageSourceButton(fact, "Доказательство")}</li>`).join("")}</ul>`
      : `<p>Пока не подтверждено.</p>${g4MessageSourceButton(facts.proof, "Уточнить доказательство")}`, "proof")}
    ${item("Предлагаемое действие клиента", facts.action?.value
      ? g4MessageText(model, "action", facts.action.value, 100) + g4MessageSourceButton(facts.action, "Источник действия")
      : `<p>Целевое действие не указано.</p>${g4MessageSourceButton(facts.action)}`, "action")}
  </div>`;
}

function g4MessageSourceEntries(model) {
  return G4_MESSAGE_SOURCE_ORDER.filter(id => model.facts[id]).map(id => [id, model.facts[id]]);
}

function g4MessageSourceDisclosure(model) {
  const count = g4MessageSourceEntries(model).filter(([id, fact]) => !G4_MESSAGE_STRATEGY.includes(id) && fact.value).length;
  const plural = new Intl.PluralRules("ru").select(count);
  const unit = { one: "фрагмент", few: "фрагмента", many: "фрагментов" }[plural];
  return `<details class="g4-message-sources g2u-guide" data-g4-message-lazy="sources"
      data-ui-keeper-key="${escapeAttr(g4MessageDisclosureKey(model, "sources"))}">
    <summary><span>Исходные данные и источники</span><span class="g4-message-source-count">${count} ${unit}</span></summary>
    <div class="g2u-guide-content"></div></details>`;
}

function g4MessageSourceRow(model, [id, fact]) {
  const title = escapeHtml(fact.label);
  const kind = G4_MESSAGE_STRATEGY.includes(id) ? "" :
    ["demand", "observations", "competitors", "marketNotes"].includes(id) ? "Исследование" :
    ["ltv", "repeat", "forecast", "metric", "intent"].includes(id) ? "Аналитический вывод" :
    fact.status === "confirmed" ? "Факт" : fact.status === "hypothesis" ? "Гипотеза" : "";
  const gate = fact.target ? guruGateLabel(fact.target.gateId) : "";
  const name = fact.target ? `<button type="button" class="g4-message-source-link" data-g4-message-source="${escapeAttr(JSON.stringify(fact.target))}"
    aria-label="${escapeAttr(`Открыть источник · ${gate} · ${fact.label}`)}">${title}</button>` : title;
  const items = fact.items || [];
  const preview = items.length ? `<p>${escapeHtml(g4MessageExcerpt(items.slice(0, 3).join(" · ")))}</p>
    ${g4MessageDisclosure(model, `Полный список · ${items.length}`, `list:${id}`)}` :
    g4MessageText(model, `source:${id}`, fact.value || "Нет данных", 180);
  return `<article class="g4-message-source-row" data-source-fact="${escapeAttr(id)}">
    <div class="g4-message-source-head"><span class="g4-message-source-gate">${escapeHtml(gate)}</span>
      <strong>${name}</strong><span class="g4-message-source-status">${escapeHtml([kind, g4MessageFactStatus(fact)].filter(Boolean).join(" · "))}</span></div>
    <div class="g4-message-source-value">${preview}</div></article>`;
}

function g4MessageSourcesHtml(model) {
  const entries = g4MessageSourceEntries(model).filter(([id]) => !G4_MESSAGE_STRATEGY.includes(id));
  const available = entries.filter(([, fact]) => fact.value);
  const missing = entries.filter(([, fact]) => !fact.value);
  const note = available.length ? "Нажмите на название источника, чтобы открыть его поле в GURU." : "В этом контексте пока нет исходных данных.";
  return `<p class="g4-message-source-note">${note}</p>
    <div class="g4-message-source-list">${available.map(entry => g4MessageSourceRow(model, entry)).join("")}</div>
    ${missing.length ? g4MessageDisclosure(model, `Источники без данных · ${missing.length}`, "sources:empty",
      missing.map(entry => g4MessageSourceRow(model, entry)).join("")) : ""}`;
}

function g4MessageBasisHtml(line, model) {
  if (!line.basisSteps?.length) return "";
  if (line.decisionV3) return "";
  const facts = g4MessageFactsForBinding(model, line.sourceBindingV1);
  return `<details class="g2u-guide"><summary>Обоснование этого варианта</summary><ol>${line.basisSteps.map(step => {
    const label = G4_MESSAGE_ANALYSIS_STEPS.find(([id]) => id === step.id)?.[1] || "";
    return `<li><strong>${label}</strong><p>${escapeHtml(step.conclusion)}</p>
      ${step.source_ids.map(id => g4MessageSourceButton(facts?.[id])).join("")}</li>`;
  }).join("")}</ol></details>`;
}

function g4MessageStageSuggestion(model, stage, index) {
  const saved = model.record?.stagesV8?.[stage.id]?.variants?.[index];
  const generated = g4MessageGeneratedLine(model.record, stage, index);
  return saved && generated && (saved.text !== generated.text || g4MessageLineStale(saved, model)) &&
    !g4MessageLineStale(generated, model) ? generated : null;
}

function g4MessageReportSource(ref) {
  const resolved = g7ReportResolveSource(ref);
  return resolved?.target.productId === (ref.productId || "") ? resolved : null;
}

function g4MessageAutomaticEvidence(model, line, key) {
  const request = model.record?.copyRequestsV1?.[line.copyRequestRefV1];
  const current = g4MessageFactsForBinding(model, line.sourceBindingV1);
  const ids = new Set([...line.decisionV3.sourceIds, ...(line.decisionV3.needSourceIds || []), ...g4MessageLineSources(line),
    ...(line.basisSteps || []).flatMap(step => step.source_ids)]);
  const used = (request?.facts || []).filter(fact => ids.has(fact.id));
  const sourceRow = (fact, limit) => {
    const companyProfile = model.context.scope === "company" && fact.id === "companyProfile";
    const source = companyProfile ? model.facts.companyProfile : current?.[fact.id];
    const sourceTarget = g4MessageEvidence(source)?.target;
    const target = request.targets?.[fact.id] || (companyProfile ? sourceTarget : null);
    const linked = target?.reportRef ? g4MessageReportSource(target.reportRef) :
      target && JSON.stringify(target) === JSON.stringify(sourceTarget);
    return `<strong>${escapeHtml(fact.label)}</strong> · ${escapeHtml(g4MessageExcerpt(fact.text, limit))}
      ${linked ? g4MessageSourceButton({ label: fact.label, target }, "К источнику") : '<small>Источник недоступен</small>'}`;
  };
  const roles = ["audience", "problem", "offer"].map(id => used.find(fact => fact.id === id)).filter(Boolean);
  const need = line.decisionV3.need || line.basisSteps?.find(step => step.id === "need")?.conclusion;
  const stage = G4_MESSAGE_STAGES.find(item => item.id === line.stage);
  const links = `<div><strong>Цель этапа</strong> · ${escapeHtml(stage?.purpose || "")}</div>
    ${roles.map(fact => `<div>${sourceRow(fact, 180)}</div>`).join("")}
    ${need ? `<div><strong>Потребность и мотив</strong> · ${escapeHtml(need)}</div>` : ""}
    <p><strong>Почему выбрана связка</strong> · ${escapeHtml(line.decisionV3.reason)}</p>`;
  const extra = used.filter(fact => !roles.includes(fact));
  const details = extra.length ? g4MessageDisclosure(model, "Аргументы и использованные источники", "used:" + key,
    `<ul>${extra.map(fact => `<li>${sourceRow(fact, 560)}</li>`).join("")}</ul>`) : "";
  return { links, details };
}

function g4MessagePublishedSources(model, line, key) {
  if (line.decisionV3) return g4MessageAutomaticEvidence(model, line, key);
  const snapshot = line.sourceBindingV1;
  if (!snapshot) return { links: line.stage ? '<small>Связь с исходным оффером требует уточнения.</small>' : "", details: "" };
  const roles = [["problem", "JTBD"], ["offer", "Оффер"]];
  const used = model.record?.copyRequestsV1?.[line.copyRequestRefV1]?.facts || [];
  const links = roles.map(([id, label]) => {
    const source = snapshot.sources[id];
    if (!source) return "";
    const active = guruV194Records(state).some(row => row.id === source.recordId && !row.archived_at && guruV185Text(row.value));
    return `<div><strong>${label}</strong> · ${escapeHtml(g4MessageExcerpt(source.value, 180))}
      ${active ? g4MessageSourceButton(source, "К источнику") : '<small>Источник недоступен</small>'}</div>`;
  }).join("");
  const sources = new Set(g4MessageLineSources(line));
  const analyzed = new Set((line.basisSteps || []).flatMap(step => step.source_ids));
  const cited = used.filter(fact => sources.has(fact.id) || analyzed.has(fact.id));
  const details = g4MessageDisclosure(model, "Использованные источники", "used:" + key, `
    <ul>${cited.map(fact => `<li><strong>${escapeHtml(fact.label)}</strong> · ${escapeHtml(fact.entityId)} · ${escapeHtml(fact.revision)}
      <small>${sources.has(fact.id) ? "Основание сообщения" : "Использовано в анализе"}</small>
      <p>${escapeHtml(fact.text)}</p></li>`).join("")}</ul>
    ${used.length ? "" : `<ul>${Object.values(snapshot.sources).map(fact =>
      `<li>${escapeHtml(fact.label)} · ${escapeHtml(fact.recordId)} · ${escapeHtml(fact.value)}</li>`).join("")}</ul>`}`);
  return { links, details };
}

function g4MessagePublishedStageHtml(model, id, { line }) {
  const sources = line && g4MessagePublishedSources(model, line, id);
  const proposed = model.record?.generatedV1?.contextVersion === 3 ? model.record.generatedV1.stages?.[id]?.[0] : null;
  const recommendation = proposed && (line?.copyRequestRefV1 !== proposed.copyRequestRefV1 || line?.text !== proposed.text)
    ? proposed : null;
  const generatedSources = recommendation && g4MessagePublishedSources(model, recommendation, id + ":proposed");
  return `${line ? `<strong>Итоговое сообщение выбрано</strong><p>${escapeHtml(line.text)}</p>
      ${g4MessageLineStale(line, model) ? '<small>Источники изменились. Требуется сверка.</small>' : ""}
      ${sources.links}${sources.details}` : "<strong>Сообщение не выбрано</strong>"}
    ${recommendation ? `<div><strong>${g4MessageLineStale(recommendation, model) ? "Рекомендация требует сверки" : "Рекомендация ИИ"}</strong>
      ${generatedSources.links}<p>${escapeHtml(recommendation.text)}</p>${generatedSources.details}</div>` : ""}`;
}

function g4MessageStageHtml(model, stage, number) {
  const stageState = g4MessageStageStateForRecord(model.record, stage.id);
  const selected = stageState.selected?.index ?? -1;
  const focused = selected >= 0 ? selected : 1;
  const title = escapeHtml(stage.title);
  const variants = g4MessageStageVariants(model, stage);
  const companyAnchor = ` id="g4-${model.context.scope}-message-${stage.id}" tabindex="-1"`;
  return `<section class="g4-message-stage" data-g4-message-stage="${stage.id}" data-active-card="${focused}"${companyAnchor}>
    <header class="g4-message-stage-head"><div><small>Этап 0${number}</small><h4>${title}</h4><p>${escapeHtml(stage.purpose)}</p></div>
      <div class="g4-message-stage-nav"><span data-stage-choice role="status">${selected >= 0 ? "Выбран №" + (selected + 1) : stageState.line ? "Используется сохранённое сообщение" : "Не выбран"}</span>
      <button type="button" class="small-btn" data-stage-move="-1" aria-label="Предыдущий вариант этапа «${title}»"${focused === 0 ? " disabled" : ""}>‹</button>
      <button type="button" class="small-btn" data-stage-move="1" aria-label="Следующий вариант этапа «${title}»"${focused === 2 ? " disabled" : ""}>›</button></div></header>
    <div class="g4-message-stage-published" data-stage-published>${g4MessagePublishedStageHtml(model, stage.id, stageState)}</div>
    <div class="g4-message-flow" data-stage-flow tabindex="0" role="region" aria-roledescription="карусель" aria-label="Три варианта. ${title}"${focused === 0 ? ' data-at-start' : focused === 2 ? ' data-at-end' : ""}>
      ${variants.map((line, index) => {
        const distance = index - focused;
        const picked = selected === index;
        const stale = g4MessageLineStale(line, model);
        const suggestion = g4MessageStageSuggestion(model, stage, index);
        return `<article class="g4-message-stage-card" data-stage-card="${index}" style="--offset:${distance};--distance:${Math.abs(distance)};z-index:${3 - Math.abs(distance)}"
          aria-hidden="${Boolean(distance)}"${distance ? " inert" : ""}${picked ? " data-picked" : ""}>
          <div class="g4-message-card-top"><span>0${index + 1} · ${escapeHtml(stage.labels[index])}</span><small data-stage-card-status>${stale ? "Источник изменился" : picked ? "Выбран для этапа" : "Вариант"}</small></div>
          <p data-stage-text>${escapeHtml(line.text ? g4MessageExcerpt(line.text, G4_MESSAGE_COPY_MAX) : "Формулировка пока не задана")}</p>
          <footer><div class="g4-message-stage-origin"><small data-stage-source>${escapeHtml(model.facts[line.source]?.label || "")}</small>
            <button type="button" class="g4-message-suggestion" data-stage-suggestion${suggestion ? "" : " hidden"}>Вариант ИИ</button></div>
            <div class="ui-actions"><button type="button" class="btn" data-stage-select aria-pressed="${picked}"${line.text && (!stale || picked) ? "" : " disabled"}>${picked ? "Снять выбор" : "Выбрать"}</button>
            <button type="button" class="btn secondary" data-stage-edit>Редактировать</button></div></footer></article>`;
      }).join("")}
    </div>
    <div class="g4-message-pagination"><strong data-stage-count aria-live="polite">0${focused + 1} / 03</strong>
      <div class="g4-message-dots">${variants.map((_, index) =>
        `<button type="button" data-stage-go="${index}" aria-pressed="${index === focused}" aria-label="Вариант ${index + 1}. ${title}"></button>`).join("")}</div>
      <span>Свайп / ← →</span>
    </div>
    <div data-stage-edit-host hidden></div>
  </section>`;
}
function g4MessageStrategyHtml(model) {
  const product = model.context.scope === "product" && model.product;
  const ids = product ? ["brand", "goal"] : G4_MESSAGE_STRATEGY;
  const foundation = product ? g4FiveReadViewV523(() =>
    guruStrategicFoundationHtmlV237(product, { embedded: true })) : "";
  return foundation + `<div class="g4-message-source-list">${ids.filter(id => model.facts[id] &&
    (model.facts[id].value || !["companySegments", "companyOffers", "audienceRefinement", "usp"].includes(id)))
    .map(id => g4MessageSourceRow(model, [id, model.facts[id]])).join("")}</div>`;
}

const G4_MESSAGE_FORMULATION = [
  ["audience", "Кому?", ["audience", "audienceRefinement"]],
  ["need", "Зачем клиенту?", ["problem", "emotion", "customerEvidence"]],
  ["demand", "Что ищет?", ["intent", "demand", "observations"]],
  ["objective", "Чего хотим добиться?", ["goal", "brand"]],
  ["offer", "Что предлагаем?", ["offer", "benefit", "usp", "difference", "positioning"]],
  ["trust", "Почему поверят?", ["proof", "routeCheck", "leadCheck"]],
  ["expression", "Как сказать?", []],
  ["action", "Что должен сделать клиент?", ["action"]],
];

function g4MessageLogicChainHtml(model) {
  const { facts, record } = model;
  const generated = record?.generatedV1;
  const example = generated?.stages?.discover?.[0];
  const stale = example && g4MessageLineStale(example, model);
  const otherBinding = generated?.sourceBindingV1 && !g4MessageSameBinding(generated.sourceBindingV1, model.binding);
  const steps = G4_MESSAGE_FORMULATION;
  const draft = record?.draft?.lines?.[0]?.text;
  return `${stale ? '<p class="g4-message-muted">Источники изменились. Ниже показана актуальная основа. Ранее сформированные варианты сохранены.</p>' : ""}
    <ol class="g4-message-rail">${steps.map(([id, label, keys]) => {
      const analysis = !stale && !otherBinding && id !== "trust" && !(id === "expression" && draft)
        ? generated?.analysis?.find(row => row.id === id) : null;
      const available = keys.filter(key => facts[key]?.value && (id !== "trust" || facts[key].status === "confirmed"));
      const previousAnalysis = !analysis ? generated?.analysis?.find(row => row.id === id) : null;
      const conclusion = analysis?.conclusion || (id === "expression" ? draft : "");
      const objective = id === "objective" ? G4_MESSAGE_STAGES.map(stage => `<li><strong>${stage.title}</strong> · ${stage.purpose}</li>`).join("") : "";
      const links = (analysis?.source_ids || available).map(key => g4MessageSourceButton(facts[key])).filter(Boolean);
      return `<li><p><strong>${label}</strong></p>
        ${objective ? `<ul>${objective}</ul>` : conclusion ? g4MessageText(model, `analysis:${id}`, conclusion, G4_MESSAGE_CONCLUSION_MAX) :
          available.length ? available.map(key => `<p>${escapeHtml(g4MessageExcerpt(facts[key].value, G4_MESSAGE_CONCLUSION_MAX))}
            <small>${escapeHtml(g4MessageFactStatus(facts[key]))}</small></p>`).join("") :
          `<p>${!model.binding && model.bindings?.length && ["audience", "need", "offer", "action"].includes(id)
            ? "Связка определяется при генерации итогового сообщения." : id === "trust" ? "Подтверждённых доказательств пока нет." : "Недостаточно данных."}</p>`}
        ${links.length ? `<div class="ui-actions">${links.join("")}</div>` : ""}
        ${previousAnalysis ? g4MessageDisclosure(model, stale ? "Прежний вывод ИИ" : "Вывод ИИ для сверки", `analysis:${id}:previous`,
          g4MessageText(model, `analysis:${id}:full`, previousAnalysis.conclusion, G4_MESSAGE_CONCLUSION_MAX) +
          previousAnalysis.source_ids.map(key => g4MessageSourceButton(facts[key])).join("")) : ""}
      </li>`;
    }).join("")}</ol>`;
}
function g4MessageLogicHtml(model) {
  return `${g4MessageDisclosure(model, "Стратегическая основа", "strategy")}
    ${g4MessageSourceDisclosure(model)}
    ${g4MessageDecisionHtml(model)}
    ${g4MessageDisclosure(model, "Сверка с 10 вопросами маркетинга", "review")}
    ${g4MessageDisclosure(model, "Методологическая основа", "methods")}`;
}
function g4MessageMethodsHtml() {
  const entries = [
    ["Котлер и Келлер", "Маркетинговая методология: сегментация, позиционирование, ценность и интегрированные коммуникации.", "https://www.pearson.com/en-us/subject-catalog/p/marketing-management/P200000010451/9780138277505", "Marketing Management"],
    ["Модель 5A", "Модель клиентского пути для определения задачи сообщения на каждом этапе.", "https://www.wiley.com/en-us/marketing-4.0-moving-from-traditional-to-digital-p-9781119341147", "Marketing 4.0"],
    ["Кристенсен", "Подход JTBD: исследование задачи клиента в конкретной ситуации.", "https://www.christenseninstitute.org/theory/jobs-to-be-done/", "Jobs to Be Done Theory"],
    ["Юнг", "Эмоциональное и символическое восприятие как гипотеза для проверки.", "https://www.loc.gov/exhibits/red-book-of-carl-jung/jungs-cultural-legacy.html", "Материалы Библиотеки Конгресса"],
    ["Бернейс", "Профессиональный подход к общественному восприятию. Доверие опирается на проверяемые основания.", "https://www.gutenberg.org/files/61364/61364-h/61364-h.htm", "Crystallizing Public Opinion"],
    ["Apple / Джобс", "Практические ориентиры для ясной коммуникации: эмпатия, фокус и представление. Принципы сформулированы Майком Марккулой.", "https://stevejobsarchive.com/artifact/the-apple-marketing-philosophy", "The Apple Marketing Philosophy"],
  ];
  return entries.map(([method, description, url, label]) =>
    `<div><strong>${method}</strong><p>${description}</p><a href="${url}" target="_blank" rel="noopener noreferrer">${label} ↗</a></div>`).join("");
}
function g4MessageCriteriaHtml(model) {
  const rows = g4MessageAuditRows(model);
  const counts = Object.fromEntries(Object.keys(G4_AUDIT_STATUS).map(status => [status, rows.filter(row => row.verdict === status).length]));
  const tally = Object.entries(counts).filter(([, count]) => count).map(([status, count]) => `${count} · ${G4_AUDIT_STATUS[status][0]}`).join(" / ");
  const auditState = g4MessageAuditUi(model.context);
  return `<div class="g4-message-audit-status">
    <p class="g4-message-muted">Автоматически проверяются заполненность, повторы и актуальность указанных источников. Соответствие формулировки аудитории, этапу, позиционированию и CTA, её ясность и достоверность подтверждаются при согласовании.</p>
    <div class="g4-message-muted" data-message-deterministic-check>${model.record?.draft ?
      g4MessageDecisionIssueHtml(model) || "Черновик прошёл формальные проверки." : "Формальная проверка станет доступна после создания черновика."}</div>
    <p class="g4-message-muted">${model.record?.auditV8 ? "Сохранённая сверка ИИ" : "Предварительная оценка GURU по данным Gate 0–2"} · ${escapeHtml(tally)}</p>
    <div class="ui-actions"><button type="button" class="btn secondary" data-g4-message-action="audit"${auditState.busy ? " disabled" : ""}>Сверить с ИИ</button>
      ${auditState.job ? `<button type="button" class="btn secondary" data-gpt-request-cancel="${escapeAttr(auditState.job)}">Отменить сверку</button>` : ""}</div>
    ${auditState.busy ? '<p role="status">ИИ проверяет источники…</p>' : ""}
    ${auditState.error ? `<p role="alert">${escapeHtml(auditState.error)}</p>` : ""}
    </div>
    <details class="g4-message-status-guide"><summary>Как присваиваются статусы?</summary>
      <p><strong>Готово</strong> · достаточные подтверждённые данные.</p>
      <p><strong>Частично</strong> · есть предметный ответ с пробелом.</p>
      <p><strong>Не подтверждён</strong> · отсутствуют критические данные.</p>
      <p><strong>Противоречие</strong> · значимые источники расходятся.</p>
      <p><strong>Требует пересмотра</strong> · использованный источник изменился.</p>
    </details>
    <div class="g4-message-audit-list">${rows.map((row, index) => {
      const [label, tone] = G4_AUDIT_STATUS[row.verdict];
      return `<details data-g4-message-lazy="criterion:${index}" data-ui-keeper-key="${escapeAttr(g4MessageDisclosureKey(model, "criterion:" + index))}">
        <summary><span>${String(index + 1).padStart(2, "0")}</span><strong>${escapeHtml(row.label)}</strong>
          <span class="status-pill status-${tone}">${label}</span></summary><div class="g2u-guide-content"></div></details>`;
    }).join("")}</div>`;
}
function g4MessageCriterionBody(model, kind) {
  const row = g4MessageAuditRows(model)[Number(kind.slice("criterion:".length))];
  if (!row) return "";
  const facts = model.facts;
  const links = row.target_field_ids.map(field => g4MessageSourceButton(facts[field.slice("field-".length)])).filter(Boolean);
  const refs = row.source_ids.map(id => g4MessageSourceButton(facts[id])).filter(Boolean);
  const stale = row.verdict === "stale";
  return `<div><h5>Ответ${stale ? " · прежняя оценка" : ""}</h5><p>${escapeHtml(row.answer)}</p></div>
    <div><h5>Почему — ${G4_AUDIT_STATUS[row.verdict][0]}</h5><p>${escapeHtml(stale ? "Изменились данные одного или нескольких источников этого вопроса." : row.reason)}</p></div>
    <div class="g4-message-needed"><h5>Чтобы получить статус «Готово»</h5><p>${escapeHtml(stale ? "Сверьте изменённые поля и запустите проверку повторно." : row.needed)}</p></div>
    <div><h5>Где исправить</h5><div class="ui-actions">${links.join("") || "В этом контексте нет адресного поля для исправления."}</div></div>
    <div><h5>Основание</h5><div class="ui-actions">${refs.join("") || "Проверяемых сведений по вопросу пока нет."}</div></div>`;
}

function g4MessageMountDisclosure(node, model) {
  if (!node.open) return;
  const body = node.querySelector(":scope > .g2u-guide-content");
  if (!body || body.dataset.loaded) return;
  const kind = node.dataset.g4MessageLazy;
  if (kind === "logic") body.innerHTML = g4MessageLogicHtml(model);
  else if (kind === "strategy") body.innerHTML = g4MessageStrategyHtml(model);
  else if (kind === "methods") body.innerHTML = g4MessageMethodsHtml();
  else if (kind === "sources") body.innerHTML = g4MessageSourcesHtml(model);
  else if (kind === "review") body.innerHTML = g4MessageCriteriaHtml(model);
  else if (kind === "history") body.innerHTML = (model.record?.history || []).map(version =>
    `<div><time datetime="${escapeAttr(version.at)}">${escapeHtml(new Date(version.at).toLocaleString("ru-RU"))}</time>${g4MessageVersionHtml(version)}</div>`).join("");
  else if (kind.startsWith("criterion:")) body.innerHTML = g4MessageCriterionBody(model, kind);
  else if (kind.startsWith("list:")) {
    const fact = model.facts[kind.slice("list:".length)];
    body.innerHTML = `<ul class="g4-message-original-list">${(fact?.items || []).map(item => `<li>${escapeHtml(item)}</li>`).join("")}</ul>`;
  }
  body.dataset.loaded = "1";
  guruApplyDisclosureStateV512(body);
}

function g4MessageDecisionHtml(model) {
  const { record, changes } = model;
  const draft = record?.draft, approved = record?.approved;
  const canReview = draft || record?.generatedV1?.contextVersion === 3;
  const approvalGap = canReview ? g4MessageDecisionGap(model) : "";
  const edited = draft && approved && JSON.stringify(draft.lines) !== JSON.stringify(approved.lines);
  const choices = g4MessageChoices(record);
  const sameApproval = approved?.contextVersionsV1 && !edited && !changes.length && g4MessageApprovalMatches(record, choices);
  return g4MessageDisclosure(model, "Смысловая основа и согласование", "decision", `
      <div data-message-analysis-chain>${g4MessageLogicChainHtml(model)}</div>
      <div data-g4-message-preview>
        ${g4MessageSummaryHtml(model, approved || draft)}
        <p class="g4-message-muted">Выбор варианта сразу обновляет итоговое сообщение. Здесь можно отдельно сверить источники.</p>
        ${approved && !approved.contextVersionsV1 ? '<p class="g4-message-muted">Согласование сохранено. Для этой версии доступна повторная сверка по актуальной основе.</p>' : ""}
        ${changes.length ? `<p class="g4-message-muted">Согласованная версия требует сверки. Изменились источники.</p>
          <ul class="g4-message-changed">${changes.map(row => `<li>${g4MessageSourceButton(model.facts[row.id]) || escapeHtml(row.label)}</li>`).join("")}</ul>` : ""}
        ${edited ? g4MessageDisclosure(model, "Черновик изменений", "draft",
          `${draft.lines.map((line, index) => index === 0 && !line.text ? "<p>Главный тезис пока пуст.</p>" :
            line.text ? g4MessageClaimHtml(model, line, draft, 260, `draft:${index}`) : "").join("")}`) : ""}
        <div class="g4-message-muted" data-message-approval-gap${canReview && !sameApproval && approvalGap ? "" : " hidden"}>${canReview ? g4MessageDecisionIssueHtml(model) : ""}</div>
        <div class="ui-actions">
          <button type="button" class="btn secondary" data-g4-message-action="${draft ? "edit" : "seed"}">${draft ? "Редактировать" : "Собрать черновик"}</button>
          <button type="button" class="btn" data-g4-message-action="approve"${approvalGap ? " disabled" : ""}${!canReview || sameApproval ? " hidden" : ""}>Сверить и подтвердить</button>
        </div>
      </div>
      <div data-g4-message-edit-host hidden></div>
      ${record?.history?.length ? g4MessageDisclosure(model, "История и изменения", "history") : ""}
        `);
}

function g4MessageHtml(model) {
  const { context, record } = model;
  const [status, label] = g4MessageStatus(model);
  const choices = g4MessageChoices(record);

  return `<details class="g4-message g2sb-block g2u-block" data-g4-message-scope="${context.scope}" data-product-id="${escapeAttr(context.productId)}"
    data-project-id="${escapeAttr(context.projectId)}" open data-ui-keeper-key="${escapeAttr(g4MessageDisclosureKey(model, "block"))}">
    <summary class="g2sb-header"><span class="g2sb-heading"><strong class="g2sb-title">${G4_MESSAGE_TITLE}</strong>
      <span class="status-pill status-${status}">${label}</span></span>
      <span class="g2sb-progress">${escapeHtml(context.scope === "company" ? "Компания" : model.productName)} · <span data-message-variant-count>Выбрано ${choices.length} из 3</span></span>
    </summary>
    <div class="g2sb-body g4-message-body">
      <section class="g4-message-v8-section" aria-label="Логика формирования + Проверка и источники">
        <details class="g2u-guide" data-g4-message-lazy="logic" data-ui-keeper-key="${escapeAttr(g4MessageDisclosureKey(model, "logic"))}">
          <summary>Логика формирования + Проверка и источники</summary>
          <div class="g2u-guide-content"></div>
        </details>
      </section>
      <section class="g4-message-v8-section" aria-label="Итоговое сообщение">
        <div class="g4-message-final-heading"><h3>Итоговое сообщение</h3>
          <div data-g4-message-generation>${g4MessageGenerationPanel(model)}</div>
        </div>
        <div class="g4-message-stages">${G4_MESSAGE_STAGES.map((stage, index) => g4MessageStageHtml(model, stage, index + 1)).join("")}</div>
      </section>
    </div></details>`;
}

function g4MessageActiveContext(node) {
  const root = node?.closest("[data-g4-message-scope]");
  if (!root || activeGateId !== "gate-4" || root.dataset.projectId !== activeProjectId) return null;
  const scope = root.dataset.g4MessageScope;
  const product = scope === "product" ? g4ProductPickSelected(state) : null;
  if (scope === "product" && (!product || product.id !== root.dataset.productId)) return null;
  return { root, scope, product };
}

document.addEventListener("toggle", event => {
  const node = event.target;
  if (!node.matches?.("details[data-g4-message-lazy][open]") || node.querySelector(":scope > [data-loaded]")) return;
  const owner = g4MessageActiveContext(node);
  if (owner) g4MessageMountDisclosure(node, g4MessageModel(owner.scope, owner.product));
}, true);

function g4MessageWrite(context, next) {
  if (typeof megaPlatformDeleteWritesLockedV1 !== "undefined" && megaPlatformDeleteWritesLockedV1.has(context.projectId)) return false;
  const current = g4MessageRecord(context);
  if (current && current.stagesV8 !== next.stagesV8) {
    const replaced = g4MessageChoices(current).flatMap(line => {
      const ref = line.messageRefV1 || g4MessageStageRef(context, line);
      return g4MessageByRef(next, ref, context) ? [] : [{ ...line, messageRefV1: ref }];
    });
    if (replaced.length) next = { ...next, history: [...(next.history || []),
      { at: new Date().toISOString(), lines: [], stageMessages: replaced }] };
  }
  if (JSON.stringify(current) === JSON.stringify(next)) return false;
  const store = ((state.gate4Production ||= {}).messagingV1 ||= { company: null, byProduct: {} });
  if (context.scope === "company") store.company = next;
  else Object.defineProperty(store.byProduct, context.productId, { value: next, enumerable: true, configurable: true, writable: true });
  nowGuideMarkWorkspaceChanged();
  guruQueueWorkspaceSave({ workspace: state, projectId: context.projectId, durable: true });
  return true;
}

function g4MessagePatchStatus(root, model) {
  const pill = root?.querySelector(":scope > .g2sb-header .status-pill");
  if (!pill) return;
  const [status, label] = g4MessageStatus(model);
  pill.className = "status-pill status-" + status;
  pill.textContent = label;
}

function g4MessageSyncPlan(root, { scope, productId }, messages) {
  const owner = root.closest("[data-gate-scope]");
  const sync = () => {
    for (const section of owner?.querySelectorAll("[data-g4-smm-company-direction]") || []) {
      if (section.closest("[data-gate-scope]") !== owner) continue;
      const selected = messages.find(line => line.stage === section.dataset.g4SmmCompanyDirection);
      g4SmmSyncCompanyIdeaAction(section, selected?.text);
    }
  };
  if (scope !== "product") sync();
  else {
    const saved = state.gate4ProductSmmV523?.byProduct?.[productId];
    if (saved?.strategy && saved.content) g4PlanWithProductV1(productId, sync, { pure: true });
    else g4FiveReadViewV523(() => g4PlanWithProductV1(productId, sync, { render: true }));
  }
}

function g4MessageSyncChoices(root, context, previous, record) {
  const current = g4MessageChoices(record);
  if (JSON.stringify(previous) === JSON.stringify(current)) return;
  g4MessageSyncPlan(root, context, current);
  g4MessageSyncAdPrompts(root, context, previous, current);
}

function g4MessageSyncAdPrompts(root, context, previous, current) {
  const version = (messages, stage) => {
    const line = messages.find(item => item.stage === stage);
    return line && (line.messageRefV1 || g4MessageStageRef(context, line));
  };
  const changed = stage => version(previous, stage) !== version(current, stage);
  const owner = root.closest("[data-gate-scope]");
  if (!owner) return;
  if (context.scope === "company") {
    if (changed("consider") && owner.querySelector("[data-g4cs-root]")) g4FiveReadViewV523(() => {
      const implementation = g4csImplementation();
      if (implementation) g4csRefreshMeta(implementation);
    });
    return;
  }
  const product = context.productId;
  const editors = changed("consider") ? owner.querySelectorAll("[data-g4sb-ad-pools-editor]") : [];
  const prompts = changed("discover") ? [...owner.querySelectorAll("[data-g4rsya-v451-ad-prompt-card]")]
    .filter(card => card.dataset.g4rsyaV451Product === product) : [];
  if (!editors.length && !prompts.length) return;
  g4FiveReadViewV523(() => {
    const build = state.gate4SearchBuild?.[normalizeAspectKey(product)];
    for (const editor of editors) {
      const target = editor.querySelector("[data-g4sb-copy-ad-variants-prompt]");
      if (target?.dataset.g4sbProduct !== product) continue;
      const draft = g4sbV439DraftFromTarget(build, target);
      if (!draft) continue;
      const jtbd = g4sbV445DraftJtbdText(product, draft);
      const prompt = editor.querySelector("[data-g4sb-ad-prompt]");
      if (prompt) prompt.value = g4sbV398AdPrompt(product, draft, jtbd);
      for (const card of editor.querySelectorAll("[data-g4sb-ad-card]"))
        g4sbV445RefreshAdVariantPrompt(card, product, draft, Number(card.dataset.g4sbAdCard), build);
    }
    const groupIds = new Set(prompts.map(card => card.dataset.g4rsyaV451GroupId));
    for (const id of groupIds) g4RsyaRefreshAdPromptsV451(product, g4RsyaFindV289(product, id).group);
  });
}

function g4MessageRefresh(root, model) {
  const owner = root.closest("[data-gate-scope]");
  const openKeys = new Set([...root.querySelectorAll("details[open][data-ui-keeper-key]")].map(node => node.dataset.uiKeeperKey));
  const template = document.createElement("template");
  template.innerHTML = g4MessageHtml(model);
  const next = template.content.firstElementChild;
  if (root.matches("details")) next.open = root.open;
  root.replaceWith(next);
  const restore = container => {
    for (const node of container.querySelectorAll("details[data-ui-keeper-key]")) {
      if (node.parentElement.closest("details[data-ui-keeper-key]") !== container.closest("details[data-ui-keeper-key]")) continue;
      node.open = openKeys.has(node.dataset.uiKeeperKey);
      if (node.open && node.dataset.g4MessageLazy) g4MessageMountDisclosure(node, model);
      restore(node.querySelector(":scope > .g2u-guide-content") || node);
    }
  };
  restore(next);
  const html = g4MessageChannelHtml(model);
  for (const platform of owner.querySelectorAll("[data-g4-platform-v1]")) {
    if (platform.closest("[data-gate-scope]") !== owner) continue;
    const old = platform.querySelector(":scope > .g4-platform-body-v1 > .g4-message-channel");
    if (old && !html) old.remove();
    else if (old) {
      const open = old.open;
      old.insertAdjacentHTML("beforebegin", html);
      old.previousElementSibling.open = open;
      old.remove();
    } else if (html) platform.querySelector(":scope > .g4-platform-body-v1")?.insertAdjacentHTML("afterbegin", html);
  }
  next.querySelector('[data-g4-message-action="edit"]')?.focus({ preventScroll: true });
  nowGuideRender();
}

function g4MessageOpenSource(target, product, button) {
  if (target.kind === "passport-company") {
    guruNavigateToProject();
    guruPassportFocus(target.field);
    return;
  }
  if (target.reportRef) {
    if (g4MessageReportSource(target.reportRef)) g7ReportNavigateSource(target.reportRef, button);
    else button.replaceWith(document.createTextNode("Источник недоступен"));
    return;
  }
  const workspace = state;
  const productId = product?.id || "";
  const selector = target.serviceId
    ? `[data-g2sb-id="${CSS.escape(target.serviceId)}"][data-g2sb-product-id="${CSS.escape(target.productId || "")}"] [data-g2sb-step-id="${CSS.escape(target.stepId || (target.productId ? "open" : "address"))}"]`
    : target.refinementId ? `textarea[data-product-audience-refinement="${CSS.escape(target.refinementId)}"]`
    : target.metric ? (productId ? `[data-g2-mp-card="g2-metrika-goals-primary"][data-g2-mp-product="${CSS.escape(productId)}"]` : "#g2-metrika-company-goals > summary")
    : target.companyDemand ? "[data-company-demand-new]"
    : target.comparison === "company" ? "[data-g1bp-company]"
    : target.comparison === "product" ? `[data-g1bp-product-v543][data-project-comparison-product="${CSS.escape(productId)}"]` : "";
  if (target.kind === "gate1-unit") {
    const itemIndex = ensureUnitV130().items.findIndex(item => item.product_id === productId);
    if (itemIndex < 0) return;
    target = { ...target, itemIndex };
  }
  g3ProductJourneyPrepareSource(target);
  guruInvalidateGateViewCache();
  guruNavigateToGate(target.gateId);
  const reveal = (attempt = 0) => {
    if (state !== workspace || activeGateId !== target.gateId || productId && g4ProductPickSelected(state)?.id !== productId) return;
    const node = target.kind === "gate1-unit"
      ? document.querySelector(`[data-uv130-item="${target.itemIndex}"][data-uv130-step="${CSS.escape(target.step)}"][data-uv130-field="${CSS.escape(target.field)}"]`) ||
        document.querySelector(`iframe[data-unit-calculator-product="${CSS.escape(productId)}"]`)
      : selector ? document.querySelector(selector) : g3ProductJourneyFindSource(target);
    if (!node) {
      if (attempt < 24) setTimeout(() => reveal(attempt + 1), 50);
      return;
    }
    if (target.serviceId) g2ServiceBlockRevealCompanyTarget(node);
    else if (target.comparison) {
      const toggle = node.querySelector(":scope > button[aria-expanded]");
      if (toggle?.getAttribute("aria-expanded") === "false") toggle.click();
      g3ProductJourneyRevealSource(node.querySelector("input[data-g1bp-domain-v543]") || toggle || node);
    } else {
      if (node.matches("iframe")) node.tabIndex = -1;
      g3ProductJourneyRevealSource(node);
    }
  };
  reveal();
}

document.addEventListener("click", event => {
  const stageLink = event.target.closest?.("[data-g4-smm-company-stage-link]");
  if (stageLink && !event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey) {
    const stage = document.getElementById(stageLink.hash.slice(1));
    if (!g4MessageActiveContext(stage)) return;
    event.preventDefault();
    g3ProductJourneyRevealSource(stage);
    return;
  }
  const button = event.target.closest?.("[data-g4-message-action], [data-g4-message-source]");
  if (!button) return;
  const owner = g4MessageActiveContext(button);
  if (!owner) return;
  const { root, scope, product } = owner;
  if (button.dataset.g4MessageSource) {
    g4MessageOpenSource(JSON.parse(button.dataset.g4MessageSource), product, button);
    return;
  }
  const model = g4MessageModel(scope, product);
  const action = button.dataset.g4MessageAction;
  if (action === "generate") {
    void g4MessageRunGeneration(model);
    return;
  }
  if (action === "audit") {
    void g4MessageRunAudit(model);
    return;
  }
  const editHost = root.querySelector("[data-g4-message-edit-host]");
  const preview = root.querySelector("[data-g4-message-preview]");
  const cancel = action === "cancel";
  const approval = action === "approve";
  if (approval && g4MessageDecisionGap(model)) return;
  preview.hidden = !cancel;
  editHost.hidden = cancel;
  editHost.innerHTML = cancel ? "" : approval ? g4MessageReviewHtml(model) : g4MessageEditorHtml(model);
  if (approval) {
    g4MessageReviews.set(editHost.firstElementChild, {
      workspace: state, basis: g4MessageReviewBasis(model), stageMessages: g4MessageChoices(model.record)
    });
  }
  (cancel ? preview.querySelector("[data-g4-message-action]") : editHost.querySelector("textarea, input"))?.focus({ preventScroll: true });
});

document.addEventListener("submit", event => {
  const form = event.target.closest?.("[data-g4-message-editor], [data-g4-message-review]");
  if (!form) return;
  event.preventDefault();
  const owner = g4MessageActiveContext(form);
  if (!owner) return;
  const { root, scope, product } = owner;
  const context = g4MessageContext(scope, product);
  const record = g4MessageRecord(context);
  const model = g4MessageModel(scope, product);
  if (form.hasAttribute("data-g4-message-review")) {
    const reviewed = g4MessageReviews.get(form);
    if (reviewed?.workspace !== state || !form.checkValidity()) return;
    const basis = g4MessageReviewBasis(model);
    if (JSON.stringify(reviewed.basis) !== JSON.stringify(basis) ||
        JSON.stringify(reviewed.stageMessages) !== JSON.stringify(g4MessageChoices(record)) ||
        g4MessageDecisionGap(model)) {
      g4MessageRefresh(root, model);
      return;
    }
    const at = new Date().toISOString();
    const previous = [...g4MessageChoices(record), ...g4MessageStoredVersions(record)];
    const approved = { lines: basis.lines, evidence: basis.evidence, contextVersionsV1: basis.contextVersionsV1,
      reviewBindingV1: basis.reviewBindingV1, at,
      stageMessages: reviewed.stageMessages.map(line => {
        const value = g4MessageChoiceWithoutRef(line);
        const match = previous.find(saved => JSON.stringify(g4MessageChoiceWithoutRef(saved)) === JSON.stringify(value));
        return { ...value, messageRefV1: match?.messageRefV1 || g4MessageStageRef(context, value) };
      }) };
    const history = [...(record.history || []), ...(record.approved ? [record.approved] : [])];
    if (g4MessageWrite(context, { ...record, approved, history })) {
      g4MessageSyncChoices(root, context, g4MessageChoices(record), g4MessageRecord(context));
      g4MessageRefresh(root, g4MessageModel(scope, product));
    }
    return;
  }
  g4MessageAutosaveDraft(form, model);
  g4MessageRefresh(root, g4MessageModel(scope, product));
});

function g4MessageAutosaveDraft(form, model) {
  const draft = { lines: Array.from({ length: 4 }, (_, index) => {
    const text = form.elements["message" + index].value.trim();
    return { text, source: text ? form.elements["source" + index].value : "" };
  }) };
  draft.evidence = g4MessageReviewEvidence(draft.lines, model.facts);
  if (model.binding) draft.sourceChoiceV1 = { ...model.binding };
  g4MessageWrite(model.context, { ...model.record, draft });
}

document.addEventListener("input", (event) => {
  const form = event.target.closest?.("[data-g4-message-editor]");
  if (!form || event.isComposing) return;
  const owner = g4MessageActiveContext(form);
  if (owner) g4MessageAutosaveDraft(form, g4MessageModel(owner.scope, owner.product));
});

function g4MessageAuditKey({ projectId, scope, productId }) {
  return JSON.stringify([projectId, scope, productId]);
}
function g4MessageAuditUi(context) {
  return g4MessageAuditPending.get(g4MessageAuditKey(context)) || {};
}
function g4MessageUpdateAudit(context) {
  if (activeGateId !== "gate-4" || activeProjectId !== context.projectId) return;
  const product = context.scope === "product" ? g4ProductPickSelected(state) : null;
  if ((product?.id || "") !== context.productId) return;
  const root = document.querySelector(`[data-g4-message-scope="${context.scope}"]`);
  const panel = root?.querySelector('[data-g4-message-lazy="review"][open]');
  const body = panel?.querySelector(":scope > .g2u-guide-content");
  if (!body) return;
  const focused = body.contains(document.activeElement);
  const opened = [...body.querySelectorAll("details[open][data-ui-keeper-key]")].map(node => node.dataset.uiKeeperKey);
  const model = g4MessageModel(context.scope, product);
  body.innerHTML = g4MessageCriteriaHtml(model);
  guruApplyDisclosureStateV512(body);
  for (const detail of body.querySelectorAll("details[data-g4-message-lazy]")) {
    if (opened.includes(detail.dataset.uiKeeperKey)) detail.open = true;
    if (detail.open) g4MessageMountDisclosure(detail, model);
  }
  if (focused) (body.querySelector("[data-gpt-request-cancel]") || body.querySelector('[data-g4-message-action="audit"]'))?.focus({ preventScroll: true });
}
async function g4MessageRunAudit(model) {
  const input = g4MessageAuditInput(model);
  const key = g4MessageAuditKey(input);
  if (g4MessageAuditUi(model.context).busy) return;
  if (!input.questions.some(question => question.sources.some(source => source.text))) {
    g4MessageAuditPending.set(key, { error: "В источниках Gate 0–2 ещё нет сведений для ИИ-сверки." });
    g4MessageUpdateAudit(model.context);
    return;
  }
  if (!window.confirm("Запустить один запрос ИИ для сверки десяти вопросов? Используется лимит Codex. Запрос может расходовать средства, если в вашем контуре включена платная тарификация.")) return;
  const workspace = state;
  const request = { busy: true, job: "" };
  g4MessageAuditPending.set(key, request);
  g4MessageUpdateAudit(model.context);
  try {
    const result = await guruGptRequest({ mode: "gate0_improve", domain: "marketing_audit", consent: true, project: input,
      request_scope: [input.projectId, "gate-4", "marketing_audit", input.productId].join("|") },
      { onStart: entry => { request.job = entry.job; g4MessageUpdateAudit(model.context); } });
    const rows = g4MessageAuditValidate(input, result);
    if (state !== workspace || activeProjectId !== input.projectId ||
        (input.scope === "product" && !guruV194Product(input.productId, workspace))) {
      request.error = "Контекст изменился во время сверки. Результат не сохранён. Откройте исходный блок и повторите сверку.";
      return;
    }
    const current = g4MessageRecord(input);
    const previous = new Map((current?.auditV8?.rows || []).map(row => [row.question_id, row]));
    const merged = rows.map(row => {
      const existing = previous.get(row.question_id);
      return existing?.source_version === row.source_version ? existing : row;
    });
    if (JSON.stringify(merged) !== JSON.stringify(current?.auditV8?.rows))
      g4MessageWrite(input, { ...current, auditV8: { rows: merged, at: new Date().toISOString() } });
  } catch (error) {
    request.error = error.name === "AbortError" ? "Сверка отменена." : error.message || "Сверка не завершена.";
  } finally {
    request.busy = false;
    request.job = "";
    if (!request.error) g4MessageAuditPending.delete(key);
    g4MessageUpdateAudit(model.context);
    g4MessageUpdateGeneration(model.context, true);
  }
}
function g4MessageAutomaticSummary(model) {
  const saved = model.record?.generatedV1;
  const result = saved?.contextVersion === 3 ? saved.stages : null;
  const current = result && Object.values(result).flatMap(rows => rows).some(line => !g4MessageLineStale(line, model));
  const notice = model.bindings?.length ? current ? "Рекомендации и использованные источники показаны по этапам." :
    "GURU определит источники и предложит формулировку для каждого этапа." :
    "Для генерации нужен актуальный оффер с доступными связями в стратегической основе.";
  return `<section aria-label="Источники сообщения"><strong>Источники сообщения</strong>
    <p class="g4-message-muted">${notice} ${!model.bindings?.length ? g4MessageSourceButton(model.facts?.offer) : ""}</p>
    ${result ? `<div class="ui-actions">${G4_MESSAGE_STAGES.map(stage =>
      `<a href="#g4-${model.context.scope}-message-${stage.id}" data-g4-smm-company-stage-link>${escapeHtml(stage.title)}</a>`).join("")}</div>` : ""}</section>`;
}

function g4MessageGenerationPanel(model) {
  const request = g4MessageCopyPending.get(g4MessageAuditKey(model.context));
  const label = model.record?.generatedV1 ? "Обновить варианты с ИИ" : "Сгенерировать варианты с ИИ";
  return `${g4MessageAutomaticSummary(model)}<div class="ui-actions">
      <button type="button" class="btn secondary" data-g4-message-action="generate"${request?.busy || !model.bindings?.length ? " disabled" : ""}>${label}</button>
      ${request?.job ? `<button type="button" class="btn secondary" data-gpt-request-cancel="${escapeAttr(request.job)}">Отменить генерацию</button>` : ""}
    </div>
    ${request?.busy ? '<p class="g4-message-muted" role="status">ИИ сравнивает источники и готовит варианты для трёх этапов…</p>' : ""}
    ${request?.error ? `<p role="alert">${escapeHtml(request.error)}</p>` : ""}
    ${request?.unchanged ? '<p class="g4-message-muted" role="status">Источники прежние. Используются сохранённые рекомендации.</p>' : ""}
    ${request?.done ? '<p class="g4-message-muted" role="status">Варианты готовы.</p>' : ""}`;
}

function g4MessageUpdateGeneration(context, patchCards = false, previous = []) {
  if (activeGateId !== "gate-4" || activeProjectId !== context.projectId) return;
  const product = context.scope === "product" ? g4ProductPickSelected(state) : null;
  if ((product?.id || "") !== context.productId) return;
  const root = document.querySelector(`[data-g4-message-scope="${context.scope}"]`);
  const panel = root?.querySelector("[data-g4-message-generation]");
  if (!panel) return;
  const focused = panel.contains(document.activeElement);
  const model = g4MessageModel(context.scope, product);
  panel.innerHTML = g4MessageGenerationPanel(model);
  if (focused) panel.querySelector("button:not(:disabled)")?.focus({ preventScroll: true });
  if (!patchCards) return;
  const analysis = root.querySelector("[data-message-analysis-chain]");
  if (analysis) analysis.innerHTML = g4MessageLogicChainHtml(model);
  for (const stage of root.querySelectorAll("[data-g4-message-stage]")) {
    const definition = G4_MESSAGE_STAGES.find(item => item.id === stage.dataset.g4MessageStage);
    const chosen = model.record?.stagesV8?.[definition.id];
    const reveal = chosen?.automaticV3 && !stage.querySelector("[data-stage-form]");
    const index = reveal ? chosen.selected : Number(stage.dataset.activeCard);
    g4MessagePatchStage(stage, model, definition, index, { updateReview: false });
  }
  g4MessagePatchStatus(root, model);
  g4MessageSyncChoices(root, context, previous, model.record);
}

async function g4MessageRunGeneration(model) {
  const { bindings, input } = g4MessageAutoInput(model);
  const key = g4MessageAuditKey(input);
  if (g4MessageCopyPending.get(key)?.busy) return;
  if (!bindings.size) {
    g4MessageCopyPending.set(key, { error: "Нужен актуальный оффер. Проверьте связи и заполненность источников в стратегической основе." });
    g4MessageUpdateGeneration(model.context);
    return;
  }
  const inputVersion = g4MessageCopyVersion(input);
  if (model.record?.generatedV1?.inputVersion === inputVersion) {
    g4MessageCopyPending.set(key, { unchanged: true });
    g4MessageUpdateGeneration(model.context);
    return;
  }
  if (!window.confirm("Передать источники GURU для выбора связок и подготовки девяти вариантов? Один запрос использует лимит Codex и может расходовать средства при включённой платной тарификации.")) return;
  const workspace = state;
  const request = { busy: true, job: "" };
  let previous = [];
  g4MessageCopyPending.set(key, request);
  g4MessageUpdateGeneration(model.context);
  try {
    const result = await guruGptRequest({ mode: "gate0_improve", domain: "message_copy", consent: true, force_refresh: true, project: input,
      request_scope: [input.projectId, "gate-4", "message_copy", input.productId].join("|") },
      { onStart: entry => { request.job = entry.job; g4MessageUpdateGeneration(model.context); } });
    const product = input.scope === "product" ? guruV194Product(input.productId, workspace) : null;
    if (state !== workspace || activeProjectId !== input.projectId || input.scope === "product" && !product)
      throw Error("Контекст проекта изменился. Варианты сохранены в прежней редакции.");
    const live = g4MessageModel(input.scope, product);
    if (JSON.stringify(input) !== JSON.stringify(g4MessageAutoInput(live).input))
      throw Error("Источники или выводы сверки изменились во время генерации. Запустите её повторно.");
    if (result?.message_copy !== 1 || result.stages?.length !== G4_MESSAGE_STAGES.length)
      throw Error("ИИ не вернул решения для трёх этапов.");
    const record = live.record || {};
    const root = document.querySelector(`[data-g4-message-scope="${input.scope}"]`);
    const owner = g4MessageActiveContext(root);
    const openVariants = owner && (owner.product?.id || "") === input.productId
      ? Array.from(root.querySelectorAll("[data-stage-form]"), form => g4MessageVariantForms.get(form)) : [];
    const protectedRefs = new Set([
      ...openVariants,
      ...Object.values(record.generatedV1?.stages || {}).flat(),
      ...Object.values(record.stagesV8 || {}).flatMap(stage => stage.variants || []),
      ...g4MessageChoices(record),
      ...g4MessageStoredVersions(record),
    ].map(line => line?.copyRequestRefV1));
    const copyRequestsV1 = Object.fromEntries(Object.entries(record.copyRequestsV1 || {}).filter(([id]) => protectedRefs.has(id)));
    previous = g4MessageChoices(record);
    const stages = {}, stagesV8 = { ...record.stagesV8 }, texts = new Set();
    for (const [index, stage] of G4_MESSAGE_STAGES.entries()) {
      const outcome = result.stages[index];
      const candidate = bindings.get(outcome?.candidateId);
      const trace = outcome?.sourceTrace;
      if (outcome?.stage !== stage.id || !candidate || !Array.isArray(trace) || trace.length !== candidate.input.facts.length ||
          trace.some((fact, i) => Object.keys(candidate.input.facts[i]).some(key => fact?.[key] !== candidate.input.facts[i][key])))
        throw Error("Сервер не подтвердил источники выбранной связки.");
      const reasonIds = outcome.source_ids;
      if (typeof outcome.reason !== "string" || !outcome.reason.trim() || outcome.reason.length > 420 ||
          !Array.isArray(reasonIds) || reasonIds.length > 8 || new Set(reasonIds).size !== reasonIds.length ||
          !reasonIds.every(id => trace.some(fact => fact.id === id)) ||
          !Object.keys(candidate.input.binding).every(id => reasonIds.includes(id)))
        throw Error("Обоснование не связано с проверенными источниками.");
      const checked = g4MessageCopyValidate(candidate.input, { ...outcome, message_copy: 1 }, candidate.facts, inputVersion, [stage]);
      const sourceBindingV1 = g4MessageBindingSnapshot({ binding: candidate.binding, facts: candidate.facts });
      const ref = inputVersion + ":" + outcome.candidateId;
      copyRequestsV1[ref] = { facts: trace, targets: Object.fromEntries(trace.map(fact =>
        [fact.id, g4MessageEvidence(candidate.facts[fact.id])?.target])) };
      const need = checked.analysis.find(step => step.id === "need");
      stages[stage.id] = checked.stages[stage.id].map(line => {
        const text = line.text.toLocaleLowerCase("ru").match(/[\p{L}\p{N}]+/gu).join(" ");
        if (texts.has(text)) throw Error("ИИ повторил вариант между этапами.");
        texts.add(text);
        const used = new Set([...line.sources, ...reasonIds, ...need.source_ids, ...line.basisSteps.flatMap(step => step.source_ids)]);
        const sourceVersionsV1 = Object.fromEntries(trace.filter(fact => used.has(fact.id)).map(fact => [fact.id, fact.revision]));
        return { ...line, stage: stage.id, sourceBindingV1, copyRequestRefV1: ref, sourceVersionsV1,
          decisionV3: { reason: outcome.reason.trim(), sourceIds: reasonIds,
            need: need.conclusion, needSourceIds: need.source_ids } };
      });
      const saved = stagesV8[stage.id];
      if (!saved && !previous.some(line => line.stage === stage.id)) {
        const variants = [...(saved?.variants || [null, null, null])];
        variants[0] = stages[stage.id][0];
        stagesV8[stage.id] = { ...saved, selected: 0, automaticV3: true, variants };
      }
    }
    const generatedV1 = { contextVersion: 3, inputVersion, stages, at: new Date().toISOString() };
    if (!g4MessageWrite(input, { ...record, generatedV1, copyRequestsV1, stagesV8 }))
      throw Error("Варианты не удалось сохранить.");
    request.done = true;
  } catch (error) {
    request.error = error.name === "AbortError" ? "Генерация отменена." : error.message || "Генерация не завершена.";
  } finally {
    request.busy = false;
    request.job = "";
    g4MessageUpdateGeneration(model.context, request.done, previous);
  }
}

function g4MessageCloseVariantEditor(stage) {
  const host = stage.querySelector("[data-stage-edit-host]");
  host.hidden = true;
  host.replaceChildren();
}
function g4MessageActivate(stage, index) {
  const next = Math.max(0, Math.min(2, index));
  if (next === Number(stage.dataset.activeCard)) return false;
  const flow = stage.querySelector("[data-stage-flow]");
  if (flow.contains(document.activeElement) && document.activeElement !== flow) flow.focus({ preventScroll: true });
  stage.dataset.activeCard = String(next);
  g4MessageCloseVariantEditor(stage);
  for (const card of flow.querySelectorAll("[data-stage-card]")) {
    const offset = Number(card.dataset.stageCard) - next;
    card.inert = offset !== 0;
    card.setAttribute("aria-hidden", String(offset !== 0));
    card.style.setProperty("--offset", offset);
    card.style.setProperty("--distance", Math.abs(offset));
    card.style.zIndex = 3 - Math.abs(offset);
  }
  flow.toggleAttribute("data-at-start", next === 0);
  flow.toggleAttribute("data-at-end", next === 2);
  for (const arrow of stage.querySelectorAll("[data-stage-move]")) {
    const disabled = Number(arrow.dataset.stageMove) < 0 ? next === 0 : next === 2;
    if (disabled && arrow === document.activeElement) flow.focus({ preventScroll: true });
    arrow.disabled = disabled;
  }
  for (const dot of stage.querySelectorAll("[data-stage-go]"))
    dot.setAttribute("aria-pressed", String(Number(dot.dataset.stageGo) === next));
  stage.querySelector("[data-stage-count]").textContent = `0${next + 1} / 03`;
  return true;
}
function g4MessageVariantEditor(stage, model, line, index) {
  const host = stage.querySelector("[data-stage-edit-host]");
  for (const sibling of stage.closest(".g4-message").querySelectorAll("[data-g4-message-stage]")) g4MessageCloseVariantEditor(sibling);
  const automatic = line.decisionV3;
  const draftKey = stage.dataset.g4MessageStage + ":" + index;
  const draft = model.record?.variantDraftsV1?.[draftKey];
  const base = JSON.stringify([line.text, line.source, line.messageRefV1 || ""]);
  const editor = draft?.base === base ? draft : line;
  const sources = g4MessageFactsForBinding(model, line.sourceBindingV1) || model.facts;
  host.innerHTML = `<form class="g4-message-variant-editor" data-stage-form="${index}">
    <label>Текст варианта<textarea name="message" maxlength="240" required rows="3" class="passport-v116-input">${escapeHtml(editor.text)}</textarea></label>
    ${automatic ? `<input type="hidden" name="source" value="${escapeAttr(line.source)}">` :
      `<label>Источник<select name="source" class="passport-v116-input"><option value="">Нет подтверждения</option>
      ${Object.entries(sources).filter(([, fact]) => fact.value && !fact.items).map(([id, fact]) =>
        `<option value="${escapeAttr(id)}"${id === editor.source ? " selected" : ""}>${escapeHtml(fact.label)}</option>`).join("")}</select></label>`}
    <div class="ui-actions"><button type="submit" class="btn">Применить вариант</button><button type="button" class="btn secondary" data-stage-cancel>Закрыть</button>
    <small data-stage-length>${editor.text.length} / 240</small></div>
    ${g4MessageBasisHtml(line, model)}</form>`;
  host.firstElementChild.dataset.stageDraftBase = base;
  host.hidden = false;
  if (line.versions) g4MessageVariantForms.set(host.firstElementChild, line);
  host.querySelector("textarea").focus({ preventScroll: true });
}
function g4MessageWriteVariant(model, stage, index, line, select) {
  const record = model.record || {};
  const saved = record.stagesV8?.[stage.id] || {};
  const variants = [...(saved.variants || [null, null, null])];
  if (!select && JSON.stringify(line) === JSON.stringify(variants[index])) return false;
  const binding = line.sourceBindingV1 || (select && saved.selected === index ? null : g4MessageBindingSnapshot(model));
  variants[index] = binding && !line.sourceBindingV1 ? { ...line, sourceBindingV1: binding,
    sourceVersionsV1: g4MessageContextVersions(model.facts, [...new Set([line.source, "action", "positioning", "goal"].filter(id => model.facts[id]?.value))]) } : line;
  const selected = select ? (saved.selected === index ? null : index) : saved.selected ?? null;
  const next = { ...saved, variants, selected, automaticV3: false,
    ...(select ? { selectionClearedV1: selected === null } : {}) };
  return g4MessageWrite(model.context, { ...record, stagesV8: { ...record.stagesV8, [stage.id]: next } });
}
function g4MessagePatchStage(stage, model, definition, index, { updateReview = true } = {}) {
  const stageState = g4MessageStageStateForRecord(model.record, definition.id);
  const selected = stageState.selected?.index;
  const variants = g4MessageStageVariants(model, definition);
  stage.querySelector("[data-stage-choice]").textContent = Number.isInteger(selected) ? "Выбран №" + (selected + 1) :
    stageState.line ? "Используется сохранённое сообщение" : "Не выбран";
  for (const card of stage.querySelectorAll("[data-stage-card]")) {
    const number = Number(card.dataset.stageCard);
    const picked = selected === number;
    const line = variants[number];
    const stale = g4MessageLineStale(line, model);
    const button = card.querySelector("[data-stage-select]");
    button.setAttribute("aria-pressed", String(picked));
    button.textContent = picked ? "Снять выбор" : "Выбрать";
    button.disabled = !line.text || (stale && !picked);
    card.toggleAttribute("data-picked", picked);
    card.querySelector("[data-stage-card-status]").textContent = stale ? "Источник изменился" : picked ? "Выбран для этапа" : "Вариант";
    card.querySelector("[data-stage-text]").textContent = line.text ? g4MessageExcerpt(line.text, G4_MESSAGE_COPY_MAX) : "Формулировка пока не задана";
    card.querySelector("[data-stage-source]").textContent = model.facts[line.source]?.label || "";
    card.querySelector("[data-stage-suggestion]").hidden = !g4MessageStageSuggestion(model, definition, number);
  }
  const root = stage.closest(".g4-message");
  const choices = g4MessageChoices(model.record);
  stage.querySelector("[data-stage-published]").innerHTML = g4MessagePublishedStageHtml(model, definition.id, stageState);
  g4MessagePatchStatus(root, model);
  if (updateReview) {
    const analysis = root.querySelector("[data-message-analysis-chain]");
    if (analysis) analysis.innerHTML = g4MessageLogicChainHtml(model);
    g4MessageUpdateAudit(model.context);
  }
  root.querySelector("[data-message-variant-count]").textContent = `Выбрано ${choices.length} из 3`;
  const approve = root.querySelector('[data-g4-message-action="approve"]');
  if (approve && (model.record?.draft || model.record?.generatedV1?.contextVersion === 3)) {
    const gap = g4MessageDecisionGap(model);
    approve.hidden = Boolean(model.record.approved?.contextVersionsV1 && g4MessageApprovalMatches(model.record, choices)) &&
      !model.changes.length && JSON.stringify(model.record.approved?.lines) === JSON.stringify(g4MessageReviewBasis(model).lines);
    approve.disabled = Boolean(gap);
    const note = root.querySelector("[data-message-approval-gap]");
    note.innerHTML = g4MessageDecisionIssueHtml(model);
    note.hidden = !gap || approve.hidden;
  }
  g4MessageActivate(stage, index);
}
document.addEventListener("click", event => {
  const control = event.target.closest?.("[data-stage-move], [data-stage-go], [data-stage-edit], [data-stage-suggestion], [data-stage-cancel], [data-stage-select]");
  if (!control) return;
  const stage = control.closest("[data-g4-message-stage]");
  if (!stage) return;
  const index = Number(stage.dataset.activeCard);
  if (control.hasAttribute("data-stage-move")) {
    g4MessageActivate(stage, index + Number(control.dataset.stageMove));
    return;
  }
  if (control.hasAttribute("data-stage-go")) {
    g4MessageActivate(stage, Number(control.dataset.stageGo));
    return;
  }
  if (control.hasAttribute("data-stage-cancel")) {
    g4MessageCloseVariantEditor(stage);
    stage.querySelector("[data-stage-flow]").focus({ preventScroll: true });
    return;
  }
  const owner = g4MessageActiveContext(stage);
  if (!owner || Number(control.closest("[data-stage-card]")?.dataset.stageCard) !== index) return;
  const model = g4MessageModel(owner.scope, owner.product);
  const definition = G4_MESSAGE_STAGES.find(item => item.id === stage.dataset.g4MessageStage);
  const line = g4MessageStageVariants(model, definition)[index];
  if (control.hasAttribute("data-stage-edit")) {
    g4MessageVariantEditor(stage, model, line, index);
  } else if (control.hasAttribute("data-stage-suggestion")) {
    const suggestion = g4MessageStageSuggestion(model, definition, index);
    if (suggestion) g4MessageVariantEditor(stage, model, suggestion, index);
  } else if (line.text && (!g4MessageLineStale(line, model) ||
      model.record?.stagesV8?.[definition.id]?.selected === index) && g4MessageWriteVariant(model, definition, index, line, true)) {
    const next = g4MessageModel(owner.scope, owner.product);
    g4MessagePatchStage(stage, next, definition, index);
    g4MessageSyncChoices(owner.root, next.context, g4MessageChoices(model.record), next.record);
  }
});
document.addEventListener("submit", event => {
  const form = event.target.closest?.("[data-stage-form]");
  if (!form) return;
  event.preventDefault();
  const stage = form.closest("[data-g4-message-stage]");
  const owner = g4MessageActiveContext(stage);
  const index = Number(form.dataset.stageForm);
  const text = form.elements.message.value.trim();
  if (!owner || index !== Number(stage.dataset.activeCard) || !text || text.length > 240) return;
  const model = g4MessageModel(owner.scope, owner.product);
  const definition = G4_MESSAGE_STAGES.find(item => item.id === stage.dataset.g4MessageStage);
  const source = form.elements.source.value;
  const provenance = g4MessageVariantForms.get(form);
  const line = provenance?.source === source ? { ...provenance, text,
    ...(provenance.decisionV3 && provenance.text !== text ? { editedV3: true } : {}) } :
    { text, source: Object.hasOwn(model.facts, source) ? source : "" };
  if (g4MessageWriteVariant(model, definition, index, line, false)) {
    const next = g4MessageModel(owner.scope, owner.product);
    g4MessagePatchStage(stage, next, definition, index);
    g4MessageSyncChoices(owner.root, next.context, g4MessageChoices(model.record), next.record);
  }
  g4MessageCloseVariantEditor(stage);
  stage.querySelector("[data-stage-flow]").focus({ preventScroll: true });
});
document.addEventListener("input", event => {
  const form = event.target.closest?.("[data-stage-form]");
  if (!form || event.isComposing) return;
  const stage = form.closest("[data-g4-message-stage]");
  const owner = g4MessageActiveContext(stage);
  if (!owner || form.dataset.stageForm !== stage.dataset.activeCard) return;
  const text = form.elements.message.value;
  form.querySelector("[data-stage-length]").textContent = `${text.length} / 240`;
  const context = g4MessageContext(owner.scope, owner.product);
  const record = g4MessageRecord(context);
  const key = stage.dataset.g4MessageStage + ":" + form.dataset.stageForm;
  const draft = { base:form.dataset.stageDraftBase, text, source:form.elements.source.value };
  g4MessageWrite(context, { ...record, variantDraftsV1: { ...record?.variantDraftsV1, [key]:draft } });
});
document.addEventListener("keydown", event => {
  if (!event.target.matches?.("[data-stage-flow]")) return;
  const stage = event.target.closest("[data-g4-message-stage]");
  const index = Number(stage.dataset.activeCard);
  const next = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: 2 }[event.key];
  if (next === undefined) return;
  event.preventDefault();
  g4MessageActivate(stage, next);
});
document.addEventListener("wheel", event => {
  const flow = event.target.closest?.("[data-stage-flow]");
  if (!flow || event.target.closest("button, input, textarea, select")) return;
  const horizontal = Math.abs(event.deltaX) > Math.abs(event.deltaY) * 1.1 && Math.abs(event.deltaX) > 5;
  if (!horizontal && !(event.shiftKey && Math.abs(event.deltaY) > 5)) return;
  event.preventDefault();
  const prior = g4MessageFlows.get(flow) || {};
  const now = performance.now();
  if (now - (prior.wheel || -Infinity) < 320) return;
  g4MessageFlows.set(flow, { ...prior, wheel: now });
  const stage = flow.closest("[data-g4-message-stage]");
  g4MessageActivate(stage, Number(stage.dataset.activeCard) + Math.sign(horizontal ? event.deltaX : event.deltaY));
}, { passive: false });
document.addEventListener("pointerdown", event => {
  const flow = event.target.closest?.("[data-stage-flow]");
  if (!flow || event.button !== 0 || event.target.closest("button, input, textarea, select")) return;
  g4MessageFlows.set(flow, { ...g4MessageFlows.get(flow), drag: { x: event.clientX, y: event.clientY, id: event.pointerId } });
  if (event.isTrusted) flow.setPointerCapture(event.pointerId);
});
for (const type of ["pointerup", "pointercancel"]) document.addEventListener(type, event => {
  const flow = event.target.closest?.("[data-stage-flow]");
  const previous = flow && g4MessageFlows.get(flow);
  const drag = previous?.drag;
  if (!drag || drag.id !== event.pointerId) return;
  delete previous.drag;
  if (type === "pointercancel") return;
  const dx = event.clientX - drag.x;
  if (Math.abs(dx) < 42 || Math.abs(dx) < 1.15 * Math.abs(event.clientY - drag.y)) return;
  const stage = flow.closest("[data-g4-message-stage]");
  g4MessageActivate(stage, Number(stage.dataset.activeCard) + (dx < 0 ? 1 : -1));
});

/* Gate 3 · Поисковая реклама компании (Яндекс Директ · Поиск).

   Повторяет структуру продуктового процесса «Яндекс Директ / Поиск»:
   источники Gate 0–2 → группы объявлений (фразы, прогноз, минус-фразы,
   объявления, уточнения, быстрые ссылки) → запуск → оценка по данным Gate 4.

   Без дублирования: кампания компании — это существующая запись реализации
   строки «Поисковая реклама» (gate4.implementations, mapInstanceId
   g4:company:promotion:paidSearch). Её канал, название, посадочная, бюджет и
   статус остаются единственным источником. Здесь хранится только сборка
   групп и запуска: implementation.searchBuildV1. Продуктовые
   gate4SearchBuild, чек-листы и фразы не читаются на запись и не меняются.
   Фразы берутся из подтверждённого фундамента ключевых слов компании, факт —
   из снимков Gate 4 выбранной кампании компании. */

const G4CS_LIMITS = Object.freeze({ title: 56, text: 81, callout: 25, calloutTotal: 66, calloutMin: 4,
  calloutMax: 20, sitelinkTitle: 30, sitelinkDesc: 60, sitelinkMax: 8, adMax: 3, groupPhraseMax: 200 });
const G4CS_UTM = "utm_source=yandex&utm_medium=cpc&utm_campaign={campaign_id}&utm_content={ad_id}&utm_term={keyword}";
const G4CS_WEEKLY_CONVERSIONS = 10;

function g4csImplementation(workspace = state) {
  return typeof g4CompanyPromotionPaidImplementation === "function"
    ? g4CompanyPromotionPaidImplementation("paidSearch", workspace) || null : null;
}

function g4csBuild(implementation, create = false) {
  if (!implementation) return null;
  const current = implementation.searchBuildV1;
  if (!current || typeof current !== "object") {
    if (!create) return null;
    implementation.searchBuildV1 = { version: 1, groups: [], settings: {}, checklist: {} };
  }
  const build = implementation.searchBuildV1;
  if (create) {
    if (!Array.isArray(build.groups)) build.groups = [];
    if (!build.settings || typeof build.settings !== "object") build.settings = {};
    if (!build.checklist || typeof build.checklist !== "object") build.checklist = {};
  }
  return build;
}

function g4csGroups(build) {
  return Array.isArray(build?.groups) ? build.groups.filter(group => group && typeof group === "object") : [];
}

function g4csText(value) {
  return String(value ?? "").trim();
}

function g4csNumber(value) {
  const text = String(value ?? "").replace(/ /g, "").replace(/\s+/g, "").replace(",", ".").replace(/(?:₽|руб\.?)$/i, "");
  if (!text) return null;
  const parsed = Number(text);
  return Number.isFinite(parsed) && parsed >= 0 ? parsed : null;
}

function g4csFormat(value, digits = 0, unit = "") {
  if (value === null || value === undefined || !Number.isFinite(value)) return "—";
  return `${value.toLocaleString("ru-RU", { maximumFractionDigits: digits, minimumFractionDigits: 0 })}${unit ? ` ${unit}` : ""}`;
}

function g4csNormalize(value) {
  return typeof guruV247KeywordNormalize === "function"
    ? guruV247KeywordNormalize(value) : g4csText(value).toLocaleLowerCase("ru-RU").replace(/\s+/g, " ");
}

function g4csLines(value) {
  return String(value || "").split(/\n+/).map(g4csText).filter(Boolean);
}

// Gate 1 · подтверждённые запросы компании (тот же фундамент, что в Gate 0/1).
function g4csCompanyKeywords(workspace = state) {
  const record = typeof guruCompanyKeywordFoundationRecordV351 === "function"
    ? guruCompanyKeywordFoundationRecordV351(workspace, false) : null;
  const seen = new Set();
  return (Array.isArray(record?.keywords) ? record.keywords : []).flatMap(keyword => {
    const entry = guruV247KeywordEntry(keyword);
    const value = guruV247KeywordText(entry);
    const key = g4csNormalize(value);
    if (!key || entry.status !== "confirmed" || seen.has(key)) return [];
    seen.add(key);
    return [{ key, value }];
  });
}

function g4csGroupPhrases(group) {
  const seen = new Set();
  return [...(Array.isArray(group?.phrases) ? group.phrases : []), ...g4csLines(group?.manualPhrases)]
    .map(g4csText).filter(value => {
      const key = g4csNormalize(value);
      if (!key || seen.has(key)) return false;
      seen.add(key);
      return true;
    });
}

// Фраза остаётся за группой выше в списке, как в продуктовом Поиске.
function g4csPhraseOwners(build) {
  const owners = new Map();
  const duplicates = [];
  g4csGroups(build).forEach(group => g4csGroupPhrases(group).forEach(value => {
    const key = g4csNormalize(value);
    if (owners.has(key)) duplicates.push({ key, value, groupId: group.id, ownerId: owners.get(key) });
    else owners.set(key, group.id);
  }));
  return { owners, duplicates };
}

// Только чтение: фразы продуктовых поисковых групп для предупреждения о пересечении.
function g4csProductPhrases(workspace = state) {
  const result = new Map();
  Object.values(workspace?.gate4SearchBuild || {}).forEach(build => {
    (Array.isArray(build?.groupRows) ? build.groupRows : []).forEach(row => {
      (Array.isArray(row?.demandRows) ? row.demandRows : []).forEach(item => {
        const value = g4csText(item?.kw);
        const key = g4csNormalize(value);
        if (key && !result.has(key)) result.set(key, value);
      });
    });
  });
  return result;
}

function g4csLanding(implementation, group = null, workspace = state) {
  const own = g4csText(group?.landing);
  if (own) return own;
  const ref = implementation?.pageRefV1;
  const linked = ref && typeof megaPlatformPageRefUrl === "function" ? megaPlatformPageRefUrl(ref, workspace) : "";
  if (linked) return linked;
  if (g4csText(implementation?.landing)) return g4csText(implementation.landing);
  return typeof megaPlatformUrl === "function" ? g4csText(megaPlatformUrl("fixed", "home", workspace)) : "";
}

function g4csFinalUrl(url) {
  const base = g4csText(url);
  if (!base) return "";
  return `${base}${base.includes("?") ? "&" : "?"}${G4CS_UTM}`;
}

function g4csSources(implementation, workspace = state) {
  const marketing = typeof g2c2Marketing === "function" ? g2c2Marketing(workspace) : {};
  const channels = (marketing.channels || []).filter(row => typeof g4FiveChannelExcludedV523 !== "function" || !g4FiveChannelExcludedV523(row));
  const channelText = row => typeof g4FiveChannelTextV523 === "function" ? g4FiveChannelTextV523(row) : [row.channel, row.platform, row.type].join(" ");
  const searchChannel = channels.some(row => /яндекс|yandex/i.test(channelText(row)) && /поиск|search/i.test(channelText(row)));
  const records = typeof guruV194Records === "function" ? guruV194Records(workspace) : [];
  const offerRecord = records.find(row => row.scope === "project" && row.field === "company_offer" && !row.archived_at);
  const offer = [g4csText(offerRecord?.value), g4csText(offerRecord?.offer?.rational), g4csText(offerRecord?.offer?.cta)].filter(Boolean);
  const positioning = typeof guruV308ProjectPositioningRecord === "function"
    ? g4csText(guruV308ProjectPositioningRecord(workspace, false)?.value) : "";
  const directConfig = typeof G2_SERVICE_BLOCK_CONFIGS !== "undefined" ? G2_SERVICE_BLOCK_CONFIGS.get("company-yandex-direct") : null;
  const directStatus = directConfig && typeof g2ServiceBlockStatus === "function"
    ? g2ServiceBlockStatus(directConfig, "", workspace) : "not_started";
  const counterId = typeof g2MetrikaCompanyCounterV374 === "function" ? g2MetrikaCompanyCounterV374(workspace) : "";
  const goals = typeof g2MetrikaCompanyGoalsV374 === "function" ? g2MetrikaCompanyGoalsV374(workspace) : [];
  const usp = typeof guruCompanyUspFieldV1 === "function" ? guruCompanyUspFieldV1(workspace) : null;
  return { searchChannel, keywords: g4csCompanyKeywords(workspace), offer, positioning, usp, directStatus, counterId, goals,
    budget: g4csNumber(implementation?.budget), landing: g4csLanding(implementation, null, workspace) };
}

function g4csForecast(group) {
  const forecast = group?.forecast || {};
  const impressions = g4csNumber(forecast.impressions);
  const ctr = g4csNumber(forecast.ctr);
  const manualClicks = g4csNumber(forecast.clicks);
  const clicks = manualClicks ?? (impressions !== null && ctr !== null ? impressions * ctr / 100 : null);
  const cpc = g4csNumber(forecast.cpc);
  const budget = clicks !== null && cpc !== null ? clicks * cpc : null;
  return { impressions, ctr, clicks, cpc, budget };
}

function g4csTotals(build, settings = build?.settings || {}) {
  const forecasts = g4csGroups(build).map(g4csForecast);
  const complete = key => forecasts.length > 0 && forecasts.every(row => row[key] !== null);
  const sum = key => complete(key) ? forecasts.reduce((total, row) => total + row[key], 0) : null;
  const clicks = sum("clicks");
  const budget = sum("budget");
  const cvr = g4csNumber(settings.cvr);
  const leads = clicks !== null && cvr !== null ? clicks * cvr / 100 : null;
  return { impressions: sum("impressions"), clicks, budget, leads,
    weeklyBudget: budget !== null ? budget / 30 * 7 : null,
    weeklyLeads: leads !== null ? leads / 30 * 7 : null,
    cpa: budget !== null && leads ? budget / leads : null };
}

function g4csAdReady(ad) {
  const title = g4csText(ad?.title), text = g4csText(ad?.text);
  return Boolean(title && text && title.length <= G4CS_LIMITS.title && text.length <= G4CS_LIMITS.text);
}

function g4csCallouts(group) {
  const rows = (Array.isArray(group?.callouts) ? group.callouts : []).map(value => String(value ?? ""));
  while (rows.length < G4CS_LIMITS.calloutMin) rows.push("");
  return rows.slice(0, G4CS_LIMITS.calloutMax);
}

function g4csCalloutState(group) {
  const filled = g4csCallouts(group).filter(value => value.trim());
  const firstLength = filled.slice(0, G4CS_LIMITS.calloutMin).reduce((sum, value) => sum + value.length, 0);
  const tooLong = filled.some(value => value.length > G4CS_LIMITS.callout);
  return { count: filled.length, firstLength,
    ready: filled.length >= G4CS_LIMITS.calloutMin && firstLength <= G4CS_LIMITS.calloutTotal && !tooLong };
}

function g4csSitelinks(group) {
  const rows = (Array.isArray(group?.sitelinks) ? group.sitelinks : []).filter(row => row && typeof row === "object");
  return rows.length ? rows.slice(0, G4CS_LIMITS.sitelinkMax) : [{}];
}

function g4csSitelinkState(group) {
  const filled = g4csSitelinks(group).filter(row => g4csText(row.title) || g4csText(row.url));
  const valid = filled.every(row => g4csText(row.title) && g4csText(row.title).length <= G4CS_LIMITS.sitelinkTitle &&
    g4csText(row.desc).length <= G4CS_LIMITS.sitelinkDesc && /^https?:\/\//i.test(g4csText(row.url)));
  return { count: filled.length, ready: filled.length > 0 && valid };
}

function g4csIntentDefinition(value) {
  return typeof value === "string" && Object.hasOwn(MEGA_SEARCH_INTENTS_V1, value) ? MEGA_SEARCH_INTENTS_V1[value] : null;
}

function g4csIntentHint(intent, phrases) {
  if (intent) return intent.description;
  const recognized = new Set(phrases.map(megaPlatformQueryIntentV1).filter(Boolean));
  if (recognized.size !== 1) return "";
  const [suggested] = recognized;
  const definition = g4csIntentDefinition(suggested);
  return definition ? `Подсказка по распознанным фразам · ${definition.label}` : "";
}

function g4csGroupState(group, owners) {
  const phrases = g4csGroupPhrases(group);
  const owned = phrases.filter(value => owners.get(g4csNormalize(value)) === group.id);
  const ads = (Array.isArray(group.ads) ? group.ads : []).filter(g4csAdReady).length;
  const callouts = g4csCalloutState(group);
  const sitelinks = g4csSitelinkState(group);
  const forecast = g4csForecast(group);
  const intent = g4csIntentDefinition(group.searchIntent);
  const checks = [
    [Boolean(g4csText(group.name)), "название"],
    // Existing groups keep their readiness until a search intent is set explicitly.
    ...(Object.hasOwn(group, "searchIntent") ? [[Boolean(intent), "поисковое намерение"]] : []),
    [owned.length > 0 && phrases.length <= G4CS_LIMITS.groupPhraseMax, "ключевые фразы"],
    [forecast.clicks !== null && forecast.cpc !== null, "прогноз"],
    [ads > 0, "объявление"],
    [callouts.ready, "уточнения"],
    [sitelinks.ready, "быстрые ссылки"],
  ];
  const missing = checks.filter(([ready]) => !ready).map(([, label]) => label);
  return { phrases, owned, ads, callouts, sitelinks, forecast, intent, missing, ready: !missing.length,
    status: !missing.length ? "ready" : missing.length === checks.length ? "not_started" : "in_progress" };
}

function g4csLaunchModel(implementation, build, workspace = state) {
  const sources = g4csSources(implementation, workspace);
  const { owners, duplicates } = g4csPhraseOwners(build);
  const groups = g4csGroups(build).map(group => ({ group, ...g4csGroupState(group, owners) }));
  const totals = g4csTotals(build);
  const goal = sources.goals.find(item => item?.entryId && item.entryId === build?.settings?.goalRefId) || null;
  const auto = [
    ["gate2", sources.directStatus === "ready", `Аккаунт Яндекс Директа компании готов (${guruGateLabel("gate-2")})`],
    ["counter", Boolean(sources.counterId), `Счётчик Метрики компании указан (${guruGateLabel("gate-2")})`],
    ["goal", Boolean(goal), "Выбрана одна цель Метрики для стратегии"],
    ["landing", Boolean(sources.landing), "Посадочная страница кампании задана"],
    ["budget", sources.budget !== null && sources.budget > 0, "Бюджет кампании указан в сохранённых данных реализации"],
    ["groups", groups.length > 0 && groups.every(item => item.ready), "Все группы объявлений готовы"],
    ["duplicates", groups.length > 0 && duplicates.length === 0, "Нет дублей фраз между группами"],
    ["weekly", totals.weeklyLeads !== null && totals.weeklyLeads >= G4CS_WEEKLY_CONVERSIONS,
      `Прогноз не ниже ${G4CS_WEEKLY_CONVERSIONS} конверсий в неделю (обучение автостратегии)`],
  ];
  const campaignItems = typeof G4SB_V406_CAMPAIGN_LAUNCH_ITEMS !== "undefined" ? G4SB_V406_CAMPAIGN_LAUNCH_ITEMS : [];
  const groupItems = typeof G4SB_V406_GROUP_LAUNCH_ITEMS !== "undefined" ? G4SB_V406_GROUP_LAUNCH_ITEMS : [];
  const checks = build?.checklist || {};
  const manualKeys = [...campaignItems.map((_, index) => `campaign:${index + 1}`),
    ...groups.flatMap(item => groupItems.map((_, index) => `group:${item.group.id}:${index + 1}`))];
  const ready = auto.filter(([, ok]) => ok).length + manualKeys.filter(key => checks[key]).length;
  return { sources, groups, duplicates, totals, goal, auto, campaignItems, groupItems,
    ready, total: auto.length + manualKeys.length };
}

function g4csDate(value) {
  const text = String(value || "").slice(0, 10);
  return /^\d{4}-\d{2}-\d{2}$/.test(text) && Number.isFinite(Date.parse(text)) ? text : "";
}

// Кампания Gate 4 — та, что связана с планом компании (implementationKeysByTool).
function g4csFacts(build, workspace = state) {
  const campaign = typeof g4spLinkedCampaign === "function" ? g4spLinkedCampaign(G4SP_COMPANY_KEY, "", workspace) : null;
  if (!campaign) return { campaign: null, snapshots: [] };
  const from = g4csDate(build.settings?.dateFrom), to = g4csDate(build.settings?.dateTo);
  const rows = typeof g5CanonicalPeriodSnapshots === "function" ? g5CanonicalPeriodSnapshots(workspace.gate5, campaign.id) : [];
  const snapshots = [];
  rows.filter(row => (!from || String(row.periodStart).slice(0, 10) >= from) &&
    (!to || String(row.periodEnd || row.date).slice(0, 10) <= to))
    .sort((a, b) => g5SnapshotDaysSafe(b) - g5SnapshotDaysSafe(a))
    .forEach(row => {
      const start = String(row.periodStart).slice(0, 10), end = String(row.periodEnd || row.date).slice(0, 10);
      if (!snapshots.some(item => start <= String(item.periodEnd || item.date).slice(0, 10) && end >= String(item.periodStart).slice(0, 10)))
        snapshots.push(row);
    });
  const total = keys => snapshots.reduce((sum, row) => sum + (keys.map(key => g4csNumber(row?.[key])).find(value => value !== null) ?? 0), 0);
  const days = new Set();
  snapshots.forEach(row => {
    const start = Date.parse(String(row.periodStart).slice(0, 10)), end = Date.parse(String(row.periodEnd || row.date).slice(0, 10));
    for (let day = start; Number.isFinite(day) && day <= end; day += 86400000) days.add(day);
  });
  const impressions = total(["impressions"]), clicks = total(["clicks"]), spend = total(["spend", "cost"]), leads = total(["leads", "conversions"]);
  return { campaign, snapshots, days: days.size, impressions, clicks, spend, leads,
    cpc: clicks > 0 ? spend / clicks : null, cpa: leads > 0 ? spend / leads : null };
}

function g5SnapshotDaysSafe(row) {
  const start = Date.parse(String(row?.periodStart || "").slice(0, 10));
  const end = Date.parse(String(row?.periodEnd || row?.date || "").slice(0, 10));
  return Number.isFinite(start) && Number.isFinite(end) ? end - start : 0;
}

/* ---------- Разметка ---------- */

function g4csAttr(implementation, extra = "") {
  return `data-g4cs-impl="${escapeAttr(implementation.id)}"${extra ? ` ${extra}` : ""}`;
}

function g4csInput(implementation, path, value, options = {}) {
  const limit = options.limit ? ` maxlength="${options.limit * 2}"` : "";
  const counter = options.limit ? `<small class="g4cs-counter" data-g4cs-counter="${options.limit}">${String(value || "").length}/${options.limit}</small>` : "";
  const control = options.rows
    ? `<textarea class="g1-input" rows="${options.rows}" ${g4csAttr(implementation, `data-g4cs-field="${escapeAttr(path)}"`)} placeholder="${escapeAttr(options.placeholder || "")}">${escapeHtml(value || "")}</textarea>`
    : `<input class="g1-input" type="${options.type || "text"}" value="${escapeAttr(value || "")}"${limit} ${g4csAttr(implementation, `data-g4cs-field="${escapeAttr(path)}"`)} placeholder="${escapeAttr(options.placeholder || "")}">`;
  return `<label class="g1-field g4cs-field"><span>${escapeHtml(options.label || "")}</span>${control}${counter}</label>`;
}

function g4csStatus(status, label = "") {
  return `<span class="status-pill status-${escapeAttr(status)}">${escapeHtml(label || STATUS_LABELS?.[status] || status)}</span>`;
}

function g4csStep(implementation, key, number, title, meta, body) {
  const uiKey = `g4:company:search:${state?.project?.id || ""}:${key}`;
  const open = state.ui?.disclosureOpenV512?.[`gate-4||data-ui-keeper-key:${uiKey}`] === true;
  return `<details class="g4cs-step" data-g4cs-step="${escapeAttr(key)}" data-ui-keeper-key="${escapeAttr(uiKey)}"${open ? " open" : ""}>
    <summary><span class="g4cs-step-number">${number}</span><span class="g4cs-step-title">${escapeHtml(title)}</span><span class="g4cs-step-meta" data-g4cs-meta="${escapeAttr(key)}">${escapeHtml(meta)}</span></summary>
    <div class="g4cs-step-body">${body}</div>
  </details>`;
}

function g4csSourcesHtml(model) {
  const s = model.sources;
  const row = (ready, gateId, title, value) => `<tr><td>${escapeHtml(guruGateLabel(gateId))}</td><td>${escapeHtml(title)}</td><td>${escapeHtml(value)}</td><td>${g4csStatus(ready ? "ready" : "not_started", ready ? "Есть" : "Нет данных")}</td><td>${typeof g4Gate3MapTargetLinkV290 === "function" ? g4Gate3MapTargetLinkV290({ gateId }, "Открыть") : ""}</td></tr>`;
  return `<p class="g4cs-note">Только чтение. Изменения вносятся в исходных разделах и сразу видны здесь.</p>
    <div class="gate5-table-wrap"><table class="gate5-table g4cs-table"><thead><tr><th>Gate</th><th>Источник</th><th>Значение</th><th>Статус</th><th></th></tr></thead><tbody>
      ${row(s.searchChannel, "gate-0", "Канал «Яндекс Директ · Поиск» в маркетинговой стратегии", s.searchChannel ? "Указан" : "Не указан")}
      ${row(s.offer.length > 0, "gate-0", "Оффер компании", s.offer.join(" · ") || "—")}
      ${row(Boolean(s.positioning), "gate-0", "Позиционирование", s.positioning || "—")}
      ${s.usp ? `<tr><td>${escapeHtml(guruGateLabel("gate-0"))}</td><td>УТП компании</td><td>${escapeHtml(s.usp.value || "—")}</td>
        <td>${g4csStatus(s.usp.status, s.usp.statusLabel)}</td><td>${guruStrategicSourceButtonV286(s.usp.target, "Открыть УТП")}</td></tr>` : ""}
      ${row(s.keywords.length > 0, "gate-1", "Подтверждённые запросы компании", `${s.keywords.length}`)}
      ${row(s.directStatus === "ready", "gate-2", "Яндекс Директ · Компания", STATUS_LABELS?.[s.directStatus] || s.directStatus)}
      ${row(Boolean(s.counterId), "gate-2", "Счётчик Метрики компании", s.counterId || "—")}
      ${row(s.goals.length > 0, "gate-2", "Цели Метрики компании", `${s.goals.length}`)}
    </tbody></table></div>`;
}

function g4csPhrasePickerHtml(implementation, group, model, productPhrases) {
  const owners = g4csPhraseOwners(g4csBuild(implementation)).owners;
  const selected = new Set((group.phrases || []).map(g4csNormalize));
  const groupName = id => g4csText(g4csGroups(g4csBuild(implementation)).find(item => item.id === id)?.name) || "другая группа";
  const list = model.sources.keywords.map(({ key, value }) => {
    const owner = owners.get(key);
    const busy = owner && owner !== group.id;
    const overlap = productPhrases.has(key);
    const intent = g4csIntentDefinition(megaPlatformQueryIntentV1(value));
    return `<label class="g4cs-phrase${busy ? " is-busy" : ""}"><input type="checkbox" ${g4csAttr(implementation, `data-g4cs-group="${escapeAttr(group.id)}" data-g4cs-phrase="${escapeAttr(value)}"`)}${selected.has(key) ? " checked" : ""}${busy && !selected.has(key) ? " disabled" : ""}>
      <span>${escapeHtml(value)}</span>${busy ? `<small>в группе «${escapeHtml(groupName(owner))}»</small>` : ""}${overlap ? `<small>есть в поиске продукта</small>` : ""}${intent ? `<small>${escapeHtml(intent.label)}</small>` : ""}</label>`;
  }).join("");
  return list || `<p class="g4cs-note">В ${escapeHtml(guruGateLabel("gate-1"))} нет подтверждённых запросов компании.</p>`;
}

function g4csGroupHtml(implementation, group, index, model, productPhrases) {
  const item = model.groups.find(row => row.group === group) || g4csGroupState(group, g4csPhraseOwners(g4csBuild(implementation)).owners);
  const base = `group.${group.id}`;
  const ads = (Array.isArray(group.ads) && group.ads.length ? group.ads : [{}]).slice(0, G4CS_LIMITS.adMax);
  const callouts = g4csCallouts(group);
  const sitelinks = g4csSitelinks(group);
  const overlap = item.phrases.filter(value => productPhrases.has(g4csNormalize(value)));
  const duplicates = model.duplicates.filter(row => row.groupId === group.id);
  const f = item.forecast;
  const uiKey = `g4:company:search:${state?.project?.id || ""}:group:${group.id}`;
  const open = state.ui?.disclosureOpenV512?.[`gate-4||data-ui-keeper-key:${uiKey}`] === true;
  return `<details class="g4cs-group" data-g4cs-group-card="${escapeAttr(group.id)}" data-ui-keeper-key="${escapeAttr(uiKey)}"${open ? " open" : ""}>
    <summary><span class="g4cs-group-title">${escapeHtml(g4csText(group.name) || `Группа ${index + 1}`)}</span><span class="g4cs-step-meta">${item.phrases.length} фраз · ${item.ads} объявл.</span>${g4csStatus(item.status)}</summary>
    <div class="g4cs-group-body">
      <section><h5>1. Поисковое намерение и тема группы</h5>
        <label class="g1-field g4cs-field"><span>Основное поисковое намерение</span>
          <select class="g1-input" ${g4csAttr(implementation, `data-g4cs-field="${escapeAttr(base)}.searchIntent"`)}>
            <option value="">Не выбрано</option>
            ${Object.entries(MEGA_SEARCH_INTENTS_V1).map(([key, intent]) =>
              `<option value="${escapeAttr(key)}"${group.searchIntent === key ? " selected" : ""}>${escapeHtml(intent.label)}</option>`).join("")}
          </select>
          <small class="g4cs-note" data-g4cs-intent-hint>${escapeHtml(g4csIntentHint(item.intent, item.owned))}</small>
        </label>
        ${g4csInput(implementation, `${base}.name`, group.name, { label: "Название группы", placeholder: "например: Магазин ремней · Москва" })}
        ${g4csInput(implementation, `${base}.landing`, group.landing, { label: "Посадочная группы (если отличается от кампании)", placeholder: model.sources.landing || "https://" })}
      </section>
      <section><h5>2. Ключевые фразы группы</h5>
        <p class="g4cs-note">Из подтверждённых запросов компании (${escapeHtml(guruGateLabel("gate-1"))}). При совпадении фраза остаётся за группой выше.</p>
        <div class="g4cs-phrases">${g4csPhrasePickerHtml(implementation, group, model, productPhrases)}</div>
        ${g4csInput(implementation, `${base}.manualPhrases`, group.manualPhrases, { label: "Дополнительные фразы (по одной на строку)", rows: 3 })}
        ${duplicates.length ? `<p class="g4cs-warning">Дубли с группами выше: ${escapeHtml(duplicates.map(row => row.value).join(", "))}</p>` : ""}
        ${overlap.length ? `<p class="g4cs-warning">Совпадают с поисковыми группами продуктов: ${escapeHtml(overlap.join(", "))}. Разведите фразы или добавьте минус-фразы, чтобы кампании не конкурировали между собой.</p>` : ""}
      </section>
      <section><h5>3. Прогноз группы (Прогноз бюджета Директа, в месяц)</h5>
        <div class="g4cs-grid">
          ${g4csInput(implementation, `${base}.forecast.impressions`, group.forecast?.impressions, { label: "Показы / мес." })}
          ${g4csInput(implementation, `${base}.forecast.ctr`, group.forecast?.ctr, { label: "CTR, %" })}
          ${g4csInput(implementation, `${base}.forecast.clicks`, group.forecast?.clicks, { label: "Клики / мес. (если известны)" })}
          ${g4csInput(implementation, `${base}.forecast.cpc`, group.forecast?.cpc, { label: "Средний CPC, ₽" })}
        </div>
        <p class="g4cs-note" data-g4cs-forecast="${escapeAttr(group.id)}">Клики: ${g4csFormat(f.clicks)} · бюджет: ${g4csFormat(f.budget, 0, "₽")} в месяц</p>
      </section>
      <section><h5>4. Минус-фразы группы</h5>
        ${g4csInput(implementation, `${base}.minus`, group.minus, { label: "Минус-фразы (по одной на строку)", rows: 3 })}
      </section>
      <section><h5>5. Объявления группы</h5>
        <p class="g4cs-note">До ${G4CS_LIMITS.adMax} объявлений: заголовок ≤${G4CS_LIMITS.title}, текст ≤${G4CS_LIMITS.text} символов.</p>
        ${ads.map((ad, adIndex) => `<div class="g4cs-ad">
          ${g4csInput(implementation, `${base}.ads.${adIndex}.title`, ad.title, { label: `Объявление ${adIndex + 1} · заголовок`, limit: G4CS_LIMITS.title })}
          ${g4csInput(implementation, `${base}.ads.${adIndex}.text`, ad.text, { label: "Текст", limit: G4CS_LIMITS.text, rows: 2 })}
        </div>`).join("")}
        ${ads.length < G4CS_LIMITS.adMax ? `<button type="button" class="small-btn" ${g4csAttr(implementation, `data-g4cs-add="ads" data-g4cs-group="${escapeAttr(group.id)}"`)}>+ Объявление</button>` : ""}
      </section>
      <section><h5>6. Уточнения группы</h5>
        <p class="g4cs-note">Минимум ${G4CS_LIMITS.calloutMin} · до ${G4CS_LIMITS.callout} символов каждое · первые ${G4CS_LIMITS.calloutMin} не более ${G4CS_LIMITS.calloutTotal} символов вместе. <span data-g4cs-callouts="${escapeAttr(group.id)}">${item.callouts.count} заполнено · ${item.callouts.firstLength}/${G4CS_LIMITS.calloutTotal}</span></p>
        <div class="g4cs-grid">${callouts.map((value, calloutIndex) => g4csInput(implementation, `${base}.callouts.${calloutIndex}`, value, { label: `Уточнение ${calloutIndex + 1}`, limit: G4CS_LIMITS.callout })).join("")}</div>
        ${callouts.length < G4CS_LIMITS.calloutMax ? `<button type="button" class="small-btn" ${g4csAttr(implementation, `data-g4cs-add="callouts" data-g4cs-group="${escapeAttr(group.id)}"`)}>+ Уточнение</button>` : ""}
      </section>
      <section><h5>7. Быстрые ссылки группы</h5>
        <p class="g4cs-note">До ${G4CS_LIMITS.sitelinkMax}: заголовок ≤${G4CS_LIMITS.sitelinkTitle}, описание ≤${G4CS_LIMITS.sitelinkDesc}, адрес страницы сайта.</p>
        ${sitelinks.map((link, linkIndex) => `<div class="g4cs-grid g4cs-sitelink">
          ${g4csInput(implementation, `${base}.sitelinks.${linkIndex}.title`, link.title, { label: `Ссылка ${linkIndex + 1} · заголовок`, limit: G4CS_LIMITS.sitelinkTitle })}
          ${g4csInput(implementation, `${base}.sitelinks.${linkIndex}.desc`, link.desc, { label: "Описание", limit: G4CS_LIMITS.sitelinkDesc })}
          ${g4csInput(implementation, `${base}.sitelinks.${linkIndex}.url`, link.url, { label: "Адрес", type: "url", placeholder: "https://" })}
        </div>`).join("")}
        ${sitelinks.length < G4CS_LIMITS.sitelinkMax ? `<button type="button" class="small-btn" ${g4csAttr(implementation, `data-g4cs-add="sitelinks" data-g4cs-group="${escapeAttr(group.id)}"`)}>+ Быстрая ссылка</button>` : ""}
      </section>
      <section><h5>Промпт для объявлений, уточнений и быстрых ссылок</h5>
        <div class="g4cs-prompt"><textarea class="g1-input" rows="6" readonly data-g4cs-prompt="${escapeAttr(group.id)}">${escapeHtml(g4csPrompt(model, group, item))}</textarea>
        <button type="button" class="small-btn" data-g4cs-copy-prompt="${escapeAttr(group.id)}">Копировать</button></div>
      </section>
      <p class="g4cs-missing">${item.missing.length ? `Не хватает: ${escapeHtml(item.missing.join(", "))}` : "Группа готова к запуску"}</p>
      <button type="button" class="small-btn g4cs-remove" ${g4csAttr(implementation, `data-g4cs-remove-group="${escapeAttr(group.id)}"`)}>Удалить группу</button>
    </div>
  </details>`;
}

function g4csPrompt(model, group, item, idea = null) {
  const s = model.sources;
  const record = g4MessageRecord({ scope: "company" });
  const ideaHasMessage = Boolean(idea?.messageRefV1 || idea?.messageTextV1);
  const line = ideaHasMessage ? g4MessageByRef(record, idea.messageRefV1, g4MessageContext("company", null)) :
    g4MessageChoices(record).find(item => item.stage === "consider");
  const liveModel = line?.sourceBindingV1 ? g4MessageModel("company", null) : null;
  const facts = liveModel && !g4MessageLineStale(line, liveModel) && g4MessageFactsForBinding(liveModel, line.sourceBindingV1);
  const message = facts || !line?.sourceBindingV1 ? line?.text || idea?.messageTextV1 : "";
  const offer = facts ? [facts.offer?.value, facts.benefit?.value, facts.action?.value].filter(Boolean) :
    line?.sourceBindingV1 || ideaHasMessage ? [] : s.offer;
  return `Ты пишешь объявления Яндекс Директа (Поиск) для ОДНОЙ группы объявлений компании.

Компания: ${state?.project?.name || "—"}
Оффер компании: ${offer.join("; ") || "нужна сверка источников"}
${facts?.audience?.value ? `Сегмент компании: ${facts.audience.value}\n` : ""}Позиционирование: ${s.positioning || "не заполнено"}
${s.usp?.value ? `УТП компании: ${s.usp.value}\n` : ""}${message ? `Итоговое сообщение этапа «Выбор»: ${message}\n` : ""}Тема группы: ${g4csText(group.name) || "не заполнено"}
Поисковое намерение: ${item.intent ? `${item.intent.label} · ${item.intent.description}` : "не выбрано"}
Ключевые фразы группы:
${item.phrases.map(value => `- ${value}`).join("\n") || "- не выбраны"}

Создай:
1. До ${G4CS_LIMITS.adMax} объявлений: заголовок ≤${G4CS_LIMITS.title} символов и текст ≤${G4CS_LIMITS.text} символов, включая пробелы.
2. ${G4CS_LIMITS.calloutMin}–6 уточнений ≤${G4CS_LIMITS.callout} символов; первые ${G4CS_LIMITS.calloutMin} вместе ≤${G4CS_LIMITS.calloutTotal} символов; каждое понятно само по себе.
3. До 4 быстрых ссылок: заголовок ≤${G4CS_LIMITS.sitelinkTitle}, описание ≤${G4CS_LIMITS.sitelinkDesc}.

Не выдумывай факты (сроки, гарантии, скидки), которых нет в оффере. Без пояснений, только списки.`;
}

function g4csLaunchItemHtml(implementation, key, item, index, checked) {
  return `<div class="g4-v406-launch-item"><label><input type="checkbox" ${g4csAttr(implementation, `data-g4cs-check="${escapeAttr(key)}"`)}${checked ? " checked" : ""}><span><b>${index + 1}.</b> ${escapeHtml(item[0])}</span></label>
    ${item[1]?.length ? `<div class="g4-v406-launch-lines">${item[1].map(line => `<div>${escapeHtml(typeof line === "object" ? line.text : line)}</div>`).join("")}</div>` : ""}</div>`;
}

function g4csLaunchHtml(implementation, build, model) {
  const s = model.sources, t = model.totals, checks = build.checklist || {};
  const campaignName = g4csText(implementation.name) || `Поиск · Компания · ${state?.project?.name || ""}`.trim();
  const landing = s.landing;
  const goalOptions = s.goals.map(goal => `<option value="${escapeAttr(goal.entryId || "")}"${goal.entryId && goal.entryId === build.settings?.goalRefId ? " selected" : ""}>${escapeHtml([goal.name, goal.goalId ? `ID ${goal.goalId}` : ""].filter(Boolean).join(" · ") || "Цель без названия")}</option>`).join("");
  return `<div class="g4cs-summary">
      <div><span>Название кампании</span><b>${escapeHtml(campaignName)}</b></div>
      <div><span>Бюджет кампании (данные реализации)</span><b>${g4csFormat(s.budget, 0, "₽")}</b></div>
      <div><span>Прогноз бюджета групп</span><b>${g4csFormat(t.budget, 0, "₽")} / мес · ${g4csFormat(t.weeklyBudget, 0, "₽")} / нед</b></div>
      <div><span>Прогноз кликов</span><b>${g4csFormat(t.clicks)} / мес</b></div>
      <div><span>Прогноз конверсий</span><b>${g4csFormat(t.weeklyLeads, 1)} / нед · CPA ${g4csFormat(t.cpa, 0, "₽")}</b></div>
      <div><span>Счётчик Метрики</span><b>${escapeHtml(s.counterId || "—")}</b></div>
    </div>
    <div class="g4cs-grid">
      <label class="g1-field g4cs-field"><span>Цель Метрики для стратегии</span><select class="g1-input" ${g4csAttr(implementation, 'data-g4cs-field="settings.goalRefId"')}><option value="">— выбрать цель —</option>${goalOptions}</select></label>
      ${g4csInput(implementation, "settings.cvr", build.settings?.cvr, { label: "Конверсия сайта для прогноза, %" })}
      ${g4csInput(implementation, "settings.dateFrom", build.settings?.dateFrom, { label: "Старт кампании", type: "date" })}
      ${g4csInput(implementation, "settings.dateTo", build.settings?.dateTo, { label: "Окончание периода", type: "date" })}
      ${g4csInput(implementation, "settings.region", build.settings?.region, { label: "География показов" })}
    </div>
    <div class="g4cs-url"><span>UTM-шаблон кампании</span><code>${escapeHtml(G4CS_UTM)}</code>
      <span>Итоговая ссылка</span><code>${escapeHtml(g4csFinalUrl(landing) || "Посадочная не задана")}</code></div>
    <section class="g4-v406-launch-level"><h4>Автоматические проверки</h4><div class="g4cs-auto">
      ${model.auto.map(([key, ok, label]) => `<div data-g4cs-auto="${escapeAttr(key)}">${g4csStatus(ok ? "ready" : "not_started", ok ? "Готово" : "Нет")} ${escapeHtml(label)}</div>`).join("")}
    </div></section>
    <section class="g4-v406-launch-level"><h4>Уровень кампании</h4><div class="g4-v406-launch-items">
      ${model.campaignItems.map((item, index) => g4csLaunchItemHtml(implementation, `campaign:${index + 1}`, item, index, checks[`campaign:${index + 1}`])).join("")}
    </div></section>
    ${model.groups.map(row => `<section class="g4-v406-launch-level"><h4>Уровень группы · ${escapeHtml(g4csText(row.group.name) || "Без названия")}</h4>
      <p class="g4cs-note">Поисковое намерение · <span data-g4cs-launch-intent="${escapeAttr(row.group.id)}">${escapeHtml(row.intent?.label || "Не выбрано")}</span></p><div class="g4-v406-launch-items">
      ${model.groupItems.map((item, index) => g4csLaunchItemHtml(implementation, `group:${row.group.id}:${index + 1}`, item, index, checks[`group:${row.group.id}:${index + 1}`])).join("")}
    </div></section>`).join("") || `<p class="g4cs-note">Чек-лист группы появится после создания группы.</p>`}`;
}

function g4csEvaluationHtml(implementation, build, model) {
  const facts = g4csFacts(build);
  const t = model.totals;
  const days = facts.days || 0;
  const plan = typeof g4spRecord === "function" ? g4spRecord(G4SP_COMPANY_KEY) : null;
  const approved = typeof g4spApproved === "function" && g4spApproved(plan);
  const planDays = approved ? g4spPeriodDays(plan.periodStart, plan.periodEnd) : 0;
  const scale = value => value === null ? null : value / 30 * (days || 30);
  const planShare = value => approved && planDays && g4csNumber(value) !== null ? g4csNumber(value) * Math.min(days || planDays, planDays) / planDays : null;
  const deviation = (base, fact) => base === null || fact === null || base === 0 ? "—" : g4csFormat((fact - base) / Math.abs(base) * 100, 0, "%");
  const planSpend = planShare(plan?.spend), planClicks = planShare(plan?.clicks), planLeads = planShare(plan?.conversions);
  const rows = facts.campaign ? [
    ["Расход", scale(t.budget), planSpend, facts.spend],
    ["Клики", scale(t.clicks), planClicks, facts.clicks],
    ["CPC", t.clicks ? t.budget / t.clicks : null, planClicks ? planSpend / planClicks : null, facts.cpc],
    ["Конверсии", scale(t.leads), planLeads, facts.leads],
    ["CPA", t.cpa, planLeads ? planSpend / planLeads : null, facts.cpa],
  ] : [];
  const stage = !facts.campaign ? "" : days < 7 ? "0–7 день · технический контроль: показы, клики, расход, работа цели, ссылки, нерелевантные запросы."
    : days < 14 ? "7 день · первичный анализ: исключить нерелевантный трафик, исправить технические ошибки."
      : days < 21 ? "7–14 день · первая полноценная оценка: сравнить прогноз и факт."
        : days < 30 ? "14–21 день · первая точка существенных корректировок." : "30 день · итог периода.";
  return `<p class="g4cs-note">Факт — снимки ${escapeHtml(guruGateLabel("gate-5"))} кампании, связанной с планом в шаге 3. Прогноз и утверждённый план приводятся к числу дней с фактом; фактом они не заменяются. Отклонение считается от утверждённого плана, а без него — от прогноза.</p>
    ${facts.campaign ? `<p class="g4cs-note">Кампания: ${escapeHtml(facts.campaign.name || facts.campaign.id)} · дней с фактом: ${days} · снимков: ${facts.snapshots.length}. ${escapeHtml(stage)}</p>
      <div class="gate5-table-wrap"><table class="gate5-table g4cs-table"><thead><tr><th>Показатель</th><th>Прогноз</th><th>Утверждённый план</th><th>Факт</th><th>Отклонение</th></tr></thead><tbody>
        ${rows.map(([label, forecast, planned, fact]) => `<tr><td>${escapeHtml(label)}</td><td>${g4csFormat(forecast)}</td><td>${g4csFormat(planned)}</td><td>${g4csFormat(fact)}</td><td>${deviation(planned ?? forecast, fact)}</td></tr>`).join("")}
      </tbody></table></div>` : `<p class="g4cs-note">Кампания ${escapeHtml(guruGateLabel("gate-5"))} не связана с планом. Выберите её в шаге 3.</p>`}
    <p>${typeof g4Gate3MapTargetLinkV290 === "function" ? g4Gate3MapTargetLinkV290({ gateId: "gate-5" }, `Открыть ${guruGateLabel("gate-5")} · импорт отчёта Поиска`) : ""}</p>`;
}

function g4csHtml(implementation) {
  if (!implementation) return "";
  const build = g4csBuild(implementation) || { groups: [], settings: {}, checklist: {} };
  const model = g4csLaunchModel(implementation, build);
  const productPhrases = g4csProductPhrases();
  const groups = g4csGroups(build);
  const readyGroups = model.groups.filter(row => row.ready).length;
  const sourcesReady = [model.sources.searchChannel, model.sources.keywords.length > 0, model.sources.directStatus === "ready", Boolean(model.sources.counterId)].filter(Boolean).length;
  const facts = g4csFacts(build);
  const body = [
    g4csStep(implementation, "sources", "0", "Источники Gate 0–2", `${sourcesReady} из 4`, g4csSourcesHtml(model)),
    g4csStep(implementation, "groups", "1", "Группы объявлений", `${readyGroups} из ${groups.length} готовы`,
      `${groups.map((group, index) => g4csGroupHtml(implementation, group, index, model, productPhrases)).join("") || `<p class="g4cs-note">Групп пока нет. У группы одно основное поисковое намерение, своя тема, фразы и объявления.</p>`}
      ${model.duplicates.length ? `<p class="g4cs-warning">Дубли фраз между группами: ${model.duplicates.length}</p>` : ""}
      <button type="button" class="small-btn add-inline-btn" ${g4csAttr(implementation, 'data-g4cs-add-group=""')}>+ Группа объявлений</button>`),
    g4csStep(implementation, "launch", "2", "Запуск", `Готово ${model.ready} из ${model.total}`, g4csLaunchHtml(implementation, build, model)),
    g4csStep(implementation, "plan", "3", `Утверждённый план → ${guruGateLabel("gate-5")}`,
      typeof g4spPlanMeta === "function" ? g4spPlanMeta(G4SP_COMPANY_KEY, { productId: "" }) : "",
      typeof g4spBlockHtml === "function" ? g4spBlockHtml(G4SP_COMPANY_KEY, { productId: "" }) : ""),
    g4csStep(implementation, "evaluation", "4", `Оценка · ${guruGateLabel("gate-5")}`, facts.campaign ? `${facts.days} дн. факта` : "Кампания не связана", g4csEvaluationHtml(implementation, build, model)),
  ].join("");
  return `<section class="g4cs" data-g4cs-root="${escapeAttr(implementation.id)}">
    <h4 class="g4cs-title">Яндекс Директ · Поиск · Компания</h4>
    ${body}
  </section>`;
}

/* ---------- Подключение к строке «Поисковая реклама» ---------- */

// Изолированные проверки исполняют часть файла без исходного редактора — тогда обёртка не ставится.
const __g4csPrevPaidEditor = typeof g4CompanyPromotionPaidEditor === "function" ? g4CompanyPromotionPaidEditor : null;
if (__g4csPrevPaidEditor) g4CompanyPromotionPaidEditor = function (row) {
  const html = __g4csPrevPaidEditor.apply(this, arguments);
  if (row?.id !== "paidSearch") return html;
  const implementation = g4csImplementation();
  return implementation ? `${html}${g4csHtml(implementation)}` : html;
};

/* ---------- Запись ---------- */

function g4csLocked() {
  return typeof megaPlatformDeleteWritesLockedV1 !== "undefined" && megaPlatformDeleteWritesLockedV1.has(activeProjectId);
}

function g4csSave() {
  if (typeof nowGuideMarkWorkspaceChanged === "function") nowGuideMarkWorkspaceChanged();
  if (typeof flashSaving === "function") flashSaving();
  guruQueueWorkspaceSave({ workspace: state, projectId: activeProjectId, durable: true });
}

function g4csTarget(control) {
  const implementation = g3Gate4ImplementationV290(control.dataset.g4csImpl);
  if (!implementation || implementation !== g4csImplementation()) return null;
  return { implementation, build: g4csBuild(implementation, true) };
}

// Путь группы адресуется по id («group.<id>.…»), а не по индексу: лишний
// элемент в groups не перенаправит запись в соседнюю группу. Массивы группы
// выравниваются до записи, чтобы не появлялись разреженные элементы.
function g4csSetPath(build, path, value) {
  let keys = String(path).split(".");
  let node = build;
  if (keys[0] === "group") {
    const group = g4csGroups(build).find(row => row.id === keys[1]);
    if (!group) return false;
    if (keys[2] === "searchIntent" && (keys.length !== 3 || (value !== "" && !g4csIntentDefinition(value)))) return false;
    if (keys[2] === "callouts") group.callouts = g4csCallouts(group);
    if (keys[2] === "sitelinks") group.sitelinks = g4csSitelinks(group);
    if (keys[2] === "ads") group.ads = (Array.isArray(group.ads) ? group.ads : []).filter(ad => ad && typeof ad === "object");
    const arrayIndex = /^\d+$/.test(keys[3] || "") ? Number(keys[3]) : -1;
    if (arrayIndex >= 0 && Array.isArray(group[keys[2]]) && arrayIndex > group[keys[2]].length) return false;
    node = group;
    keys = keys.slice(2);
  }
  for (let index = 0; index < keys.length - 1; index++) {
    const key = keys[index], nextIsIndex = /^\d+$/.test(keys[index + 1]);
    if (node[key] === undefined || node[key] === null || typeof node[key] !== "object") node[key] = nextIsIndex ? [] : {};
    node = node[key];
  }
  node[keys.at(-1)] = value;
}

function g4csRerender(implementation) {
  const root = document.querySelector(`[data-g4cs-root="${CSS.escape(implementation.id)}"]`);
  if (!root) return;
  const template = document.createElement("template");
  template.innerHTML = g4csHtml(implementation);
  const next = template.content.firstElementChild;
  root.replaceWith(next);
  if (typeof guruApplyFieldStates === "function") guruApplyFieldStates(next);
  g4csRefreshMeta(implementation);
}

function g4csRefreshMeta(implementation) {
  const root = document.querySelector(`[data-g4cs-root="${CSS.escape(implementation.id)}"]`);
  if (!root) return;
  const build = g4csBuild(implementation);
  const model = g4csLaunchModel(implementation, build);
  const ideaId = root.closest("[data-g4-promotion-card]")?.dataset.g4SmmIdeaCardV299;
  const idea = ideaId && state.gate4SmmContentV299?.ideas.find(row => row.id === ideaId && g4PlanOwnsV1(row));
  const launch = root.querySelector('[data-g4cs-meta="launch"]');
  if (launch) launch.textContent = `Готово ${model.ready} из ${model.total}`;
  const groups = root.querySelector('[data-g4cs-meta="groups"]');
  if (groups) groups.textContent = `${model.groups.filter(row => row.ready).length} из ${model.groups.length} готовы`;
  model.groups.forEach(row => {
    const card = root.querySelector(`[data-g4cs-group-card="${CSS.escape(row.group.id)}"]`);
    if (!card) return;
    const pill = card.querySelector(":scope > summary .status-pill");
    if (pill) { pill.className = `status-pill status-${row.status}`; pill.textContent = STATUS_LABELS?.[row.status] || row.status; }
    const missing = card.querySelector(".g4cs-missing");
    if (missing) missing.textContent = row.missing.length ? `Не хватает: ${row.missing.join(", ")}` : "Группа готова к запуску";
    const hint = card.querySelector("[data-g4cs-intent-hint]");
    if (hint) hint.textContent = g4csIntentHint(row.intent, row.owned);
    const launchIntent = root.querySelector(`[data-g4cs-launch-intent="${CSS.escape(row.group.id)}"]`);
    if (launchIntent) launchIntent.textContent = row.intent?.label || "Не выбрано";
    const forecast = card.querySelector(`[data-g4cs-forecast="${CSS.escape(row.group.id)}"]`);
    if (forecast) forecast.textContent = `Клики: ${g4csFormat(row.forecast.clicks)} · бюджет: ${g4csFormat(row.forecast.budget, 0, "₽")} в месяц`;
    const callouts = card.querySelector(`[data-g4cs-callouts="${CSS.escape(row.group.id)}"]`);
    if (callouts) callouts.textContent = `${row.callouts.count} заполнено · ${row.callouts.firstLength}/${G4CS_LIMITS.calloutTotal}`;
    const prompt = card.querySelector(`[data-g4cs-prompt="${CSS.escape(row.group.id)}"]`);
    if (prompt) prompt.value = g4csPrompt(model, row.group, row, idea);
  });
  model.auto.forEach(([key, ok]) => {
    const pill = root.querySelector(`[data-g4cs-auto="${CSS.escape(key)}"] .status-pill`);
    if (pill) { pill.className = `status-pill status-${ok ? "ready" : "not_started"}`; pill.textContent = ok ? "Готово" : "Нет"; }
  });
}

document.addEventListener("input", event => {
  const control = event.target?.closest?.("[data-g4cs-field]");
  if (!control || control.tagName === "SELECT" || g4csLocked()) return;
  const target = g4csTarget(control);
  if (!target) return;
  if (g4csSetPath(target.build, control.dataset.g4csField, control.value) === false) return;
  target.build.updatedAt = new Date().toISOString();
  const counter = control.parentElement?.querySelector("[data-g4cs-counter]");
  if (counter) {
    counter.textContent = `${control.value.length}/${counter.dataset.g4csCounter}`;
    counter.classList.toggle("is-over", control.value.length > Number(counter.dataset.g4csCounter));
  }
  g4csRefreshMeta(target.implementation);
  g4csSave();
});

document.addEventListener("change", event => {
  const control = event.target;
  if (!control?.dataset || g4csLocked()) return;
  if (control.matches?.("select[data-g4cs-field], input[type=date][data-g4cs-field]")) {
    const target = g4csTarget(control);
    if (!target) return;
    if (g4csSetPath(target.build, control.dataset.g4csField, control.value) === false) return;
    g4csSave();
    // Факт Gate 4 зависит от кампании и периода; цель меняет только проверки.
    if (/^settings\.date(From|To)$/.test(control.dataset.g4csField)) g4csRerender(target.implementation);
    else g4csRefreshMeta(target.implementation);
    return;
  }
  if (control.dataset.g4csCheck !== undefined) {
    const target = g4csTarget(control);
    if (!target) return;
    target.build.checklist[control.dataset.g4csCheck] = control.checked;
    g4csSave();
    g4csRefreshMeta(target.implementation);
    return;
  }
  if (control.dataset.g4csPhrase !== undefined) {
    const target = g4csTarget(control);
    const group = target && g4csGroups(target.build).find(row => row.id === control.dataset.g4csGroup);
    if (!group) return;
    const key = g4csNormalize(control.dataset.g4csPhrase);
    const phrases = (Array.isArray(group.phrases) ? group.phrases : []).filter(value => g4csNormalize(value) !== key);
    if (control.checked) phrases.push(control.dataset.g4csPhrase);
    group.phrases = phrases;
    g4csSave();
    g4csRerender(target.implementation);
  }
});

document.addEventListener("click", async event => {
  const copy = event.target?.closest?.("[data-g4cs-copy-prompt]");
  if (copy) {
    const text = copy.parentElement?.querySelector("textarea")?.value || "";
    try { await navigator.clipboard.writeText(text); copy.textContent = "Скопировано"; }
    catch { copy.parentElement?.querySelector("textarea")?.select(); }
    return;
  }
  const control = event.target?.closest?.("[data-g4cs-add-group], [data-g4cs-add], [data-g4cs-remove-group]");
  if (!control || g4csLocked()) return;
  const target = g4csTarget(control);
  if (!target) return;
  event.preventDefault();
  const { implementation, build } = target;
  const now = new Date().toISOString();
  if (control.hasAttribute("data-g4cs-add-group")) {
    const id = makeId("g4cs-group");
    build.groups.push({ id, name: "", searchIntent: "", phrases: [], manualPhrases: "", minus: "", landing: "", forecast: {},
      ads: [{}], callouts: ["", "", "", ""], sitelinks: [{}], createdAt: now });
    state.ui ||= {};
    state.ui.disclosureOpenV512 ||= {};
    state.ui.disclosureOpenV512[`gate-4||data-ui-keeper-key:g4:company:search:${state?.project?.id || ""}:groups`] = true;
    state.ui.disclosureOpenV512[`gate-4||data-ui-keeper-key:g4:company:search:${state?.project?.id || ""}:group:${id}`] = true;
  } else if (control.hasAttribute("data-g4cs-remove-group")) {
    const group = g4csGroups(build).find(row => row.id === control.dataset.g4csRemoveGroup);
    if (!group || !window.confirm(`Удалить группу «${g4csText(group.name) || "без названия"}» вместе с её фразами и объявлениями?`)) return;
    build.groups = build.groups.filter(row => row !== group);
    Object.keys(build.checklist).filter(key => key.startsWith(`group:${group.id}:`)).forEach(key => delete build.checklist[key]);
  } else {
    const group = g4csGroups(build).find(row => row.id === control.dataset.g4csGroup);
    if (!group) return;
    const kind = control.dataset.g4csAdd;
    if (kind === "ads") { group.ads = Array.isArray(group.ads) && group.ads.length ? group.ads : [{}]; if (group.ads.length < G4CS_LIMITS.adMax) group.ads.push({}); }
    if (kind === "callouts") { group.callouts = g4csCallouts(group); if (group.callouts.length < G4CS_LIMITS.calloutMax) group.callouts.push(""); }
    if (kind === "sitelinks") { group.sitelinks = g4csSitelinks(group); if (group.sitelinks.length < G4CS_LIMITS.sitelinkMax) group.sitelinks.push({}); }
  }
  build.updatedAt = now;
  g4csSave();
  g4csRerender(implementation);
});

// Keep checked controls in the DOM: the publication editor reads the full
// checkbox group when saving a different platform.
const G4_MARKETING_PLATFORM_CONTROLS = [
  ["[data-g4-smm-platform-option-v335]", (node) => g4SmmPlatformIdV529(node.value)],
  ["[data-g4-product-smm-strategy-platform-v529]", (node) => node.dataset.g4ProductSmmStrategyPlatformV529],
  ["[data-g4-product-smm-idea-platform-v529]", (node) => node.dataset.g4ProductSmmIdeaPlatformV529],
  ["[data-g4-smm-idea-platform-v529]", (node) => node.dataset.g4SmmIdeaPlatformV529],
  ["[data-g4-product-smm-pair-card-v529]", (node) => node.dataset.g4ProductSmmPairCardV529],
  ["[data-g4-smm-pair-card-v529]", (node) => node.dataset.g4SmmPairCardV529],
];

function g4ApplyMarketingPlatformVisibility(roots) {
  if (activeGateId !== "gate-4") return;
  const disabled = guruMarketingVisibility();
  for (const root of roots) {
    for (const [selector, platform] of G4_MARKETING_PLATFORM_CONTROLS) {
      const nodes = root.matches(selector) ? [root] : root.querySelectorAll(selector);
      for (const node of nodes) {
        const container = node.tagName === "INPUT" ? node.closest("label") : node;
        if (container) container.hidden = !guruMarketingToolVisible(g4MarketingContentTool(platform(node)), state, disabled);
      }
    }
  }
}

new MutationObserver((mutations) => {
  const roots = mutations.flatMap((mutation) => [...mutation.addedNodes].filter((node) => node.nodeType === 1));
  if (roots.length) g4ApplyMarketingPlatformVisibility(roots);
}).observe(els.contentArea, { childList: true, subtree: true });
