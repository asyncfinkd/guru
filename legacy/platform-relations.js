/* Gate 0 · Платформа: единственный источник связи товара с категориями.
   Прежние поля остаются в рабочем пространстве только для миграции. */

function megaPlatformRelationText(value) {
  return typeof value === "string" || typeof value === "number"
    ? String(value).trim() : "";
}

function megaPlatformRelationProductId(productOrId) {
  return megaPlatformRelationText(
    productOrId && typeof productOrId === "object" ? productOrId.id : productOrId,
  );
}

function megaPlatformCategoryStore(workspace = state) {
  const gate = workspace?.gates?.find((entry) => entry.id === "gate-0");
  const card = gate?.cards?.find((entry) =>
    typeof isMegaMarketingCard === "function"
      ? isMegaMarketingCard(entry)
      : entry?.id === "card-7",
  );
  if (!card) return null;
  card.megaMarketing ||= {};
  card.megaMarketing.platformV2 ||= { fundamental: [], landings: {}, extra: [] };
  const platform = card.megaMarketing.platformV2;
  const store = (platform.relationsV1 ||= {});
  if (!store.categoryIdsByProduct || typeof store.categoryIdsByProduct !== "object" ||
      Array.isArray(store.categoryIdsByProduct)) store.categoryIdsByProduct = {};
  if (!store.productOrderByCategory || typeof store.productOrderByCategory !== "object" ||
      Array.isArray(store.productOrderByCategory)) store.productOrderByCategory = {};
  if (!Array.isArray(store.migrationConflicts)) store.migrationConflicts = [];
  return store;
}

function megaPlatformRelationStableCategoryIds(workspace) {
  const platform = workspace?.gates?.find((gate) => gate.id === "gate-0")
    ?.cards?.find((card) => card.megaMarketing?.platformV2)
    ?.megaMarketing?.platformV2;
  const missing = new Set(platform?.urlsV1?.missingCategoryIds || []);
  const generated = new Set(platform?.urlsV1?.missingCategoryGeneratedIds || []);
  const categories = Array.isArray(workspace?.project?.productRegistryV185)
    ? workspace.project.productRegistryV185 : [];
  return new Set(categories
    .filter((category) => category?.manualOriginV2 ||
      !missing.has(category?.name) && !generated.has(category?.id))
    .map((category) => megaPlatformRelationText(category?.id)).filter(Boolean));
}

function megaPlatformRelationDistinctIds(values) {
  return [...new Set((Array.isArray(values) ? values : [])
    .map(megaPlatformRelationText).filter(Boolean))];
}

function megaPlatformProductCategoryIds(productOrId, workspace = state) {
  const productId = megaPlatformRelationProductId(productOrId);
  if (!productId) return [];
  const store = megaPlatformCategoryStore(workspace);
  if (!store) return [];
  return megaPlatformRelationDistinctIds(store.categoryIdsByProduct[productId]);
}

function megaPlatformProductCategoryId(productOrId, workspace = state) {
  return megaPlatformProductCategoryIds(productOrId, workspace)[0] || "";
}

function megaPlatformProductAdditionalCategoryIds(productOrId, workspace = state) {
  return megaPlatformProductCategoryIds(productOrId, workspace).slice(1);
}

function megaPlatformOrderedProductsInCategory(categoryId, products, workspace = state) {
  const order = megaPlatformCategoryStore(workspace)?.productOrderByCategory?.[categoryId];
  if (!Array.isArray(order) || !order.length) return products;
  const positions = new Map(order.map((id, index) => [id, index]));
  return products.map((product, index) => ({ product, index }))
    .sort((a, b) => (positions.get(a.product.id || a.product.urlId) ?? Infinity) -
      (positions.get(b.product.id || b.product.urlId) ?? Infinity) || a.index - b.index)
    .map(({ product }) => product);
}

function megaPlatformReorderProductInCategory(
  productId, categoryId, targetProductId = "", placement = "end", workspace = state,
) {
  const key = categoryId || "__uncategorized__";
  const products = (workspace?.project?.catalogItemsV189 || []).filter((product) => {
    const ids = megaPlatformProductCategoryIds(product.id, workspace);
    return key === "__uncategorized__" ? !ids.length : ids.includes(key);
  });
  if (!products.some((product) => product.id === productId)) return false;
  const order = megaPlatformOrderedProductsInCategory(key, products, workspace)
    .map((product) => product.id);
  const without = order.filter((id) => id !== productId);
  const targetIndex = without.indexOf(targetProductId);
  const index = placement === "start" ? 0
    : targetIndex < 0 ? without.length
      : targetIndex + (placement === "after" ? 1 : 0);
  without.splice(index, 0, productId);
  if (without.every((id, position) => id === order[position])) return false;
  megaPlatformCategoryStore(workspace).productOrderByCategory[key] = without;
  return true;
}

function megaPlatformSetProductCategoryIds(productId, categoryIds = [], workspace = state) {
  const id = megaPlatformRelationProductId(productId);
  if (!id || !(workspace?.project?.catalogItemsV189 || [])
    .some((item) => megaPlatformRelationText(item?.id) === id)) return false;
  const store = megaPlatformCategoryStore(workspace);
  if (!store) return false;
  const valid = megaPlatformRelationStableCategoryIds(workspace);
  const ids = megaPlatformRelationDistinctIds(categoryIds);
  if (ids.some((categoryId) => !valid.has(categoryId))) return false;
  const previous = megaPlatformRelationDistinctIds(store.categoryIdsByProduct[id]);
  store.categoryIdsByProduct[id] = ids;
  const oldKeys = previous.length ? previous : ["__uncategorized__"];
  const newKeys = ids.length ? ids : ["__uncategorized__"];
  for (const key of oldKeys.filter((key) => !newKeys.includes(key))) {
    const order = store.productOrderByCategory[key];
    if (Array.isArray(order)) store.productOrderByCategory[key] = order.filter((item) => item !== id);
  }
  for (const key of newKeys.filter((key) => !oldKeys.includes(key))) {
    const order = store.productOrderByCategory[key];
    if (Array.isArray(order) && !order.includes(id)) order.push(id);
  }
  return true;
}

function megaPlatformSetProductCategories(
  productId, primaryId, additionalIds = [], workspace = state,
) {
  return megaPlatformSetProductCategoryIds(productId, [
    primaryId, ...(Array.isArray(additionalIds) ? additionalIds : []),
  ], workspace);
}

function megaPlatformMoveProductCategory(
  productId, fromCategoryId, toCategoryId, workspace = state,
) {
  const from = megaPlatformRelationText(fromCategoryId);
  const to = megaPlatformRelationText(toCategoryId);
  const current = megaPlatformProductCategoryIds(productId, workspace);
  const index = from ? current.indexOf(from) : 0;
  if ((from && index < 0) || from === to) return false;
  const next = from ? current.filter((id) => id !== from) : [...current];
  // A product already present under the destination only leaves its source.
  if (to && !next.includes(to)) next.splice(Math.min(index, next.length), 0, to);
  return megaPlatformSetProductCategoryIds(productId, next, workspace);
}

function megaPlatformToggleProductCategory(
  productId, categoryId, selected, workspace = state,
) {
  const category = megaPlatformRelationText(categoryId);
  if (!category) return false;
  const current = megaPlatformProductCategoryIds(productId, workspace);
  const next = selected
    ? [...current, category]
    : current.filter((id) => id !== category);
  return megaPlatformSetProductCategoryIds(productId, next, workspace);
}

function megaPlatformRelationMigrationCandidates(workspace, missingCategoryNames = []) {
  const project = workspace?.project || {};
  const products = Array.isArray(project.catalogItemsV189)
    ? project.catalogItemsV189 : [];
  const productIds = new Set(products.map((item) =>
    megaPlatformRelationText(item?.id)).filter(Boolean));
  const stableIds = megaPlatformRelationStableCategoryIds(workspace);
  const categories = (Array.isArray(project.productRegistryV185)
    ? project.productRegistryV185 : [])
    .filter((item) => stableIds.has(megaPlatformRelationText(item?.id)) &&
      !missingCategoryNames.includes(item?.name));
  const categoryIds = new Set(categories.map((item) =>
    megaPlatformRelationText(item.id)));
  const normalizedName = (value) => megaPlatformRelationText(value)
    .toLocaleLowerCase("ru-RU");
  const resolve = (value) => {
    const raw = megaPlatformRelationText(value);
    if (!raw) return "";
    if (categoryIds.has(raw)) return raw;
    const name = normalizedName(raw);
    const matches = categories.filter((item) =>
      [item.name, ...(Array.isArray(item.legacyNames) ? item.legacyNames : [])]
        .some((candidate) => normalizedName(candidate) === name));
    return matches.length === 1 ? megaPlatformRelationText(matches[0].id) : "";
  };
  const candidatesByProduct = {};
  const unresolved = [];
  const pendingRows = [];
  const add = (productId, value, source, options = {}) => {
    const id = megaPlatformRelationText(productId);
    const raw = megaPlatformRelationText(value);
    if (!productIds.has(id) || !raw) return;
    const categoryId = resolve(raw);
    if (!categoryId) {
      if (options.ignoreUnresolved) return;
      unresolved.push({ productId: id, source, value: raw,
        reason: "Категория не найдена по стабильному ID или однозначному имени" });
      return;
    }
    (candidatesByProduct[id] ||= []).push({ categoryId, source, value: raw });
  };

  // Самое прямое старое поле имеет приоритет перед производными снимками.
  products.forEach((item, index) => {
    const productId = megaPlatformRelationText(item?.id);
    add(productId, item?.categoryId, `project.catalogItemsV189[${index}].categoryId`);
    add(productId, item?.category_id, `project.catalogItemsV189[${index}].category_id`);
  });

  // Старые карты Gate 1 группировали позиции по ID категории. Это
  // самостоятельное свидетельство связи, даже если поле карточки товара
  // пусто; в новом хранилище карта остаётся только историческим снимком.
  const legacyMaps = workspace?.painV130?.productMaps;
  if (Array.isArray(legacyMaps)) legacyMaps.forEach((map, mapIndex) => {
    const categoryId = megaPlatformRelationText(map?.product_id);
    if (!categoryId || !map?.items || typeof map.items !== "object") return;
    Object.keys(map.items).forEach((productId) => add(productId, categoryId,
      `painV130.productMaps[${mapIndex}].items[${productId}]`));
  });

  const gate1 = workspace?.gates?.find((gate) => gate.id === "gate-1");
  for (const card of gate1?.cards || []) {
    (card.pageRows || []).forEach((row, index) => {
      if (row?.categoryId && ["card-23", "card-24"].includes(card.id))
        pendingRows.push({ cardId: card.id, rowId: megaPlatformRelationText(row.id),
          index, rawCategoryId: megaPlatformRelationText(row.categoryId) });
      const directId = megaPlatformRelationText(row?.catalogItemIdV189);
      const linked = directId ? null : products.find((item) => {
        const source = item?.source;
        if (source?.kind !== "gate1" || source.cardId !== card.id) return false;
        return source.rowId
          ? source.rowId === row.id : source.rowIndex === index;
      });
      const productId = directId || megaPlatformRelationText(linked?.id);
      add(productId, row?.categoryId,
        `gate-1.${card.id}.pageRows[${index}].categoryId`);
    });
  }

  (Array.isArray(project.gate0ScopedValuesV194)
    ? project.gate0ScopedValuesV194 : []).forEach((record, index) => {
    const productId = record?.product_id;
    add(productId, record?.category_id,
      `project.gate0ScopedValuesV194[${index}].category_id`);
    // Это текстовое поле позиционирования, поэтому принимаем его лишь при
    // точном и однозначном совпадении с существующей категорией.
    if (record?.field === "positioning") add(productId,
      record?.positioning?.category,
      `project.gate0ScopedValuesV194[${index}].positioning.category`,
      { ignoreUnresolved: true });
  });

  const overrides = project.productScopedOverridesV194;
  if (overrides && typeof overrides === "object") {
    for (const [productId, fields] of Object.entries(overrides)) {
      if (!fields || typeof fields !== "object") continue;
      for (const [field, record] of Object.entries(fields)) {
        add(productId, record?.category_id,
          `project.productScopedOverridesV194[${productId}].${field}.category_id`);
      }
    }
  }
  return { candidatesByProduct, unresolved, pendingRows };
}

function megaPlatformMigrateCategories(workspace = state, phase = "apply") {
  if (!workspace?.project) return null;
  const store = megaPlatformCategoryStore(workspace);
  if (!store) return null;
  const temporaryKey = "_platformRelationMigrationCandidatesV1";
  if (store.orderedMigratedAt) {
    delete workspace[temporaryKey];
    return store;
  }
  if (phase === "capture") {
    if (!workspace[temporaryKey]) {
      const missingCategoryNames = (workspace.project.productRegistryV185 || [])
        .filter((item) => !megaPlatformRelationText(item?.id))
        .map((item) => megaPlatformRelationText(item?.name));
      workspace[temporaryKey] = {
        ...megaPlatformRelationMigrationCandidates(workspace, missingCategoryNames),
        missingCategoryNames,
      };
    }
    return null;
  }
  const before = workspace[temporaryKey] ||
    megaPlatformRelationMigrationCandidates(workspace);
  const after = megaPlatformRelationMigrationCandidates(workspace,
    before.missingCategoryNames || []);
  const captured = {
    candidatesByProduct: { ...after.candidatesByProduct },
    unresolved: [...before.unresolved, ...after.unresolved],
  };
  for (const [id, entries] of Object.entries(before.candidatesByProduct || {}))
    captured.candidatesByProduct[id] = [...entries,
      ...(captured.candidatesByProduct[id] || [])];
  const categories = workspace.project.productRegistryV185 || [];
  const products = workspace.project.catalogItemsV189 || [];
  for (const pending of before.pendingRows || []) {
    const raw = pending.rawCategoryId;
    const category = categories.find((item) => megaPlatformRelationText(item.id) === raw &&
      !(before.missingCategoryNames || []).includes(item.name));
    const product = products.find((item) => item.source?.kind === "gate1" &&
      item.source.cardId === pending.cardId &&
      (pending.rowId ? item.source.rowId === pending.rowId :
        item.source.rowIndex === pending.index));
    if (!product || !category || before.candidatesByProduct?.[product.id]?.length) continue;
    const entries = (captured.candidatesByProduct[product.id] ||= []);
    entries.unshift({ categoryId: category.id,
      source: `gate-1.${pending.cardId}.pageRows[${pending.index}].categoryId (до подготовки)`,
      value: raw });
  }
  captured.unresolved = [...new Map(captured.unresolved.map((item) =>
    [`${item.productId}:${item.source}:${item.value}`, item])).values()];
  const stableIds = megaPlatformRelationStableCategoryIds(workspace);
  const conflictExists = (entry) => store.migrationConflicts.some((known) =>
    known.productId === entry.productId &&
    known.type === entry.type &&
    (entry.type === "unresolved"
      ? known.source === entry.source && known.value === entry.value
      : entry.type === "legacy_disagrees"
        ? JSON.stringify(known.platformCategoryIds || []) ===
            JSON.stringify(entry.platformCategoryIds || []) &&
          JSON.stringify((known.candidates || []).map((item) => item.categoryId)) ===
            JSON.stringify((entry.candidates || []).map((item) => item.categoryId))
      : known.primaryId === entry.primaryId &&
        JSON.stringify(known.additionalIds || []) ===
          JSON.stringify(entry.additionalIds || [])));
  const logConflict = (entry) => {
    if (!conflictExists(entry)) store.migrationConflicts.push(entry);
  };
  const productIds = [...new Set((Array.isArray(workspace.project.catalogItemsV189)
    ? workspace.project.catalogItemsV189 : [])
    .map((item) => megaPlatformRelationText(item?.id)).filter(Boolean))];
  for (const productId of productIds) {
    // An existing ordered value, including [], is an explicit user choice.
    if (Object.hasOwn(store.categoryIdsByProduct, productId)) continue;
    const hasPreviousPlatformValue =
      Object.hasOwn(store.primaryByProduct || {}, productId) ||
      Object.hasOwn(store.additionalByProduct || {}, productId);
    if (hasPreviousPlatformValue) {
      const primary = megaPlatformRelationText(store.primaryByProduct?.[productId]);
      const additional = Array.isArray(store.additionalByProduct?.[productId])
        ? store.additionalByProduct[productId] : [];
      const previous = megaPlatformRelationDistinctIds([primary, ...additional]);
      store.categoryIdsByProduct[productId] =
        previous.filter((categoryId) => stableIds.has(categoryId));
      const divergent = (captured.candidatesByProduct?.[productId] || [])
        .filter((candidate) => !previous.includes(candidate.categoryId));
      if (divergent.length) logConflict({
        type: "legacy_disagrees", productId,
        platformCategoryIds: previous,
        candidates: divergent,
      });
      for (const missing of previous.filter((categoryId) => !stableIds.has(categoryId))) {
        logConflict({ type: "unresolved", productId,
          source: primary === missing
            ? "platformV2.relationsV1.primaryByProduct"
            : "platformV2.relationsV1.additionalByProduct",
          value: missing,
          reason: "В прежней связи нет подтверждённого стабильного ID категории" });
      }
      continue;
    }
    const candidates = captured.candidatesByProduct?.[productId] || [];
    const distinct = megaPlatformRelationDistinctIds(
      candidates.map((item) => item.categoryId));
    store.categoryIdsByProduct[productId] = distinct;
    if (distinct.length > 1) logConflict({
      productId,
      primaryId: distinct[0],
      additionalIds: distinct.slice(1),
      candidates,
    });
  }
  for (const item of captured.unresolved || []) {
    logConflict({ type: "unresolved", ...item });
  }
  store.migratedAt ||= new Date().toISOString();
  store.orderedMigratedAt = new Date().toISOString();
  delete workspace[temporaryKey];
  return store;
}

/* Passport evaluation windows. This UTC date-only contract is shared by
   browser and server without loading or altering the workspace on Node. */
const GuruPassportPeriods = (() => {
  const day = 86400000;
  const valid = value => typeof value === "string" && /^\d{4}-\d{2}-\d{2}$/.test(value) &&
    Number.isFinite(Date.parse(value)) && new Date(Date.parse(value)).toISOString().slice(0,10) === value;
  const shift = (value,n) => new Date(Date.parse(value)+n*day).toISOString().slice(0,10);
  const length = range => valid(range?.start)&&valid(range?.end)&&range.start<=range.end ?
    1+(Date.parse(range.end)-Date.parse(range.start))/day : 0;
  const equal = (a,b) => !!a&&!!b&&a.start===b.start&&a.end===b.end;
  const duration = s => Number(s.duration==="custom"?s.custom:s.duration);
  function plan(settings,today) {
    const n=duration(settings);
    const base={n,elapsed:0,remaining:Number.isInteger(n)&&n>=1&&n<=550?n:0,plan:null,status:"Не настроено"};
    if(!["7","14","28","custom"].includes(settings.duration)||!base.remaining)
      return {...base,why:"Укажите целое число дней от 1 до 550."};
    if(!valid(settings.change))return {...base,why:"Укажите фактическую дату внесения изменений."};
    if(!valid(settings.from)||!valid(settings.after))
      return {...base,why:"Укажите начало исходного периода и периода оценки."};
    const before={start:settings.from,end:shift(settings.from,n-1)};
    const after={start:settings.after,end:shift(settings.after,n-1)};
    const periods={...base,before,after};
    if(!valid(before.end)||!valid(after.end))return {...periods,why:"Дата окончания выходит за допустимые границы."};
    if(before.end>=settings.change)return {...periods,why:"Исходный период должен закончиться до даты изменения."};
    if(after.start<=settings.change)return {...periods,why:"Период оценки начинается после дня изменения."};
    if(!valid(today))return {...periods,why:"Не указана дата контроля."};
    const elapsed=Math.max(0,Math.min(n,(Date.parse(today)-Date.parse(after.start))/day));
    return {...periods,elapsed,remaining:n-elapsed,plan:{change:settings.change,before,after},
      status:!elapsed?"Ожидается начало оценки":elapsed<n?"Предварительные":"Ожидается статистика"};
  }
  function verify(raw,today="2000-01-01"){
    const n=length(raw?.before);
    const checked=plan({change:raw?.change,duration:"custom",custom:n,from:raw?.before?.start,after:raw?.after?.start},today).plan;
    return checked&&equal(raw.before,checked.before)&&equal(raw.after,checked.after)?checked:null;
  }
  function windows(raw,today){
    const checked=verify(raw,today);
    if(!checked||raw.after.start>=today)return null;
    return {before:checked.before,current:{start:checked.after.start,end:checked.after.end<today?checked.after.end:shift(today,-1)}};
  }
  function pair(before,current,through=current?.end) {
    if(!length(before)||!length(current)||!valid(through)||through>current.end||through<current.start)return null;
    const days=length({start:current.start,end:through});
    if(days>length(before))return null;
    return {before:{start:shift(before.end,1-days),end:before.end},current:{start:current.start,end:through}};
  }
  function within(config,role,period){
    if(!config||!length(period))return false;
    if(role==="baseline")return equal(period,config.before);
    if(role==="before")return period.start>=config.before.start&&period.end===config.before.end;
    return role==="after"&&period.start===config.after.start&&period.end<=config.after.end;
  }
  const signature=raw=>raw?[raw.change,raw.before.start,raw.before.end,raw.after.start,raw.after.end].join("/"):"";
  return Object.freeze({day,valid,shift,length,equal,duration,plan,verify,windows,pair,within,signature});
})();
if (typeof module !== "undefined" && module.exports) module.exports.GuruPassportPeriods = GuruPassportPeriods;

// The embedded form and Gate 1 read the same calculation, including historical local plans.
const GuruBrownCalculator = (() => {
  const storageKey = key => 'brown-roi-calculator-v1' + (key ? ':' + key : '');
  const UNIT_META={м:{group:'length',factor:1},'м²':{group:'area',factor:1},кг:{group:'mass',factor:1},г:{group:'mass',factor:.001},л:{group:'volume',factor:1},мл:{group:'volume',factor:.001},'шт.':{group:'piece',factor:1},'уп.':{group:'pack',factor:1}};
  const n=v=>String(v??'').trim()===''?NaN:Number(String(v).replace(',','.'));
  const optional=v=>String(v??'').trim()===''?0:n(v);
  const pct=(v,max=95)=>Math.min(max,optional(v))/100;
  const dateMs=v=>{const m=String(v||'').match(/^(\d{4})-(\d{2})-(\d{2})$/);if(!m)return NaN;const ms=Date.UTC(+m[1],+m[2]-1,+m[3]),d=new Date(ms);return d.getUTCFullYear()===+m[1]&&d.getUTCMonth()===+m[2]-1&&d.getUTCDate()===+m[3]?ms:NaN};
  const periodDays=(state)=>{const start=dateMs(state.business.periodStart),end=dateMs(state.business.periodEnd);return Number.isFinite(start)&&Number.isFinite(end)&&end>=start?Math.floor((end-start)/86400000)+1:0};
  function individualApplies(row,model,scope){
    const ref=row.unitCostSource;
    if(!ref)return true;
    return ref.project===scope.projectId && ref.product===scope.productId &&
      (!ref.period || (ref.period.start===model.business.periodStart && ref.period.end===model.business.periodEnd));
  }
  function currentIndividual(model,scope){return model.product.individual.filter(row=>individualApplies(row,model,scope))}
  function hasCostOverlap(model,scope){
    const p=model.product;
    const individual=currentIndividual(model,scope);
    const sourced=individual.some(row=>row.unitCostSource);
    const detailed=p.baseMaterials.length || p.work.length || p.extraMaterials.length;
    return sourced ? Boolean(detailed || individual.length>1 || model.budgets.length || optional(p.qualityLoss)!==0)
      : Boolean(detailed && individual.some(row=>/(себестоим|все.{0,8}затрат|готов.{0,8}затрат)/i.test(row.name)&&n(row.amount)>0));
  }
  function valid(s){return s&&s.business&&Array.isArray(s.materials)&&Array.isArray(s.labor)&&Array.isArray(s.budgets)&&s.product&&s.pricing}
  function calculate(state,scope){
    const b=state.business,p=state.product,pr=state.pricing,volume=n(b.volume),annual=volume*(periodDays(state)?365/periodDays(state):NaN);
    const mats=state.materials.map(m=>({...m,unitCost:n(m.qty)>0?n(m.cost)/n(m.qty):NaN,avgQty:(n(m.start)+n(m.end))/2})).map(m=>({...m,capital:m.avgQty*m.unitCost}));
    const labor=state.labor.map(x=>({...x,hourCost:n(x.hours)>0?n(x.cost)/n(x.hours):NaN}));
    const totalBuy=mats.reduce((s,x)=>s+n(x.cost),0), inventory=mats.reduce((s,x)=>s+x.capital,0), budgetTotal=state.budgets.reduce((s,x)=>s+n(x.amount),0), budgetPer=state.budgets.length===0?0:volume>0?budgetTotal/volume:NaN;
    const base=p.baseMaterials.map(x=>{const m=mats.find(y=>y.id===x.materialId),purchaseUnit=m?.unit||'шт.',purchaseMeta=UNIT_META[purchaseUnit],isArea=purchaseMeta?.group==='area',selectedUsageUnit=isArea?'м²':(x.usageUnit||purchaseUnit),selectedMeta=UNIT_META[selectedUsageUnit],usageUnit=selectedMeta&&purchaseMeta&&selectedMeta.group===purchaseMeta.group?selectedUsageUnit:purchaseUnit,from=UNIT_META[usageUnit],to=UNIT_META[purchaseUnit],rawUsage=isArea?n(x.width)*n(x.length):n(x.usage),usageInPurchaseUnit=rawUsage*(from?.factor??NaN)/(to?.factor??NaN),used=usageInPurchaseUnit/(1-pct(x.loss)||.05);return {...x,m,purchaseUnit,isArea,usageUnit,rawUsage,usageInPurchaseUnit,used,value:(m?.unitCost??NaN)*used}});
    const work=p.work.map(x=>{const l=labor.find(y=>y.id===x.laborId);return {...x,l,value:(l?.hourCost??NaN)*n(x.hours)}});
    const extra=p.extraMaterials.map(x=>{const cost=n(x.qty)>0?n(x.cost)/n(x.qty):NaN,selectedUsageUnit=x.usageUnit||x.unit,selectedMeta=UNIT_META[selectedUsageUnit],purchaseMeta=UNIT_META[x.unit],usageUnit=selectedMeta&&purchaseMeta&&selectedMeta.group===purchaseMeta.group?selectedUsageUnit:x.unit,from=UNIT_META[usageUnit],to=UNIT_META[x.unit],usageInPurchaseUnit=n(x.usage)*(from?.factor??NaN)/(to?.factor??NaN),used=usageInPurchaseUnit/(1-pct(x.loss)||.05);return {...x,unitCost:cost,usageUnit,usageInPurchaseUnit,used,value:cost*used}});
    const mainCost=base.reduce((s,x)=>s+x.value,0),workCost=work.reduce((s,x)=>s+x.value,0),extraCost=extra.reduce((s,x)=>s+x.value,0),individual=currentIndividual(state,scope).reduce((s,x)=>s+n(x.amount),0),quality=optional(p.qualityLoss),full=mainCost+workCost+budgetPer+extraCost+individual+quality;
    const fee=pct(pr.fees),markup=n(pr.markup);
    const breakEven=full/(1-fee||.05);
    const markupPrice=full*(1+markup/100)/(1-fee||.05),markupNet=markupPrice*(1-fee),markupMargin=markupPrice>0?(markupNet-full)/markupPrice:NaN;
    const raw=Math.max(breakEven,markupPrice),step=[10,50,100,500].includes(n(pr.round))?n(pr.round):100,recommended=Math.ceil(raw/step)*step;
    const missing=[],errors=[];
    const requireNumber=(value,label,{positive=false,max=Infinity,path=''}={})=>{if(String(value??'').trim()===''){missing.push(label);return}const x=n(value);if(!Number.isFinite(x)||x<0||(positive&&x===0)||x>max)errors.push({path,text:label+': '+(positive?'нужно число больше нуля':'нужно неотрицательное число')+(max<Infinity?', не больше '+max:'')})};
    const usedMaterials=new Set(p.baseMaterials.map(row=>row.materialId)),usedLabor=new Set(p.work.map(row=>row.laborId));
    function checkInventory(used){
      state.materials.forEach((x,i)=>{if(usedMaterials.has(x.id)!==used)return;requireNumber(x.cost,'Стоимость материала '+(i+1),{path:'materials.'+i+'.cost'});requireNumber(x.qty,'Количество материала '+(i+1),{positive:true,path:'materials.'+i+'.qty'})});
      state.labor.forEach((x,i)=>{if(usedLabor.has(x.id)!==used)return;requireNumber(x.cost,'Стоимость работы '+(i+1),{path:'labor.'+i+'.cost'});requireNumber(x.hours,'Часы работы '+(i+1),{positive:true,path:'labor.'+i+'.hours'})});
    }
    checkInventory(true);
    state.budgets.forEach((x,i)=>requireNumber(x.amount,'Бюджет '+(i+1),{path:'budgets.'+i+'.amount'}));
    if(!p.baseMaterials.length&&!p.work.length&&!p.extraMaterials.length&&!currentIndividual(state,scope).length)missing.push(p.individual.length?'Себестоимость для выбранного продукта и периода. Сохранённая статья относится к другому расчёту.':'Хотя бы одна статья себестоимости изделия или услуги');
    base.forEach((x,i)=>{if(!x.m)errors.push({text:'Выберите основной материал '+(i+1)});requireNumber(x.isArea?x.width:x.usage,'Расход основного материала '+(i+1));if(x.isArea)requireNumber(x.length,'Длина материала '+(i+1));if(String(x.loss??'').trim())requireNumber(x.loss,'Потери материала '+(i+1),{max:95})});
    work.forEach((x,i)=>{if(!x.l)errors.push({text:'Выберите работу '+(i+1)});requireNumber(x.hours,'Часы на изделие '+(i+1))});
    p.extraMaterials.forEach((x,i)=>{requireNumber(x.cost,'Стоимость дополнительного материала '+(i+1));requireNumber(x.qty,'Купленное количество '+(i+1),{positive:true});requireNumber(x.usage,'Расход дополнительного материала '+(i+1));if(String(x.loss??'').trim())requireNumber(x.loss,'Потери дополнительного материала '+(i+1),{max:95})});
    p.individual.forEach((x,i)=>individualApplies(x,state,scope)&&requireNumber(x.amount,'Расход на единицу '+(i+1),{path:'product.individual.'+i+'.amount'}));
    if(String(p.qualityLoss??'').trim())requireNumber(p.qualityLoss,'Потери качества, ₽',{path:'product.qualityLoss'});
    if(hasCostOverlap(state,scope))errors.push({text:'Сверьте готовую себестоимость и подробные статьи. Исключите пересечение перед расчётом прибыли.'});
    const costGaps=[...missing,...errors.map(error=>error.text)];
    if(state.budgets.length && (!periodDays(state) || !(volume>0)))costGaps.push('Период и план продаж для распределения общих расходов');
    const costReady=!costGaps.length&&Number.isFinite(full);
    requireNumber(pr.fees,'Комиссии и налоги, %',{max:95,path:'pricing.fees'});
    if(String(pr.actual??'').trim())requireNumber(pr.actual,'Ваша плановая цена, ₽',{positive:true,path:'pricing.actual'});
    const saleGaps=[...missing,...errors.map(error=>error.text)];
    if(!String(pr.actual??'').trim())saleGaps.push('Итоговая цена за единицу, ₽');
    if(!periodDays(state))errors.push({path:'business.periodEnd',text:'Укажите даты периода: окончание не раньше начала.'});
    requireNumber(b.volume,'План продаж, ед.',{positive:true,path:'business.volume'});
    if(state.budgets.length){
      if(!periodDays(state))saleGaps.push('Даты периода для распределения общих расходов');
      if(!(volume>0&&Number.isFinite(volume)))saleGaps.push('План продаж для распределения общих расходов');
    }
    const salePrice=n(pr.actual), retained=salePrice*fee;
    const netProfit=saleGaps.length?NaN:salePrice-retained-full;
    checkInventory(false);
    requireNumber(pr.markup,'Целевая наценка, %',{path:'pricing.markup'});
    const ready=!missing.length&&!errors.length&&Number.isFinite(full);
    const breakEvenReady=costReady && Number.isFinite(n(pr.fees)) && n(pr.fees)>=0 && n(pr.fees)<=95;
    const markupReady=breakEvenReady && Number.isFinite(markup) && markup>=0;
    const adPer=volume>0?state.budgets.filter(x=>x.category==='Реклама и продажи').reduce((sum,x)=>sum+n(x.amount),0)/volume:NaN;
    return {sale:{price:salePrice,retained:String(pr.fees??'').trim()&&n(pr.fees)>=0&&n(pr.fees)<=95?retained:NaN,netProfit,gaps:saleGaps},volume,annual,mats,labor,totalBuy,inventory,budgetTotal,budgetPer,base,work,extra,mainCost,workCost,extraCost,individual,quality,costGaps,full:costReady?full:NaN,fee,markup,markupPrice:markupReady?markupPrice:NaN,markupMargin:markupReady?markupMargin:NaN,breakEven:breakEvenReady?breakEven:NaN,raw,step,recommended:markupReady?recommended:NaN,ready,missing,errors,adPer};
  }

  const goalFields = {periodStart:'start', periodEnd:'end', volume:'volume'};
  function withGoalPlan(model, plan) {
    if (!plan) return model;
    const business = {...model.business};
    for (const [field, source] of Object.entries(goalFields)) business[field] = plan[source];
    if (business.aiPlanBasis) {
      business.aiPlanBasis = {...business.aiPlanBasis};
      for (const field of Object.keys(goalFields)) delete business.aiPlanBasis[field];
      if (!Object.keys(business.aiPlanBasis).length) delete business.aiPlanBasis;
    }
    return {...model, business};
  }

  // Local backups cannot populate inherited fields. Retain any historical
  // values as inactive data while applying the rest of the backup.
  function preserveGoalFields(model, previous) {
    const business = {...model.business}, basis = {...business.aiPlanBasis};
    for (const field of Object.keys(goalFields)) {
      if (Object.hasOwn(previous.business, field)) business[field] = previous.business[field];
      else delete business[field];
      if (Object.hasOwn(previous.business.aiPlanBasis || {}, field)) basis[field] = previous.business.aiPlanBasis[field];
      else delete basis[field];
    }
    if (Object.keys(basis).length) business.aiPlanBasis = basis;
    else delete business.aiPlanBasis;
    return {...model, business};
  }

  function hasPlanEstimates(model, scope) {
    const p = model.product;
    return [model.business, model.pricing, p, ...p.baseMaterials, ...p.work, ...p.extraMaterials,
      ...currentIndividual(model,scope), ...model.budgets, ...model.materials, ...model.labor]
      .some(row => Object.keys(row.aiPlanBasis || {}).length);
  }

  function publishedEconomics(model, scope, result = calculate(model, scope)) {
    if (hasPlanEstimates(model, scope) || !result.ready) return null;
    const aov = String(model.pricing.actual ?? '').trim() ? n(model.pricing.actual) : result.recommended;
    // The linked forecast subtracts advertising separately.
    const marginPercent = aov > 0 ? (aov * (1-result.fee) - (result.full-result.adPer)) / aov * 100 : NaN;
    return aov > 0 && Number.isFinite(marginPercent) ? {aov, marginPercent} : null;
  }

  function readiness(model, scope, plan) {
    if (!valid(model)) return null;
    const effective = withGoalPlan(model, plan), product = effective.product;
    const hasRows = [model.materials, model.labor, model.budgets, product.baseMaterials,
      product.work, product.extraMaterials, currentIndividual(effective,scope)].some(rows => rows.length);
    const hasValue = value => String(value ?? '').trim() !== '';
    const hasInputs = Object.entries(model.business).some(([field, value]) =>
      field !== 'period' && field !== 'aiPlanBasis' && !(plan && Object.hasOwn(goalFields, field)) && hasValue(value))
      || [product.qualityLoss, model.pricing.actual, model.pricing.fees, model.pricing.markup].some(hasValue)
      || (hasValue(model.pricing.round) && Number(model.pricing.round) !== 100);
    if (!hasRows && !hasInputs) return 'not_started';
    return calculate(effective, scope).ready ? 'ready' : 'in_progress';
  }

  return { UNIT_META, n, optional, dateMs, periodDays, individualApplies, currentIndividual,
    hasCostOverlap, withGoalPlan, preserveGoalFields, hasPlanEstimates, publishedEconomics, calculate, valid, readiness, storageKey };
})();
