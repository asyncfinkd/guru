/* Confirmed Platform deletion. All matching is by stable ID. Legacy names are
   used only to retire the exact mirror of an already identified category. */

const megaPlatformDeleteApprovalsV1 = new WeakMap();
const megaPlatformDeletePendingV1 = new Map();
const megaPlatformDeleteWritesLockedV1 = new Set();

function megaPlatformSearchAdCountV1(branch) {
  const stable = Object.values(branch?.adsByGroupIdV420 || {});
  const rows = stable.some(Array.isArray)
    ? stable : Object.values(branch?.adsRows || {});
  return rows.reduce((sum, ads) => sum + (Array.isArray(ads) ? ads.length : 0), 0);
}

function megaPlatformProductCountWordV1(count) {
  const lastTwo = Math.abs(count) % 100;
  const last = lastTwo % 10;
  return lastTwo >= 11 && lastTwo <= 14 ? "товаров"
    : last === 1 ? "товар" : last >= 2 && last <= 4 ? "товара" : "товаров";
}

function megaPlatformGate5IdCountV1(gate5, key) {
  const flatten = (value) => {
    if (Array.isArray(value)) return value.flatMap(flatten);
    if (!value || typeof value !== "object") return [];
    if (Object.hasOwn(value, "product_id") || Object.hasOwn(value, "productId")) return [value];
    return Object.values(value).flatMap(flatten);
  };
  return flatten(gate5).filter((row) => row.product_id === key || row.productId === key).length;
}

function megaPlatformDeletePlan(kind, id, workspace = state) {
  return megaPlatformDeleteCollectV1(kind, id, workspace, false);
}

function megaPlatformDeleteCollectV1(kind, id, workspace, perform) {
  const key = String(id || "");
  const project = workspace?.project || {};
  const categories = Array.isArray(project.productRegistryV185) ? project.productRegistryV185 : [];
  const products = Array.isArray(project.catalogItemsV189) ? project.catalogItemsV189 : [];
  const target = kind === "product"
    ? products.find((row) => row?.id === key)
    : kind === "category" ? categories.find((row) => row?.id === key) : null;
  if (!target || !key) return null;
  // Historical byProduct maps can also contain category IDs. A matching ID in
  // both registries is insufficient to establish which entity owns a row.
  const oppositeIdCollision = kind === "product"
    ? categories.some((row) => row?.id === key)
    : products.some((row) => row?.id === key);

  const details = [];
  const protectedDetails = [];
  const unresolved = [];
  const note = (path, count, action = null, preservesData = false) => {
    if (!count) return;
    const detail = { path, count };
    details.push(detail);
    if (!preservesData) protectedDetails.push(detail);
    if (perform && action) action();
  };
  const remove = (list, predicate, path, preservesData = false) => {
    if (!Array.isArray(list)) return;
    const count = list.filter(predicate).length;
    note(path, count, () => {
      for (let index = list.length - 1; index >= 0; index -= 1)
        if (predicate(list[index])) list.splice(index, 1);
    }, preservesData);
  };
  const drop = (object, objectKey, path, preservesData = false) => {
    if (!object || typeof object !== "object" || !Object.hasOwn(object, objectKey)) return;
    note(path, 1, () => { delete object[objectKey]; }, preservesData);
  };
  const sharedDrop = (object, objectKey, path, preservesData = false) => {
    if (!object || typeof object !== "object" || !Object.hasOwn(object, objectKey)) return;
    if (oppositeIdCollision) {
      unresolved.push({ path, reason: "Один ID есть и у товара, и у категории; владелец записи не подтверждён" });
      return;
    }
    drop(object, objectKey, path, preservesData);
  };
  const sharedRemove = (list, predicate, path) => {
    if (!Array.isArray(list)) return;
    const count = list.filter(predicate).length;
    if (oppositeIdCollision && count) {
      unresolved.push({ path: `${path}: ${count}`, reason: "Один ID есть и у товара, и у категории; владелец записей не подтверждён" });
      return;
    }
    remove(list, predicate, path);
  };
  const clear = (object, field, path, preservesData = false) => {
    if (!object || object[field] !== key) return;
    note(path, 1, () => { object[field] = ""; }, preservesData);
  };
  const sharedClear = (object, field, path) => {
    if (!object || object[field] !== key) return;
    if (oppositeIdCollision) {
      unresolved.push({ path, reason: "Один ID есть и у товара, и у категории; владелец значения не подтверждён" });
      return;
    }
    clear(object, field, path);
  };
  const gate = (gateId) => (workspace.gates || []).find((row) => row?.id === gateId);
  const allCards = (workspace.gates || []).flatMap((row) => row.cards || []);
  const platform = gate("gate-0")?.cards?.find((card) =>
    card?.megaMarketing?.platformV2)?.megaMarketing?.platformV2;
  const urls = platform?.urlsV1;
  const relations = platform?.relationsV1;
  const targetName = String(target.name || "");
  const sourceRowId = kind === "product" ? String(target.source?.rowId || "") : "";
  const pageGroup = kind === "product" ? "products" : "categories";
  const promotedManualIds = new Set((platform?.extra || [])
    .filter((row) => row?.promotedV2?.kind === kind && row.promotedV2.id === key)
    .map((row) => row.id));
  const linkedPages = (Array.isArray(workspace.linkBank) ? workspace.linkBank : [])
    .filter((link) =>
      (link?.pageRefV1?.group === pageGroup && link.pageRefV1.id === key) ||
      (link?.pageRefV1?.group === "custom" && promotedManualIds.has(link.pageRefV1.id)) ||
      (kind === "category" && urls?.onOrderCategoryId === key &&
        link?.pageRefV1?.group === "fixed" && link.pageRefV1.id === "on_order"));
  note("Банк ссылок · снятые ссылки на удаляемую страницу", linkedPages.length,
    () => linkedPages.forEach((link) => { delete link.pageRefV1; }));
  // Capture membership before removing the category from the registry. The
  // ordered list is canonical; old scalar fields are retained for migration.
  const categoryLists = new Map(kind === "category" ? products
    .filter((row) => row?.id)
    .map((row) => {
      const saved = relations?.categoryIdsByProduct?.[row.id];
      const ids = Array.isArray(saved) ? saved.slice()
        : typeof megaPlatformProductCategoryIds === "function"
          ? megaPlatformProductCategoryIds(row.id, workspace) : [];
      return [row.id, ids];
    }) : []);
  const affectedProductIds = kind === "category" ? [...categoryLists]
    .filter(([, ids]) => ids.includes(key)).map(([productId]) => productId) : [];

  // Company stores historically recorded an optional product reference.
  // Detach the reference while keeping the idea, publication and their link.
  for (const idea of workspace.gate4SmmContentV299?.ideas || [])
    sharedClear(idea, "productId", `${guruGateLabel("gate-4")} · ссылка идеи компании на позицию каталога`);
  for (const publication of workspace.gate4SmmContentV299?.publications || [])
    sharedClear(publication, "productId", `${guruGateLabel("gate-4")} · ссылка публикации компании на позицию каталога`);

  if (kind === "product") {
    remove(products, (row) => row?.id === key, "Что продаём · позиции", true);
    sharedDrop(project.productBindingsV185, key, "Gate 0 · productBindingsV185[product_id]");
    drop(project.productScopedOverridesV194, key, "Gate 0 · productScopedOverridesV194[product_id]");
    drop(project.productAudienceSelectionV1, key, `${guruGateLabel("gate-0")} · выбор ЦА продукта[product_id]`);
    drop(project.gate0ScopeUiV194?.commonMetaByProduct, key,
      "Gate 0 · commonMetaByProduct[product_id]");
    sharedDrop(workspace.projectComparison?.productsById, key,
      `${guruGateLabel("gate-1")} · сравнение продуктов[product_id]`);
    sharedDrop(workspace.ui?.gate1LandingContinuumV234?.byProduct, key,
      `${guruGateLabel("gate-1")} · карточка посадочной[product_id]`);
    sharedDrop(workspace.gate1WebmasterV295?.byProduct, key,
      `${guruGateLabel("gate-1")} · прежний Вебмастер[product_id]`);
    sharedDrop(workspace.gate3ProductJourneyV210?.openStepsByProduct, key,
      `${guruGateLabel("gate-3")} · раскрытые этапы[product_id]`);
    clear(workspace.gate3ProductJourneyV210, "selectedProductId",
      `${guruGateLabel("gate-3")} · прежний выбранный товар`);
    sharedDrop(workspace.gate3Gate4StructureV290?.byProduct, key,
      `${guruGateLabel("gate-3")} · структура ${guruGateLabel("gate-4")}[product_id]`);
    clear(workspace.gate4ProductPickV210, "selectedProductId",
      `${guruGateLabel("gate-4")} · прежний выбранный товар`);
    drop(workspace.gate4Production?.messagingV1?.byProduct, key,
      `${guruGateLabel("gate-4")} · сообщения продукта и история согласования`);
    sharedDrop(workspace.gate4Production?.readinessV225?.byProduct, key,
      `${guruGateLabel("gate-4")} · готовность[product_id]`);
    sharedDrop(workspace.gate4Production?.forecastAssumptionsByProduct, key,
      `${guruGateLabel("gate-4")} · прогноз[product_id]`);
    sharedDrop(workspace.gate4Production?.forecastAssumptionsUiV3, key,
      `${guruGateLabel("gate-4")} · интерфейс прогноза[product_id]`);
    sharedDrop(workspace.gate5?.importsByProduct, key,
      `${guruGateLabel("gate-5")} · импорты[product_id]`);
    sharedDrop(workspace.gate6Calendar?.byProduct, key,
      `${guruGateLabel("gate-6")} · календарь[product_id]`);
    sharedDrop(workspace.gate8Forecast?.byProduct, key,
      `${guruGateLabel("gate-8")} · прогноз и история[product_id]`);
    drop(urls?.products, key, "Платформа · URL товара");
    drop(relations?.categoryIdsByProduct, key, "Платформа · категории товара", true);
    for (const [categoryId, order] of Object.entries(relations?.productOrderByCategory || {})) {
      if (!Array.isArray(order) || !order.includes(key)) continue;
      note(`Платформа · порядок товаров категории ${categoryId}`, 1,
        () => { relations.productOrderByCategory[categoryId] = order.filter((id) => id !== key); }, true);
    }
    drop(relations?.primaryByProduct, key, "Платформа · основная категория товара", true);
    drop(relations?.additionalByProduct, key, "Платформа · доп. категории товара", true);
    if (project.gate0ScopeUiV194?.selectedProductId === key)
      clear(project.gate0ScopeUiV194, "selectedProductId", `${guruGateLabel("gate-0")} · выбранный товар`, true);
    clear(workspace.gate4Production, "launchProduct", `${guruGateLabel("gate-4")} · выбранный товар`);

    const scoped = project.gate0ScopedValuesV194;
    remove(scoped, (row) => row?.product_id === key,
      "Strategic Foundation · значения товара[product_id]");
    for (const card of allCards) {
      if (Array.isArray(card.pageRows)) {
        remove(card.pageRows, (row) => row?.catalogItemIdV189 === key ||
          Boolean(sourceRowId && row?.id === sourceRowId &&
            card.id === target.source?.cardId),
        `${guruGateLabel("gate-1")} · ${card.id} · карточки товара`);
      }
      for (const field of ["metrikaQualityV360", "metrikaProductV367"])
        sharedRemove(card.fields?.[field]?.perProduct,
          (row) => row?.product_id === key,
          `${guruGateLabel("gate-2")} · ${card.id} · ${field}.perProduct`);
      sharedDrop(card.currentResultsByScopeV1, "product:" + key,
        "Паспорт проекта · фактические показатели продукта");
      sharedDrop(card.controlFixationByProductV1, "product:" + key,
        "Паспорт проекта · контрольная дата продукта");
      if (card.currentResultsMeta?.positionId === key) {
        const resultRows = (card.currentResults || []).filter((row) =>
          row?.value || row?.source || row?.comment);
        note(`${guruGateLabel("gate-0")} · ${card.id} · показатели результатов товара`,
          resultRows.length, () => { card.currentResults = []; });
        note(`${guruGateLabel("gate-0")} · ${card.id} · продукт результатов`, 1, () => {
          card.currentResultsMeta = {
            ...card.currentResultsMeta, period: "", sources: "", positionId: "",
          };
        });
      }
      sharedDrop(card.legacyGate1WebmasterV295?.data?.byProduct, key,
        `${guruGateLabel("gate-1")} · ${card.id} · архив Вебмастера[product_id]`);
    }
    for (const [index, map] of (workspace.painV130?.productMaps || []).entries())
      sharedDrop(map?.items, key, `${guruGateLabel("gate-1")} · спрос[${index}].items[product_id]`);
    for (const [index, map] of (workspace.painV130?.productMaps || []).entries()) {
      const archived = map?.legacyPageItemsV237;
      const keyed = archived?.[key];
      const conflictingOwner = keyed && [keyed.mapped_product_id, keyed.data?.product_id]
        .some((ownerId) => ownerId && ownerId !== key);
      if (conflictingOwner) unresolved.push({
        path: `${guruGateLabel("gate-1")} · спрос[${index}].legacyPageItemsV237[product_id]`,
        reason: "Ключ совпадает с product_id, но вложенная запись указывает на другой товар",
      });
      else sharedDrop(archived, key,
        `${guruGateLabel("gate-1")} · спрос[${index}].legacyPageItemsV237[product_id]`);
      for (const [archiveId, entry] of Object.entries(archived || {})) {
        if (archiveId === key || !entry || typeof entry !== "object") continue;
        sharedClear(entry, "mapped_product_id",
          `${guruGateLabel("gate-1")} · спрос[${index}].legacyPageItemsV237[${archiveId}].mapped_product_id`);
        sharedClear(entry, "source_key",
          `${guruGateLabel("gate-1")} · спрос[${index}].legacyPageItemsV237[${archiveId}].source_key`);
        sharedClear(entry.data, "product_id",
          `${guruGateLabel("gate-1")} · спрос[${index}].legacyPageItemsV237[${archiveId}].data.product_id`);
      }
    }
    const archivedSemantics = workspace.painV130?.legacySemanticLevelsV264?.pageByProduct;
    const keyedSemantics = archivedSemantics?.[key];
    if (keyedSemantics?.product_id && keyedSemantics.product_id !== key)
      unresolved.push({
        path: `${guruGateLabel("gate-1")} · спрос · legacySemanticLevelsV264.pageByProduct[product_id]`,
        reason: "Ключ совпадает с product_id, но запись указывает на другой товар",
      });
    else sharedDrop(archivedSemantics, key,
      `${guruGateLabel("gate-1")} · спрос · legacySemanticLevelsV264.pageByProduct[product_id]`);
    for (const [archiveId, entry] of Object.entries(archivedSemantics || {})) {
      if (archiveId === key || !entry || typeof entry !== "object") continue;
      if (entry.product_id === key) {
        if (oppositeIdCollision)
          unresolved.push({
            path: `${guruGateLabel("gate-1")} · спрос · legacySemanticLevelsV264.pageByProduct[${archiveId}]`,
            reason: "Один ID есть и у товара, и у категории; владелец записи не подтверждён",
          });
        else drop(archivedSemantics, archiveId,
          `${guruGateLabel("gate-1")} · спрос · legacySemanticLevelsV264.pageByProduct[${archiveId}]`);
      } else sharedClear(entry, "source_key",
        `${guruGateLabel("gate-1")} · спрос · legacySemanticLevelsV264.pageByProduct[${archiveId}].source_key`);
    }
    remove(workspace.unitV130?.items, (row) =>
      Boolean(!oppositeIdCollision && row?.product_id === key || sourceRowId && row?.sourceItemId === sourceRowId &&
        row?.catalogKind !== "direction"),
      `${guruGateLabel("gate-1")} · юнит экономика товара`);
    sharedRemove(workspace.unitV130?.items, (row) =>
      row?.sourceItemId === key || row?.productKey === key,
    `${guruGateLabel("gate-1")} · юнит экономика товара по старому ID`);
    for (const article of workspace.gate1BlogV304?.articles || [])
      remove(article?.product_links, (row) => row?.product_id === key,
        `${guruGateLabel("gate-1")} · блог «${article.title || article.id || "статья"}» · связи товара`);
    const normalized = typeof normalizeAspectKey === "function"
      ? normalizeAspectKey(key) : key;
    const keyCollision = oppositeIdCollision || [...products, ...categories].some((row) => row?.id !== key &&
      (typeof normalizeAspectKey === "function" ? normalizeAspectKey(row.id) : row.id)
        === normalized);
    const searchBranch = workspace.gate4SearchBuild?.[normalized];
    if (searchBranch && keyCollision)
      unresolved.push({ path: `${guruGateLabel("gate-4")} Search · ${normalized}`,
        reason: "Ключ совпадает с другим product_id после нормализации" });
    if (searchBranch && !keyCollision) {
      note(`${guruGateLabel("gate-4")} Search · сборка товара`, 1,
        () => { delete workspace.gate4SearchBuild[normalized]; });
      note(`${guruGateLabel("gate-4")} Search · группы`, (searchBranch.groupRows || []).length);
      note(`${guruGateLabel("gate-4")} Search · объявления`, megaPlatformSearchAdCountV1(searchBranch));
    }
    const rsyaBranch = workspace.gate4Rsya?.[normalized];
    const rsyaMixed = (rsyaBranch?.groups || []).some((group) =>
      group?.product_id && group.product_id !== key);
    if (rsyaBranch && (keyCollision || rsyaMixed))
      unresolved.push({ path: `${guruGateLabel("gate-4")} РСЯ · ${normalized}`,
        reason: keyCollision ? "Ключ совпадает с другим product_id после нормализации" :
          "В ветке есть группы с другим product_id" });
    if (rsyaBranch && !keyCollision && !rsyaMixed) {
      note(`${guruGateLabel("gate-4")} РСЯ · сборка товара`, 1,
        () => { delete workspace.gate4Rsya[normalized]; });
      note(`${guruGateLabel("gate-4")} РСЯ · группы`, (rsyaBranch.groups || []).length);
      note(`${guruGateLabel("gate-4")} РСЯ · объявления`, (rsyaBranch.groups || [])
        .reduce((sum, group) => sum + (group.ads || []).length, 0));
    }
    for (const [branchId, branch] of Object.entries(workspace.gate4Rsya || {})) {
      if (branchId === normalized && !rsyaMixed && !keyCollision) continue;
      sharedRemove(branch?.groups, (row) => row?.product_id === key,
        `${guruGateLabel("gate-4")} РСЯ · ${branchId} · группы товара`);
    }
    const campaigns = workspace.gate4Production?.campaigns || {};
    const matchingCampaigns = Object.entries(campaigns).filter(([, row]) =>
      row?.product === key || row?.product_id === key || row?.productId === key);
    for (const [branchId, row] of Object.entries(campaigns))
      if (branchId.startsWith(`${normalized}_`) &&
          !row?.product && !row?.product_id && !row?.productId)
        unresolved.push({ path: `${guruGateLabel("gate-4")} · кампания ${branchId}`,
          reason: "Нет подтверждённого product_id" });
    const campaignKeys = matchingCampaigns.map(([branchId]) => branchId);
    if (oppositeIdCollision && matchingCampaigns.length)
      unresolved.push({ path: `${guruGateLabel("gate-4")} · кампании с общим ID: ${matchingCampaigns.length}`,
        reason: "Один ID есть и у товара, и у категории" });
    else note(`${guruGateLabel("gate-4")} · кампании товара`, matchingCampaigns.length, () =>
      campaignKeys.forEach((branchId) => { delete campaigns[branchId]; }));
    sharedRemove(workspace.gate4?.implementations,
      (row) => row?.product_id === key || row?.productId === key,
      `${guruGateLabel("gate-4")} · реализации товара`);

    // Gate 5 reports and setup are owned by campaign identifiers rather than
    // product_id. Remove only records whose campaign belongs to this product.
    const g5 = workspace.gate5 || {};
    if (oppositeIdCollision) {
      const count = megaPlatformGate5IdCountV1(g5, key);
      if (count) unresolved.push({ path: `${guruGateLabel("gate-5")} · записи с общим ID: ${count}`,
        reason: "Один ID есть и у товара, и у категории; кампании оставлены для сверки" });
    } else {
    const ownedCampaigns = (g5.campaignRegistry || []).filter((row) =>
      row?.product_id === key || row?.productId === key);
    const internalIds = new Set(ownedCampaigns.map((row) => String(row.id || "")).filter(Boolean));
    const cabinetIds = megaPlatformExclusiveCabinetIdsV2(g5.campaignRegistry, ownedCampaigns);
    const owner = (row) => row?.product_id || row?.productId;
    const ownsInternal = (row) => internalIds.has(String(row?.campaignId || ""));
    const ownsCabinet = (row) => cabinetIds.has(String(row?.campaignId || ""));
    const ownsSetup = (row) => !owner(row) && (ownsCabinet(row) || cabinetIds.has(String(row?.id || "")));
    const ownsAny = (row) => owner(row) ? owner(row) === key : ownsInternal(row) || ownsCabinet(row);
    remove(g5.campaignRegistry,
      (row) => row?.product_id === key || row?.productId === key,
      `${guruGateLabel("gate-5")} · реестр кампаний товара`);
    for (const field of ["periodSnapshots", "assessments", "goals", "links",
      "iterations", "comparisons", "finalDecisions"])
      remove(g5[field], ownsAny, `${guruGateLabel("gate-5")} · ${field}`);
    for (const [reportName, rows] of Object.entries(g5.reports || {}))
      remove(rows, ownsAny, `${guruGateLabel("gate-5")} · отчёт ${reportName}`);
    for (const [groupName, rows] of Object.entries(g5.setup || {}))
      if (rows && typeof rows === "object" && !Array.isArray(rows))
        for (const [rowId, row] of Object.entries(rows))
          if (ownsAny(row) || ownsSetup(row))
            drop(rows, rowId, `${guruGateLabel("gate-5")} · настройка ${groupName}`);
    for (const [groupName, rows] of Object.entries(g5.yandexDirect || {})) {
      if (Array.isArray(rows) && groupName === "imports") {
        const ids = (row) => String(row?.campaignId || "").split(",")
          .map((value) => value.trim()).filter(Boolean);
        remove(rows, (row) => ownsAny(row) ||
          !owner(row) && ids(row).length > 0 && ids(row).every((value) => cabinetIds.has(value)),
        `${guruGateLabel("gate-5")} · Яндекс Директ imports`);
        for (const row of rows) {
          const values = ids(row);
          const owned = values.filter((value) => cabinetIds.has(value));
          if (!owned.length || owned.length === values.length) continue;
          note(`${guruGateLabel("gate-5")} · смешанный документ импорта · снята связь кампании`, 1,
            () => { row.campaignId = values.filter((value) => !cabinetIds.has(value)).join(","); });
        }
      } else if (Array.isArray(rows)) remove(rows, ownsAny,
        `${guruGateLabel("gate-5")} · Яндекс Директ ${groupName}`);
      else if (rows && typeof rows === "object")
        for (const [rowId, row] of Object.entries(rows))
          if (ownsAny(row) || ownsSetup(row)) drop(rows, rowId,
            `${guruGateLabel("gate-5")} · Яндекс Директ ${groupName}`);
    }
    }
  } else {
    remove(categories, (row) => row?.id === key, "Что продаём · категория", true);
    const binding = project.productBindingsV185?.[key];
    sharedDrop(project.productBindingsV185, key, "Gate 0 · productBindingsV185[category_id]",
      !megaPlatformDeleteHasOwnCategoryBindingV1(binding, project, workspace.sharedEvidence, categories, key));
    sharedDrop(project.productScopedOverridesV194, key,
      `${guruGateLabel("gate-0")} · прежний category_id в overrides`);
    sharedDrop(workspace.projectComparison?.productsById, key,
      `${guruGateLabel("gate-1")} · прежнее сравнение категории`);
    sharedDrop(workspace.gate1WebmasterV295?.byProduct, key,
      `${guruGateLabel("gate-1")} · прежний Вебмастер категории`);
    sharedDrop(workspace.gate3ProductJourneyV210?.openStepsByProduct, key,
      `${guruGateLabel("gate-3")} · прежние этапы категории`);
    sharedDrop(workspace.gate3Gate4StructureV290?.byProduct, key,
      `${guruGateLabel("gate-3")} · прежняя структура категории`);
    sharedDrop(workspace.gate4Production?.readinessV225?.byProduct, key,
      `${guruGateLabel("gate-4")} · прежняя готовность категории`);
    sharedDrop(workspace.gate4Production?.forecastAssumptionsByProduct, key,
      `${guruGateLabel("gate-4")} · прежний прогноз категории`);
    sharedDrop(workspace.gate4Production?.forecastAssumptionsUiV3, key,
      `${guruGateLabel("gate-4")} · интерфейс прежнего прогноза категории`);
    sharedDrop(workspace.gate5?.importsByProduct, key,
      `${guruGateLabel("gate-5")} · прежние импорты категории`);
    sharedDrop(workspace.gate6Calendar?.byProduct, key,
      `${guruGateLabel("gate-6")} · прежний календарь категории`);
    sharedDrop(workspace.gate8Forecast?.byProduct, key,
      `${guruGateLabel("gate-8")} · прежний прогноз категории`);
    drop(urls?.categories, key, "Платформа · URL категории");
    drop(relations?.productOrderByCategory, key, "Платформа · порядок товаров категории", true);
    if (urls?.onOrderCategoryId === key) {
      drop(urls?.fixed, "on_order", "Платформа · URL «На заказ»");
      clear(urls, "onOrderCategoryId", "Платформа · категория «На заказ»");
    }
    const scoped = project.gate0ScopedValuesV194;
    remove(scoped, (row) => row?.category_id === key && row?.scope === "category",
      "Strategic Foundation · значения категории[category_id]");
    if (Array.isArray(scoped)) {
      const retained = scoped.filter((row) => row?.category_id === key && row?.scope !== "category");
      note("Strategic Foundation · обновляемые ссылки товара на категорию",
        retained.length, () => retained.forEach((row) => { row.category_id = ""; }), true);
    }
    if (Array.isArray(products)) {
      const affected = products.filter((row) => row?.categoryId === key);
      note("Что продаём · очищаемые прежние ссылки товаров на категорию", affected.length,
        () => affected.forEach((row) => { row.categoryId = ""; }), true);
    }
    if (relations?.categoryIdsByProduct) {
      note("Платформа · связи товаров с удаляемой категорией",
        affectedProductIds.length, () => affectedProductIds.forEach((productId) => {
          relations.categoryIdsByProduct[productId] = (categoryLists.get(productId) || [])
            .filter((categoryId) => categoryId !== key);
        }), true);
    }
    if (relations?.primaryByProduct) {
      const affected = Object.entries(relations.primaryByProduct)
        .filter(([, categoryId]) => categoryId === key);
      note("Платформа · прежние основные ссылки на категорию", affected.length,
        () => affected.forEach(([productId]) => { relations.primaryByProduct[productId] = ""; }), true);
    }
    if (relations?.additionalByProduct) {
      for (const [productId, extras] of Object.entries(relations.additionalByProduct)) {
        if (!Array.isArray(extras) || !extras.includes(key)) continue;
        note("Платформа · удаляемые доп. привязки товара", 1,
          () => { relations.additionalByProduct[productId] = extras.filter((id) => id !== key); }, true);
      }
    }
    clear(project.gate0ScopeUiV194, "selectedCategoryId",
      `${guruGateLabel("gate-0")} · выбранная категория`, true);
    drop(project.catalogUiV191?.collapsedGroupsV193, key,
      `${guruGateLabel("gate-0")} · раскрытие категории`, true);

    for (const card of allCards) {
      if (card.id === "card-22")
        remove(card.pageRows, (row) => row?.categoryId === key,
          `${guruGateLabel("gate-1")} · карточка категории`);
      else if (Array.isArray(card.pageRows)) {
        const affected = card.pageRows.filter((row) => row?.categoryId === key);
        note(`${guruGateLabel("gate-1")} · ${card.id} · привязки страниц товара к категории`,
          affected.length, () => affected.forEach((row) => { row.categoryId = ""; }));
      }
      for (const row of card.pageRows || []) {
        drop(row.catalogHubShowcaseV502, key,
          `${guruGateLabel("gate-1")} · ${card.id} · витрина категории`);
        drop(row.homeSegmentImagesV509, key,
          `${guruGateLabel("gate-1")} · ${card.id} · изображение категории`);
      }
      sharedClear(card.currentResultsMeta, "productId",
        `${guruGateLabel("gate-0")} · ${card.id} · прежняя категория результатов`);
      for (const field of ["metrikaQualityV360", "metrikaProductV367"])
        sharedRemove(card.fields?.[field]?.perProduct,
          (row) => row?.product_id === key,
          `${guruGateLabel("gate-2")} · ${card.id} · прежние цели категории`);
    }
    // Direction-level pain rows contain product-specific items. Keep those
    // items in an uncategorized shell so deleting a category cannot erase
    // surviving product semantics.
    for (const [index, map] of (workspace.painV130?.productMaps || []).entries()) {
      if (map?.product_id !== key && map?.category_id !== key) continue;
      if (oppositeIdCollision && map?.category_id !== key) {
        unresolved.push({ path: `${guruGateLabel("gate-1")} · спрос[${index}] · product_id`,
          reason: "ID также принадлежит сохранённому товару; направление не подтверждено category_id" });
        continue;
      }
      const survivingIds = new Set(products.map(({ id }) => id));
      const belongsToProduct = ([id, data]) => survivingIds.has(data?.product_id) ||
        survivingIds.has(data?.mapped_product_id) || survivingIds.has(id);
      const retainedItems = Object.entries(map.items || {}).filter(belongsToProduct);
      const retainedArchives = Object.entries(map.legacyPageItemsV237 || {}).filter(belongsToProduct);
      note(`${guruGateLabel("gate-1")} · спрос[${index}] · данные категории`, 1, () => {
        const maps = workspace.painV130.productMaps;
        const position = maps.indexOf(map);
        if (position < 0) return;
        if (retainedItems.length || retainedArchives.length) maps[position] = {
          product_id: "", category_id: "", product: "Без категории",
          items: Object.fromEntries(retainedItems),
          ...(retainedArchives.length ? { legacyPageItemsV237: Object.fromEntries(retainedArchives) } : {}),
        };
        else maps.splice(position, 1);
      });
      note(`${guruGateLabel("gate-1")} · спрос[${index}] · сохранённые данные товаров`,
        retainedItems.length);
    }
    const units = workspace.unitV130?.items;
    const legacyDirectionNames = new Set(megaPlatformUniqueDeleteNamesV2(target, categories, products));
    remove(units, (row) => (row?.catalogKind === "direction" || row?.type === "direction") &&
      (row.product_id === key || !row.product_id && legacyDirectionNames.has(row.productKey || row.name)),
    `${guruGateLabel("gate-1")} · юнит экономика категории`);
    if (Array.isArray(units)) {
      const affected = units.filter((row) => row && row.catalogKind !== "direction" && row.type !== "direction" &&
        (row.product_id === key || legacyDirectionNames.has(row.directionKey)));
      if (oppositeIdCollision && affected.length)
        unresolved.push({ path: `${guruGateLabel("gate-1")} · юнит экономика · product_id: ${affected.length}`,
          reason: "ID также принадлежит сохранённому товару" });
      else note(`${guruGateLabel("gate-1")} · юнит экономика сохранённых товаров · снимаем категорию`,
        affected.length, () => affected.forEach((row) => {
          if (row.product_id === key) row.product_id = "";
          if (legacyDirectionNames.has(row.directionKey)) row.directionKey = "";
        }));
    }
    // Historical category-level campaign branches may still exist. Exact ID
    // ownership is safe; a branch keyed only by the category name is not.
    const normalized = typeof normalizeAspectKey === "function"
      ? normalizeAspectKey(key) : key;
    const collision = oppositeIdCollision || [...products, ...categories].some((row) => row?.id !== key &&
      (typeof normalizeAspectKey === "function" ? normalizeAspectKey(row.id) : row.id)
        === normalized);
    const categorySearch = workspace.gate4SearchBuild?.[normalized];
    if (categorySearch && collision)
      unresolved.push({ path: `${guruGateLabel("gate-4")} Search · ${normalized}`,
        reason: "Нормализованный ключ совпадает с другим ID" });
    if (categorySearch && !collision) {
      note(`${guruGateLabel("gate-4")} Search · прежняя сборка категории`, 1,
        () => { delete workspace.gate4SearchBuild[normalized]; });
      note(`${guruGateLabel("gate-4")} Search · группы категории`, (categorySearch.groupRows || []).length);
      note(`${guruGateLabel("gate-4")} Search · объявления категории`, megaPlatformSearchAdCountV1(categorySearch));
    }
    const categoryRsya = workspace.gate4Rsya?.[normalized];
    const mixedRsya = (categoryRsya?.groups || []).some((group) =>
      group?.product_id && group.product_id !== key);
    if (categoryRsya && (collision || mixedRsya))
      unresolved.push({ path: `${guruGateLabel("gate-4")} РСЯ · ${normalized}`,
        reason: collision ? "Нормализованный ключ совпадает с другим ID" :
          "Есть группы товаров, которые должны сохраниться" });
    if (categoryRsya && !collision && !mixedRsya) {
      note(`${guruGateLabel("gate-4")} РСЯ · прежняя сборка категории`, 1,
        () => { delete workspace.gate4Rsya[normalized]; });
      note(`${guruGateLabel("gate-4")} РСЯ · группы категории`, (categoryRsya.groups || []).length);
      note(`${guruGateLabel("gate-4")} РСЯ · объявления категории`, (categoryRsya.groups || [])
        .reduce((sum, group) => sum + (group.ads || []).length, 0));
    }
    const nameKey = typeof normalizeAspectKey === "function"
      ? normalizeAspectKey(targetName) : targetName;
    if (nameKey !== normalized && workspace.gate4SearchBuild?.[nameKey])
      unresolved.push({ path: `${guruGateLabel("gate-4")} Search · ${nameKey}`,
        reason: "Старая ветка названа текстом категории, владелец не подтверждён ID" });
    if (nameKey !== normalized && workspace.gate4Rsya?.[nameKey])
      unresolved.push({ path: `${guruGateLabel("gate-4")} РСЯ · ${nameKey}`,
        reason: "Старая ветка названа текстом категории, владелец не подтверждён ID" });
    for (const [branchId, branch] of Object.entries(workspace.gate4Rsya || {})) {
      if (branchId === normalized) continue;
      const count = (branch?.groups || []).filter((group) => group?.product_id === key).length;
      if (count) unresolved.push({ path: `${guruGateLabel("gate-4")} РСЯ · ${branchId} · ${count} групп`,
        reason: "Группы помечены category_id, но ветка может принадлежать сохранённому товару" });
    }
    const campaigns = workspace.gate4Production?.campaigns || {};
    const categoryCampaignKeys = Object.entries(campaigns)
      .filter(([, row]) => row?.product === key || row?.product_id === key ||
        row?.productId === key).map(([campaignKey]) => campaignKey);
    if (oppositeIdCollision && categoryCampaignKeys.length)
      unresolved.push({ path: `${guruGateLabel("gate-4")} · кампании с общим ID: ${categoryCampaignKeys.length}`,
        reason: "Один ID есть и у товара, и у категории" });
    else note(`${guruGateLabel("gate-4")} · прежние кампании категории`, categoryCampaignKeys.length,
      () => categoryCampaignKeys.forEach((campaignKey) => { delete campaigns[campaignKey]; }));
    for (const [campaignKey, campaign] of Object.entries(campaigns))
      if (!campaign?.product_id && !campaign?.productId && legacyDirectionNames.has(campaign?.product))
        drop(campaigns, campaignKey, `${guruGateLabel("gate-4")} · прежняя кампания категории`);
    const legacyGate5 = workspace.gate5 || {};
    if (oppositeIdCollision) {
      const count = megaPlatformGate5IdCountV1(legacyGate5, key);
      if (count) unresolved.push({ path: `${guruGateLabel("gate-5")} · записи с общим ID: ${count}`,
        reason: "Один ID есть и у товара, и у категории; кампании оставлены для сверки" });
    } else {
    const categoryGate5Campaigns = (legacyGate5.campaignRegistry || []).filter((row) =>
      row?.product_id === key || row?.productId === key);
    const internalIds = new Set(categoryGate5Campaigns.map((row) => String(row.id || ""))
      .filter(Boolean));
    const cabinetIds = megaPlatformExclusiveCabinetIdsV2(legacyGate5.campaignRegistry, categoryGate5Campaigns);
    const owner = (row) => row?.product_id || row?.productId;
    const ownedByCategory = (row) => owner(row) ? owner(row) === key :
      internalIds.has(String(row?.campaignId || "")) ||
      cabinetIds.has(String(row?.campaignId || ""));
    remove(legacyGate5.campaignRegistry,
      (row) => row?.product_id === key || row?.productId === key,
      `${guruGateLabel("gate-5")} · прежние кампании категории`);
    for (const field of ["periodSnapshots", "assessments", "goals", "links",
      "iterations", "comparisons", "finalDecisions"])
      remove(legacyGate5[field], ownedByCategory,
        `${guruGateLabel("gate-5")} · прежние данные категории · ${field}`);
    for (const [reportName, rows] of Object.entries(legacyGate5.reports || {}))
      remove(rows, ownedByCategory,
        `${guruGateLabel("gate-5")} · прежний отчёт категории ${reportName}`);
    for (const [groupName, rows] of Object.entries(legacyGate5.setup || {}))
      if (rows && typeof rows === "object" && !Array.isArray(rows))
        for (const [rowId, row] of Object.entries(rows))
          if (ownedByCategory(row) || !owner(row) && cabinetIds.has(String(row?.id || "")))
            drop(rows, rowId, `${guruGateLabel("gate-5")} · прежняя настройка категории ${groupName}`);
    for (const [groupName, rows] of Object.entries(legacyGate5.yandexDirect || {})) {
      if (Array.isArray(rows)) remove(rows, ownedByCategory,
        `${guruGateLabel("gate-5")} · прежний Яндекс Директ категории ${groupName}`);
      else if (rows && typeof rows === "object")
        for (const [rowId, row] of Object.entries(rows))
          if (ownedByCategory(row) || !owner(row) && cabinetIds.has(String(row?.id || "")))
            drop(rows, rowId,
              `${guruGateLabel("gate-5")} · прежний Яндекс Директ категории ${groupName}`);
    }
    }
    // Exact legacy category mirror. Sync functions otherwise recreate the
    // removed category from whatSell/whatSellExtra during the next render.
    const remainingNames = categories.filter((row) => row?.id !== key)
      .map((row) => String(row.name || "")).filter(Boolean);
    const legacyNames = [project.whatSell,
      ...(Array.isArray(project.whatSellExtra) ? project.whatSellExtra : [])];
    if (JSON.stringify(legacyNames.filter(Boolean)) !== JSON.stringify(remainingNames))
      note(`${guruGateLabel("gate-0")} · прежний список «Что продаём»`, 1, () => {
        project.whatSell = remainingNames[0] || "";
        project.whatSellExtra = remainingNames.slice(1);
        if (workspace.sharedEvidence) workspace.sharedEvidence.что_продаем = project.whatSell;
      }, true);
    if (project.productMainJtbds?.[targetName] !== undefined &&
        !categories.some((row) => row.id !== key && row.name === targetName)) {
      const legacyJtbd = project.productMainJtbds[targetName];
      if (legacyJtbd === "" || typeof legacyJtbd === "string" && legacyDirectionNames.has(targetName) &&
          !products.some((item) => item.name === targetName))
        drop(project.productMainJtbds, targetName,
          `${guruGateLabel("gate-0")} · прежний JTBD категории по названию`, true);
      else if (!oppositeIdCollision && legacyJtbd && typeof legacyJtbd === "object" &&
          (legacyJtbd.productId === key || legacyJtbd.categoryId === key))
        drop(project.productMainJtbds, targetName,
          `${guruGateLabel("gate-0")} · прежний JTBD категории по названию`);
      else unresolved.push({ path: `${guruGateLabel("gate-0")} · прежний JTBD «${targetName}»`,
        reason: "Ключ основан на названии; category_id записи не подтверждён" });
    }
    for (const [name, offer] of Object.entries(project.offersV2?.productOffers || {})) {
      if (offer?.productId === key) sharedDrop(project.offersV2.productOffers, name,
        `${guruGateLabel("gate-0")} · прежний оффер категории по названию`,
        !megaPlatformDeleteHasContentV1(offer, ["productId"]));
    }
    for (const [name, landing] of Object.entries(platform?.landings || {})) {
      if (landing?.productId === key) sharedDrop(platform.landings, name,
        "Платформа · прежняя посадочная категории по названию",
        !megaPlatformDeleteHasContentV1(landing, ["productId"]));
    }
    for (const overrides of Object.values(project.productScopedOverridesV194 || {}))
      if (overrides && typeof overrides === "object") {
        const affected = Object.values(overrides).filter((row) => row?.category_id === key);
        note(`${guruGateLabel("gate-0")} · прежние производные ссылки на категорию`, affected.length,
          () => affected.forEach((row) => { row.category_id = ""; }));
      }
  }

  // A page promoted from a manual row belongs to its category/product. Keep
  // the original row for migration until this confirmed, system-wide delete.
  // Match the promotion marker by stable ID, never by its editable name.
  const promotedRow = (row) => row?.promotedV2?.kind === kind &&
    String(row.promotedV2.id || "") === key;
  const promotedRows = (platform?.extra || []).filter(promotedRow);
  const promotedRowIds = [...new Set(promotedRows.map((row) =>
    String(row?.id || "")).filter(Boolean))];
  remove(platform?.extra, promotedRow,
    "Платформа · исходные строки добавленных страниц");
  for (const rowId of promotedRowIds) {
    if ((platform?.extra || []).some((row) =>
        row?.id === rowId && !promotedRow(row))) {
      unresolved.push({ path: `Платформа · старый URL добавленной страницы ${rowId}`,
        reason: "Тот же ID использует другая ручная страница; владелец URL не подтверждён" });
      continue;
    }
    drop(urls?.custom, rowId,
      "Платформа · старый URL добавленной страницы");
  }

  // Other manual pages survive; only their target is cleared. Audit landing
  // rows survive as pages too, retaining their URL and own content.
  if (Array.isArray(platform?.extra)) {
    const affected = platform.extra.filter((row) => !promotedRow(row) && row?.targetV1?.kind ===
      (kind === "product" ? "products" : "categories") && row?.targetV1?.id === key);
    note("Платформа · очищаемые привязки «Для чего»", affected.length,
      () => affected.forEach((row) => { row.targetV1 = null; }));
  }
  const targetKind = kind === "product" ? "products" : "categories";
  const auditExtra = Object.values(platform?.auditExtraV1 || {});
  const auditBindings = auditExtra.filter((row) =>
    row?.targetV1?.kind === targetKind && row?.targetV1?.id === key);
  note("Платформа · привязки аудитных лендингов «Для чего»",
    auditBindings.length,
    () => auditBindings.forEach((row) => { row.targetV1 = null; }));
  for (const card of gate("gate-1")?.cards || []) {
    if (card.id !== "card-32") continue;
    const rows = (card.pageRows || []).filter((row) =>
      row?.targetV1?.kind === targetKind && row?.targetV1?.id === key);
    note(`${guruGateLabel("gate-1")} · лендинги · привязка «Для чего»`, rows.length,
      () => rows.forEach((row) => { row.targetV1 = null; }));
  }

  return { kind, id: key, name: targetName, details, protectedDetails, unresolved,
    affectedProducts: affectedProductIds.length };
}

function megaPlatformExclusiveCabinetIdsV2(campaigns, owned) {
  const deleted = new Set(owned);
  const kept = new Set((campaigns || []).filter((row) => !deleted.has(row)).map((row) => String(row.cabinetId || "")));
  return new Set(owned.map((row) => String(row.cabinetId || "")).filter((id) => id && !kept.has(id)));
}

function megaPlatformUniqueDeleteNamesV2(target, categories, products) {
  return [target.name, ...(target.legacyNames || [])].filter((name) => name &&
    ![...categories, ...products].some((row) => row !== target &&
      (row.name === name || row.legacyNames?.includes(name))));
}

function megaPlatformDeleteHasContentV1(value, ignore = []) {
  if (value && typeof value === "object")
    return Object.entries(value).some(([key, entry]) => !ignore.includes(key) && megaPlatformDeleteHasContentV1(entry));
  return value != null && value !== "" && value !== false;
}

function megaPlatformDeleteHasOwnCategoryBindingV1(binding, project, evidence, categories, removedId) {
  if (megaPlatformDeleteHasContentV1(binding, ["_v185Migrated", "audiences", "goal"])) return true;
  const sharedAudience = [project.targetSegment || evidence?.["кому_продаем"],
    ...(Array.isArray(project.targetSegmentExtra) ? project.targetSegmentExtra : [])]
    .map(guruV185Text).filter(Boolean);
  // The old company audience mirror follows the first canonical category.
  // Removing that source is safe only for audiences kept by the next one.
  const inheritedAudience = categories[0]?.id === removedId && categories[1]
    ? (project.productBindingsV185?.[categories[1].id]?.audiences || []).map((row) => row.text)
    : sharedAudience;
  const audiences = Array.isArray(binding?.audiences) ? binding.audiences : [];
  const hasAudience = audiences.some((row) => megaPlatformDeleteHasContentV1(row) &&
    (!row?.shared || !inheritedAudience.includes(row.text) || megaPlatformDeleteHasContentV1(row, ["text", "shared"])));
  const inheritedGoalFields = new Set(G8_PROJECT_GOAL_FIELDS.map(([key]) => key));
  return hasAudience || Object.entries(binding?.goal || {}).some(([key, value]) =>
    megaPlatformDeleteHasContentV1(value) && (!inheritedGoalFields.has(key) || value !== project[key]));
}

// Current scoped records also occur in newer Gate branches and AI stores.
// Whole rows require an explicit owner. Shared rows retain their other scopes.
function megaPlatformDeleteRelationsV2(plan, workspace, removedCampaigns, removedSnapshots) {
  const { id, kind } = plan;
  const products = kind === "product";
  const other = workspace.project[products ? "productRegistryV185" : "catalogItemsV189"] || [];
  const ambiguous = other.some((entry) => entry.id === id);
  const scopedKey = `${kind}:${id}`;
  const productFields = ["product_id", "productId", "catalogItemIdV189"];
  const categoryFields = ["category_id", "categoryId"];
  const ownFields = products ? productFields : categoryFields;
  const refKey = /^(?:(?:source|target|mapped|related|primary|selected|owner|parent)?(?:product|category)(?:_?(?:id|key))?|ref|source_key|sourceItemId)$/i;
  const refs = new Set([id, scopedKey]);
  const visited = new WeakSet();
  const explicitOwners = (row, fields) => fields.map((field) => row?.[field]).filter(Boolean);
  const exclusivelyOwned = (row) => {
    if (!row || typeof row !== "object" || Array.isArray(row)) return false;
    const scope = row.calendarProductIds ?? row.productIds;
    if (Array.isArray(scope) && scope.length) {
      if (scope.some((owner) => owner !== id)) return false;
      if (products && (row.calendarProductIds || row.scope === "product")) return true;
    }
    const owners = explicitOwners(row, ownFields);
    const productOwners = explicitOwners(row, productFields);
    return (owners.length > 0 && owners.every((owner) => owner === id) &&
      (products || productOwners.every((owner) => owner === id))) ||
      (!products && !ambiguous && !owners.length && productOwners.length > 0 && productOwners.every((owner) => owner === id));
  };
  const count = (value, parentKey = "") => {
    if (!value || typeof value !== "object" || visited.has(value)) return 0;
    visited.add(value);
    let total = 0;
    if (Array.isArray(value)) {
      const scopedIds = /^(?:calendar|additional|linked|related)?(?:product|category)_?ids$/i.test(parentKey);
      for (let index = value.length - 1; index >= 0; index -= 1) {
        if (exclusivelyOwned(value[index]) || scopedIds && !ambiguous && refs.has(value[index])) {
          total += 1;
          value.splice(index, 1);
        } else total += count(value[index], parentKey);
      }
      return total;
    }
    for (const [key, entry] of Object.entries(value)) {
      const owners = [...explicitOwners(entry, productFields), ...explicitOwners(entry, categoryFields),
        ...explicitOwners(entry?.data, productFields), entry?.mapped_product_id].filter((owner) => owner && owner !== id);
      const soleLink = ["reportResultLink", "forecastLink"].includes(key) && entry &&
        (removedCampaigns.has(entry.campaignId) || removedSnapshots.has(entry.snapshotId) ||
          explicitOwners(entry, ownFields).includes(id));
      const deadCampaign = ["campaignId", "campaign_id"].includes(key) && removedCampaigns.has(entry);
      const deadSnapshot = ["snapshotId", "snapshot_id"].includes(key) && removedSnapshots.has(entry);
      const compositeUiKey = /^(?:disclosureOpenV512|g1DisclosureOpenV512|lastStep|openedByKey)$/.test(parentKey) &&
        key.split(":").includes(id) && !ambiguous;
      const keyed = key === scopedKey || products && key.startsWith(id + ":product:") ||
        !ambiguous && key === id || compositeUiKey;
      if (keyed && owners.length && !exclusivelyOwned(entry)) {
        const owner = owners[0];
        if (!Object.hasOwn(value, owner)) value[owner] = entry;
        else if (value[owner] && typeof value[owner] === "object") gate1PainMergePreferredV237(value[owner], entry, []);
        delete value[key];
        total += 1 + count(entry, owner);
      } else if (soleLink || keyed ||
          entry?.group === (products ? "products" : "categories") && entry.id === id) {
        total += 1;
        delete value[key];
      } else if (deadCampaign || deadSnapshot || refs.has(entry) &&
          (ownFields.includes(key) || entry === scopedKey || !ambiguous && refKey.test(key))) {
        total += 1;
        value[key] = "";
      } else total += count(entry, key);
    }
    return total;
  };
  const record = (value, path) => {
    const total = count(value);
    if (total) plan.details.push({ path, count: total });
  };
  for (const gate of workspace.gates || []) record(gate, guruGateLabel(gate.id) + " · дополнительные связи");
  const legacyGates = { painV130: "gate-1", unitV130: "gate-1", projectComparison: "gate-1" };
  for (const [key, value] of Object.entries(workspace)) {
    const gate = legacyGates[key] || (/^gate[0-8]/.test(key) ? "gate-" + key[4] : "");
    if (gate) record(value, guruGateLabel(gate) + " · дополнительные данные");
  }
  for (const [key, value] of Object.entries(workspace.project)) {
    if (/^(?:gate[0-8]|aiGate0V1|aiUnitEconomicsV1)/.test(key))
      record(value, "Паспорт и Gate · связанные настройки");
  }
  record(workspace.ui, "Навигация · ссылки и настройки");
  record(workspace.linkBank, "Банк ссылок · связи с каталогом");
}

function megaPlatformMoveMixedCampaignGroupsV2(id, workspace) {
  const sourceKey = normalizeAspectKey(id);
  const survivors = new Set((workspace.project.catalogItemsV189 || []).map(({ id }) => id));
  survivors.delete(id);
  for (const [branches, field] of [[workspace.gate4Rsya, "groups"], [workspace.gate4SearchBuild, "groupRows"]]) {
    const source = branches?.[sourceKey];
    if (!Array.isArray(source?.[field])) continue;
    const owner = (group) => group?.product_id || group?.productId;
    const moving = source[field].filter((group) => survivors.has(owner(group)) && normalizeAspectKey(owner(group)) !== sourceKey);
    for (const group of moving) {
      const destination = (branches[normalizeAspectKey(owner(group))] ||= {});
      const groups = (destination[field] ||= []);
      const existing = groups.find((entry) => group.id && entry.id === group.id);
      if (existing) gate1PainMergePreferredV237(existing, group, []);
      else groups.push(group);
      for (const map of ["adsByGroupIdV420", "adsRows"]) {
        const key = Object.hasOwn(source[map] || {}, group.id) ? group.id : group.name;
        if (!key || !Object.hasOwn(source[map] || {}, key)) continue;
        const ads = (destination[map] ||= {});
        if (!Object.hasOwn(ads, key)) ads[key] = source[map][key];
        else if (Array.isArray(ads[key]) && Array.isArray(source[map][key])) {
          const ids = new Set(ads[key].map((row) => row.id).filter(Boolean));
          ads[key].push(...source[map][key].filter((row) => !row.id || !ids.has(row.id)));
        }
      }
    }
    source[field] = source[field].filter((group) => !moving.includes(group));
  }
}

function megaPlatformDeleteSystemV2(kind, id, workspace) {
  const working = structuredClone(workspace);
  megaPlatformMoveMixedCampaignGroupsV2(id, working);
  const plan = megaPlatformDeleteCollectV1(kind, id, working, true);
  if (!plan) return null;
  const removedCampaigns = new Set((workspace.gate5?.campaignRegistry || []).map((row) => row.id).filter(Boolean));
  for (const { id } of working.gate5?.campaignRegistry || []) removedCampaigns.delete(id);
  const removedSnapshots = new Set((workspace.gate5?.periodSnapshots || []).map((row) => row.id).filter(Boolean));
  for (const { id } of working.gate5?.periodSnapshots || []) removedSnapshots.delete(id);
  megaPlatformDeleteRelationsV2(plan, working, removedCampaigns, removedSnapshots);
  return { plan, working };
}

async function megaPlatformDeleteBackupV2(projectId, serialized) {
  const key = STORAGE_BACKUP_PREFIX + projectId + "-" + makeId("catalog-delete");
  try {
    if (await guruWorkspaceIdbWriteV1(key, serialized)) return;
  } catch (_) { /* Fall back to the existing local backup store. */ }
  localStorage.setItem(key, serialized);
}

function megaPlatformDeleteSameDataV2(workspace, original) {
  const current = JSON.stringify(workspace);
  if (current === original) return true;
  // Native details toggle events can settle while the dialog opens. They
  // update only presentation state, and the removed row has no disclosure.
  const compare = (serialized) => {
    const data = JSON.parse(serialized);
    if (data.ui) delete data.ui.disclosureOpenV512;
    return JSON.stringify(data);
  };
  return compare(current) === compare(original);
}

async function megaPlatformDeleteCommitV2(kind, id, workspace, projectId) {
  if (guruPassportPendingWrites.has(projectId) && !await guruPassportWaitForWrites(projectId))
    throw new Error("Дождитесь сохранения последней правки и повторите удаление.");
  const stillCurrent = () => workspace === state && activeProjectId === projectId;
  if (!stillCurrent()) return null;
  const pendingAutosave = Boolean(_saveTimer);
  if (_saveTimer) {
    clearTimeout(_saveTimer);
    _saveTimer = null;
  }
  megaPlatformDeleteWritesLockedV1.add(projectId);
  guruCancelDerivedRefresh();
  let committed = false;
  let changedDuringBackup = false;
  let newerStored = false;
  try {
    const priorWrite = guruWorkspaceIdbWrites.get(projectId);
    if (priorWrite && !await priorWrite || !stillCurrent()) return null;
    const storageKey = WORKSPACE_STORAGE_PREFIX + projectId;
    const markerKey = WORKSPACE_IDB_MARKER_PREFIX + projectId;
    const inIdb = guruWorkspaceIdbMode.has(projectId) || Boolean(localStorage.getItem(markerKey));
    const stored = inIdb ? (await guruWorkspaceIdbReadV1(projectId))?.serialized ?? null : localStorage.getItem(storageKey);
    const known = guruStoredWorkspaceV1.get(projectId)?.serialized;
    newerStored = Boolean(known && known !== stored || g6CalendarStoredAhead(JSON.parse(stored || "null"), workspace));
    if (newerStored) throw new Error("В другой вкладке изменился проект. Откройте актуальную версию.");
    if (!stillCurrent()) return null;
    const categories = kind === "product" ? megaPlatformProductCategoryIds(id, workspace) : [];
    const affectedProducts = kind === "category" ? (workspace.project.catalogItemsV189 || []).filter((item) =>
      megaPlatformProductCategoryIds(item, workspace).includes(id)).map((item) => item.id) : [];
    const original = JSON.stringify(workspace);
    const result = megaPlatformDeleteSystemV2(kind, id, workspace);
    if (!result) return null;
    const { plan, working } = result;
    plan.affectedCategories = kind === "category"
      ? [id, "", ...affectedProducts.flatMap((productId) => megaPlatformProductCategoryIds(productId, working))]
      : categories.length ? categories : [""];
    guruV194Ui(working);
    const revisions = working.project.aiGate0V1?.passportChanges;
    if (revisions) revisions.assortment = ++revisions.revision;
    guruPrepareWorkspaceSave(working, {});
    working._guruDurableMutationAt = working.updatedAt;
    const serialized = JSON.stringify(working);
    await megaPlatformDeleteBackupV2(projectId, original);
    if (!stillCurrent()) return null;
    const canWrite = () => {
      if (!stillCurrent()) return false;
      changedDuringBackup = !megaPlatformDeleteSameDataV2(workspace, original);
      return !changedDuringBackup;
    };
    if (inIdb) {
      if (!await guruWorkspaceIdbWriteV1(projectId, serialized, stored, canWrite))
        throw new Error("Проект изменился во время удаления. Откройте актуальную версию.");
      try { localStorage.setItem(markerKey, makeId("catalog-delete")); }
      catch (_) { /* The project is already committed in IndexedDB. */ }
    } else {
      if (localStorage.getItem(storageKey) !== stored || localStorage.getItem(markerKey) || !canWrite())
        throw new Error("Проект изменился во время удаления. Откройте актуальную версию.");
      localStorage.setItem(storageKey, serialized);
    }
    committed = true;
    guruInvalidateQueuedWorkspaceSave(storageKey);
    guruRememberStoredWorkspaceV1(projectId, serialized, guruSaveMetaV1(working));
    if (stillCurrent()) {
      state = working;
      _guruTabDirty = false;
    }
    return { plan, working };
  } finally {
    megaPlatformDeleteWritesLockedV1.delete(projectId);
    if (!committed && stillCurrent() && guruDerivedRefreshRequired) guruScheduleDerivedRefresh();
    if (!committed && !newerStored && stillCurrent() && (pendingAutosave || changedDuringBackup)) {
      g6CalendarStored(projectId).then((latest) => {
        if (stillCurrent() && !g6CalendarStoredAhead(latest, workspace))
          guruQueueWorkspaceSave({ workspace, projectId, quiet: true });
      }).catch((error) => console.warn("Предыдущая правка ожидает сохранения", error));
    }
  }
}

function megaPlatformDeleteRequest(kind, id, workspace = state, options = {}) {
  const projectId = activeProjectId;
  if (workspace !== state || !projectId || megaPlatformDeletePendingV1.has(projectId) ||
      document.querySelector(".mega-platform-delete-dialog[open]")) return null;
  const preview = megaPlatformDeleteSystemV2(kind, id, workspace);
  if (!preview) return null;
  const { plan } = preview;
  const modal = document.createElement("dialog");
  modal.className = "mega-platform-delete-dialog";
  const type = kind === "product" ? "позицию" : "категорию";
  modal.innerHTML = `<div class="mega-platform-delete-content">
    <h3></h3><p>GURU сохранит резервную копию и удалит связанные данные этой записи.</p>
    ${kind === "category" && plan.affectedProducts ? `<p class="mega-platform-delete-survivors">Позиции сохранятся (${plan.affectedProducts}). Без других привязок они перейдут в «Без категории».</p>` : ""}
    <details><summary>Что будет изменено</summary><ul></ul></details>
    <p role="status" hidden></p>
    <div class="mega-platform-delete-actions"><button type="button" data-platform-delete-cancel autofocus>Отмена</button><button type="button" data-platform-delete-confirm>Удалить</button></div>
  </div>`;
  modal.querySelector("h3").textContent = `Удалить ${type} «${plan.name}» из GURU?`;
  const list = modal.querySelector("ul");
  for (const { path, count } of plan.details) {
    const item = document.createElement("li");
    item.textContent = `${path}: ${count}`;
    list.appendChild(item);
  }
  const close = () => { modal.close?.(); modal.remove(); };
  const cancel = modal.querySelector("[data-platform-delete-cancel]");
  const confirm = modal.querySelector("[data-platform-delete-confirm]");
  const status = modal.querySelector('[role="status"]');
  cancel.onclick = close;
  confirm.onclick = async () => {
    if (confirm.disabled || megaPlatformDeletePendingV1.has(projectId)) return;
    confirm.disabled = cancel.disabled = true;
    status.hidden = false;
    status.textContent = "Сохраняю изменения…";
    const operation = megaPlatformDeleteCommitV2(kind, id, workspace, projectId);
    megaPlatformDeletePendingV1.set(projectId, operation);
    let result;
    try {
      result = await operation;
      if (!result) throw new Error("Проект уже изменился. Откройте подтверждение заново.");
    } catch (error) {
      status.textContent = `Удаление не сохранено. ${error.message || "Повторите попытку."}`;
      confirm.disabled = cancel.disabled = false;
      return;
    } finally {
      megaPlatformDeletePendingV1.delete(projectId);
    }
    close();
    if (projectId !== activeProjectId || result.working !== state) return;
    guruDiscardUiPreferenceSave(projectId);
    guruCancelDerivedRefresh();
    guruDerivedRefreshRequired = false;
    guruV194PersistProductSelectionV1(state);
    // Catalogue and URL readiness depend on the registry itself. Later
    // sections need a refresh when their data changed or the current product
    // set changed for the portfolio forecast.
    const gateIds = state.gates.map(({ id }) => id).filter((id) => {
      if (["gate-0", "gate-1", "gate-2"].includes(id) ||
          kind === "product" && id === "gate-8" || activeView === "gate" && id === activeGateId) return true;
      const label = guruGateLabel(id);
      return result.plan.details.some(({ path }) => path === label || path.startsWith(label + " "));
    });
    guruPassportInvalidateReadiness(gateIds);
    if (typeof guruAiInvalidate === "function") guruAiInvalidate();
    els.saveStatus.textContent = "Сохранено локально: " + new Date().toLocaleTimeString("ru-RU", { hour: "2-digit", minute: "2-digit" });
    els.autosaveDot.style.background = "#82d48d";
    if (options.onDeleted) options.onDeleted(result.plan);
    else if (activeView === "gate") renderGate();
    else if (activeView === "project") renderProject();
    guruPassportRefreshDeletedProgress(state, gateIds);
  };
  modal.oncancel = (event) => { event.preventDefault(); if (!cancel.disabled) close(); };
  document.body.appendChild(modal);
  modal.showModal();
  return { modal, plan };
}

function megaPlatformDeleteApply(kind, id, workspace = state) {
  if (megaPlatformDeleteApprovalsV1.get(workspace) !== `${kind}:${id}`) return null;
  megaPlatformDeleteApprovalsV1.delete(workspace);
  return megaPlatformDeleteCollectV1(kind, id, workspace, true);
}

// Exact IDs explicitly requested for removal from «Коричное яблоко».
// The guards prevent deleting a later edited product or a category that is no
// longer the empty duplicate shown in the supplied Gate 0 export.
function megaPlatformApplyRequestedCleanupV2(workspace = state) {
  if (!workspace?.project) return false;
  const productId = "catalog-item-1790858859476-58e86f";
  const duplicateId = "platform-page-1790856979268-85128b";
  const survivorId = "platform-page-1790858796945-b73ebf";
  const products = workspace.project.catalogItemsV189 || [];
  const categories = workspace.project.productRegistryV185 || [];
  const product = products.find((item) => item.id === productId);
  const duplicate = categories.find((item) => item.id === duplicateId);
  const survivor = categories.find((item) => item.id === survivorId);
  const remove = (kind, id) => {
    megaPlatformDeleteApprovalsV1.set(workspace, `${kind}:${id}`);
    return Boolean(megaPlatformDeleteApply(kind, id, workspace));
  };
  let changed = false;
  // Remove only genuinely empty orphan products. A blank name with any URL,
  // continuum, source audit row or gate data is preserved for review.
  const emptyPaths = new Set(["Что продаём · позиции", "Платформа · категории товара"]);
  for (const item of [...products]) {
    if (String(item?.name || "").trim() || String(item?.continuum || "").trim() ||
        item?.source || megaPlatformUrl("products", item.id, workspace)) continue;
    const meaningfulField = Object.entries(item).some(([field, value]) =>
      !["id", "name", "continuum", "categoryId", "createdAt", "manualOriginV2"].includes(field) &&
      value !== "" && value !== null && value !== undefined);
    if (meaningfulField) continue;
    const plan = megaPlatformDeletePlan("product", item.id, workspace);
    if (plan?.unresolved?.length || plan?.details?.some((entry) => !emptyPaths.has(entry.path))) continue;
    changed = remove("product", item.id) || changed;
  }
  if (workspace.project.id !== "project-1783243907480-ec7d8c") return changed;
  if (product && !String(product.name || "").trim() &&
      !megaPlatformUrl("products", productId, workspace) &&
      !megaPlatformProductCategoryIds(productId, workspace).length)
    changed = remove("product", productId) || changed;
  if (duplicate && survivor && duplicate.name === "Символ 2027" &&
      survivor.name === duplicate.name &&
      !megaPlatformUrl("categories", duplicateId, workspace))
    changed = remove("category", duplicateId) || changed;
  return changed;
}

queueMicrotask(() => {
  if (typeof state === "undefined" || !megaPlatformApplyRequestedCleanupV2(state)) return;
  if (typeof flashSaving === "function") flashSaving();
  if (typeof guruInvalidateGateViewCache === "function") guruInvalidateGateViewCache();
  if (typeof render === "function") render();
});
