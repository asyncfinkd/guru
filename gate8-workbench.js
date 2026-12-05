/* Gate 8 compact workbench — evidence-first forecast model.
 *
 * Loaded after app.js on purpose: the legacy implementation remains readable
 * for old snapshots and exports, while these final overrides are the only
 * active Gate 8 analysis and renderer. No benchmark values are introduced.
 */
const GATE8_WORKBENCH_VERSION = "gate8-evidence-model-v3.2";
const GATE8_WORKBENCH_MIGRATION = "gate8-visible-scenarios-workbench-v5";
const GATE8_SECTION_DEFAULTS = Object.freeze({
  goal: true,
  data: false,
  expect: true,
  scenario: true,
  risks: false,
  action: true,
  history: false,
  moreRecommendations: false,
});
const GATE8_LEGACY_SECTION_MAP = Object.freeze([
  ["1. Цель проекта", "Верхняя панель · Цель"],
  ["2. Что прогнозируем", "Верхняя панель · Цель / выбранный результат"],
  ["3. Полнота данных", "Данные и расчёт · только поля активной формулы"],
  ["4. Готовность проекта", "Чего ожидать · конкретное ограничение запуска"],
  ["5. Надёжность прогноза", "Чего ожидать · основание и объём наблюдений"],
  ["6. Прогнозируемый результат", "Чего ожидать"],
  ["7. Вероятность достижения цели", "Чего ожидать · только при фактической выборке"],
  ["8. Базовый сценарий", "Что изменится, если… · Базовый"],
  ["9. Позитивный сценарий", "Что изменится, если… · Благоприятный"],
  ["10. Негативный сценарий", "Что изменится, если… · Неблагоприятный"],
  ["11. Стрессовый сценарий", "Что изменится, если… · Стрессовый"],
  ["12. Создать свой сценарий", "Что изменится, если… · Пользовательский"],
  ["13. Что сильнее всего влияет", "Что изменится, если… · изменённые параметры"],
  ["14. Что помогает", "Что сделать · обоснованные рекомендации"],
  ["15. Что мешает", "Что сделать · ограничения"],
  ["16. Главный риск", "Что сделать · основание рекомендации"],
  ["17. Главное действие", "Что сделать · первая рекомендация"],
  ["18. Создать задачу", "Что сделать · кнопка у каждой рекомендации"],
  ["19. История прогнозов", "История: прогноз и факт"],
  ["20. Сравнение с фактом", "История: прогноз и факт"],
]);

function g8TextV3(value) {
  return value === null || value === undefined ? "" : String(value).trim();
}

function g8NumericV3(raw, { nonNegative = true, maximum = Infinity } = {}) {
  const text = g8TextV3(raw);
  if (!text) return { present: false, valid: false, value: NaN, raw, error: "Значение не задано" };
  const normalized = text
    .replace(/\u00a0/g, "")
    .replace(/\s+/g, "")
    .replace(",", ".")
    .replace(/[₽%]/g, "");
  const value = Number(normalized);
  if (!Number.isFinite(value)) return { present: true, valid: false, value: NaN, raw, error: "Нужно указать число" };
  if (nonNegative && value < 0) return { present: true, valid: false, value, raw, error: "Отрицательное значение недопустимо" };
  if (value > maximum) return { present: true, valid: false, value, raw, error: `Значение не может быть больше ${maximum}` };
  return { present: true, valid: true, value, raw, error: "" };
}

function g8OwnNumericV3(object, keys, options) {
  for (const key of keys) {
    if (!object || !Object.prototype.hasOwnProperty.call(object, key)) continue;
    const parsed = g8NumericV3(object[key], options);
    if (parsed.present) return { ...parsed, key };
  }
  return { present: false, valid: false, value: NaN, raw: undefined, key: "", error: "Значение не задано" };
}

function g8MetricRecordV3(key, label, unit, parsed, metadata = {}) {
  return {
    key,
    label,
    unit,
    value: parsed?.value,
    raw: parsed?.raw,
    present: Boolean(parsed?.present),
    valid: Boolean(parsed?.valid),
    error: parsed?.error || "",
    kind: metadata.kind || "assumption",
    source: metadata.source || "Источник не указан",
    periodStart: metadata.periodStart || "",
    periodEnd: metadata.periodEnd || "",
    updatedAt: metadata.updatedAt || "",
    productId: metadata.productId || "",
    campaignId: metadata.campaignId || "",
    observations: Number(metadata.observations || 0),
    note: metadata.note || "",
  };
}

function g8DerivedRecordV3(key, label, unit, value, metadata = {}) {
  return g8MetricRecordV3(
    key,
    label,
    unit,
    { present: Number.isFinite(value), valid: Number.isFinite(value), value, raw: value, error: "" },
    metadata,
  );
}

function g8DateOnlyV3(value) {
  const text = g8TextV3(value).slice(0, 10);
  return /^\d{4}-\d{2}-\d{2}$/.test(text) && Number.isFinite(Date.parse(`${text}T00:00:00Z`)) ? text : "";
}

function g8DefaultPeriodV3(goal) {
  const now = new Date();
  const today = now.toISOString().slice(0, 10);
  const monthEnd = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth() + 1, 0)).toISOString().slice(0, 10);
  const deadline = g8DateOnlyV3(goal?.deadline);
  return { start: today, end: deadline && deadline >= today ? deadline : monthEnd };
}

function g8CompactStateV3(product = guruV194SelectedProduct(state), goal = null,
  root = ensureGate8Workspace()) {
  if (!root) return null;
  const base = state.gate8Forecast;
  const holder = product
    ? gate8EnsureProductStateV230(base, product.id)
    : base;
  const defaults = g8DefaultPeriodV3(goal);
  holder.compactV3 = holder.compactV3 && typeof holder.compactV3 === "object" ? holder.compactV3 : {};
  const compact = holder.compactV3;
  compact.schemaVersion = 4;
  compact.open = { ...GATE8_SECTION_DEFAULTS, ...(compact.open || {}) };
  // Both scope levels expose all five scenarios together. Keep later choices.
  if (!compact.scenarioVisibilityV5) {
    compact.open.scenario = true;
    compact.scenarioVisibilityV5 = true;
  }
  compact.periodStart = g8DateOnlyV3(compact.periodStart) || defaults.start;
  compact.periodEnd = g8DateOnlyV3(compact.periodEnd) || defaults.end;
  compact.campaignId = g8TextV3(compact.campaignId);
  // При раскрытии все пять вариантов отображаются вместе. Старое UI-состояние
  // не должно выбирать или скрывать отдельный вариант.
  compact.scenario = "base";
  compact.updatedAt = compact.updatedAt || "";
  base.migrationLog = Array.isArray(base.migrationLog) ? base.migrationLog : [];
  if (!base.migrationLog.some((entry) => entry?.id === GATE8_WORKBENCH_MIGRATION)) {
    base.migrationLog.push({
      id: GATE8_WORKBENCH_MIGRATION,
      appliedAt: new Date().toISOString(),
      description: "20 legacy sections mapped to three calculation-driven workbench blocks; all five scenarios are available together inside a collapsed section, while data details and history remain nested inside the forecast block. Existing manual values, tasks and history retained in place.",
      legacyMap: GATE8_LEGACY_SECTION_MAP,
    });
  }
  return compact;
}

const __g8WorkbenchPreviousEnsureWorkspace = ensureGate8Workspace;
ensureGate8Workspace = function (workspace = state) {
  const result = __g8WorkbenchPreviousEnsureWorkspace(workspace);
  if (workspace === state && result && state?.gate8Forecast) {
    // The previous wrapper already resolved the selected product and exposes
    // its id on the view. Resolving it again repeats all Gate 0 migrations.
    const holder = result.product_id
      ? gate8EnsureProductStateV230(state.gate8Forecast, result.product_id)
      : state.gate8Forecast;
    holder.compactV3 = holder.compactV3 && typeof holder.compactV3 === "object" ? holder.compactV3 : {};
  }
  return result;
};

function g8StrictGoalV3() {
  const project = state?.project || {};
  const hasCompanyGoals = Array.isArray(project.companyGoalsV360);
  const primary = hasCompanyGoals && typeof guruCompanyPrimaryGoalV360 === "function"
    ? guruCompanyPrimaryGoalV360(state) : null;
  const source = hasCompanyGoals ? primary || {} : project;
  const description = g8TextV3(hasCompanyGoals
    ? source.goalDescription
    : project.goalDescription || project.goalText || (typeof project.goal === "string" ? project.goal : project.goal?.description));
  const explicitMetric = g8TextV3(hasCompanyGoals
    ? source.goalMetric
    : project.goalMetric || project.goal?.metric).toLowerCase();
  const aliases = { заявки: "leads", лиды: "leads", продажи: "sales", выручка: "revenue", прибыль: "profit", окупаемость: "roi" };
  const metric = GATE8_RESULTS.some(([key]) => key === explicitMetric)
    ? explicitMetric
    : aliases[explicitMetric] || g8MetricFromText(description);
  const target = g8NumericV3(hasCompanyGoals ? source.goalTargetValue : project.goalTargetValue ?? project.goal?.targetValue ?? project.goal?.target);
  const budget = g8NumericV3(hasCompanyGoals ? source.goalBudget : project.goalBudget ?? project.goal?.budget);
  const allowedCost = g8NumericV3(hasCompanyGoals ? source.goalAllowedCost : project.goalAllowedCost ?? project.goal?.allowedCost);
  const deadline = g8DateOnlyV3(hasCompanyGoals ? source.goalDeadline : project.goalDeadline || project.goal?.deadline);
  return {
    present: Boolean(description || metric || target.present || deadline),
    valid: Boolean(metric && target.valid),
    description,
    metric,
    target: target.valid ? target.value : NaN,
    targetRecord: target,
    deadline,
    budget: budget.valid ? budget.value : NaN,
    budgetRecord: budget,
    allowedCost: allowedCost.valid ? allowedCost.value : NaN,
    allowedCostRecord: allowedCost,
    source: `${guruGateLabel("gate-0")} → Цель проекта`,
    updatedAt: primary?.updated_at || project.goalUpdatedAt || "",
    missing: [!metric && "измеримый показатель цели", !target.valid && "целевое значение"].filter(Boolean),
  };
}

function g8ProductGoalV4(product) {
  const rows = product ? g8ProductDataV3(product).projected.goals || [] : [];
  const source = rows.slice().sort((a, b) =>
    g8TextV3(b.updatedAt || b.createdAt).localeCompare(g8TextV3(a.updatedAt || a.createdAt)))[0] || {};
  const description = g8TextV3(source.description || source.goalDescription || source.name || source.title);
  const explicitMetric = g8TextV3(source.metric || source.goalMetric || source.resultMetric).toLowerCase();
  const aliases = { заявки: "leads", лиды: "leads", продажи: "sales", выручка: "revenue", прибыль: "profit", окупаемость: "roi" };
  const metric = GATE8_RESULTS.some(([key]) => key === explicitMetric)
    ? explicitMetric : aliases[explicitMetric] || g8MetricFromText(description);
  const targetRecord = g8NumericV3(source.targetValue ?? source.goalTargetValue ?? source.target);
  const budgetRecord = g8NumericV3(source.budget ?? source.goalBudget);
  const allowedCostRecord = g8NumericV3(source.allowedCost ?? source.goalAllowedCost);
  return {
    present: Boolean(description || metric || targetRecord.present),
    valid: Boolean(metric && targetRecord.valid),
    description,
    metric,
    target: targetRecord.valid ? targetRecord.value : NaN,
    targetRecord,
    deadline: g8DateOnlyV3(source.deadline || source.goalDeadline),
    budget: budgetRecord.valid ? budgetRecord.value : NaN,
    budgetRecord,
    allowedCost: allowedCostRecord.valid ? allowedCostRecord.value : NaN,
    allowedCostRecord,
    source: `${guruGateLabel("gate-5")} → цель выбранного продукта`,
    updatedAt: source.updatedAt || source.createdAt || "",
    productId: product?.id || "",
    missing: [!metric && "измеримый показатель цели продукта", !targetRecord.valid && "целевое значение продукта"].filter(Boolean),
  };
}

function g8ProductDataV3(product) {
  const original = state?.gate5 || {};
  const projected = product && typeof gate5ProductProjectionV230 === "function"
    ? gate5ProductProjectionV230(original, product.id)
    : original;
  const campaigns = Array.isArray(projected.campaignRegistry) ? projected.campaignRegistry : [];
  return { projected, campaigns };
}

function g8CampaignContextV3(product, compact) {
  const productData = g8ProductDataV3(product);
  const campaigns = productData.campaigns;
  let campaign = campaigns.find((row) => g8TextV3(row.id) === compact.campaignId) || null;
  if (!campaign && campaigns.length === 1) campaign = campaigns[0];
  return {
    ...productData,
    campaign,
    campaignId: campaign?.id || "",
    campaignLabel: campaign?.name || campaign?.campaignName || campaign?.cabinetId || "Кампания не выбрана",
    needsSelection: campaigns.length > 1 && !campaign,
  };
}

function g8LatestLinkV3(links, campaignId, start, end) {
  return (links || [])
    .filter((row) => g8TextV3(row?.campaignId) === campaignId)
    .filter((row) => {
      const rowStart = g8DateOnlyV3(row?.periodStart);
      const rowEnd = g8DateOnlyV3(row?.periodEnd || row?.date);
      if (!rowStart && !rowEnd) return false;
      return (!rowStart || rowStart === start) && (!rowEnd || rowEnd === end);
    })
    .sort((a, b) => g8TextV3(a.updatedAt || a.createdAt).localeCompare(g8TextV3(b.updatedAt || b.createdAt)))
    .at(-1) || null;
}

function g8ObservationV3(snapshot, link, product, campaign) {
  const spend = g8OwnNumericV3(snapshot, ["spend", "cost"]);
  const impressions = g8OwnNumericV3(snapshot, ["impressions"]);
  const clicks = g8OwnNumericV3(snapshot, ["clicks"]);
  const leads = g8OwnNumericV3(snapshot, ["leads", "conversions"]);
  const sales = g8OwnNumericV3(link, ["orders", "sales"]);
  let revenue = g8OwnNumericV3(link, ["actualRevenue", "revenue"]);
  const averageCheck = g8OwnNumericV3(link, ["avgCheck", "minCheck"]);
  if (!revenue.present && sales.valid && averageCheck.valid) {
    revenue = { present: true, valid: true, value: sales.value * averageCheck.value, raw: "derived", error: "" };
  }
  return {
    id: snapshot.id || `${campaign?.id || "campaign"}:${snapshot.periodStart}:${snapshot.periodEnd || snapshot.date}`,
    productId: product?.id || "",
    campaignId: campaign?.id || "",
    campaignLabel: campaign?.name || campaign?.campaignName || "",
    reportType: snapshot.reportType || "",
    periodStart: g8DateOnlyV3(snapshot.periodStart),
    periodEnd: g8DateOnlyV3(snapshot.periodEnd || snapshot.date),
    updatedAt: snapshot.updatedAt || snapshot.createdAt || "",
    spend,
    impressions,
    clicks,
    leads,
    sales,
    revenue,
    link,
  };
}

function g8ObservationDaysV3(row) {
  const start = Date.parse(`${row.periodStart}T00:00:00Z`);
  const end = Date.parse(`${row.periodEnd}T00:00:00Z`);
  return Number.isFinite(start) && Number.isFinite(end) && end >= start ? Math.floor((end - start) / 86400000) + 1 : 0;
}

function g8NonOverlappingV3(rows) {
  const chosen = [];
  rows
    .slice()
    .sort((a, b) => g8ObservationDaysV3(b) - g8ObservationDaysV3(a) || g8TextV3(b.updatedAt).localeCompare(g8TextV3(a.updatedAt)))
    .forEach((row) => {
      const overlaps = chosen.some((item) => row.periodStart <= item.periodEnd && row.periodEnd >= item.periodStart);
      if (!overlaps) chosen.push(row);
    });
  return chosen.sort((a, b) => a.periodStart.localeCompare(b.periodStart));
}

function g8ObservationsV3(product, context) {
  if (!product || !context.campaign) return [];
  const raw = typeof g5CanonicalPeriodSnapshots === "function"
    ? g5CanonicalPeriodSnapshots(context.projected, context.campaign.id)
    : (context.projected.periodSnapshots || []).filter((row) => row.campaignId === context.campaign.id);
  const today = new Date().toISOString().slice(0, 10);
  const observations = raw.map((snapshot) => {
    const start = g8DateOnlyV3(snapshot.periodStart);
    const end = g8DateOnlyV3(snapshot.periodEnd || snapshot.date);
    return g8ObservationV3(snapshot, g8LatestLinkV3(context.projected.links, context.campaign.id, start, end), product, context.campaign);
  }).filter((row) => row.periodStart && row.periodEnd && row.periodEnd <= today);
  return g8NonOverlappingV3(observations);
}

function g8RowsWithV3(rows, ...keys) {
  return rows.filter((row) => keys.every((key) => row[key]?.valid));
}

function g8RatioRecordV3(rows, numerator, denominator, config) {
  const usable = g8RowsWithV3(rows, numerator, denominator);
  if (!usable.length) return null;
  const numeratorSum = usable.reduce((sum, row) => sum + row[numerator].value, 0);
  const denominatorSum = usable.reduce((sum, row) => sum + row[denominator].value, 0);
  if (denominatorSum <= 0) return null;
  return g8DerivedRecordV3(config.key, config.label, config.unit, (numeratorSum / denominatorSum) * (config.multiplier || 1), {
    kind: "fact",
    source: `${guruGateLabel("gate-5")} → ${usable.length} сопоставимых ${usable.length === 1 ? "период" : "периода"}`,
    periodStart: usable[0].periodStart,
    periodEnd: usable.at(-1).periodEnd,
    updatedAt: usable.at(-1).updatedAt,
    productId: usable[0].productId,
    campaignId: usable[0].campaignId,
    observations: usable.length,
  });
}

function g8AssumptionRecordV3(key, label, unit, raw, source, product, campaignId, options = {}) {
  const parsed = g8NumericV3(raw, options);
  return g8MetricRecordV3(key, label, unit, parsed, {
    kind: "assumption",
    source,
    productId: product?.id || "",
    campaignId,
    observations: 0,
  });
}

function g8ParameterBundleV3(product, context, observations) {
  const plan = product ? gate8ProductGate4PlanV230(product.id) : { assumptions: {}, campaigns: [] };
  const assumptions = plan.assumptions || {};
  const exactImplementation = context.campaign
    ? plan.campaigns.find((row) => [row?.id, row?.campaignId, row?.cabinetId].some((id) => g8TextV3(id) === context.campaign.id))
    : plan.campaigns.length === 1 ? plan.campaigns[0] : null;
  const budgetRaw = Object.prototype.hasOwnProperty.call(assumptions, "budget")
    ? assumptions.budget
    : exactImplementation?.budget;
  const meta = { productId: product?.id || "", campaignId: context.campaignId };
  const factual = {
    cpc: g8RatioRecordV3(observations, "spend", "clicks", { key: "cpc", label: "Стоимость клика", unit: "₽" }),
    clickToLead: g8RatioRecordV3(observations, "leads", "clicks", { key: "clickToLead", label: "Конверсия клик → заявка", unit: "%", multiplier: 100 }),
    leadToSale: g8RatioRecordV3(observations, "sales", "leads", { key: "leadToSale", label: "Конверсия заявка → продажа", unit: "%", multiplier: 100 }),
    clickToSale: g8RatioRecordV3(observations, "sales", "clicks", { key: "clickToSale", label: "Конверсия клик → продажа", unit: "%", multiplier: 100 }),
    cpl: g8RatioRecordV3(observations, "spend", "leads", { key: "cpl", label: "Фактическая стоимость заявки", unit: "₽" }),
    cpa: g8RatioRecordV3(observations.filter((row) => row.sales?.value > 0), "spend", "sales", { key: "cpa", label: "Фактическая стоимость продажи", unit: "₽" }),
    averageCheck: g8RatioRecordV3(observations.filter((row) => row.sales?.value > 0), "revenue", "sales", { key: "averageCheck", label: "Фактический средний чек", unit: "₽" }),
  };
  const economics = product ? gate8ExactEconomicsV230(product.id) : {};
  const choose = (fact, assumption) => fact?.valid ? fact : assumption;
  const budgetRecord = g8AssumptionRecordV3("budget", "Утверждённый бюджет", "₽", budgetRaw, `${guruGateLabel("gate-4")} → бюджет выбранного продукта/кампании`, product, context.campaignId);
  budgetRecord.kind = "plan";
  const parameters = {
    budget: budgetRecord,
    cpc: choose(factual.cpc, g8AssumptionRecordV3("cpc", "Стоимость клика", "₽", assumptions.cpc, `${guruGateLabel("gate-4")} → допущения кампании`, product, context.campaignId)),
    clickToLead: choose(factual.clickToLead, g8AssumptionRecordV3("clickToLead", "Конверсия клик → заявка", "%", assumptions.siteConversion, `${guruGateLabel("gate-4")} → допущения кампании`, product, context.campaignId, { maximum: 100 })),
    leadToSale: choose(factual.leadToSale, g8AssumptionRecordV3("leadToSale", "Конверсия заявка → продажа", "%", assumptions.saleConversion, `${guruGateLabel("gate-4")} → допущения кампании`, product, context.campaignId, { maximum: 100 })),
    clickToSale: factual.clickToSale,
    cpl: choose(factual.cpl, g8AssumptionRecordV3("cpl", "Стоимость заявки", "₽", assumptions.cpl, `${guruGateLabel("gate-4")} → допущения кампании`, product, context.campaignId)),
    cpa: factual.cpa,
    averageCheck: choose(factual.averageCheck, g8AssumptionRecordV3("averageCheck", "Средний чек", "₽", economics.aov, `${guruGateLabel("gate-1")} → Юнит-экономика продукта`, product, context.campaignId)),
    margin: g8AssumptionRecordV3("margin", "Маржинальность", "%", economics.marginPercent, `${guruGateLabel("gate-1")} → Юнит-экономика продукта`, product, context.campaignId, { maximum: 100 }),
  };
  const allowedCpa = g8AssumptionRecordV3("allowedCpa", "Допустимый CPA", "₽", economics.allowedCpa, `${guruGateLabel("gate-1")} → Юнит-экономика продукта`, product, context.campaignId);
  const allowedCpl = g8AssumptionRecordV3("allowedCpl", "Допустимый CPL", "₽", economics.allowedCpl, `${guruGateLabel("gate-1")} → Юнит-экономика продукта`, product, context.campaignId);
  return { parameters, factual, allowedCpa, allowedCpl, plan, assumptions };
}

function g8ActualForPeriodV3(observations, start, end) {
  const today = new Date().toISOString().slice(0, 10);
  const rows = observations.filter((row) => row.periodStart >= start && row.periodEnd <= end && row.periodEnd <= today);
  const sum = (key) => {
    const usable = rows.filter((row) => row[key]?.valid);
    return {
      present: rows.length > 0 && usable.length === rows.length,
      value: usable.reduce((total, row) => total + row[key].value, 0),
      observations: usable.length,
    };
  };
  return { rows, spend: sum("spend"), clicks: sum("clicks"), leads: sum("leads"), sales: sum("sales"), revenue: sum("revenue") };
}

function g8CloneParametersV3(parameters) {
  return Object.fromEntries(Object.entries(parameters).map(([key, value]) => [key, value ? { ...value } : value]));
}

function g8ValidValueV3(record) {
  return record?.valid && Number.isFinite(record.value) ? record.value : NaN;
}

function g8ComputeV3(parameters, actual, period, today = new Date().toISOString().slice(0, 10)) {
  const errors = [];
  const missing = [];
  const used = [];
  if (!period.start || !period.end || period.start > period.end) {
    return { values: Object.fromEntries(["spend", "clicks", "leads", "sales", "revenue", "profit", "cpl", "cpa", "roi"].map((key) => [key, NaN])),
      errors: [{ key: "period", label: "Период прогноза", reason: "Дата начала должна быть не позже даты окончания", gateId: "gate-8" }],
      missing, used, route: "", incompleteActual: [], totalSpend: NaN };
  }
  const budgetRecord = parameters.budget;
  if (budgetRecord?.present && !budgetRecord.valid) errors.push({ key: "budget", label: "Бюджет", reason: budgetRecord.error, gateId: "gate-4" });
  const budget = g8ValidValueV3(budgetRecord);
  const current = period.start <= today && period.end >= today;
  const past = period.end < today;
  const actualSpend = actual.spend.present ? actual.spend.value : 0;
  const actualKeys = ["spend", "clicks", "leads", "sales", "revenue"];
  const hasActual = Boolean(actual.rows?.length) || actualKeys.some((key) => actual[key]?.present);
  const incompleteActual = [];
  let futureSpend = Number.isFinite(budget) ? budget : NaN;
  if (past) futureSpend = 0;
  else if (current && hasActual && !actual.spend.present) futureSpend = NaN;
  else if (current && Number.isFinite(budget)) futureSpend = Math.max(0, budget - actualSpend);
  if (!Number.isFinite(budget) && !past) missing.push({ key: "budget", label: "Бюджет выбранного продукта/кампании", gateId: "gate-4", source: `${guruGateLabel("gate-4")} → Кампании` });
  if (Number.isFinite(budget)) used.push(budgetRecord);

  const values = { spend: Number.isFinite(futureSpend) ? futureSpend : NaN, clicks: NaN, leads: NaN, sales: NaN, revenue: NaN, profit: NaN, cpl: NaN, cpa: NaN, roi: NaN };
  let route = "";
  if (!past && Number.isFinite(futureSpend)) {
    if (futureSpend === 0) values.clicks = 0;
    else {
      const cpc = g8ValidValueV3(parameters.cpc);
      if (cpc > 0) {
        values.clicks = futureSpend / cpc;
        used.push(parameters.cpc);
      } else if (parameters.cpc?.present && parameters.cpc?.valid && cpc === 0) {
        errors.push({ key: "cpc", label: "Стоимость клика", reason: "При CPC = 0 нельзя рассчитать количество кликов", gateId: parameters.cpc.kind === "fact" ? "gate-5" : "gate-4" });
      }
    }

    const cpl = g8ValidValueV3(parameters.cpl);
    const clickToLead = g8ValidValueV3(parameters.clickToLead);
    if (futureSpend === 0) values.leads = 0;
    else if (cpl > 0) {
      values.leads = futureSpend / cpl;
      used.push(parameters.cpl);
      route = "бюджет ÷ фактический CPL";
    } else if (Number.isFinite(values.clicks) && Number.isFinite(clickToLead)) {
      values.leads = values.clicks * clickToLead / 100;
      used.push(parameters.clickToLead);
      route = "бюджет ÷ CPC × конверсия клик → заявка";
    }

    const cpa = g8ValidValueV3(parameters.cpa);
    const leadToSale = g8ValidValueV3(parameters.leadToSale);
    const clickToSale = g8ValidValueV3(parameters.clickToSale);
    if (futureSpend === 0) values.sales = 0;
    else if (cpa > 0) {
      values.sales = futureSpend / cpa;
      used.push(parameters.cpa);
      route = "бюджет ÷ фактическая стоимость продажи";
    } else if (Number.isFinite(values.leads) && Number.isFinite(leadToSale)) {
      values.sales = values.leads * leadToSale / 100;
      used.push(parameters.leadToSale);
      route = "бюджет ÷ CPC × конверсия клик → заявка × конверсия заявка → продажа";
    } else if (Number.isFinite(values.clicks) && Number.isFinite(clickToSale)) {
      values.sales = values.clicks * clickToSale / 100;
      used.push(parameters.clickToSale);
      route = "бюджет ÷ CPC × фактическая конверсия клик → продажа";
    }

    const averageCheck = g8ValidValueV3(parameters.averageCheck);
    if (Number.isFinite(values.sales) && Number.isFinite(averageCheck)) {
      values.revenue = values.sales * averageCheck;
      used.push(parameters.averageCheck);
    }
  }

  const addActual = (key, sourceKey = key) => {
    const fact = actual[sourceKey];
    if (past) {
      values[key] = fact?.present ? fact.value : NaN;
      if (!fact?.present) incompleteActual.push(sourceKey);
      return;
    }
    // A partial measured period is not an observed zero. Likewise, a known
    // actual result cannot replace an unknown remaining forecast.
    if (current && hasActual && !fact?.present) {
      values[key] = NaN;
      incompleteActual.push(sourceKey);
    } else if (fact?.present) {
      values[key] = Number.isFinite(values[key]) ? values[key] + fact.value : NaN;
    }
  };
  addActual("clicks");
  addActual("leads");
  addActual("sales");
  addActual("revenue");
  const totalSpend = (Number.isFinite(futureSpend) ? futureSpend : 0) + actualSpend;
  values.spend = past ? (actual.spend.present ? actualSpend : NaN)
    : Number.isFinite(futureSpend) ? totalSpend : NaN;
  if ((past || current && hasActual) && !actual.spend.present) incompleteActual.push("spend");
  values.cpl = Number.isFinite(values.leads) && values.leads > 0 && Number.isFinite(values.spend) ? values.spend / values.leads : NaN;
  values.cpa = Number.isFinite(values.sales) && values.sales > 0 && Number.isFinite(values.spend) ? values.spend / values.sales : NaN;
  const margin = g8ValidValueV3(parameters.margin);
  if (Number.isFinite(values.revenue) && Number.isFinite(values.spend) && Number.isFinite(margin)) {
    values.profit = values.revenue * margin / 100 - values.spend;
    values.roi = values.spend > 0 ? values.profit / values.spend * 100 : NaN;
    used.push(parameters.margin);
  }
  return {
    values,
    route,
    used: [...new Map(used.filter(Boolean).map((item) => [item.key, item])).values()],
    errors,
    missing,
    current,
    past,
    incompleteActual,
    actualSpend,
    futureSpend,
    totalSpend: values.spend,
  };
}

function g8PercentileV3(values, percentile) {
  const sorted = values.filter(Number.isFinite).slice().sort((a, b) => a - b);
  if (!sorted.length) return NaN;
  if (sorted.length === 1) return sorted[0];
  const position = (sorted.length - 1) * percentile;
  const lower = Math.floor(position);
  const upper = Math.ceil(position);
  if (lower === upper) return sorted[lower];
  return sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower);
}

function g8OutcomeSamplesV3(observations, metric, plannedSpend, actual) {
  if (!Number.isFinite(plannedSpend)) return [];
  const actualValue = actual?.[metric]?.present ? actual[metric].value : 0;
  const actualSpend = actual?.spend?.present ? actual.spend.value : 0;
  return observations.map((row) => {
    if (!row.spend.valid || row.spend.value <= 0) return NaN;
    const incrementalSpend = Math.max(0, plannedSpend - actualSpend);
    if (["clicks", "leads", "sales", "revenue"].includes(metric)) {
      if (!row[metric]?.valid) return NaN;
      return actualValue + incrementalSpend * row[metric].value / row.spend.value;
    }
    if (metric === "cpl") {
      if (!row.leads.valid || row.leads.value <= 0) return NaN;
      return row.spend.value / row.leads.value;
    }
    if (metric === "cpa") {
      if (!row.sales.valid || row.sales.value <= 0) return NaN;
      return row.spend.value / row.sales.value;
    }
    if (["profit", "roi"].includes(metric)) {
      if (!row.revenue.valid) return NaN;
      const margin = g8NumericV3(gate8ExactEconomicsV230(row.productId)?.marginPercent, { maximum: 100 });
      if (!margin.valid) return NaN;
      const profit = row.revenue.value * margin.value / 100 - row.spend.value;
      return metric === "roi" ? profit / row.spend.value * 100 : actualValue + incrementalSpend * profit / row.spend.value;
    }
    return NaN;
  }).filter(Number.isFinite);
}

function g8ObservationDistributionV3(observations, key) {
  const ratio = (numerator, denominator, multiplier = 1, predicate = () => true) => observations
    .filter((row) => predicate(row) && row[numerator]?.valid && row[denominator]?.valid && row[denominator].value > 0)
    .map((row) => row[numerator].value / row[denominator].value * multiplier)
    .filter(Number.isFinite);
  if (key === "cpc") return ratio("spend", "clicks");
  if (key === "clickToLead") return ratio("leads", "clicks", 100);
  if (key === "leadToSale") return ratio("sales", "leads", 100);
  if (key === "clickToSale") return ratio("sales", "clicks", 100);
  if (key === "cpl") return ratio("spend", "leads");
  if (key === "cpa") return ratio("spend", "sales", 1, (row) => row.sales?.value > 0);
  if (key === "averageCheck") return ratio("revenue", "sales", 1, (row) => row.sales?.value > 0);
  return [];
}

function g8PresetParametersV3(kind, parameters, observations) {
  const copy = g8CloneParametersV3(parameters);
  if (kind === "base") return { parameters: copy, changes: [], available: true, basis: "Текущие факты и явные допущения" };
  const favorable = kind === "favorable";
  const stress = kind === "stress";
  const changes = [];
  const costKeys = new Set(["cpc", "cpl", "cpa"]);
  ["cpc", "clickToLead", "leadToSale", "clickToSale", "cpl", "cpa", "averageCheck"].forEach((key) => {
    const values = g8ObservationDistributionV3(observations, key);
    if (values.length < 2 || !copy[key]) return;
    const previous = copy[key];
    let quantile;
    if (stress) quantile = costKeys.has(key) ? 1 : 0;
    else if (favorable) quantile = costKeys.has(key) ? 0.25 : 0.75;
    else quantile = costKeys.has(key) ? 0.75 : 0.25;
    const value = g8PercentileV3(values, quantile);
    if (!Number.isFinite(value) || Math.abs(value - copy[key].value) < 0.000001) return;
    copy[key] = g8DerivedRecordV3(key, copy[key].label, copy[key].unit, value, {
      kind: "fact",
      source: `${guruGateLabel("gate-5")} → ${values.length} сопоставимых периодов (${stress ? "наблюдавшаяся граница" : `квартиль ${Math.round(quantile * 100)}%`})`,
      productId: copy[key].productId,
      campaignId: copy[key].campaignId,
      observations: values.length,
      note: "Сценарное значение из наблюдавшегося диапазона, не скрытый бенчмарк",
    });
    changes.push({
      key,
      label: copy[key].label,
      fromValue: previous?.value,
      fromValid: Boolean(previous?.valid),
      value,
      unit: copy[key].unit,
      valid: true,
      basis: copy[key].source,
    });
  });
  return {
    parameters: copy,
    changes,
    available: changes.length > 0,
    basis: changes.length ? `Параметры взяты из фактического диапазона ${guruGateLabel("gate-5")}` : "Недостаточно сопоставимых периодов для непроизвольного сценария",
  };
}

function g8CustomParametersV3(parameters, data, product, campaignId) {
  const copy = g8CloneParametersV3(parameters);
  const changes = [];
  const mapping = {
    budget: ["budget", "Бюджет сценария", "₽", {}],
    cpc: ["cpc", "Стоимость клика", "₽", {}],
    siteConversion: ["clickToLead", "Конверсия клик → заявка", "%", { maximum: 100 }],
    saleConversion: ["leadToSale", "Конверсия заявка → продажа", "%", { maximum: 100 }],
    cpl: ["cpl", "Стоимость заявки", "₽", {}],
    averageCheck: ["averageCheck", "Средний чек", "₽", {}],
    margin: ["margin", "Маржинальность", "%", { maximum: 100 }],
  };
  Object.entries(mapping).forEach(([manualKey, [key, label, unit, options]]) => {
    const raw = data.manual?.[manualKey];
    if (!g8TextV3(raw)) return;
    const previous = copy[key];
    const record = g8AssumptionRecordV3(key, label, unit, raw, `${guruGateLabel("gate-8")} → пользовательский сценарий`, product, campaignId, options);
    copy[key] = record;
    changes.push({
      key,
      manualKey,
      label,
      fromValue: previous?.value,
      fromValid: Boolean(previous?.valid),
      value: record.value,
      unit,
      valid: record.valid,
      error: record.error,
      basis: record.source,
    });
  });
  if (changes.some((item) => ["cpc", "clickToLead", "leadToSale"].includes(item.key))) {
    copy.cpa = null;
    if (changes.some((item) => ["cpc", "clickToLead"].includes(item.key))) copy.cpl = null;
  }
  if (changes.some((item) => item.key === "cpl")) copy.cpa = null;
  const invalid = changes.filter((item) => !item.valid);
  return {
    parameters: copy,
    changes,
    available: changes.length > 0 && invalid.length === 0,
    basis: !changes.length
      ? "Задайте хотя бы одно условие — значения не подставляются автоматически"
      : invalid.length
        ? `Исправьте условия: ${invalid.map((item) => `${item.label} — ${item.error}`).join("; ")}`
        : "Явно заданные пользователем допущения",
  };
}

function g8ScenarioSetV3(parameters, observations, data, product, campaignId) {
  return {
    base: g8PresetParametersV3("base", parameters, observations),
    favorable: g8PresetParametersV3("favorable", parameters, observations),
    unfavorable: g8PresetParametersV3("unfavorable", parameters, observations),
    stress: g8PresetParametersV3("stress", parameters, observations),
    custom: g8CustomParametersV3(parameters, data, product, campaignId),
  };
}

function g8MissingForMetricV3(metric, calculation, parameters, context) {
  const list = calculation.errors.map((item) => ({ ...item, issueType: "invalid" }));
  calculation.missing.forEach((item) => {
    if (!list.some((candidate) => candidate.key === item.key))
      list.push({ ...item, issueType: "missing" });
  });
  const push = (key, label, gateId, source, reason = "Значение не задано") => {
    if (!list.some((item) => item.key === key))
      list.push({ key, label, gateId, source, reason, issueType: "missing" });
  };
  const actualRequired = ["profit", "roi"].includes(metric) ? ["revenue", "spend"]
    : metric === "cpa" ? ["sales", "spend"] : metric === "cpl" ? ["leads", "spend"] : [metric];
  if (calculation.current && calculation.incompleteActual?.includes("spend") && !actualRequired.includes("spend")) actualRequired.push("spend");
  const actualLabels = { spend: "Фактические расходы", clicks: "Фактические клики", leads: "Фактические заявки", sales: "Фактические продажи", revenue: "Фактическая выручка" };
  for (const key of actualRequired) if (calculation.incompleteActual?.includes(key))
    push(`actual_${key}`, actualLabels[key], "gate-5", `${guruGateLabel("gate-5")} → факты выбранного периода`, "Нет измерения; отсутствие данных не означает ноль");
  if (context.needsSelection) push("campaign", "Кампания", "gate-5", `${guruGateLabel("gate-5")} → Реестр кампаний`, "Выберите одну кампанию: смешивать статистику кампаний нельзя");
  if (Number.isFinite(calculation.values[metric])) return list;
  if (calculation.past) {
    if (["profit", "roi"].includes(metric) && !parameters.margin?.valid)
      push("margin", "Маржинальность", "gate-1", `${guruGateLabel("gate-1")} → Юнит-экономика продукта`);
    const denominator = metric === "cpa" ? calculation.values.sales : metric === "cpl" ? calculation.values.leads : calculation.values.spend;
    if (["cpa", "cpl", "roi"].includes(metric) && denominator === 0)
      push("ratioDenominator", "Основание для расчёта показателя больше нуля", "gate-5", `${guruGateLabel("gate-5")} → факты периода`, "При нулевом знаменателе показатель не рассчитывается");
    return list;
  }
  if (["leads", "sales", "revenue", "profit", "cpl", "cpa", "roi"].includes(metric)) {
    const leadRoute = parameters.cpl?.valid || (parameters.cpc?.valid && parameters.clickToLead?.valid);
    if (!leadRoute && !parameters.cpa?.valid && !parameters.clickToSale?.valid) {
      if (!parameters.cpc?.valid) push("cpc", "Стоимость клика больше нуля", "gate-5", `${guruGateLabel("gate-5")} → фактический период`);
      if (!parameters.cpl?.valid && !parameters.clickToLead?.valid) push("clickToLead", "CPL или конверсия клик → заявка", "gate-5", `${guruGateLabel("gate-5")} → фактический период`);
    }
  }
  if (["sales", "revenue", "profit", "cpa", "roi"].includes(metric) && !parameters.cpa?.valid && !parameters.clickToSale?.valid && !parameters.leadToSale?.valid) {
    push("leadToSale", "Конверсия в подтверждённую продажу", "gate-5", `${guruGateLabel("gate-5")} → Связка с бизнесом`);
  }
  if (metric === "cpa" && calculation.values.sales === 0 && Number.isFinite(calculation.values.spend)) {
    push("salesForCpa", "Подтверждённые продажи больше нуля", "gate-5", `${guruGateLabel("gate-5")} → Связка с бизнесом`, "При измеренном нуле продаж CPA не рассчитывается");
  }
  if (["revenue", "profit", "roi"].includes(metric) && !parameters.averageCheck?.valid) push("averageCheck", "Средний чек", "gate-1", `${guruGateLabel("gate-1")} → Юнит-экономика продукта`);
  if (["profit", "roi"].includes(metric) && !parameters.margin?.valid) push("margin", "Маржинальность", "gate-1", `${guruGateLabel("gate-1")} → Юнит-экономика продукта`);
  return list;
}

function g8MetricTargetV3(goal, metric, constraints) {
  if (goal.valid && goal.metric === metric && Number.isFinite(goal.target)) return { value: goal.target, source: goal.source, kind: "goal" };
  if (metric === "cpl" && constraints.allowedCpl.valid) return { value: constraints.allowedCpl.value, source: constraints.allowedCpl.source, kind: "maximum" };
  if (metric === "cpa" && constraints.allowedCpa.valid) return { value: constraints.allowedCpa.value, source: constraints.allowedCpa.source, kind: "maximum" };
  return { value: NaN, source: "", kind: "" };
}

function g8MetricDifferenceV3(value, target, metric) {
  if (!Number.isFinite(value) || !Number.isFinite(target.value)) return NaN;
  return ["cpl", "cpa"].includes(metric) ? target.value - value : value - target.value;
}

function g8MetricReachedV3(value, target, metric) {
  if (!Number.isFinite(value) || !Number.isFinite(target.value)) return null;
  return ["cpl", "cpa"].includes(metric) ? value <= target.value : value >= target.value;
}

function g8RecommendationSignatureV3(recommendation, analysis) {
  return [
    GATE8_WORKBENCH_VERSION,
    activeProjectId || "",
    analysis.context.product?.id || "",
    analysis.context.campaignId || "",
    analysis.period.start,
    analysis.period.end,
    recommendation.id,
  ].join("|");
}

function g8RecommendationsV3({ missing, calculation, parameters, constraints, readiness, context, metric, data }) {
  const rows = [];
  const add = (id, what, where, basis, effect, checkWhen, gateId, implementationId = "") => {
    if (rows.some((row) => row.id === id)) return;
    rows.push({ id, what, where, basis, effect, checkWhen, gateId, implementationId });
  };
  // Пропуски и ошибки исходных данных исправляются прямыми переходами из
  // «Чего ожидать». Они не являются маркетинговыми рекомендациями и никогда
  // не должны становиться задачами Gate 7.
  const actualCost = metric === "leads" ? calculation.values.cpl : calculation.values.cpa;
  const allowed = metric === "leads" ? constraints.allowedCpl : constraints.allowedCpa;
  if (Number.isFinite(actualCost) && allowed.valid && actualCost > allowed.value) add(
    `cost-over-limit-${metric}`,
    `Снизить стоимость ${metric === "leads" ? "заявки" : "продажи"} до допустимого ограничения`,
    `${guruGateLabel("gate-4")} → кампания выбранного продукта`,
    `${g8Money(actualCost)} сейчас против допустимых ${g8Money(allowed.value)} из юнит-экономики`,
    `Тест считается успешным, если стоимость результата станет не выше ${g8Money(allowed.value)}`,
    "После следующего сопоставимого объёма трафика",
    "gate-4",
    context.campaignId,
  );
  return rows.slice(0, 8);
}

function g8AnalysisV3() {
  const data = ensureGate8Workspace();
  const product = guruV194SelectedProduct(state);
  const goal = g8ProductGoalV4(product);
  const compact = g8CompactStateV3(product, goal, data);
  const context = g8CampaignContextV3(product, compact);
  const observations = g8ObservationsV3(product, context);
  const parameterBundle = g8ParameterBundleV3(product, context, observations);
  const period = { start: compact.periodStart, end: compact.periodEnd };
  const periodValid = Boolean(period.start && period.end && period.start <= period.end);
  const actual = periodValid ? g8ActualForPeriodV3(observations, period.start, period.end) : g8ActualForPeriodV3([], "", "");
  const scenarios = g8ScenarioSetV3(parameterBundle.parameters, observations, data, product, context.campaignId);
  const baseCalculation = g8ComputeV3(scenarios.base.parameters, actual, period);
  const metric = g8ResolvedMetric(data.resultMetric, goal) || goal.metric || "sales";
  const selectedScenario = scenarios.base;
  const selectedCalculation = baseCalculation;
  const missing = g8MissingForMetricV3(metric, baseCalculation, parameterBundle.parameters, context);
  const selectedMissing = missing;
  const target = g8MetricTargetV3(goal.deadline === period.end ? goal : { ...goal, valid: false }, metric, parameterBundle);
  const value = baseCalculation.values[metric];
  const selectedValue = selectedCalculation.values[metric];
  const reached = g8MetricReachedV3(value, target, metric);
  const samples = periodValid && !baseCalculation.past ? g8OutcomeSamplesV3(observations, metric, g8ValidValueV3(parameterBundle.parameters.budget), actual) : [];
  const range = samples.length >= 3
    ? { available: true, min: g8PercentileV3(samples, 0.1), max: g8PercentileV3(samples, 0.9), observations: samples.length, method: "10–90% фактических результатов сопоставимых периодов" }
    : { available: false, min: NaN, max: NaN, observations: samples.length, method: "Для диапазона нужны минимум 3 сопоставимых фактических периода" };
  const scenarioResults = Object.fromEntries(Object.entries(scenarios).map(([key, definition]) => {
    const calculation = key === "base"
      ? baseCalculation
      : definition.available
        ? g8ComputeV3(definition.parameters, actual, period)
        : null;
    const scenarioMissing = calculation
      ? g8MissingForMetricV3(metric, calculation, definition.parameters, context)
      : [];
    const scenarioValue = calculation?.values?.[metric];
    return [key, {
      key,
      definition,
      calculation,
      missing: scenarioMissing,
      value: scenarioValue,
      available: Boolean(definition.available && Number.isFinite(scenarioValue)),
      differenceFromBase: Number.isFinite(scenarioValue) && Number.isFinite(value) ? scenarioValue - value : NaN,
      differenceFromGoal: g8MetricDifferenceV3(scenarioValue, target, metric),
      range: key === "base" ? range : { available: false },
    }];
  }));
  const probability = range.available && Number.isFinite(target.value)
    ? {
        available: true,
        percent: samples.filter((sample) => ["cpl", "cpa"].includes(metric) ? sample <= target.value : sample >= target.value).length / samples.length * 100,
        count: samples.length,
        source: "Эмпирическая доля сопоставимых фактических периодов при выбранном плановом бюджете; не Monte Carlo",
      }
    : { available: false, percent: NaN, count: samples.length, source: "Недостаточно фактических наблюдений для процента вероятности" };
  const assumptionsUsed = baseCalculation.used.filter((item) => item.kind === "assumption");
  const factualUsed = baseCalculation.used.filter((item) => item.kind === "fact");
  const basis = !Number.isFinite(value)
    ? { label: "Не хватает данных", reason: missing[0]?.reason || `Не хватает «${missing[0]?.label || "входных данных"}»`, level: "missing" }
    : assumptionsUsed.length
      ? { label: "Используются допущения", reason: `${assumptionsUsed.map((item) => item.label).join(", ")} — не подтверждено фактической выборкой`, level: "assumption" }
      : observations.length < 3
        ? { label: "Мало наблюдений", reason: `Расчёт основан на ${observations.length} сопоставимых ${observations.length === 1 ? "периоде" : "периодах"}`, level: "small" }
        : { label: "Есть фактическая статистика", reason: `${observations.length} сопоставимых периодов выбранной кампании`, level: "fact" };
  const relevant = [...baseCalculation.used, ...missing.map((item) => ({ key: item.key, label: item.label, valid: false }))];
  const completeness = {
    required: relevant,
    filled: relevant.filter((item) => item.valid).length,
    total: relevant.length,
    percent: relevant.length ? Math.round(relevant.filter((item) => item.valid).length / relevant.length * 100) : 0,
    missing,
  };
  // Внутри одного анализа факты неизменны: собираем их один раз и тем же
  // снимком питаем readiness и итоговый bundle.
  const bundle = g8CollectFacts();
  const readiness = g8ReadinessChecks(bundle, goal);
  const reliability = {
    level: basis.level === "fact" ? "фактическая" : basis.level === "small" ? "ограниченная" : basis.level === "assumption" ? "по допущениям" : "нет основания",
    mode: assumptionsUsed.length ? "Расчёт по допущениям" : factualUsed.length ? "Прогноз по фактическим данным" : "Не хватает данных",
    factual: factualUsed.length,
    sources: baseCalculation.used.length,
    stale: factualUsed.filter((item) => g8Stale(item)).length,
    periods: observations.length,
    compared: 0,
  };
  const readinessConstraint = readiness.checks?.find((item) => !item.passed)?.label;
  const mainConstraint = baseCalculation.errors[0]?.reason || missing[0]?.reason || (readinessConstraint ? `Не подтверждено: ${readinessConstraint}` : "Критическое ограничение не выявлено");
  const recommendations = g8RecommendationsV3({ missing, calculation: baseCalculation, parameters: parameterBundle.parameters, constraints: parameterBundle, readiness, context, metric, data });
  const actionRow = recommendations[0] || { what: "Обоснованных маркетинговых изменений пока нет", where: "", effect: "", checkWhen: "", gateId: "", basis: "" };
  const action = { title: actionRow.what, where: actionRow.where, result: g8MetricLabel(metric), impact: actionRow.effect, criterion: actionRow.checkWhen, gateId: actionRow.gateId };
  const baseModel = { ...baseCalculation.values };
  const compatibilityScenarios = {
    base: { available: Number.isFinite(value), model: baseModel, changes: [] },
    positive: { available: scenarioResults.favorable.available, model: scenarioResults.favorable.calculation?.values || {}, changes: scenarios.favorable.changes },
    negative: { available: scenarioResults.unfavorable.available, model: scenarioResults.unfavorable.calculation?.values || {}, changes: scenarios.unfavorable.changes },
    stress: { available: scenarioResults.stress.available, model: scenarioResults.stress.calculation?.values || {}, changes: scenarios.stress.changes },
    custom: { available: scenarioResults.custom.available, model: scenarioResults.custom.calculation?.values || {}, changes: scenarios.custom.changes },
  };
  return {
    data,
    compact,
    context: { product, ...context },
    period,
    goal,
    metric,
    parameters: parameterBundle.parameters,
    constraints: parameterBundle,
    observations,
    actual,
    calculation: baseCalculation,
    selectedCalculation,
    selectedScenario,
    scenarios: compatibilityScenarios,
    scenarioDefinitions: scenarios,
    scenarioResults,
    baseInputs: Object.fromEntries(Object.entries(parameterBundle.parameters).map(([key, item]) => [key, g8ValidValueV3(item)])),
    baseModel,
    forecastCore: { available: Number.isFinite(value), baseModel, runs: 0, benchmarkUsed: false, range, probability },
    completeness,
    missingData: missing,
    selectedMissing,
    contradictions: baseCalculation.errors.map((item) => item.reason),
    readiness,
    reliability,
    probability,
    range,
    basis,
    target,
    value,
    selectedValue,
    reached,
    goalDifference: g8MetricDifferenceV3(value, target, metric),
    selectedDifference: g8MetricDifferenceV3(selectedValue, target, metric),
    mainConstraint,
    recommendations,
    risks: recommendations.slice(0, 3).map((item) => ({ title: item.what, consequence: item.effect, signal: item.basis, action: item.what, source: item.where, gateId: item.gateId })),
    action,
    sensitivity: Object.values(scenarios).flatMap((scenario) => scenario.changes || []),
    bundle,
  };
}

g8Analysis = g8AnalysisV3;

g8Completeness = function (_bundle, _goal, _metric, base) {
  if (base?.__g8V3Completeness) return base.__g8V3Completeness;
  return g8AnalysisV3().completeness;
};

getGate8Status = function (analysis = null) {
  return g8CalculationStateV3(analysis || g8AnalysisV3()).systemStatus;
};

g8BlockStatuses = function (analysis = null) {
  // Gate 8 имеет одно состояние расчёта. Количество экранных секций,
  // история и наличие формы сценария не участвуют в готовности гейта.
  return [g8CalculationStateV3(analysis || g8AnalysisV3()).systemStatus];
};

function g8CalculationStateV3(analysis) {
  if (analysis.calculation.errors.length) {
    return { key: "invalid", label: "Требуется исправить данные", systemStatus: "problem" };
  }
  if (!Number.isFinite(analysis.value)) {
    return { key: "missing", label: "Не хватает данных", systemStatus: "not_started" };
  }
  if (analysis.calculation.used.some((item) => item.kind === "assumption")) {
    return { key: "assumption", label: "Расчёт по допущениям", systemStatus: "in_progress" };
  }
  return { key: "calculated", label: "Рассчитано", systemStatus: "ready" };
}

const __g8WorkbenchPreviousCollectFacts = g8CollectFacts;
g8CollectFacts = function () {
  const bundle = __g8WorkbenchPreviousCollectFacts();
  const product = guruV194SelectedProduct(state);
  const units = {
    spend: "₽", budget: "₽", cpc: "₽", cpl: "₽", targetCpl: "₽", allowedCpl: "₽", allowedCpa: "₽",
    averageCheck: "₽", revenue: "₽", impressions: "показы", clicks: "клики", leads: "заявки", sales: "продажи",
    ctr: "%", siteConversion: "%", saleConversion: "%", margin: "%", taskReadiness: "%",
  };
  Object.values(bundle.facts || {}).forEach((record) => {
    record.unit = record.unit || units[record.key] || "";
    record.productId = record.productId || record.product_id || product?.id || "";
    record.campaignId = record.campaignId || (record.periodStart ? bundle.latestPeriod?.campaignId || "" : "");
    record.observations = Number(record.observations || (record.periodStart ? 1 : 0));
    record.basis = record.basis || (record.type === "факт" ? "fact" : "assumption");
    record.period = record.period || [record.periodStart, record.periodEnd].filter(Boolean).join(" — ");
  });
  return bundle;
};

/* Readiness is a list of concrete launch conditions. It is intentionally not
 * a percentage multiplier and does not contain task/history/scenario counts. */
g8ReadinessChecks = function (_bundle, goal) {
  const product = guruV194SelectedProduct(state);
  const snapshot = product ? g3ProductJourneySnapshot(product) : {};
  const plan = product ? gate8ProductGate4PlanV230(product.id) : { assumptions: {}, campaigns: [] };
  const gate2 = state?.gates?.find((gate) => gate.id === "gate-2");
  const trackingCards = (gate2?.cards || []).filter((card) => /метрика,\s*(сч[её]тчик|цели|события)/i.test(g8TextV3(card.title)));
  const trackingReady = trackingCards.length > 0 && trackingCards.every((card) => g2CardStatus(card) === "ready");
  const budgetRaw = Object.prototype.hasOwnProperty.call(plan.assumptions || {}, "budget")
    ? plan.assumptions.budget
    : plan.campaigns.length === 1 ? plan.campaigns[0]?.budget : "";
  const budget = g8NumericV3(budgetRaw);
  const economics = product ? gate8ExactEconomicsV230(product.id) : {};
  const hasEconomics = [economics.allowedCpa, economics.allowedCpl].some((value) => g8NumericV3(value).valid);
  const configuredCampaign = (plan.campaigns || []).some((campaign) =>
    [campaign?.decision, campaign?.campaignName, campaign?.launchStatus, campaign?.status].some((value) => g8TextV3(value)),
  );
  const checks = [
    { label: "Цель и целевая метрика заданы", passed: Boolean(goal?.valid), source: `${guruGateLabel("gate-0")} → Цель проекта`, gateId: "gate-0" },
    { label: "Посадочная выбранного продукта указана", passed: Boolean(g8TextV3(snapshot.landing)), source: `${guruGateLabel("gate-1")}–2 → Посадочная продукта`, gateId: "gate-1" },
    { label: "Счётчик, цели и события аналитики подтверждены", passed: trackingReady, source: `${guruGateLabel("gate-2")} → Аналитика`, gateId: "gate-2" },
    { label: "Бюджет продукта/кампании валиден", passed: budget.valid, source: `${guruGateLabel("gate-4")} → Кампании продукта`, gateId: "gate-4" },
    { label: "Кампания сконфигурирована для запуска", passed: configuredCampaign, source: `${guruGateLabel("gate-4")} → Кампания продукта`, gateId: "gate-4" },
    { label: "Экономическое ограничение результата задано", passed: hasEconomics, source: `${guruGateLabel("gate-1")} → Юнит-экономика продукта`, gateId: "gate-1" },
  ];
  return { checks, ready: checks.filter((item) => item.passed).length, total: checks.length, percent: checks.length ? Math.round(checks.filter((item) => item.passed).length / checks.length * 100) : 0 };
};

function g8FormatValueV3(metric, value) {
  if (!Number.isFinite(value)) return "Недостаточно данных";
  if (["revenue", "profit", "cpl", "cpa"].includes(metric)) return g8Money(value);
  if (metric === "roi") return g8Percent(value);
  if (["sales", "leads", "clicks"].includes(metric)) {
    return new Intl.NumberFormat("ru-RU", { maximumFractionDigits: value < 10 ? 1 : 0 }).format(value);
  }
  return g8NumberLabel(value, 1);
}

function g8UnitValueV3(record) {
  if (!record?.valid) return record?.present ? `Ошибка: ${record.error}` : "Не задано";
  if (record.unit === "₽") return g8Money(record.value);
  if (record.unit === "%") return g8Percent(record.value);
  return `${g8NumberLabel(record.value, 2)}${record.unit ? ` ${record.unit}` : ""}`;
}

function g8DeltaLabelV3(metric, delta) {
  if (!Number.isFinite(delta)) return "Сравнение недоступно";
  const sign = delta > 0 ? "+" : "";
  return `${sign}${g8FormatValueV3(metric, delta)}`;
}

const G8_FORECAST_SECTIONS = {
  goal: ["Цель и период", "Объект, целевой показатель и даты расчёта"],
  data: ["Исходные данные", "Значения, единицы измерения и источники"],
  expect: ["Прогноз", "Маркетинговые и финансовые результаты"],
  scenario: ["Сценарии", "Прогноз, допущения и отклонение от базы"],
  risks: ["Риски и ограничения", "Пробелы в данных и применимость расчёта"],
  action: ["Действия и история", "Рекомендации, проверка готовности и снимки прогноза"],
};

function g8ForecastSectionHeading(key, status, ready = false) {
  const [title, description] = G8_FORECAST_SECTIONS[key];
  return `<span class="g2vk-service-main"><span class="g2vk-service-heading"><strong>${title}</strong>${status ? `<span class="g2sb-status" data-status="${ready ? "ready" : "pending"}">${escapeHtml(status)}</span>` : ""}</span><span class="g2u-purpose">${description}</span></span>`;
}

function g8CompactDisclosureV3(key, body, analysis, status = "", ready = false) {
  const open = analysis.compact.open[key] !== false;
  const bodyId = `g8-workbench-${key}-body`;
  return `<section class="g2sb-block g2u-block g2vk-service g8-forecast-section ${open ? "is-open" : "is-collapsed"}" data-g8-v3-section="${key}">
    <button type="button" class="g2vk-service-header g8-forecast-toggle" data-g8-v3-toggle="${key}" aria-expanded="${open}" aria-controls="${bodyId}">${g8ForecastSectionHeading(key, status, ready)}</button>
    <div class="g2vk-service-body g8-workbench-section-body" id="${bodyId}" ${open ? "" : "hidden"}>${body}</div>
  </section>`;
}

function g8PeriodModeLabel(period) {
  if (period.start > period.end) return "Проверьте даты периода";
  const today = new Date().toISOString().slice(0, 10);
  if (period.end < today) return "Прошлый период · подтверждённые факты";
  if (period.start > today) return "Будущий период · прогноз";
  return "Текущий период · факт и остаток прогноза";
}

function g8ForecastComparisonV5(rows, metric) {
  return `<div class="g8-forecast-comparison" tabindex="0" role="region" aria-label="Сравнение сценариев">
    <table><thead><tr><th scope="col">Сценарий</th><th scope="col">${escapeHtml(g8MetricLabel(metric))}</th><th scope="col">К базе</th><th scope="col">Прибыль</th><th scope="col">Расходы</th><th scope="col">Основание</th></tr></thead>
    <tbody>${rows.map((row) => `<tr><th scope="row">${escapeHtml(G8_SCENARIO_LABELS_V4[row.key])}</th><td>${escapeHtml(g8CompanyValueV4(metric, row.value))}</td><td>${escapeHtml(g8DeltaLabelV3(metric, row.delta))}</td><td>${escapeHtml(g8CompanyValueV4("profit", row.profit))}</td><td>${escapeHtml(g8CompanyValueV4("spend", row.spend))}</td><td>${escapeHtml(row.basis)}</td></tr>`).join("")}</tbody></table>
  </div>`;
}

function g8CompanyNameV3() {
  const registry = Array.isArray(projects) ? projects.find((item) => item.id === activeProjectId) : null;
  return registry?.name || state?.project?.name || state?.project?.companyName || "Текущий проект";
}

function g8UnitItemIndexV3(productId) {
  if (typeof uv130ActiveEntries !== "function") return -1;
  const entries = uv130ActiveEntries();
  const exact = entries.find(({item}) => item.product_id === productId);
  if (exact) return exact.index;
  return entries.find(({item}) => !guruV194Product(item.product_id, state) &&
    [item.productKey, item.sourceItemId].some(key => g8TextV3(key) === productId))?.index ?? -1;
}

function g8SourceTargetV3(item, analysis) {
  const productId = analysis.context.product?.id || "";
  const campaignId = analysis.context.campaignId || "";
  const record = analysis.parameters[item?.key];
  if (item?.key === "campaign")
    return { gateId: "gate-8", kind: "gate8-context-v3", field: "campaignId", productId, campaignId };
  if (item?.key === "period")
    return { gateId: "gate-8", kind: "gate8-context-v3", field: "periodStart", productId, campaignId };
  if (item?.key === "salesForCpa" || record?.kind === "fact") {
    return { gateId: "gate-5", kind: "gate5-import-v3", block: "input", productId, campaignId };
  }
  if (item?.key === "averageCheck" || item?.key === "margin") {
    return {
      gateId: "gate-1",
      kind: "gate1-unit-calculator-v3",
      productId,
      campaignId,
      itemIndex: g8UnitItemIndexV3(productId),
      calculatorPath: item.key === "averageCheck" ? "pricing.actual" : "",
      calculatorLabel: item.key === "margin" ? "Маржа после комиссий" : "",
    };
  }
  const gate4Fields = {
    budget: "budget",
    cpc: "cpc",
    clickToLead: "siteConversion",
    leadToSale: "saleConversion",
    cpl: "cpl",
  };
  if (gate4Fields[item?.key]) {
    return {
      gateId: "gate-4",
      kind: "gate4-forecast-input-v3",
      field: gate4Fields[item.key],
      productId,
      campaignId,
    };
  }
  return { gateId: item?.gateId || "gate-5", kind: "gate5-import-v3", block: "input", productId, campaignId };
}

function g8SourceButtonV3(item, analysis, label = "Открыть источник") {
  const target = g8SourceTargetV3(item, analysis);
  return `<button type="button" class="g8-link" data-g8-v3-source="${escapeAttr(JSON.stringify(target))}">${escapeHtml(label)} →</button>`;
}

function g8IssueCopyV3(item) {
  const labels = {
    budget: "бюджет продукта",
    cpc: "стоимость клика",
    clickToLead: "конверсия клик → заявка",
    leadToSale: "конверсия заявка → продажа",
    salesForCpa: "подтверждённые продажи",
    averageCheck: "средний чек",
    margin: "маржинальность",
    campaign: "кампания",
    period: "период прогноза",
  };
  const missingCopy = {
    budget: "Не указан бюджет продукта",
    cpc: "Не указана стоимость клика",
    clickToLead: "Не указана конверсия клик → заявка",
    leadToSale: "Не указана конверсия заявка → продажа",
    salesForCpa: "Не указаны подтверждённые продажи",
    averageCheck: "Не указан средний чек",
    margin: "Не указана маржинальность",
    campaign: "Не выбрана кампания",
    period: "Не указан период прогноза",
  };
  const label = labels[item.key] || g8TextV3(item.label).toLocaleLowerCase("ru-RU");
  if (item.issueType === "invalid") {
    if (/отрицатель/i.test(item.reason || ""))
      return `${label.charAt(0).toUpperCase()}${label.slice(1)} содержит отрицательное значение`;
    return `${label.charAt(0).toUpperCase()}${label.slice(1)} содержит некорректное значение: ${item.reason || "проверьте значение"}`;
  }
  return missingCopy[item.key] || `Не указано значение «${label}»`;
}

function g8RequiredDataHtmlV3(analysis) {
  if (!analysis.missingData.length) return "";
  const invalid = analysis.missingData.some((item) => item.issueType === "invalid");
  return `<section class="g8-required-data ${invalid ? "has-invalid" : "has-missing"}" aria-label="Необходимые данные для прогноза">
    <strong>${invalid ? "Для прогноза нужно исправить данные" : "Для прогноза не хватает данных"}</strong>
    <div>${analysis.missingData.map((item) => `<div class="g8-required-row" data-g8-v3-required-key="${escapeAttr(item.key)}"><span>${escapeHtml(g8IssueCopyV3(item))}</span>${g8SourceButtonV3(item, analysis, item.issueType === "invalid" ? "Исправить" : item.key === "campaign" ? "Выбрать" : "Указать")}</div>`).join("")}</div>
  </section>`;
}

function g8PrepareSourceV3(target) {
  const product = guruV194Product(target.productId, state);
  if (product) {
    const ui = guruV194Ui(state);
    ui.selectedProductId = product.id;
    const categories = megaPlatformProductCategoryIds(product, state);
    if (!categories.includes(ui.selectedCategoryId)) ui.selectedCategoryId = categories[0] || "__uncategorized__";
  }
  if (target.kind === "gate4-forecast-input-v3") {
    const production = ensureGate4Production();
    production.launchProduct = target.productId || production.launchProduct || "";
    production.forecastAssumptionsUiV3 = production.forecastAssumptionsUiV3 || {};
    production.forecastAssumptionsUiV3[target.productId] = {
      ...(production.forecastAssumptionsUiV3[target.productId] || {}),
      open: true,
    };
  }
  if (target.kind === "gate1-unit-calculator-v3") {
    const accordion = getGate1AccordionState();
    accordion.subblocks.unit_economics = true;
    const items = ensureUnitV130().items || [];
    const item = items[target.itemIndex];
    if (item) {
      item.open = true;
      const direction = items.find((candidate) =>
        candidate.catalogKind === "direction" &&
        g8TextV3(candidate.productKey || candidate.name) === g8TextV3(item.directionKey),
      );
      if (direction) direction.open = true;
    }
  }
  if (target.kind === "gate5-import-v3" || target.kind === "gate5-snapshot-v1") {
    const g5 = ensureGate5State();
    g5.ui.openBlocks[target.block || "input"] = true;
    if (target.campaignId && (g5.campaignRegistry || []).some((row) => row.id === target.campaignId)) {
      g5.ui.filters.campaignId = target.campaignId;
      g5.ui.filters.periodRange = "";
      g5.ui.filters.periodFrom = "";
      g5.ui.filters.periodTo = "";
    }
  }
  if (target.kind === "gate5-goal-v1") {
    const g5 = ensureGate5State();
    g5.ui.openBlocks.input = true;
  }
  if (target.kind === "gate7-task-v1" && target.taskId) {
    const journal = ensureGate7State();
    const task = journal.tasks.find((row) => row.id === target.taskId);
    if (task) journal.ui.openSections[task.sectionId || "new"] = true;
  }
}

function g8RevealIframeCalculatorV3(frame, target) {
  const doc = frame?.contentDocument;
  if (!doc?.body) return false;
  if (target.calculatorFieldId) {
    const api=frame.contentWindow?.GuruUnitAssistant;
    if (!api || frame.dataset.unitCalculatorProduct!==target.productId) return false;
    const snapshot=api.snapshot();
    if (snapshot.productId!==target.productId) return false;
    if (!snapshot.fields.some(field=>field.id===target.calculatorFieldId)) return false;
    api.open(target.calculatorFieldId);
    return true;
  }
  let node = target.calculatorPath
    ? doc.querySelector(`[data-path="${CSS.escape(target.calculatorPath)}"]`)
    : null;
  if (!node && target.calculatorLabel) {
    const label = [...doc.querySelectorAll(".field > span")]
      .find((candidate) => g8TextV3(candidate.textContent) === target.calculatorLabel);
    node = label?.closest(".field") || null;
  }
  if (!node) return false;
  const highlight = node.closest(".field, .sub") || node;
  const previousOutline = highlight.style.outline;
  const previousShadow = highlight.style.boxShadow;
  highlight.style.outline = "3px solid #2f8f52";
  highlight.style.boxShadow = "0 0 0 7px rgb(47 143 82 / 18%)";
  highlight.scrollIntoView({ behavior: "smooth", block: "center" });
  const focusable = node.matches("input, textarea, select")
    ? node
    : node.querySelector("input, textarea, select");
  if (focusable && !focusable.disabled) focusable.focus({ preventScroll: true });
  setTimeout(() => {
    highlight.style.outline = previousOutline;
    highlight.style.boxShadow = previousShadow;
  }, 4200);
  return true;
}

function g8FindSourceV3(target) {
  const esc = (value) => CSS.escape(String(value ?? ""));
  if (target.kind === "gate8-context-v3")
    return document.querySelector(`[data-g8-v3-context="${esc(target.field)}"]`);
  if (target.kind === "gate4-forecast-input-v3")
    return document.querySelector(`[data-g4-forecast-input-v3="${esc(target.field)}"][data-g4-forecast-product-v3="${esc(target.productId)}"]`);
  if (target.kind === "gate5-import-v3")
    return document.querySelector("[data-g5-yandex-file]");
  if (target.kind === "gate5-snapshot-v1")
    return document.querySelector(`[data-g5-snapshot-id="${esc(target.recordId)}"]`) || document.querySelector("[data-g5-yandex-file]");
  if (target.kind === "gate5-goal-v1")
    return document.querySelector(target.recordId
      ? `[data-g5-goal-record="${esc(target.recordId)}"]`
      : `[data-g5-goal-product="${esc(target.productId)}"]`) || document.querySelector("[data-g5-goal-registry]");
  if (target.kind === "gate7-task-v1")
    return document.querySelector(target.taskId
      ? `[data-g7-task="${esc(target.taskId)}"]`
      : `[data-g7-add-task]`);
  if (target.kind === "gate6-calendar")
    return document.querySelector('[data-g6-context="period"], .gate6-calendar');
  if (target.kind === "gate1-unit-calculator-v3") {
    const frame = els.contentArea.querySelector(`iframe[data-unit-calculator-product="${esc(target.productId)}"]`);
    if (frame) return frame;
    const legacy = els.contentArea.querySelector(`[data-uv130-item-toggle="${esc(target.itemIndex)}"]`)?.closest(".g1-card")?.querySelector("iframe[data-brown-calculator]");
    return legacy && !legacy.dataset.unitCalculatorProduct ? legacy : null;
  }
  return null;
}

function g8FocusSourceV3(target, attempt = 0) {
  if (activeGateId !== target.gateId) return;
  const node = g8FindSourceV3(target);
  if (node) {
    if (target.kind === "gate8-context-v3") {
      const step = node.closest('[data-g8-v3-section="goal"]');
      step?.querySelector('[data-g8-v3-toggle][aria-expanded="false"]')?.click();
    }
    if (target.kind === "gate1-unit-calculator-v3") {
      g3ProductJourneyRevealSource(node);
      if (!target.calculatorFieldId && !target.calculatorLabel && !target.calculatorPath) return;
      if (g8RevealIframeCalculatorV3(node, target)) return;
    } else {
      g3ProductJourneyRevealSource(node);
      return;
    }
  }
  if (attempt < 40)
    setTimeout(() => g8FocusSourceV3(target, attempt + 1), 75);
}

function g8NavigateToSourceV3(target) {
  if (guruPassportOpenLegacyMetricTarget(target)) return;
  if (target.gateId === "gate-8") {
    g8FocusSourceV3(target);
    return;
  }
  if (target.kind === "gate0-company-goal") {
    g3ProductJourneyPrepareSource(target);
    guruInvalidateGateViewCache();
    guruNavigateToGate(target.gateId);
    g3ProductJourneyFocusSource(target);
    return;
  }
  g8PrepareSourceV3(target);
  saveState();
  guruInvalidateGateViewCache();
  if (target.kind === "gate1-unit-calculator-v3" && activeView === "gate" && activeGateId === target.gateId &&
      guruRenderedGateId === target.gateId && !g8FindSourceV3(target)?.getClientRects().length) renderGate();
  else guruNavigateToGate(target.gateId);
  g8FocusSourceV3(target);
}

function g8Gate4ForecastPlanV3(productId) {
  const production = ensureGate4Production();
  production.forecastAssumptionsByProduct =
    production.forecastAssumptionsByProduct &&
    typeof production.forecastAssumptionsByProduct === "object"
      ? production.forecastAssumptionsByProduct
      : {};
  return (production.forecastAssumptionsByProduct[productId] = {
    ...(production.forecastAssumptionsByProduct[productId] || {}),
    product_id: productId,
  });
}

function g8Gate4ForecastFieldV3(productId, plan, field, label, hint, options = {}) {
  const value = plan[field] ?? "";
  const parsed = g8TextV3(value)
    ? g8NumericV3(value, options.maximum ? { maximum: options.maximum } : {})
    : null;
  return `<label class="g1-field g4-forecast-field-v3 ${parsed && !parsed.valid ? "has-error" : ""}"><span>${escapeHtml(label)}</span><input class="g1-input ${g8TextV3(value) ? parsed?.valid ? "is-filled" : "is-empty" : "is-empty"}" type="number" min="0" step="any" ${options.maximum ? `max="${escapeAttr(options.maximum)}"` : ""} value="${escapeAttr(value)}" placeholder="${escapeAttr(hint)}" data-g4-forecast-input-v3="${escapeAttr(field)}" data-g4-forecast-product-v3="${escapeAttr(productId)}"><small>${parsed && !parsed.valid ? escapeHtml(parsed.error) : escapeHtml(hint)}</small></label>`;
}

function g8Gate4ForecastSourceHtmlV3(product) {
  const production = ensureGate4Production();
  const plan = g8Gate4ForecastPlanV3(product.id);
  const open = Boolean(production.forecastAssumptionsUiV3?.[product.id]?.open);
  return `<details class="g1-card g4-forecast-source-v3" data-g4-forecast-source-v3="${escapeAttr(product.id)}" ${open ? "open" : ""}>
    <summary><span><strong>Параметры прогноза выбранного продукта</strong><small>Единый источник планового бюджета и допущений для ${guruGateLabel("gate-8")}</small></span><b>${open ? "Свернуть ↑" : "Открыть ↓"}</b></summary>
    <div class="g4-forecast-source-body-v3">
      ${g8Gate4ForecastFieldV3(product.id, plan, "budget", "Плановый бюджет продукта, ₽", "Например, 50 000")}
      ${g8Gate4ForecastFieldV3(product.id, plan, "cpc", "Допущение CPC, ₽", `Используется только при отсутствии факта ${guruGateLabel("gate-5")}`)}
      ${g8Gate4ForecastFieldV3(product.id, plan, "siteConversion", "Допущение клик → заявка, %", "От 0 до 100", { maximum: 100 })}
      ${g8Gate4ForecastFieldV3(product.id, plan, "saleConversion", "Допущение заявка → продажа, %", "От 0 до 100", { maximum: 100 })}
      ${g8Gate4ForecastFieldV3(product.id, plan, "cpl", "Допущение CPL, ₽", `Используется только при отсутствии факта ${guruGateLabel("gate-5")}`)}
    </div>
  </details>`;
}

const __g8WorkbenchPreviousGate4LaunchCenterV3 = g4CampaignLaunchCenterHtml;
g4CampaignLaunchCenterHtml = function () {
  const html = __g8WorkbenchPreviousGate4LaunchCenterV3.apply(this, arguments);
  const product = g4ProductPickSelected(state);
  if (!product || !html) return html;
  const panel = g8Gate4ForecastSourceHtmlV3(product);
  return /<\/div>\s*$/.test(html)
    ? html.replace(/<\/div>\s*$/, `${panel}</div>`)
    : `${html}${panel}`;
};

document.addEventListener("input", (event) => {
  const input = event.target?.closest?.("[data-g4-forecast-input-v3]");
  if (!input) return;
  const plan = g8Gate4ForecastPlanV3(input.dataset.g4ForecastProductV3);
  plan[input.dataset.g4ForecastInputV3] = input.value;
  plan.updatedAt = new Date().toISOString();
  const maximum = ["siteConversion", "saleConversion"].includes(input.dataset.g4ForecastInputV3) ? 100 : Infinity;
  const parsed = g8TextV3(input.value) ? g8NumericV3(input.value, { maximum }) : null;
  input.classList.toggle("is-filled", Boolean(parsed?.valid));
  input.classList.toggle("is-empty", !parsed?.valid);
  input.closest(".g4-forecast-field-v3")?.classList.toggle("has-error", Boolean(parsed && !parsed.valid));
  flashSaving();
}, true);

document.addEventListener("change", (event) => {
  const input = event.target?.closest?.("[data-g4-forecast-input-v3]");
  if (!input) return;
  setTimeout(() => saveState(), 0);
}, true);

document.addEventListener("toggle", (event) => {
  const panel = event.target?.closest?.("[data-g4-forecast-source-v3]");
  if (!panel || panel !== event.target) return;
  const production = ensureGate4Production();
  production.forecastAssumptionsUiV3 = production.forecastAssumptionsUiV3 || {};
  production.forecastAssumptionsUiV3[panel.dataset.g4ForecastSourceV3] = {
    ...(production.forecastAssumptionsUiV3[panel.dataset.g4ForecastSourceV3] || {}),
    open: panel.open,
  };
  flashSaving();
}, true);

function g8GoalCardV5(scope, goal, options = {}) {
  const isCompany = scope === "company";
  const title = isCompany ? "Цель компании" : "Цель продукта / услуги";
  const result = goal.valid
    ? g8FinalMetricPhraseV3(goal.metric, goal.target)
    : isCompany ? "Измеримая цель компании не задана"
      : options.product ? "Отдельная цель продукта не задана" : "Выберите продукт";
  const expired = goal.deadline && goal.deadline < new Date().toISOString().slice(0, 10);
  const deadline = goal.deadline ? `До ${g8DateLabel(goal.deadline)}${expired ? " · срок прошёл" : ""}` : "Срок не указан";
  const sourceLabel = isCompany ? `${guruGateLabel("gate-0")} · Цель компании` : `${guruGateLabel("gate-5")} · Цель продукта`;
  const source = goal.updatedAt ? `${sourceLabel} · обновлено ${g8DateLabel(goal.updatedAt)}` : sourceLabel;
  if (isCompany) return `<section class="g8-goal-card is-company" data-g8-goal-scope="company" aria-label="${title}">
    <header><h3>${title}</h3><span>${escapeHtml(g8CompanyNameV3())}</span></header>
    <div class="g8-goal-card-result"><strong>${escapeHtml(result)}</strong><small>${escapeHtml(deadline)} · ${escapeHtml(source)}</small>${g8JumpButton("gate-0", "Уточнить цель")}</div>
  </section>`;
  return `<section class="g8-goal-card" data-g8-goal-scope="${scope}" aria-label="${title}">
    <header><h3>${title}</h3></header>
    <div class="g8-goal-card-body">
      <div class="g8-goal-card-entity">${guruV194ProductSelectHtml("gate8-forecast", { compact: true })}</div>
      <div class="g8-goal-card-result"><span>Результат</span><strong>${escapeHtml(result)}</strong><small>${escapeHtml(deadline)} · ${escapeHtml(source)}</small>${options.product ? g8JumpButton("gate-5", "Уточнить цель") : ""}</div>
    </div>
  </section>`;
}

function g8ContextPanelV3(analysis) {
  const disabled = guruMarketingVisibility();
  const campaignRows = (analysis.context.campaigns || []).filter((row) =>
    guruMarketingToolVisible(row.evaluation?.tool || row.tool || row.platform, state, disabled));
  const hiddenSelection = analysis.context.campaign && !campaignRows.some((row) => row.id === analysis.context.campaignId);
  const metric = analysis.data.resultMetric;
  return `<section class="g8-context-panel" aria-label="Настройки прогноза продукта">
    <div class="g8-context-cell"><span>Период прогноза</span><div class="g8-period-inputs"><input type="date" data-g8-v3-context="periodStart" value="${escapeAttr(analysis.period.start)}" aria-label="Начало периода"><span>—</span><input type="date" data-g8-v3-context="periodEnd" value="${escapeAttr(analysis.period.end)}" aria-label="Конец периода"></div></div>
    ${analysis.parameters.budget.valid ? `<div class="g8-context-cell"><span>Бюджет продукта / кампании</span><strong>${escapeHtml(g8UnitValueV3(analysis.parameters.budget))}</strong>${g8SourceButtonV3({ key: "budget" }, analysis, `Изменить в ${guruGateLabel("gate-4")}`)}</div>` : ""}
    <div class="g8-context-cell"><span>Показатель прогноза</span><select data-g8-field="resultMetric">${GATE8_RESULTS.map(([key, label]) => `<option value="${escapeAttr(key)}" ${metric === key ? "selected" : ""}>${escapeHtml(label)}</option>`).join("")}</select></div>
    ${(campaignRows.length || hiddenSelection) ? `<label class="g8-context-campaign"><span>Кампания — статистика разных кампаний не смешивается</span><select data-g8-v3-context="campaignId"><option value="">${campaignRows.length > 1 ? "Выберите кампанию" : "Без отдельного выбора"}</option>${hiddenSelection ? `<option value="${escapeAttr(analysis.context.campaignId)}" selected disabled>Сохранённая кампания скрыта настройками проекта</option>` : ""}${campaignRows.map((row) => `<option value="${escapeAttr(row.id)}" ${analysis.context.campaignId === row.id ? "selected" : ""}>${escapeHtml(row.name || row.campaignName || row.cabinetId || row.id)}</option>`).join("")}</select></label>` : ""}
  </section>`;
}

function g8IntermediateHtmlV3(analysis) {
  const rows = [["clicks", "Клики"], ["leads", "Заявки"], ["sales", "Продажи"], ["revenue", "Выручка"]]
    .filter(([key]) => key !== analysis.metric && Number.isFinite(analysis.calculation.values[key]));
  if (!rows.length) return "";
  return `<div class="g8-intermediate"><span>Что уже можно рассчитать</span>${rows.map(([key, label]) => `<b>${escapeHtml(label)}: ${escapeHtml(g8FormatValueV3(key, analysis.calculation.values[key]))}</b>`).join("")}</div>`;
}

function g8ProductMetricsV5(analysis) {
  const values = analysis.calculation.values;
  const ctr = g8RatioRecordV3(analysis.observations, "clicks", "impressions", { key: "ctr", label: "CTR", unit: "%", multiplier: 100 });
  const actualImpressions = analysis.actual.rows.length && analysis.actual.rows.every((row) => row.impressions.valid)
    ? analysis.actual.rows.reduce((total, row) => total + row.impressions.value, 0) : NaN;
  const impressions = analysis.calculation.past ? actualImpressions
    : ctr?.value > 0 && Number.isFinite(values.clicks) && !analysis.calculation.current
      ? values.clicks * 100 / ctr.value : NaN;
  const cpc = values.clicks > 0 ? values.spend / values.clicks : NaN;
  const rows = [
    ["Показы", g8CompanyValueV4("impressions", impressions)],
    ["Расходы на рекламу", g8CompanyValueV4("spend", values.spend)],
    ["CPC", g8CompanyValueV4("cpl", cpc)], ["CPL", g8CompanyValueV4("cpl", values.cpl)],
    ["CPA", g8CompanyValueV4("cpa", values.cpa)],
    ["Клик → заявка", g8CompanyValueV4("roi", values.clicks > 0 ? values.leads / values.clicks * 100 : NaN)],
    ["Заявка → продажа", g8CompanyValueV4("roi", values.leads > 0 ? values.sales / values.leads * 100 : NaN)],
    ["Маржинальность", g8UnitValueV3(analysis.parameters.margin)],
    ["Прибыль после рекламы", g8CompanyValueV4("profit", values.profit)],
    ["ROI (окупаемость рекламы)", g8CompanyValueV4("roi", values.roi)],
  ];
  return `<details class="g8-scenario-detail" data-ui-keeper-key="g8-detail-metrics-${escapeAttr(analysis.context.product?.id || "none")}"><summary>Все показатели</summary><dl class="g8-forecast-metrics">${rows.map(([label, value]) => `<div><dt>${label}</dt><dd>${escapeHtml(value)}</dd></div>`).join("")}</dl></details>`;
}

function g8ExpectHtmlV3(analysis) {
  const available = Number.isFinite(analysis.value);
  const statement = !available
    ? "Недостаточно данных для прогноза"
    : analysis.reached === null
      ? "Базовый прогноз рассчитан; цель для этой метрики не задана"
      : analysis.reached
        ? "Базовый прогноз достигает цели"
        : "Базовый прогноз ниже цели";
  const resultCost = analysis.metric === "leads"
    ? analysis.calculation.values.cpl
    : analysis.metric === "sales" ? analysis.calculation.values.cpa : NaN;
  const resultCostMetric = analysis.metric === "leads" ? "cpl" : "cpa";
  const range = analysis.range.available
    ? `${g8FormatValueV3(analysis.metric, analysis.range.min)} — ${g8FormatValueV3(analysis.metric, analysis.range.max)}`
    : "";
  const actual = analysis.actual;
  const actualFields = [["spend", "расход"], ["clicks", "клики"], ["leads", "заявки"], ["sales", "продажи"], ["revenue", "выручка"]];
  const actualProgress = actual.rows.length
    ? `<div class="g8-fact-progress"><span>Факт за выбранный период</span><b>${actualFields.map(([key, label]) => `${label}: ${escapeHtml(g8CompanyValueV4(key, actual[key].present ? actual[key].value : NaN))}`).join(" · ")}</b>${analysis.calculation.current ? `<small>Остаток бюджета для прогноза: ${escapeHtml(g8CompanyValueV4("spend", analysis.calculation.futureSpend))}.</small>` : ""}</div>`
    : "";
  const summaryCards = available ? [
    range && ["Диапазон", range],
    Number.isFinite(analysis.target.value) && ["Цель и разница", `${g8FormatValueV3(analysis.metric, analysis.target.value)} · ${g8DeltaLabelV3(analysis.metric, analysis.goalDifference)}`],
    Number.isFinite(resultCost) && ["Стоимость результата", g8FormatValueV3(resultCostMetric, resultCost)],
    analysis.mainConstraint && ["Главное ограничение", analysis.mainConstraint],
  ].filter(Boolean) : [];
  return `<div class="g8-expect-summary ${available ? "" : "is-missing"}">
    ${available ? `<div class="g8-expect-main"><span>${escapeHtml(g8MetricLabel(analysis.metric))} · ${escapeHtml(analysis.period.start)} — ${escapeHtml(analysis.period.end)}</span><strong>${escapeHtml(g8FormatValueV3(analysis.metric, analysis.value))}</strong><b>${escapeHtml(statement)}</b></div>` : ""}
    ${!available ? `<strong>${statement}</strong>` : ""}
    ${summaryCards.length ? `<div class="g8-expect-grid">${summaryCards.map(([label, value]) => `<div><span>${escapeHtml(label)}</span><b>${escapeHtml(value)}</b></div>`).join("")}</div>` : ""}
    ${actualProgress}
    ${g8IntermediateHtmlV3(analysis)}
    ${g8ProductMetricsV5(analysis)}
    ${available ? `<div class="g8-basis-line"><span class="g8-basis-tag is-${escapeAttr(analysis.basis.level)}">${escapeHtml(analysis.basis.label)}</span><b>${escapeHtml(analysis.basis.reason)}</b><small>${escapeHtml(analysis.calculation.route)}</small></div>` : ""}
    ${analysis.probability.available ? `<div class="g8-probability"><b>Историческая доля достижения цели: ${escapeHtml(g8Percent(analysis.probability.percent))}</b><span>${escapeHtml(analysis.probability.source)} · ${analysis.probability.count} периодов</span></div>` : ""}
  </div>`;
}

function g8ProductRisksHtmlV5(analysis) {
  const basisNotes = [
    analysis.range.method,
    "Сезонность и объём спроса требуют измеренной поправки для выбранной кампании.",
    "Готовность гейтов и задачи не меняют числовой результат.",
    "Перенос эффективности требует сопоставимых продукта, кампании, периода и способа учёта.",
    analysis.reliability.stale ? `Показателей со старой датой обновления: ${analysis.reliability.stale}.` : "",
    analysis.calculation.current && !analysis.actual.rows.length ? "За текущий период подтверждённые факты ещё не загружены." : "",
  ].filter(Boolean);
  return `${g8RequiredDataHtmlV3(analysis)}
    <div class="g8-limitations"><ul>${basisNotes.map((item) => `<li>${escapeHtml(item)}</li>`).join("")}</ul></div>`;
}

function g8LinkedTaskV3(recommendation, analysis) {
  const signature = g8RecommendationSignatureV3(recommendation, analysis);
  const link = (analysis.data.linkedTasks || []).find((item) => item.signature === signature);
  const task = link ? ensureGate7State().tasks.find((item) => item.id === link.taskId) : null;
  return { signature, link, task };
}

function g8RecommendationCardV3(recommendation, analysis) {
  const linked = g8LinkedTaskV3(recommendation, analysis);
  return `<article class="g8-recommendation" data-g8-v3-recommendation="${escapeAttr(recommendation.id)}">
    <div class="g8-recommendation-copy"><strong>${escapeHtml(recommendation.what)}</strong>
      <dl><div><dt>Где</dt><dd>${escapeHtml(recommendation.where)}</dd></div><div><dt>Основание</dt><dd>${escapeHtml(recommendation.basis)}</dd></div><div><dt>Ожидаемый эффект</dt><dd>${escapeHtml(recommendation.effect)}</dd></div><div><dt>Когда проверить</dt><dd>${escapeHtml(recommendation.checkWhen)}</dd></div></dl>
    </div>
    <button type="button" class="${linked.task ? "secondary-btn" : "primary-btn"}" data-g8-v3-task="${escapeAttr(recommendation.id)}">${linked.task ? "Открыть задачу" : "Создать задачу"}</button>
  </article>`;
}

function g8ActionsHtmlV3(analysis) {
  if (!analysis.recommendations.length) return `<div class="g8-empty"><strong>Обоснованных рекомендаций пока нет.</strong><span>Система не добавляет общие советы ради заполнения списка.</span></div>`;
  const main = analysis.recommendations.slice(0, 3);
  const other = analysis.recommendations.slice(3);
  const otherOpen = analysis.compact.open.moreRecommendations === true;
  return `<div class="g8-recommendations">${main.map((item) => g8RecommendationCardV3(item, analysis)).join("")}</div>
    ${other.length ? `<button type="button" class="g8-more-button" data-g8-v3-toggle="moreRecommendations" data-g8-v3-more-count="${other.length}" aria-expanded="${otherOpen}" aria-controls="g8-more-recommendations">${otherOpen ? "Скрыть остальные" : `Ещё ${other.length} ${other.length === 1 ? "вывод" : "вывода"}`} ${otherOpen ? "↑" : "↓"}</button><div class="g8-recommendations" id="g8-more-recommendations" ${otherOpen ? "" : "hidden"}>${other.map((item) => g8RecommendationCardV3(item, analysis)).join("")}</div>` : ""}`;
}

function g8ScenarioFieldV3(key, label, unit, analysis) {
  const value = analysis.data.manual?.[key] ?? "";
  const options = ["siteConversion", "saleConversion", "margin"].includes(key) ? { maximum: 100 } : {};
  const parsed = g8TextV3(value) ? g8NumericV3(value, options) : null;
  return `<label class="g8-scenario-field ${parsed && !parsed.valid ? "is-error" : ""}"><span>${escapeHtml(label)}</span><input type="number" min="0" ${options.maximum ? `max="${escapeAttr(options.maximum)}"` : ""} step="any" data-g8-v3-manual="${escapeAttr(key)}" value="${escapeAttr(value)}" placeholder="не менять"><small>${parsed && !parsed.valid ? escapeHtml(parsed.error) : escapeHtml(unit)}</small></label>`;
}

const G8_SCENARIO_LABELS_V4 = Object.freeze({
  base: "Базовый",
  favorable: "Благоприятный",
  unfavorable: "Неблагоприятный",
  stress: "Стрессовый",
  custom: "Пользовательский",
});

function g8ScenarioValueLabelV4(value, unit) {
  if (!Number.isFinite(value)) return "не задано";
  if (unit === "₽") return g8Money(value);
  if (unit === "%") return g8Percent(value);
  return g8NumberLabel(value, 2);
}

function g8ScenarioConditionsV4(result) {
  const changes = result.definition.changes || [];
  if (!changes.length) {
    return `<div class="g8-scenario-condition is-static"><b>${result.key === "base" ? "Без изменений" : result.key === "custom" ? "Задайте условия" : "Условия не сформированы"}</b><small>${escapeHtml(result.definition.basis)}</small></div>`;
  }
  return changes.map((item) => {
    const before = item.fromValid ? g8ScenarioValueLabelV4(item.fromValue, item.unit) : "не задано";
    const after = item.valid === false ? `ошибка: ${item.error}` : g8ScenarioValueLabelV4(item.value, item.unit);
    return `<div class="g8-scenario-condition"><span>${escapeHtml(item.label)}</span><b>${escapeHtml(before)} → ${escapeHtml(after)}</b><small>${escapeHtml(item.basis)}</small></div>`;
  }).join("");
}

function g8ScenarioUnavailableReasonV4(result, analysis) {
  if (result.key === "custom" && !(result.definition.changes || []).length)
    return "Задайте хотя бы одно условие ниже — значения не подставляются автоматически.";
  if (!result.definition.available) return result.definition.basis;
  const invalidChanges = (result.definition.changes || []).filter((item) => item.valid === false);
  if (invalidChanges.length)
    return invalidChanges.map((item) => `${item.label}: ${item.error}`).join("; ");
  const commonKeys = new Set(analysis.missingData.map((item) => item.key));
  const local = (result.missing || []).filter((item) => !commonKeys.has(item.key));
  if (local.length) return local.map((item) => g8IssueCopyV3(item)).join("; ");
  if (analysis.missingData.length)
    return "Не хватает общих исходных данных — они перечислены один раз в разделе «Риски и ограничения».";
  return result.calculation?.errors?.map((item) => item.reason).filter(Boolean).join("; ") || "Для этого набора условий нет обоснованного результата.";
}

function g8ScenarioResultCostV4(analysis, calculation) {
  if (!calculation) return { label: "Стоимость результата", value: "Недостаточно данных" };
  if (analysis.metric === "leads") return { label: "Стоимость результата", value: g8FormatValueV3("cpl", calculation.values.cpl) };
  if (analysis.metric === "sales") return { label: "Стоимость результата", value: g8FormatValueV3("cpa", calculation.values.cpa) };
  return { label: "Стоимость результата", value: "Не применяется к выбранной метрике" };
}

function g8ScenarioCustomFieldsV4(analysis) {
  return `<div class="g8-scenario-fields" aria-label="Условия пользовательского сценария">
    ${g8ScenarioFieldV3("budget", "Бюджет", "₽", analysis)}
    ${g8ScenarioFieldV3("cpc", "CPC", "₽", analysis)}
    ${g8ScenarioFieldV3("cpl", "CPL", "₽", analysis)}
    ${g8ScenarioFieldV3("siteConversion", "Клик → заявка", "%", analysis)}
    ${g8ScenarioFieldV3("saleConversion", "Заявка → продажа", "%", analysis)}
    ${g8ScenarioFieldV3("averageCheck", "Средний чек", "₽", analysis)}
    ${g8ScenarioFieldV3("margin", "Маржинальность", "%", analysis)}
    <button type="button" class="secondary-btn" data-g8-v3-reset-scenario>Сбросить условия</button>
  </div>`;
}

function g8ScenarioCardV4(result, analysis) {
  const calculation = result.calculation;
  const budgetRecord = result.definition.parameters?.budget;
  const budget = calculation && Number.isFinite(calculation.totalSpend)
    ? g8Money(calculation.totalSpend)
    : g8UnitValueV3(budgetRecord);
  const range = result.range?.available
    ? `${g8FormatValueV3(analysis.metric, result.range.min)} — ${g8FormatValueV3(analysis.metric, result.range.max)}`
    : "Не рассчитан: нет отдельного основания";
  const cost = g8ScenarioResultCostV4(analysis, calculation);
  const fromBase = Number.isFinite(result.differenceFromBase)
    ? g8DeltaLabelV3(analysis.metric, result.differenceFromBase)
    : "Нет сопоставимого базового расчёта";
  const fromGoal = Number.isFinite(result.differenceFromGoal)
    ? g8DeltaLabelV3(analysis.metric, result.differenceFromGoal)
    : "Цель для метрики не задана или расчёт недоступен";
  const status = result.available
    ? result.key === "base" ? "Базовый расчёт" : result.key === "custom" ? "Явное допущение" : "По фактическому диапазону"
    : result.key === "custom" && !(result.definition.changes || []).length ? "Задайте условия" : "Нет расчёта";
  return `<article class="g8-scenario-card ${result.available ? "is-available" : "is-unavailable"}" data-g8-v3-scenario-card="${escapeAttr(result.key)}">
    <header><div><strong>${escapeHtml(G8_SCENARIO_LABELS_V4[result.key])}</strong><span>${escapeHtml(g8MetricLabel(analysis.metric))} · ${escapeHtml(analysis.period.start)} — ${escapeHtml(analysis.period.end)}</span></div><span class="g8-scenario-status">${escapeHtml(status)}</span></header>
    <div class="g8-scenario-conditions"><strong>Условия</strong>${g8ScenarioConditionsV4(result)}</div>
    ${result.key === "custom" ? g8ScenarioCustomFieldsV4(analysis) : ""}
    ${result.available ? "" : `<div class="g8-scenario-unavailable"><strong>Результат не рассчитан</strong><span>${escapeHtml(g8ScenarioUnavailableReasonV4(result, analysis))}</span></div>`}
    <div class="g8-scenario-metrics">
      <div><span>Бюджет</span><b>${escapeHtml(budget)}</b></div>
      <div><span>Прогноз · ${escapeHtml(g8MetricLabel(analysis.metric))}</span><b>${escapeHtml(g8FormatValueV3(analysis.metric, result.value))}</b><small>Диапазон: ${escapeHtml(range)}</small></div>
      <div><span>${escapeHtml(cost.label)}</span><b>${escapeHtml(cost.value)}</b></div>
      <div><span>Разница с базой</span><b>${escapeHtml(result.key === "base" && result.available ? g8DeltaLabelV3(analysis.metric, 0) : fromBase)}</b></div>
      <div><span>Разница с целью</span><b>${escapeHtml(fromGoal)}</b></div>
    </div>
  </article>`;
}

function g8ScenarioHtmlV3(analysis) {
  const order = ["base", "favorable", "stress", "custom", "unfavorable"];
  const rows = order.map((key) => {
    const result = analysis.scenarioResults[key];
    const values = result.calculation?.values;
    return { key, value: result.value, delta: result.differenceFromBase,
      profit: values?.profit, spend: values?.spend, basis: result.available
        ? result.definition.basis : g8ScenarioUnavailableReasonV4(result, analysis) };
  });
  return `${g8ForecastComparisonV5(rows, analysis.metric)}
    <details class="g8-scenario-detail" data-ui-keeper-key="g8-scenario-details-${escapeAttr(analysis.context.product?.id || "none")}"><summary>Условия и настройка сценариев</summary>
    <div class="g8-scenario-list">${order.map((key) => g8ScenarioCardV4(analysis.scenarioResults[key], analysis)).join("")}</div>
    <p class="g8-scenario-note">Условия относятся к выбранному продукту, кампании и периоду. Они хранятся отдельно от фактов, утверждённого бюджета и истории.</p></details>`;
}

function g8DataHtmlV3(analysis) {
  const records = [...new Map([...Object.values(analysis.parameters).filter(Boolean), ...analysis.calculation.used]
    .map((record) => [record.key, record])).values()];
  return `<div class="g8-data-summary"><div><span>Режим</span><b>${escapeHtml(analysis.reliability.mode)}</b></div><div><span>Формула</span><b>${escapeHtml(analysis.calculation.route || "Не выбрана: не хватает входных данных")}</b></div><div><span>Наблюдения</span><b>${analysis.observations.length} сопоставимых периодов</b></div><div><span>Заполненность активной формулы</span><b>${analysis.completeness.filled} из ${analysis.completeness.total}</b><small>Это не процент уверенности и не прогноз продаж.</small></div></div>
    <div class="g8-data-list">${records.map((record) => `<div class="g8-data-row"><div><strong>${escapeHtml(record.label)}</strong><span>${!record.valid ? "Нет данных" : record.kind === "fact" ? "Факт" : record.kind === "plan" ? "Утверждённый план" : "Допущение"} · ${escapeHtml(record.unit || "без единицы")}</span></div><div><b>${escapeHtml(g8UnitValueV3(record))}</b><small>${escapeHtml(record.source)}${record.periodStart ? ` · ${escapeHtml(record.periodStart)} — ${escapeHtml(record.periodEnd)}` : " · период источника не зафиксирован"}</small><small>product_id: ${escapeHtml(record.productId || "—")} · campaign_id: ${escapeHtml(record.campaignId || "—")} · наблюдений: ${record.observations || 0} · обновлено: ${escapeHtml(g8DateLabel(record.updatedAt))}</small></div>${g8SourceButtonV3(record, analysis, "Источник")}</div>`).join("")}</div>
    <div class="g8-constraints"><strong>Ограничения экономики — не фактические затраты</strong><span>Допустимый CPL: ${escapeHtml(g8UnitValueV3(analysis.constraints.allowedCpl))}</span><span>Допустимый CPA: ${escapeHtml(g8UnitValueV3(analysis.constraints.allowedCpa))}</span></div>
    ${analysis.context.product ? guruPassportDemandHtml(analysis.context.product.id) : ""}
    <details class="g8-legacy-map"><summary>Технические подробности модели</summary><div><p><b>Версия расчёта</b><span>${escapeHtml(GATE8_WORKBENCH_VERSION)}</span></p>${GATE8_LEGACY_SECTION_MAP.map(([before, after]) => `<p><b>${escapeHtml(before)}</b><span>→ ${escapeHtml(after)}</span></p>`).join("")}</div></details>`;
}

function g8SnapshotActualV3(snapshot) {
  const today = new Date().toISOString().slice(0, 10);
  if (!snapshot?.forecastPeriod?.end || snapshot.forecastPeriod.end >= today) return { available: false, reason: "Период ещё не завершён" };
  if (!snapshot.product_id || snapshot.product_id !== guruV194SelectedProduct(state)?.id) return { available: false, reason: "Нет точного product_id для сопоставления" };
  const product = guruV194Product(snapshot.product_id, state);
  const productData = g8ProductDataV3(product);
  const campaign = productData.campaigns.find((row) => row.id === snapshot.campaignId);
  if (snapshot.campaignId && !campaign) return { available: false, reason: "Кампания снимка не найдена в текущем проекте" };
  const context = { ...productData, campaign, campaignId: campaign?.id || "", needsSelection: false };
  const observations = campaign ? g8ObservationsV3(product, context) : [];
  const actual = g8ActualForPeriodV3(observations, snapshot.forecastPeriod.start, snapshot.forecastPeriod.end);
  const spend = actual.spend.present ? actual.spend.value : NaN;
  let value = actual[snapshot.metric]?.present ? actual[snapshot.metric].value : NaN;
  if (snapshot.metric === "cpl") value = actual.leads.present && actual.leads.value > 0 && Number.isFinite(spend) ? spend / actual.leads.value : NaN;
  if (snapshot.metric === "cpa") value = actual.sales.present && actual.sales.value > 0 && Number.isFinite(spend) ? spend / actual.sales.value : NaN;
  if (["profit", "roi"].includes(snapshot.metric)) {
    const revenue = actual.revenue.present ? actual.revenue.value : NaN;
    const marginRecord = (snapshot.inputs || []).find((item) => item.key === "margin");
    const margin = marginRecord?.valid ? marginRecord.value : NaN;
    const profit = Number.isFinite(revenue) && Number.isFinite(margin) && Number.isFinite(spend) ? revenue * margin / 100 - spend : NaN;
    value = snapshot.metric === "roi" && spend > 0 ? profit / spend * 100 : profit;
  }
  if (!Number.isFinite(value)) return { available: false, reason: "Для той же метрики и контекста факт пока не загружен" };
  const forecastValue = Number(snapshot.result?.value ?? snapshot.forecastValue);
  const absolute = Number.isFinite(forecastValue) ? value - forecastValue : NaN;
  const percent = Number.isFinite(absolute) && forecastValue !== 0 ? absolute / Math.abs(forecastValue) * 100 : NaN;
  return { available: true, value, absolute, percent, observations: actual.rows.length };
}

function g8HistoryHtmlV3(analysis) {
  const rows = (analysis.data.history || []).slice().reverse();
  return `<div class="g8-history-actions"><button type="button" class="primary-btn" data-g8-v3-snapshot ${Number.isFinite(analysis.selectedValue) ? "" : "disabled"}>Зафиксировать прогноз</button><span>Запись создаётся только по нажатию. Изменения полей не переписывают историю.</span></div>
    ${rows.length ? `<div class="g8-history-list">${rows.map((item) => {
      const oldModel = item.modelVersion !== GATE8_WORKBENCH_VERSION;
      const metric = item.metric || "sales";
      const forecastValue = Number(item.result?.value ?? item.forecastValue);
      const actual = g8SnapshotActualV3(item);
      const range = Array.isArray(item.range) ? item.range : item.range?.available ? [item.range.min, item.range.max] : [];
      return `<article class="g8-history-card"><div><strong>${escapeHtml(g8DateLabel(item.createdAt))}</strong><span>${escapeHtml(item.scenario === "custom" ? "Пользовательский сценарий" : item.scenario || "Базовый сценарий")}</span>${oldModel ? '<em>Рассчитано прежней моделью</em>' : ""}</div><div><span>Период и контекст</span><b>${escapeHtml(item.forecastPeriod ? `${item.forecastPeriod.start} — ${item.forecastPeriod.end}` : "В старом снимке период не зафиксирован")}</b><small>product_id: ${escapeHtml(item.product_id || "не зафиксирован")} · campaign_id: ${escapeHtml(item.campaignId || "не зафиксирован")}</small></div><div><span>Прогноз</span><b>${escapeHtml(g8FormatValueV3(metric, forecastValue))}</b>${range.length === 2 ? `<small>${escapeHtml(g8FormatValueV3(metric, Number(range[0])))} — ${escapeHtml(g8FormatValueV3(metric, Number(range[1])))}</small>` : ""}</div><div><span>Факт и отклонение</span>${actual.available ? `<b>${escapeHtml(g8FormatValueV3(metric, actual.value))}</b><small>абсолютно ${escapeHtml(g8DeltaLabelV3(metric, actual.absolute))}${Number.isFinite(actual.percent) ? ` · ${escapeHtml(g8Percent(actual.percent))}` : " · процент не рассчитывается при нулевом прогнозе"}</small>` : `<b>Пока не сопоставлен</b><small>${escapeHtml(actual.reason)}</small>`}</div></article>`;
    }).join("")}</div>` : `<div class="g8-empty"><strong>История пуста.</strong><span>Корректный прогноз можно зафиксировать явным действием выше.</span></div>`}`;
}

function g8ProductHistoryDetailsV5(analysis) {
  const open = analysis.compact.open.history === true;
  return `<div class="g8-scenario-detail">
    <button type="button" class="secondary-btn" data-g8-v3-toggle="history" aria-expanded="${open}" aria-controls="g8-product-history-body">История: прогноз и факт</button>
    <div id="g8-product-history-body" data-selected-value="${analysis.selectedValue}" ${open ? "" : "hidden"}>${open ? g8HistoryHtmlV3(analysis) : ""}</div>
  </div>`;
}

function g8SnapshotMeasurementV3(analysis) {
  // Retain the measurement context only when the calculation has one
  // confirmed reporting definition for all of its source observations.
  if (!analysis.context.campaignId || !analysis.observations.length) return {};
  const index = new Map((state.gate5?.periodSnapshots || []).map((row) => [row.id, row]));
  const sources = analysis.observations.map((row) => index.get(row.id));
  const first = sources[0]?.evaluation;
  if (!first?.confirmed || !first.tool || first.currency !== "RUB" || !first.timeZone || !first.conversionDefinition)
    return {};
  const fields = ["tool", "currency", "timeZone", "conversionDefinition", "conversionKind", "salesDefinition"];
  if (sources.some((row, i) => row?.campaignId !== analysis.context.campaignId || row.evaluation?.confirmed !== true ||
      fields.some((key) => row.evaluation[key] !== first[key]) ||
      (analysis.observations[i].link && (analysis.observations[i].link.evaluation?.confirmed !== true ||
        fields.some((key) => analysis.observations[i].link.evaluation[key] !== first[key]))))) return {};
  return {
    tool: first.tool, currency: first.currency, timeZone: first.timeZone,
    metricDefinition: first.conversionDefinition, conversionKind: first.conversionKind || "",
    salesDefinition: first.salesDefinition || "", sourceSnapshotIds: sources.map((row) => row.id),
  };
}

function g8StoreSnapshotV3() {
  const analysis = g8AnalysisV3();
  if (!Number.isFinite(analysis.selectedValue) || !analysis.context.product) {
    analysis.data.message = "Прогноз не зафиксирован: сначала получите рассчитываемый результат для выбранного продукта.";
    saveState();
    renderGate();
    return;
  }
  const selectedKey = analysis.compact.scenario;
  const record = {
    id: makeId("g8-forecast"),
    createdAt: new Date().toISOString(),
    product_id: analysis.context.product.id,
    productName: analysis.context.product.name,
    campaignId: analysis.context.campaignId || "",
    campaignName: analysis.context.campaignLabel || "",
    forecastPeriod: { start: analysis.period.start, end: analysis.period.end },
    metric: analysis.metric,
    scenario: selectedKey,
    inputs: structuredClone(analysis.selectedCalculation.used),
    assumptions: structuredClone(analysis.selectedCalculation.used.filter((item) => item.kind === "assumption")),
    result: { value: analysis.selectedValue, unit: g8MetricLabel(analysis.metric) },
    forecastValue: analysis.selectedValue,
    range: selectedKey === "base" ? structuredClone(analysis.range) : { available: false },
    sourceUpdatedAt: analysis.observations.at(-1)?.updatedAt || state?.updatedAt || "",
    modelVersion: GATE8_WORKBENCH_VERSION,
    ...g8SnapshotMeasurementV3(analysis),
  };
  analysis.data.history.push(record);
  analysis.data.history = analysis.data.history.slice(-60);
  analysis.data.message = "Прогноз зафиксирован. Последующие изменения исходных данных этот снимок не пересчитают.";
  saveState();
  renderGate();
}

function g8CreateOrOpenTaskV3(recommendationId) {
  const analysis = g8AnalysisV3();
  const recommendation = analysis.recommendations.find((item) => item.id === recommendationId);
  if (!recommendation) return;
  const linked = g8LinkedTaskV3(recommendation, analysis);
  if (linked.task) {
    g8NavigateToSourceV3({ gateId: "gate-7", kind: "gate7-task-v1", taskId: linked.task.id });
    return;
  }
  const product = analysis.context.product;
  const g7 = ensureGate7State();
  const task = {
    id: makeId("g7-task"),
    product_id: product.id,
    campaign_id: analysis.context.campaignId || "",
    implementation_id: recommendation.implementationId || "",
    task: recommendation.what,
    where: recommendation.where,
    date: analysis.period.end,
    result: "",
    status: "not_started",
    sectionId: "new",
    order: typeof gate7InsertAtTop === "function" ? gate7InsertAtTop("new") : 0,
    createdAt: new Date().toISOString(),
    priority: "Высокий",
    readinessCriterion: recommendation.checkWhen,
    sourceProblem: recommendation.basis,
    forecastLink: {
      gate: "gate-8",
      recommendationId: recommendation.id,
      product_id: product.id,
      campaignId: analysis.context.campaignId || "",
      periodStart: analysis.period.start,
      periodEnd: analysis.period.end,
      metric: analysis.metric,
    },
  };
  g7.tasks.push(task);
  analysis.data.linkedTasks.push({ signature: linked.signature, taskId: task.id, product_id: product.id, campaignId: analysis.context.campaignId || "", recommendationId: recommendation.id, createdAt: task.createdAt });
  analysis.data.message = "Задача создана и связана с рекомендацией, продуктом, кампанией и периодом.";
  saveState();
  renderGate();
}

function g8FinalMetricPhraseV3(metric, value) {
  const formatted = g8FormatValueV3(metric, value);
  const noun = {
    leads: ["заявка", "заявки", "заявок"],
    sales: ["продажа", "продажи", "продаж"],
  }[metric];
  if (noun) {
    const form = { one: noun[0], few: noun[1], many: noun[2], other: noun[2] }[new Intl.PluralRules("ru-RU").select(value)];
    return `${formatted} ${form}`;
  }
  if (metric === "revenue") return `${formatted} выручки`;
  if (metric === "profit") return `${formatted} прибыли после рекламы`;
  if (metric === "roi") return `окупаемость ${formatted}`;
  return `${g8MetricLabel(metric)}: ${formatted}`;
}

renderGate8Forecast = function () {
  const analysis = g8AnalysisV3();
  els.contentArea.innerHTML = `<div class="g8-workbench guru-company-product-layout-v230" data-gate-scope-layout="v230" data-g8-workbench-version="${escapeAttr(GATE8_WORKBENCH_VERSION)}">
    <section class="guru-gate-scope-v230" data-gate-scope="company"></section>
    <section class="guru-gate-scope-v230" data-gate-scope="product">
      ${gate0SectionHeadingHtml("Продукт-Услуга", "Цель, итоговая проверка и прогноз выбранной позиции.")}
      <div class="guru-product-scope-body-v230">
        <section class="g8-model" data-g8-model-scope="product" aria-label="Прогноз и моделирование продукта">
          <div class="g8-primary-stack">
            ${g8CompactDisclosureV3("goal", g8GoalCardV5("product", analysis.goal, { product: analysis.context.product }) + g8ContextPanelV3(analysis), analysis, analysis.goal.valid ? "Цель задана" : "Цель не задана", analysis.goal.valid)}
            ${g8CompactDisclosureV3("data", g8DataHtmlV3(analysis), analysis, `${analysis.observations.length} периодов`)}
            ${g8CompactDisclosureV3("expect", `<p class="g8-company-note">${g8PeriodModeLabel(analysis.period)}</p>` + g8ExpectHtmlV3(analysis), analysis, Number.isFinite(analysis.value) ? analysis.basis.label : "Недостаточно данных", analysis.basis.level === "fact")}
            ${g8CompactDisclosureV3("scenario", g8ScenarioHtmlV3(analysis), analysis)}
            ${g8CompactDisclosureV3("risks", g8ProductRisksHtmlV5(analysis), analysis, analysis.missingData.length ? "Требуется уточнение" : "")}
            ${g8CompactDisclosureV3("action", g8ActionsHtmlV3(analysis) + g8AuditHtmlV1("product", analysis) + g8ProductHistoryDetailsV5(analysis), analysis)}
          </div>
          ${analysis.data.message ? `<div class="g8-toast">${escapeHtml(analysis.data.message)}</div>` : ""}
        </section>
      </div>
    </section>
  </div>`;
};

let g8ManualScenarioRenderTimerV4 = 0;

function g8RefreshManualScenarioBodyV4(body, analysis) {
  const active = document.activeElement;
  const template = document.createElement("template");
  template.innerHTML = g8ScenarioHtmlV3(analysis);
  const next = template.content;
  body.querySelector(".g8-forecast-comparison")?.replaceWith(next.querySelector(".g8-forecast-comparison"));
  const list = body.querySelector(".g8-scenario-list");
  const nextList = next.querySelector(".g8-scenario-list");
  if (!list || !nextList) return;
  nextList.querySelectorAll("[data-g8-v3-scenario-card]").forEach((nextCard) => {
    const key = nextCard.dataset.g8V3ScenarioCard;
    const card = list.querySelector(`[data-g8-v3-scenario-card="${CSS.escape(key)}"]`);
    if (!card) return;
    if (!card.contains(active)) { card.replaceWith(nextCard); return; }
    card.className = nextCard.className;
    for (const selector of ["header", ".g8-scenario-conditions", ".g8-scenario-metrics"]) {
      const oldNode = card.querySelector(`:scope > ${selector}`);
      const newNode = nextCard.querySelector(`:scope > ${selector}`);
      if (oldNode && newNode) oldNode.replaceWith(newNode);
    }
    const oldUnavailable = card.querySelector(":scope > .g8-scenario-unavailable");
    const newUnavailable = nextCard.querySelector(":scope > .g8-scenario-unavailable");
    if (oldUnavailable && newUnavailable) oldUnavailable.replaceWith(newUnavailable);
    else if (oldUnavailable) oldUnavailable.remove();
    else if (newUnavailable) card.querySelector(":scope > .g8-scenario-metrics")?.before(newUnavailable);
    nextCard.querySelectorAll("[data-g8-v3-manual]").forEach((nextInput) => {
      const field = card.querySelector(`[data-g8-v3-manual="${CSS.escape(nextInput.dataset.g8V3Manual)}"]`);
      const label = field?.closest(".g8-scenario-field");
      const nextLabel = nextInput.closest(".g8-scenario-field");
      if (label && nextLabel) {
        label.className = nextLabel.className;
        const hint = label.querySelector("small");
        if (hint) hint.textContent = nextLabel.querySelector("small")?.textContent || "";
      }
    });
  });
}

function g8UpdateManualScenarioV4(input, renderImmediately = false) {
  const key = input?.dataset?.g8V3Manual;
  if (key === undefined) return;
  const workspace = state;
  const projectId = activeProjectId;
  const data = ensureGate8Workspace();
  data.manual[key] = input.value;
  data.message = "";
  els.saveStatus.textContent = "Сохраняю...";
  els.autosaveDot.style.background = "#d4b05f";
  clearTimeout(g8ManualScenarioRenderTimerV4);
  const commit = () => {
    g8ManualScenarioRenderTimerV4 = 0;
    guruQueueWorkspaceSave({ workspace, projectId, durable: true });
    if (workspace !== state || projectId !== activeProjectId ||
        activeView !== "gate" || activeGateId !== "gate-8") return;
    const body = document.getElementById("g8-workbench-scenario-body");
    if (!body) return;
    g8RefreshManualScenarioBodyV4(body, g8AnalysisV3());
  };
  if (renderImmediately) commit();
  else g8ManualScenarioRenderTimerV4 = setTimeout(commit, 220);
}

document.addEventListener("input", (event) => {
  const input = event.target?.closest?.("[data-g8-v3-manual]");
  if (!input) return;
  g8UpdateManualScenarioV4(input);
}, true);

document.addEventListener("change", (event) => {
  if (event.target?.matches?.("[data-g8-product-pick-select]")) {
    saveState();
    return;
  }
  const contextKey = event.target?.dataset?.g8V3Context;
  if (contextKey !== undefined) {
    const product = guruV194SelectedProduct(state);
    const compact = g8CompactStateV3(product, g8ProductGoalV4(product));
    compact[contextKey] = event.target.value;
    compact.updatedAt = new Date().toISOString();
    flashSaving();
    saveState();
    renderGate();
    return;
  }
  const manualKey = event.target?.dataset?.g8V3Manual;
  if (manualKey !== undefined) {
    g8UpdateManualScenarioV4(event.target, true);
  }
});

document.addEventListener("click", (event) => {
  const sourceButton = event.target?.closest?.("[data-g8-v3-source]");
  if (sourceButton) {
    let target = null;
    try {
      target = JSON.parse(sourceButton.dataset.g8V3Source || "null");
    } catch (_error) {
      return;
    }
    if (!target?.gateId) return;
    event.preventDefault();
    event.stopPropagation();
    g8NavigateToSourceV3(target);
    return;
  }
  const toggle = event.target?.closest?.("[data-g8-v3-toggle]");
  if (toggle) {
    const product = guruV194SelectedProduct(state);
    const compact = g8CompactStateV3(product, g8ProductGoalV4(product));
    const key = toggle.dataset.g8V3Toggle;
    const section = ["history", "moreRecommendations"].includes(key) ? null : toggle.closest("[data-g8-v3-section]");
    const open = toggle.getAttribute("aria-expanded") !== "true";
    if (section) {
      const body = section.querySelector(".g8-workbench-section-body");
      section.classList.toggle("is-open", open);
      section.classList.toggle("is-collapsed", !open);
      body.hidden = !open;
      toggle.setAttribute("aria-expanded", String(open));
    } else if (key === "history") {
      const body = document.getElementById("g8-product-history-body");
      if (open && !body.firstElementChild) body.innerHTML = g8HistoryHtmlV3({ data: ensureGate8Workspace(),
        selectedValue: Number(body.dataset.selectedValue) });
      body.hidden = !open;
      toggle.setAttribute("aria-expanded", String(open));
    } else if (key === "moreRecommendations") {
      const body = document.getElementById("g8-more-recommendations");
      if (body) body.hidden = !open;
      toggle.setAttribute("aria-expanded", String(open));
      const count = Number(toggle.dataset.g8V3MoreCount || 0);
      toggle.textContent = open
        ? "Скрыть остальные ↑"
        : `Ещё ${count} ${count === 1 ? "вывод" : "вывода"} ↓`;
    }
    compact.open[key] = open;
    compact.updatedAt = new Date().toISOString();
    guruScheduleUiPreferenceSave();
    if (!section && !["history", "moreRecommendations"].includes(key)) renderGate();
    return;
  }
  const task = event.target?.closest?.("[data-g8-v3-task]");
  if (task) {
    g8CreateOrOpenTaskV3(task.dataset.g8V3Task);
    return;
  }
  if (event.target?.closest?.("[data-g8-v3-snapshot]")) {
    g8StoreSnapshotV3();
    return;
  }
  if (event.target?.closest?.("[data-g8-v3-reset-scenario]")) {
    const data = ensureGate8Workspace();
    data.manual = { ...g8BlankState().manual };
    data.message = "Пользовательские допущения сброшены. Исходные данные проекта не менялись.";
    saveState();
    renderGate();
  }
});

function g8EnsureMigrationV3(workspace) {
  if (!workspace) return workspace;
  const base = __g8WorkbenchPreviousEnsureWorkspace(workspace);
  if (!base) return workspace;
  base.migrationLog = Array.isArray(base.migrationLog) ? base.migrationLog : [];
  if (!base.migrationLog.some((entry) => entry?.id === GATE8_WORKBENCH_MIGRATION)) {
    base.migrationLog.push({
      id: GATE8_WORKBENCH_MIGRATION,
      appliedAt: new Date().toISOString(),
      description: "Gate 8 uses three calculation-driven blocks. All five scenarios appear together when opened, data/history are nested, missing inputs use exact source targets, and legacy manual values, task links and history are preserved.",
      sourceTargets: {
        gate4: "gate4Production.forecastAssumptionsByProduct[product_id]",
        gate1: "unitV130.items[product_id] / embedded Brown calculator",
        gate5: "gate5 product projection + selected campaign import",
      },
      legacyMap: GATE8_LEGACY_SECTION_MAP,
    });
  }
  return workspace;
}

const __g8WorkbenchPreviousPrepareCards = prepareSystemCards;
prepareSystemCards = function (workspace) {
  __g8WorkbenchPreviousPrepareCards(workspace);
  g8EnsureMigrationV3(workspace);
};

const __g8WorkbenchPreviousMigrate = migrateWorkspace;
migrateWorkspace = function (workspace, projectId) {
  return g8EnsureMigrationV3(__g8WorkbenchPreviousMigrate(workspace, projectId));
};

const __g8WorkbenchPreviousFresh = createFreshWorkspace;
createFreshWorkspace = function (meta) {
  return g8EnsureMigrationV3(__g8WorkbenchPreviousFresh(meta));
};

if (state) g8EnsureMigrationV3(state);

const __g8WorkbenchPreviousRenderGateNavV3 = renderGateNav;
renderGateNav = function () {
  const result = __g8WorkbenchPreviousRenderGateNavV3.apply(this, arguments);
  // Быстрый переход меняет в меню только active-состояние. Полный анализ
  // Gate 8 здесь не нужен и заметно задерживал открытие любого другого Gate.
  if (
    (typeof guruFastGateNavigation !== "undefined" && guruFastGateNavigation) ||
    (typeof guruUserEditDispatchActive !== "undefined" &&
      guruUserEditDispatchActive &&
      guruUserEditEventType === "input")
  )
    return result;
  try {
    const button = els.gateNav?.querySelector?.('[data-gate-id="gate-8"]');
    const label = button?.querySelector?.(".small");
    if (label) {
      // Core уже свёл единственный статус Gate 8 в readiness-кэш. Эта
      // проекция полностью эквивалентна повторному g8AnalysisV3(), но не
      // пересобирает весь прогноз второй раз ради подписи меню.
      const readiness =
        typeof guruGateReadinessCache !== "undefined"
          ? guruGateReadinessCache.get("gate-8")
          : null;
      const calculationState = readiness?.problem
        ? { key: "invalid", label: "Требуется исправить данные" }
        : readiness?.notStarted
          ? { key: "missing", label: "Не хватает данных" }
          : readiness?.inProgress
            ? { key: "assumption", label: "Расчёт по допущениям" }
            : readiness?.total && readiness.ready + readiness.notRequired === readiness.total
              ? { key: "calculated", label: "Рассчитано" }
              : g8CalculationStateV3(g8AnalysisV3());
      label.textContent = calculationState.label;
      button.dataset.g8CalculationState = calculationState.key;
    }
  } catch (_error) {}
  return result;
};

/* Diagnostics describe only the three actual Gate 8 blocks. Nested data and
 * history remain auditable details, not readiness units of their own. */
const __g8WorkbenchPreviousRuntimeExport = guruExportRuntimeModelV223;
guruExportRuntimeModelV223 = function (gateId) {
  if (gateId !== "gate-8") return __g8WorkbenchPreviousRuntimeExport(gateId);
  try {
    const analysis = g8AnalysisV3();
    const definitions = [
      ["expect", "Чего ожидать", GATE8_LEGACY_SECTION_MAP.slice(3, 7)],
      ["action", "Что сделать", GATE8_LEGACY_SECTION_MAP.slice(13, 18)],
      ["scenario", "Что изменится, если…", GATE8_LEGACY_SECTION_MAP.slice(7, 13)],
    ];
    const calculationState = g8CalculationStateV3(analysis);
    const units = definitions.map(([key, title, legacySections], index) => guruExportModelUnitV223({
      unitId: `gate8-workbench-${key}`,
      gateId,
      title,
      status: calculationState.systemStatus,
      displayedStatus: calculationState.systemStatus,
      sourceType: "gate8_compact_workbench_block",
      path: "g8CalculationStateV3(g8Analysis())",
      displayedPath: `renderGate8Forecast → data-g8-v3-section=${key}`,
      includedInGateReadiness: index === 0,
      details: {
        blockNumber: index + 1,
        calculationState: calculationState.label,
        nestedViews: key === "expect" ? ["Данные и расчёт", "История: прогноз и факт"] : [],
        legacySections: key === "expect" ? [...GATE8_LEGACY_SECTION_MAP.slice(0, 7), ...GATE8_LEGACY_SECTION_MAP.slice(18, 20)] : legacySections,
      },
    }));
    return {
      model: "gate8_visible_scenarios_workbench_v5",
      modelVersion: GATE8_WORKBENCH_VERSION,
      displayedStatus: getGate8Status(analysis),
      displayedStatusLabel: calculationState.label,
      forecastAvailable: Boolean(analysis.forecastCore.available),
      completeness: analysis.completeness.percent,
      reliability: analysis.reliability.level,
      benchmarkUsed: false,
      legacySectionMap: GATE8_LEGACY_SECTION_MAP,
      units,
    };
  } catch (error) {
    return { model: "gate8_visible_scenarios_workbench_v5", modelVersion: GATE8_WORKBENCH_VERSION, units: [], error: String(error?.message || error) };
  }
};

if (GURU_EXPORT_CODE_REFERENCES_V223?.["gate-8"]) {
  GURU_EXPORT_CODE_REFERENCES_V223["gate-8"].push({
    file: "gate8-workbench.js",
    line: 1,
    symbol: "g8AnalysisV3 / renderGate8Forecast",
    role: "Active compact evidence-first Gate 8 model, renderer, scenarios, recommendations and explicit history",
  });
}

/* V14 presentation with the existing Gate 5/6 data and v3.2 calculation.
 * The HTML prototype is a layout reference, not a source of inputs. */

const gsfV14Scopes = new WeakMap();
const gsfV14Stage = Object.freeze([
  ["aware", "Aware · Осведомлённость", ["impressions", "spend"]],
  ["appeal", "Appeal · Привлекательность", ["clicks", "cpc", "ctr"]],
  ["ask", "Ask · Изучение", ["leads", "clickToLead", "cpl"]],
  ["act", "Act · Действие", ["sales", "cpa", "revenue", "profit"]],
  ["advocate", "Advocate · Рекомендации", ["referrals", "repeatSales"]],
]);
const gsfV14Labels = {
  impressions: "Показы", spend: "Расходы", clicks: "Клики", cpc: "CPC", ctr: "CTR",
  leads: "Заявки", clickToLead: "Клик → заявка", cpl: "CPL", sales: "Продажи",
  cpa: "CPA", revenue: "Выручка", profit: "Прибыль", roi: "ROI",
  referrals: "Реферальные продажи", repeatSales: "Повторные покупки",
  traffic: "Визиты", pageviews: "Просмотры страницы", organicClicks: "Клики из поиска",
  organicImpressions: "Показы в поиске", targetVisits: "Целевые визиты",
};
const gsfV14Measure = value => typeof value === "number" && Number.isFinite(value);
const gsfV14Ratio = (a,b,scale=1) => gsfV14Measure(a)&&gsfV14Measure(b)&&b>0?a/b*scale:NaN;
const gsfV14Shift = (value, delta) => GuruPassportPeriods.valid(value) && Number.isInteger(delta) ? GuruPassportPeriods.shift(value, delta) : "";
const gsfV14Open = id => id === "gate-3" || id === "gate-8";
const gsfV14Target = (gateId,kind,productId="",details={}) => ({gateId,kind,productId,...details});

function gsfV14Period(holder, today) {
  const saved = holder?.forecastPeriodV14;
  const length = GuruPassportPeriods.length({start:holder?.periodStart,end:holder?.periodEnd});
  const change = saved?.change ?? (length ? gsfV14Shift(holder.periodStart,-1) : "");
  const duration = saved?.duration ?? (length ? ["7","14","28"].includes(String(length)) ? String(length) : "custom" : "");
  const custom = saved?.custom ?? (length || "");
  const n = GuruPassportPeriods.duration({duration,custom});
  const timing = GuruPassportPeriods.plan({change,duration,custom,from:gsfV14Shift(change,-n),after:gsfV14Shift(change,1)},today);
  return {...timing,change,duration,custom};
}

function gsfV14Coverage(rows, period) {
  if(!GuruPassportPeriods.length(period)||!rows.length)return false;
  let next=period.start;
  for(const row of rows) {
    if(row.periodStart!==next||row.periodEnd>period.end||row.periodStart>row.periodEnd)return false;
    next=gsfV14Shift(row.periodEnd,1);
  }
  return next===gsfV14Shift(period.end,1);
}

function gsfV14TypedCampaign(product, context, workspace) {
  if (!product || !context.campaign || context.needsSelection) return [];
  const docs = new Map((workspace.gate5?.yandexDirect?.imports || []).map(doc => [doc.id,doc]));
  const owner = gate5CampaignProductIdV230(context.campaign);
  if (owner !== product.id) return [];
  const reports = typeof g5CanonicalPeriodSnapshots === "function"
    ? g5CanonicalPeriodSnapshots(context.projected, context.campaignId)
    : (context.projected.periodSnapshots || []).filter(row => row.campaignId === context.campaignId);
  return reports.flatMap(snapshot => {
    const meta = snapshot.evaluation;
    if (!meta?.confirmed || meta.directCompanyAnalysis || meta.currency !== "RUB" ||
        meta.timeZone !== "Europe/Moscow" || !meta.accountId || !meta.tool ||
        meta.accountId !== context.campaign.evaluation?.accountId || meta.tool !== context.campaign.evaluation?.tool ||
        snapshot.product_id && snapshot.product_id !== product.id ||
        snapshot.importId && docs.get(snapshot.importId)?.supersededBy ||
        !GuruPassportPeriods.length({start:snapshot.periodStart,end:snapshot.periodEnd})) return [];
    const peers = (context.projected.links || []).filter(link => {
      const typed=link.evaluation;
      const owners=[link.productId,link.product_id,typed?.productId].filter(Boolean);
      return typed?.confirmed === true && typed.accountId === meta.accountId && typed.tool === meta.tool &&
        typed.currency === meta.currency && typed.timeZone === meta.timeZone &&
        typed.conversionDefinition===meta.conversionDefinition && (typed.conversionKind||"")===(meta.conversionKind||"") &&
        typed.salesDefinition === "paid_sales" && owners.length>0&&owners.every(id=>id===product.id) &&
        link.periodStart===snapshot.periodStart && (link.periodEnd||link.date)===snapshot.periodEnd;
    });
    const exactLink = g8LatestLinkV3(peers, context.campaignId,snapshot.periodStart,snapshot.periodEnd);
    const fact = g8ObservationV3(snapshot,exactLink,product,context.campaign);
    if (meta.conversionKind !== "lead" || !meta.conversionDefinition) fact.leads = {present:false,valid:false};
    if (!g8OwnNumericV3(exactLink,["actualRevenue","revenue"]).valid) fact.revenue = {present:false,valid:false};
    if (exactLink?.evaluation?.salesDefinition !== "paid_sales") {
      fact.sales = {present:false,valid:false};
      fact.revenue = {present:false,valid:false};
    }
    const axis = JSON.stringify([meta.tool,meta.accountId,meta.currency,meta.timeZone,meta.conversionDefinition||"",
      meta.conversionKind||"",exactLink?.evaluation?.salesDefinition || "", meta.attributionModel||"",meta.vatMode||"",meta.coverage||""]);
    return [{...fact,axis,measurement:meta}];
  });
}

function gsfV14FactsFor(rows, period, axis = "") {
  if (!GuruPassportPeriods.length(period)) return [];
  const inRange=rows.filter(row=>row.periodStart>=period.start&&row.periodEnd<=period.end);
  const keys=new Set(inRange.map(row=>row.axis));
  if(keys.size!==1 || axis && !keys.has(axis))return [];
  const ordered=inRange.slice().sort((a,b)=>a.periodStart.localeCompare(b.periodStart));
  // An overlap or a gap cannot be rolled into a complete period.
  return gsfV14Coverage(ordered,period)?ordered:[];
}

function gsfV14Product(product, period, today, workspace, ambiguous, options = {}) {
  const data = workspace.gate8Forecast?.byProduct?.[product.id] || {};
  const legacy=data.compactV3 || {};
  const goal=g8ProductGoalV4(product);
  const plan=workspace.gate4Production?.forecastAssumptionsByProduct?.[product.id];
  const explicitlyBound=plan?.campaignId||plan?.campaign_id||"";
  let context=g8CampaignContextV3(product,{campaignId:options.exactCampaign??(explicitlyBound||legacy.campaignId)});
  const approved=(campaign)=>period.plan&&typeof g5DirectApprovedPlan==="function"?
    g5DirectApprovedPlan(workspace,campaign,campaign?.evaluation?.tool,period.after.start,period.after.end,
      {beforePeriod:true,productId:product.id})?.source:null;
  if(context.needsSelection&&period.plan&&!options.exactCampaign&&!explicitlyBound){
    const choices=context.campaigns.filter(campaign=>approved(campaign));
    if(choices.length===1)context=g8CampaignContextV3(product,{campaignId:choices[0].id});
  }
  if ((options.exactCampaign||explicitlyBound) && context.campaignId!==(options.exactCampaign||explicitlyBound))
    return {product,context,goal,values:{},actual:{},parameters:{},reason:"Привязанная к плану кампания недоступна",rows:[]};
  const eligible = !ambiguous.has(context.campaignId);
  const evidence=eligible?gsfV14TypedCampaign(product,context,workspace):[];
  if(!period.plan)return {product,context,goal,values:{},actual:{},parameters:{},reason:period.why,rows:[]};
  const rows=period.before.end<today?gsfV14FactsFor(evidence,period.before):[];
  const actualEnd=period.after.end<today?period.after.end:gsfV14Shift(today,-1);
  const completed=period.after.start<=actualEnd;
  const factPeriod={start:period.after.start,end:actualEnd};
  const actualRows=completed?gsfV14FactsFor(evidence,factPeriod,options.axis||rows[0]?.axis):[];
  const observation=(key,label,unit,a,b,multiplier=1)=>rows.every(row=>row[a]?.valid&&row[b]?.valid)
    ?g8RatioRecordV3(rows,a,b,{key,label,unit,multiplier}):null;
  const parameters = {
    cpc:observation("cpc","Стоимость клика","₽","spend","clicks"),
    clickToLead:observation("clickToLead","Конверсия клик → заявка","%","leads","clicks",100),
    leadToSale:observation("leadToSale","Конверсия заявка → продажа","%","sales","leads",100),
    clickToSale:observation("clickToSale","Конверсия клик → продажа","%","sales","clicks",100),
    cpl:observation("cpl","Стоимость заявки","₽","spend","leads"),
    cpa:observation("cpa","Стоимость продажи","₽","spend","sales"),
    averageCheck:observation("averageCheck","Средний чек","₽","revenue","sales"),
  };
  for (const key of ["clickToLead","leadToSale","clickToSale"])
    if (parameters[key]?.value>100) parameters[key]=null;
  const exactGoal = goal.valid && goal.deadline === period.after.end && goal.deadline>=today;
  const goalSource=goal.directGoalV1 ? g5DirectGoalSnapshot(g5DirectBusinessGoal(workspace,product.id)):
    (context.projected?.goals||[]).slice().sort((a,b)=>
      g8TextV3(b.updatedAt||b.createdAt).localeCompare(g8TextV3(a.updatedAt||a.createdAt)))[0];
  const goalStart=goal.directGoalV1?goalSource?.start:goalSource?.periodStart||goalSource?.startDate||goalSource?.goalStartDate;
  const signedPlan=approved(context.campaign);
  const approval=g8NumericV3(signedPlan?.spend??plan?.budget);
  const goalBudget = exactGoal && goalStart===period.after.start && goal.budgetRecord?.valid;
  const planSame=GuruPassportPeriods.equal({start:plan?.periodStart,end:plan?.periodEnd},period.after);
  const budget=eligible && !context.needsSelection && (signedPlan||planSame)&&approval.valid ? approval :
    eligible && !context.needsSelection && goalBudget ? goal.budgetRecord : null;
  if (budget) parameters.budget=g8MetricRecordV3("budget","Бюджет периода","₽",budget,{
    kind:"plan",source:budget===goal.budgetRecord?goal.source:guruGateLabel("gate-4")+" · Бюджет",
    periodStart:period.after.start,periodEnd:period.after.end,productId:product.id,campaignId:context.campaignId,
    observations:0,
  });
  const historicalMargins=rows.map(row=>g8OwnNumericV3(row.link,["margin"],{maximum:100}));
  if(historicalMargins.length&&historicalMargins.every(record=>record.valid&&record.value===historicalMargins[0].value)){
    parameters.margin=g8MetricRecordV3("margin","Маржа","%",historicalMargins[0],{kind:"fact",source:guruGateLabel("gate-5")+" · Связка с бизнесом",
      periodStart:period.before.start,periodEnd:period.before.end,productId:product.id,campaignId:context.campaignId,observations:rows.length});
  }else if(gsfV14Measure(options.margin)) {
    parameters.margin=g8MetricRecordV3("margin","Маржа снимка","%",g8NumericV3(options.margin,{maximum:100}),{kind:"fact"});
  }
  const actual=g8ActualForPeriodV3(actualRows,period.after.start,period.after.end);
  let calculation={values:{},route:"",used:[],errors:[],missing:[],incompleteActual:[]};
  const past=period.after.end<today;
  const reason=!eligible?"Кампания связана с несколькими продуктами":
    context.needsSelection?"Факты нескольких кампаний нельзя смешивать без подтверждённого распределения":
    completed&&!actualRows.length?"Нет полного сопоставимого факта за завершённую часть периода":
    !parameters.budget?.valid&&!past?"Нет утверждённого бюджета на точный период":
    !rows.length&&!past?"Нет полного сопоставимого исходного периода":"";
  if(eligible && !context.needsSelection && (!completed||actualRows.length)){
    calculation=g8ComputeV3(parameters,actual,period.after,today);
    if (completed && !actual.spend.present && !past) calculation.values={};
  }
  const values={...calculation.values};
  const ctr=observation("ctr","CTR","%","clicks","impressions",100);
  if(past&&actualRows.length&&actualRows.every(row=>row.impressions.valid))
    values.impressions=actualRows.reduce((sum,row)=>sum+row.impressions.value,0);
  else if(!completed&&ctr?.valid&&ctr.value>0)
    values.impressions=gsfV14Ratio(values.clicks,ctr.value,100);
  values.ctr=gsfV14Ratio(values.clicks,values.impressions,100);
  values.cpc=gsfV14Ratio(values.spend,values.clicks);
  values.clickToLead=gsfV14Ratio(values.leads,values.clicks,100);
  // A budget ceiling is a supported adjustment only within the same horizon.
  let correction=null;
  if(!past&&!reason&&goalBudget&&goal.budget<parameters.budget?.value&&
    (!completed||actual.spend.present&&goal.budget>=actual.spend.value)){
    const adjusted={...parameters,budget:{...parameters.budget,value:goal.budget}};
    const projected=g8ComputeV3(adjusted,actual,period.after,today).values;
    if(!completed&&ctr?.value>0)projected.impressions=gsfV14Ratio(projected.clicks,ctr.value,100);
    projected.ctr=gsfV14Ratio(projected.clicks,projected.impressions,100);
    projected.cpc=gsfV14Ratio(projected.spend,projected.clicks);
    projected.clickToLead=gsfV14Ratio(projected.leads,projected.clicks,100);
    correction={values:projected,budget:goal.budget};
  }
  return {product,context,goal,values,actual,actualRows,calculation,parameters,rows,evidence,reason,past,correction};
}

function gsfV14Company(products) {
  const contributions=products.map(item=>({product_id:item.product.id,coverageIssue:"",
    scenarios:{base:{values:item.values}}}));
  const totals=g8CompanyTotalsV4(contributions,"base");
  const values=Object.fromEntries(Object.entries(totals).filter(([,item])=>item.complete).map(([key,item])=>[key,item.value]));
  values.cpc=gsfV14Ratio(values.spend,values.clicks);
  values.ctr=gsfV14Ratio(values.clicks,values.impressions,100);
  return values;
}

// Read the same bound, scope-checked assessment results as Passport. Its V7
// evaluation ledger is independent of the legacy current/baseline display.
function gsfV14PassportRows(workspace, scope, period, today, legacy) {
  if (!period.plan) return [];
  const saved = guruPassportV7Period(workspace,scope,today);
  const plans = new Map([period,saved].filter(item=>item.plan).map(item=>[GuruPassportPeriods.signature(item.plan),item]));
  const store = guruPassportSourceRead(workspace);
  for (const signature of Object.keys(store.assessment?.results?.[guruPassportV7Key(scope)] || {})) {
    if (plans.has(signature)) continue;
    const [change,start,end,afterStart,afterEnd] = signature.split("/");
    const plan = GuruPassportPeriods.verify({change,before:{start,end},after:{start:afterStart,end:afterEnd}},today);
    if (plan && GuruPassportPeriods.signature(plan) === signature && afterEnd >= period.before.start && start <= period.after.end)
      plans.set(signature,{plan,today});
  }
  const assessed = [...plans.values()].flatMap(item=>guruPassportV7Facts(workspace,scope,item).map(entry=>entry.row));
  const view = guruPassportSourceViews.get(workspace);
  const info = view?.info || {};
  const target = guruPassportSourceTarget(workspace);
  const approved = row => {
    const source = row.source, entry = store.entries?.[source], live = info[source];
    if (view?.checked && !live?.connectionId || !entry?.connectionId || entry.target!==target || live && (live.connectionId!==entry.connectionId ||
      live.status==="reauthorize" || live.binding && live.binding.access!=="available")) return false;
    if (source==="direct") return (!live || live.scopeMatches===true) && guruPassportV7AssessmentCoverage(row,source,
      {...guruPassportDirectInputs(workspace),target,uniqueLanding:!legacy.landing?.shared});
    return !scope || legacy.landing?.confirmed && row.method.url===legacy.landing.url;
  };
  return [...assessed,...legacy.current,...legacy.comparisons].filter(row=>row.scope===scope &&
    row.complete===true && !row.method.sampled && row.method.report!=="url-query-export" &&
    row.method.zone==="Europe/Moscow" && GuruPassportPeriods.length(row.period) &&
    row.observedThrough>=row.period.end && row.period.end<today && approved(row));
}

// Each series has a single owner and measurement method. Never add channels,
// infer paid leads from visits, or write this conditional estimate to history.
function gsfV14Pace(records, period) {
  const estimates = {};
  if (!period.plan) return estimates;
  const finished = period.elapsed===period.n;
  const elapsedPeriod = {start:period.after.start,end:gsfV14Shift(period.after.start,period.elapsed-1)};
  const historical = records.filter(row=>row.period.end<=period.before.end && row.period.end>=period.before.start &&
    GuruPassportPeriods.length(row.period)>=period.n);
  const rank = (a,b)=>b.period.end.localeCompare(a.period.end)||b.period.start.localeCompare(a.period.start);
  const observed = records.filter(row=>GuruPassportPeriods.equal(row.period,elapsedPeriod));
  for (const key of new Set(records.flatMap(row=>Object.keys(row.metrics)))) {
    const has = row=>gsfV14Measure(row.metrics[key]) && row.metrics[key]>=0;
    const candidates = (finished?observed:historical).filter(has).sort(rank);
    const first = candidates[0];
    if (!first) continue;
    const same = rows=>rows.length && rows.every(row=>row.axis===first.axis && row.metrics[key]===rows[0].metrics[key]);
    if (!same(candidates.filter(row=>GuruPassportPeriods.equal(row.period,first.period)))) continue;
    const basisDays = GuruPassportPeriods.length(first.period);
    const actual = observed.filter(has);
    if (period.elapsed && !finished && !same(actual)) continue;
    const value = finished?first.metrics[key]:(period.elapsed?actual[0].metrics[key]:0)+first.metrics[key]/basisDays*period.remaining;
    if (!gsfV14Measure(value)) continue;
    const fact = gsfV14Format(key,first.metrics[key])+" за "+gsfV14Range(first.period);
    estimates[key] = {value,source:first.source,axis:first.axis,period:first.period,note:finished?first.source+" · факт "+fact:
      first.source+" · "+fact+". "+(period.elapsed?"Учтён факт за "+gsfV14Range(elapsedPeriod)+". ":"")+
      "Оценка на "+period.remaining+" дн. при сохранении среднего дневного темпа."};
  }
  return estimates;
}

function gsfV14Estimates(rows, period, analysis) {
  const records = rows.map(row=>{
    const metrics = {};
    const keys = row.source==="metrika" ? ["traffic","pageviews","targetVisits"] :
      row.source==="webmaster" ? ["organicClicks","organicImpressions"] : row.source==="direct" ?
      ["impressions","clicks",...(row.method.currency==="RUB"?["cost"]:[])] : [];
    for (const key of keys) {
      if (key==="targetVisits" && !row.method.goal) continue;
      metrics[key==="cost"?"spend":key]=row.metrics[key];
    }
    return {period:row.period,metrics,source:GURU_PASSPORT_SOURCES[row.source],
      axis:JSON.stringify([row.source,row.resource.id,row.resource.account,row.method])};
  });
  const result = gsfV14Pace(records,period);
  if (analysis && analysis.rows.length) {
    const campaignRow = (facts,range)=>{
      const metrics={};
      for (const key of ["impressions","clicks","spend","leads","sales","revenue"]) {
        if (facts.length && facts.every(row=>row[key]?.valid))
          metrics[key]=facts.reduce((sum,row)=>sum+row[key].value,0);
      }
      return {metrics,period:range,axis:facts[0]?.axis,source:analysis.context.campaignLabel};
    };
    const series=[campaignRow(analysis.rows,period.before)];
    if (analysis.actualRows?.length) series.push(campaignRow(analysis.actualRows,
      {start:period.after.start,end:analysis.actualRows.at(-1).periodEnd}));
    // Keep the product-wide evidence for independently measured quantities.
    // Ratios below require a common axis, even across these fallback paths.
    Object.assign(result,gsfV14Pace(series,period));
  }
  for (const [key,top,bottom,scale] of [["cpc","spend","clicks",1],["ctr","clicks","impressions",100],
    ["cpl","spend","leads",1],["clickToLead","leads","clicks",100],["cpa","spend","sales",1]]) {
    const a=result[top], b=result[bottom];
    if (!a || !b || a.axis!==b.axis || !GuruPassportPeriods.equal(a.period,b.period) || b.value<=0) continue;
    const value=gsfV14Ratio(a.value,b.value,scale);
    if(!gsfV14Measure(value)||scale===100&&value>100)continue;
    result[key]={...a,value,note:a.source+" · "+gsfV14Labels[top]+" / "+gsfV14Labels[bottom]+
      " по одной серии за "+gsfV14Range(a.period)+"."};
  }
  return result;
}

// The private Gate readers normalize legacy records. Cache their projection at the
// same durable revision as the existing readiness assessment, never the live data.
const gsfV14ContextCache = new WeakMap();
function gsfV14ScopedSources(workspace,id) {
  const version = [nowGuideWorkspaceRevision,workspace._guruDurableMutationAt,g6CalendarClock(workspace).day].join("/");
  let saved = gsfV14ContextCache.get(workspace);
  if (!saved || saved.version !== version) {
    saved = {version,scopes:new Map()};
    gsfV14ContextCache.set(workspace,saved);
  }
  if (!saved.scopes.has(id)) saved.scopes.set(id,nowGuidePlainRead(view =>
    gsfV14SourceContext(view,id ? guruV194Product(id,view) : null)));
  return saved.scopes.get(id);
}

function gsfV14PublicationIdea(publication,ideas,publications) {
  const links=ideas.filter(idea=>idea.id===publication.sourceIdeaId || idea.publicationId===publication.id);
  if (links.length!==1) return null;
  const idea=links[0];
  if (publication.sourceIdeaId && publication.sourceIdeaId!==idea.id ||
      idea.publicationId && idea.publicationId!==publication.id ||
      publications.some(other=>other.id!==publication.id && other.sourceIdeaId===idea.id)) return null;
  return idea;
}

// A saved calculator review is evidence of what the owner entered at that
// time. Its proposals and free-text answers are never numeric forecast inputs.
function gsfV14EconomicsReview(store,productId) {
  if (!productId) return null;
  const review=store?.reviews?.[productId];
  if (review?.domain!=="unit" || review.scope!=="product" || review.stage!=="awaiting_facts") return null;
  const question=review.questions?.find(row=>row.question && row.field_ids?.length);
  if (!question) return null;
  let business;
  try { business=JSON.parse(review.fingerprint).business; } catch { return null; }
  const period={start:business?.periodStart,end:business?.periodEnd};
  if (!GuruPassportPeriods.length(period)) return null;
  const answers=(store.facts || []).filter(row=>row.product_id===productId && row.answer && row.at && row.at<=review.at &&
    GuruPassportPeriods.equal(row.source_period,period));
  return {at:review.at,question:question.question,field:question.field_ids[0],period,answers};
}

function gsfV14EconomicEvidence(review) {
  const keys=new Map([[review.field,"Ответ по полю"],["business.volume","Плановый объём"]]);
  const material=/^materials:([^:]+):cost$/.exec(review.field);
  if (material) keys.set("materials:"+material[1]+":qty","Количество той же строки закупки");
  const values=new Map();
  for (const fact of review.answers) {
    for (const key of fact.field_ids || []) {
      if (!keys.has(key)) continue;
      const previous=values.get(key);
      if (!previous || fact.at>previous.fact.at) values.set(key,{label:keys.get(key),fact});
    }
  }
  return [...values.values()];
}

function gsfV14SearchGroups(workspace,id) {
  const search = [], drafts = [];
  if (id) {
    const key = normalizeAspectKey(id);
    const unique = guruV194Products(workspace).filter(row => normalizeAspectKey(row.id) === key).length === 1;
    const build = unique && guruMarketingToolVisible("yandex_search",workspace) && workspace.gate4SearchBuild?.[key];
    for (const [i,row] of (build?.groupRows || []).entries()) {
      if (!row.groupId || row.itemId !== id) continue;
      const ads = build.adsByGroupIdV420?.[row.groupId] || build.adsRows?.[i] || [];
      const pools = g4sbV439SavedPools(row, ads);
      (row.isFixed ? search : drafts).push({id:row.groupId, intent:row.searchIntent || row.col0, jtbd:row.jtbdId,
        hasPhrases:(row.demandRows || []).some(phrase => String(phrase?.kw || "").trim()),
        headings:pools.headlines.flatMap(value => g4sbV443VariantValues(value,G4SB_V443_HEADLINE_VARIANT_MAX,56)).filter(Boolean),
        texts:pools.texts.flatMap(value => g4sbV443VariantValues(value,G4SB_V443_TEXT_VARIANT_MAX,81)).filter(Boolean), fixedAt:row.fixedAt});
    }
  }
  return {search,drafts};
}

function gsfV14SourceContext(workspace, product) {
  const id = product?.id || "";
  const scope = id ? "product" : "company";
  const facts = g4MessageFacts(scope, product, undefined, workspace);
  const own = row => !row?.archived_at && [id, ""].includes(g6CalendarProjectOwners(row));
  const comparison = id ? workspace.projectComparison?.productsById?.[id] : workspace.projectComparison;
  const competitors = (comparison?.competitors || []).filter(own).flatMap(row => {
    const research=row.bergenV543 || {};
    let domain=row.siteDomainV538 || row.domain || row.url;
    if (!domain && research.landingUrl) {
      try {domain=new URL(research.landingUrl).hostname;} catch { /* retain unattributed research by record id */ }
    }
    return domain || research.product || research.advertisements ? [{id:row.id,domain,product:research.product,
      price:research.price,landingUrl:research.landingUrl,similarity:research.similarity,cta:research.cta,
      advertising:research.advertisements,classification:row.typeV539,phrases:row.foundPhraseKeysV539 || []}] : [];
  });
  const bucket = id ? workspace.gate4ProductSmmV523?.byProduct?.[id] : null;
  const content = id ? (bucket && own(bucket) ? bucket.content : null) : workspace.gate4SmmContentV299;
  const ideaRows = (content?.ideas || []).filter(row => own(row) && row.id);
  const ideas = ideaRows.filter(row => row.insight || row.name || row.title);
  const publishedRows = (content?.publications || []).filter(row => own(row) && row.id);
  const publications = publishedRows.filter(row => row.title).map(row => {
    const idea=gsfV14PublicationIdea(row,ideaRows,publishedRows);
    return {id:row.id,title:row.title,date:row.date,status:row.status,ideaId:idea?.id,scheduled:idea?.scheduledDate};
  });
  const articles = (workspace.gate1BlogV304?.articles || []).filter(row => row.title && !row.archived_at &&
    (!id || row.product_links?.some(link => link.product_id === id)));
  const messageRecord = g4MessageRecord({scope, productId:id}, workspace);
  const choices = g4MessageChoices(messageRecord);
  const communication = choices.length ? g4MessageModel(scope, product) : null;
  const messages = choices.map(row => ({stage:row.stage, text:row.text, stale:g4MessageLineStale(row,communication),
    ref:row.messageRefV1 || row.sourceBindingV1 || row.stage}));
  const {search,drafts} = gsfV14SearchGroups(workspace,id);
  const network = [], disputed = [];
  if (product) {
    const key = normalizeAspectKey(id);
    // Search and network editors index by normalized catalogue id. A collision
    // or a conflicting item id cannot establish ownership.
    const unique = guruV194Products(workspace).filter(row => normalizeAspectKey(row.id) === key).length === 1;
    const placement = unique && guruMarketingToolVisible("yandex_rsya",workspace) && workspace.gate4Rsya?.[key];
    for (const group of placement?.groups || []) {
      const status = g4RsyaLaunchProductIdStateV454(key, group);
      const ads = (group.ads || []).filter(ad => ad.landing || ad.texts?.some(row => row.value) || ad.headings?.some(row => row.value));
      if (!ads.length) continue;
      if (!status.ready || !status.expected) {
        disputed.push({group:group.id, reason:status.status, landing:ads.find(ad => ad.landing)?.landing});
        continue;
      }
      for (const ad of ads) network.push({group:group.id, ad:ad.id, landing:ad.landing, cta:ad.ctaText,
        headings:(ad.headings || []).map(x => x.value).filter(Boolean), texts:(ad.texts || []).map(x => x.value).filter(Boolean),
        images:(ad.images || []).map(x => x.originalName || x.name).filter(Boolean)});
    }
  }
  const sources = g6CalendarSourceEntries(workspace,id);
  const explicit = g6CalendarEntries(workspace);
  const calendar = [...new Map([...sources,...explicit].map(row => [row.id,row])).values()]
    .filter(row => id ? row.productIds?.includes(id) : !row.productIds?.length);
  // The recurring query import is descriptive research. Non-dated queries
  // cannot substitute for measured performance in the forecast window.
  const registry = (workspace.gate5?.campaignRegistry || []).filter(row => !row.archived_at &&
    (!id || g7ReportCampaignProduct(row)===id));
  const cabinetIds = new Set(registry.map(row => String(row.cabinetId || "")).filter(Boolean));
  const projectId = guruV194ProjectId(workspace);
  const undatedQueries = (workspace.gate5?.reports?.query || []).filter(row =>
    row.query && !g6CalendarDate(row.date) && cabinetIds.has(String(row.campaignId)) &&
    [row.project_id,row.projectId].every(value=>!value || value===projectId) &&
    (!id || g6CalendarProjectOwners(row)===id));
  const sample = undatedQueries[0];
  const queryReport = sample && {count:undatedQueries.length,phrase:sample.query,campaign:sample.campaignId,
    registryId:registry.find(row => String(row.cabinetId)===String(sample.campaignId))?.id};
  const economics=gsfV14EconomicsReview(workspace.project?.aiUnitEconomicsV1,id);
  return {facts, competitors, search, drafts, network, disputed, messages, ideas, publications, articles, calendar, queryReport,economics};
}

function gsfV14Calendar(workspace,scope,period,context) {
  if (!period.plan) return [];
  const dated = new Map(context.calendar.map(row => [row.id,row]));
  const view = {scope:scope ? "product" : "company",productId:scope,quarterSelected:true};
  // Legacy quarterly cards are relevant only when the owner explicitly chose
  // to use the event. Catalogue holidays and unfilled cards are not plans.
  for (let year=Number(period.after.start.slice(0,4)); year<=Number(period.after.end.slice(0,4)); year++) {
    const date=year+"-01-01";
    const rows=g6CalendarLegacyEntries(workspace,g6QuarterView({...view,date},date),[]);
    for (const row of rows) {
      if (dated.has(row.id) || !row.plans?.some(plan => plan.productId===scope && plan.row.decision==="use")) continue;
      dated.set(row.id,{...row,status:"planned"});
    }
  }
  return g6CalendarOccurrences([...dated.values()],period.after.start,period.after.end);
}

function gsfV14Evidence(stages, context) {
  const {facts} = context;
  const fields = {segments:"audience", jtbd:"problem", positioning:"positioning", usp:"usp", offers:"offer"};
  const kinds = {"gate0-company-segmentation":"audience", "gate0-company-offer":"offer",
    "gate0-company-positioning":"positioning", "gate0-company-brand-purpose":"brand",
    "gate0-company-keyword-foundation":"demand", "gate1-keywords":"observations"};
  return stages.map(stage => ({...stage, entries:stage.entries.map(entry => {
    const target = entry.target;
    if (!target || entry.archive) return entry;
    const fact = facts[fields[target.field] || kinds[target.kind]];
    if (!fact?.value) return entry;
    const certainty = {hypothesis:"Гипотеза",conflict:"Противоречие",confirmed:"Подтверждённый источник"};
    return {...entry, target:fact.target ? {...fact.target,productId:fact.target.productId ?? target.productId} : target,
      value:[certainty[fact.status],fact.items ? fact.items.slice(0,4).join(" · ") : fact.value].filter(Boolean).join(" · ")};
  })}));
}

function gsfV14ContentDecisions(model) {
  const {facts,competitors,search,network,disputed,messages,publications,articles} = model.sourceContext;
  const id = model.scopeId, rows = [];
  const target = (gate,kind,extra) => gsfV14Target(gate,kind,id,extra);
  const passport = target("project","passport-metrics-v14");

  const comparison = target("gate-1","gate1-project-comparison");
  const quote = value => "«" + String(value || "").trim().split("\n")[0].slice(0,150) + "»";
  function add(key,stage,name,basis,action,effect,dest,identity) {
    rows.push({id:"source-"+key+"-"+JSON.stringify(identity),stage,name,basis,action,effect,target:dest,decision:"Проверить"});
  }
  const foundations={segments:"сегмент аудитории",jtbd:"задачу покупателя",positioning:"позиционирование",usp:"отличие продукта",offers:"оффер и действие покупателя"};
  for (const stage of model.stages || []) {
    for (const entry of stage.entries) {
      const field=entry.target?.field;
      if (entry.archive || entry.ready || !foundations[field] || entry.value || !id) continue;
      add("foundation",stage.key,"Уточнить "+foundations[field],entry.gap,
        "Откройте поле «"+entry.label+"» выбранного продукта. Внесите "+foundations[field]+
        " и укажите подтверждение из исследования покупателей или спроса.",
        "Сверьте формулировку с запросами и откликом на тот же оффер.",entry.target,[field,entry.target.recordId]);
    }
  }
  const unrelated = competitors.filter(row => row.domain && row.similarity === "no" && row.price && (row.product || row.landingUrl));
  if (unrelated.length) {
    const row = unrelated[0];
    add("comparison","appeal","Проверить сопоставимость цен конкурентов",
      row.domain+" · "+quote(row.product || row.landingUrl)+". В карточке указана цена "+quote(row.price)+" и отмечено различие продуктов.",
      "В сравнении проектов проверьте товар, комплектацию и задачу покупателя. Исключите несопоставимые предложения из ценового ориентира.",
      "Сверьте диапазон цен только для сопоставимых предложений перед решением об изменении оффера.",comparison,row.id || [row.domain,row.landingUrl]);
  }
  // Token coverage is only a way to locate wording to inspect. Use a single
  // saved variant and retain its group; pooled words across variants are not evidence.
  const tokens = value => String(value).toLocaleLowerCase("ru").match(/[\p{L}\p{N}]+/gu) || [];
  if (!model.estimates.ctr && !gsfV14Measure(model.values.ctr)) {
    for (const group of search) {
      let match;
      for (const heading of group.headings) {
        const words = new Set(tokens(heading));
        const phrase = facts.observations?.items?.find(query => tokens(query).length && tokens(query).every(word => words.has(word)));
        if (phrase) { match={phrase,heading}; break; }
      }
      if (!match) continue;
      add("search","aware","Сверить поисковый запрос с результатом группы",
        "В исследовании спроса есть "+quote(match.phrase)+". В группе "+group.id+" сохранён заголовок "+quote(match.heading)+".",
        "В поисковой группе сверьте запрос и текст объявления. В отчёте Директа отберите эту группу, сеть «Поиск» и исходный период.",
        "Сравните показы, CTR и стоимость клика этой группы за сопоставимые периоды.",
        target("gate-4","gsf-search-group",{groupId:group.id}),[group.id,match.phrase,match.heading]);
      break;
    }
  }
  if (disputed.length) add("network-owner","aware","Сверить принадлежность группы РСЯ",
    "В плане продукта есть группа "+disputed[0].group+". Результат проверки реестра: "+disputed[0].reason+
      (disputed[0].landing?". Посадочная: "+disputed[0].landing:"")+".",
    "В плане РСЯ сверьте product_id группы с реестром и AdGroupId с кабинетом. Уточните даты действия связи до распределения статистики.",
    "Проверьте показы и клики РСЯ в отчёте только за период подтверждённой принадлежности.",target("gate-4","gsf-network-group",{groupId:disputed[0].group}),disputed[0].group);
  const research = model.sourceContext.queryReport;
  if (research && model.period.plan && !model.estimates.clicks && !gsfV14Measure(model.values.clicks)) add("query-period","aware","Сверить охват отчёта поисковых запросов",
    "В реестре оценки "+research.count+" строк запросов без дневной разбивки. Пример: "+quote(research.phrase)+", кампания "+research.campaign+".",
    "В источнике оценки сверьте границы исходного отчёта с периодом прогноза и проверьте ID кампании. Если интервалы различаются, используйте отчёт за нужные даты.",
    "Агрегат за подтверждённый интервал можно сравнить целиком. Для выделения части интервала нужны датированные наблюдения.",
    target("gate-5","gate5-import-v3",{block:"input",campaignId:research.registryId}),[research.campaign,research.phrase]);
  const indirect = !id && competitors.find(row => row.classification==="unrelated" && row.domain && row.advertising && row.phrases.length);
  if (indirect) add("indirect","appeal","Отделить конкурента в выдаче от прямого аналога",
    indirect.domain+" найден по запросу "+quote(indirect.phrases[0])+". Текст объявления: "+quote(indirect.advertising)+". Классификация: другой рынок или тип бизнеса.",
    "В сравнении компаний проверьте рыночную категорию и аудиторию. Используйте объявление для анализа выдачи, а для сравнения офферов отберите прямые аналоги.",
    "Проверьте, как меняется перечень прямых конкурентов по тем же запросам.",comparison,indirect.id || indirect.domain);
  const measured=model.product && model.analyses?.[0];
  if (measured?.rows.length && measured.rows.every(row=>row.leads?.valid) && measured.rows.some(row=>row.leads.value>0) &&
      !measured.rows.every(row=>row.sales?.valid)) {
    const leads=measured.rows.reduce((sum,row)=>sum+row.leads.value,0);
    add("sales","act","Сверить оплаченные заказы с заявками",
      "За "+gsfV14Range(model.period.before)+" учтены заявки: "+leads+". Для той же серии отсутствует полное измерение оплат.",
      "В оценке откройте кампанию и сверьте заявки с оплаченными заказами CRM за те же даты.",
      "После сверки проверьте конверсию заявки в оплату и стоимость продажи.",
      target("gate-5","gate5-import-v3",{block:"input",campaignId:measured.context.campaignId}),
      [measured.context.campaignId,measured.rows.map(row=>row.id)]);
  }
  const cta = facts.action?.value, route = facts.route?.value;
  const ad = network.find(row => row.landing && route && guruPassportLandingUrl(row.landing,route) !== guruPassportLandingUrl(route,route));
  if (ad) add("landing","appeal","Сверить адрес объявления с посадочной продукта",
    "Объявление "+ad.ad+" ведёт на "+ad.landing+". В источнике продукта сохранён "+route+".",
    "Сверьте конечную страницу объявления с карточкой продукта и подтвердите актуальный маршрут.",
    "Сопоставьте клики группы и входные визиты на проверенный URL за один период.",target("gate-4","gsf-network-group",{groupId:ad.group}),[ad.group,ad.ad]);
  if (cta && route && facts.metricCheck && facts.metricCheck.status !== "confirmed") {
    add("conversion","act","Проверить измерение действия "+quote(cta),
      "В оффере действие "+quote(cta)+". Страница "+route+". "+facts.metricCheck.value,
      "В проверке Метрики сверьте ID и назначение цели. Пройдите путь от посадочной до действия и проверьте регистрацию достижения.",
      "Сравните целевые визиты по этой цели и входные визиты той же страницы за одинаковый период.",
      {...facts.metricCheck.target,productId:id},[route,facts.action.target?.recordId,cta]);
  }
  const review=model.sourceContext.economics;
  if (review && model.period.plan && review.period.start<=model.period.after.end && review.period.end>=model.period.after.start &&
      !measured?.parameters?.margin?.valid) {
    const related=gsfV14EconomicEvidence(review);
    const notes=related.map(({label,fact})=>label+" — "+quote(fact.answer));
    add("economics","act","Сверить основание расчёта маржи",
      "В сохранённой проверке калькулятора от "+gsfV14Date(review.at.slice(0,10))+" оставлен вопрос: "+quote(review.question)+
      (notes.length?". "+notes.join(". "):"")+".",
      "Откройте калькулятор продукта. Сверьте строки затрат и даты с первичными документами. Проверьте сумму и рассчитанную маржу перед использованием в прогнозе.",
      "Проверьте себестоимость единицы и допустимую стоимость продажи за тот же период. Ответы владельца описывают план и не подтверждают продажи.",
      target("gate-1","gate1-unit-calculator-v3",{calculatorFieldId:review.field}),[review.at,review.field,related.map(({fact})=>fact.id)]);
  }
  const stale = messages.find(row => row.stale);
  if (stale) add("message-revision","ask","Сверить версию рекламного сообщения",
    "Выбран текст "+quote(stale.text)+". Проверка связанной версии в редакторе сообщений выявила изменение основания.",
    "Откройте выбранный вариант и сравните его с текущей версией JTBD, сегмента и оффера. Подтвердите текст после сверки.",
    "Оценивайте отклик по фактически размещённой версии и дате изменения.",target("gate-4","gsf-message"),[stale.stage,stale.ref,stale.text]);
  const selected = messages.find(row => !row.stale);
  if (selected && facts.offer?.value && !facts.proof?.value && id) {
    add("message","ask","Подтвердить обещание рекламного сообщения",
      "Выбран текст "+quote(selected.text)+". Оффер: "+quote(facts.offer.value)+". В карточке страницы отсутствуют условия доставки и гарантий.",
      facts.proof?.target ? "Сверьте обещание с условиями заказа. В карточке страницы укажите действительные условия получения и проверьте опубликованную страницу." :
        "В исходном оффере проверьте условия заказа. Сверьте их с опубликованной посадочной страницей.",
      "Сравните долю целевых визитов по той же странице и цели до и после изменения.",facts.proof?.target || facts.offer.target,[selected.stage,selected.ref,selected.text,facts.offer.target?.recordId]);
  }
  const limited = model.partial.slice().sort((a,b)=>b.period.end.localeCompare(a.period.end))[0];
  if (limited && !model.estimates.organicClicks && gsfV14Measure(limited.metrics.organicClicks)) {
    add("organic","aware","Проверить полноту поисковой статистики",
      "Вебмастер вернул "+gsfV14Format("",limited.metrics.organicClicks)+" кликов за "+
        gsfV14Range(limited.period)+". Срез помечен как неполный.",
      "В Паспорте откройте показатели поиска и сверьте покрытие дат посадочной. Сравните периоды после подтверждения полного интервала.",
      "Неполное наблюдение сохраняет значение для диагностики. Для экстраполяции нужен полный срез.",passport,
      [limited.resource.id,limited.method.url,limited.period,limited.revision]);
  }
  const undated = publications.find(row => row.status !== "cancelled" && !g6CalendarDate(row.date) && !g6CalendarDate(row.scheduled));
  const article = articles.find(row => !g6CalendarDate(row.publication_date));
  if (undated || article) add("publication","aware","Уточнить дату материала",
    "У материала "+quote((undated || article).title)+" отсутствует дата "+(undated?"размещения":"публикации")+".",
    "Сверьте дату с фактическим размещением. Для запланированного материала задайте дату плана и проверьте ссылку после выхода.",
    "Сопоставьте дату публикации и переходы на посадочную за выбранный период.",
    undated ? target("gate-4","gsf-publication",{publicationId:undated.id,ideaId:undated.ideaId || ""}) :
      target("gate-4","gsf-article",{articleId:article.id}), [undated ? "publication" : "article",(undated || article).id]);
  return rows;
}

function gsfV14Model(workspace, scope, today = guruPassportV7Today()) {
  const scopeId=scope?.productId||"";
  const product=scopeId?guruV194Product(scopeId,workspace):null;
  const root=workspace.gate8Forecast||{};
  const data=product?root.byProduct?.[product.id]||{}:root.companyForecast||{};
  const holder=product?data.compactV3||{}:data;
  const period=gsfV14Period(holder,today);
  const goal=product?g8ProductGoalV4(product):g8StrictGoalV3();
  const ambiguous=g8CompanyAmbiguousCampaigns(workspace.gate5?.campaignRegistry||[]);
  const products=product?[product]:guruV194Products(workspace);
  const analyses=period.plan?products.map(item=>gsfV14Product(item,period,today,workspace,ambiguous)):[];
  const values=product?analyses[0]?.values||{}:gsfV14Company(analyses);
  const actual=product?analyses[0]?.actual||{}:{};
  const after=product?analyses[0]?.correction?.values||{}:{};
  const goalCurrent = Boolean(period.plan&&goal.valid&&goal.deadline===period.after.end&&goal.deadline>=today);
  const metric=goal.metric||"";
  const firstGap=analyses.find(row=>row.reason);
  const missing=(firstGap?product?firstGap.reason:`${firstGap.product.name}: ${firstGap.reason}`:"")||period.why||
    (!gsfV14Measure(values[metric])?"Не хватает подтверждённого измерения выбранного показателя.":"");
  const reach=goalCurrent?g8MetricReachedV3(values[metric],{value:goal.target},metric):null;
  const {stages,sourceContext}=nowGuideWithReadPass(()=>{
    const sourceContext=gsfV14ScopedSources(workspace,scopeId);
    const readiness=window.guruStrategyScopeAssessment(product?"product":"company",scopeId);
    return {sourceContext,stages:gsfV14Evidence(readiness,sourceContext)};
  });
  const passport=guruPassportApiFacts(workspace,product?.id||"");
  const passportRows=gsfV14PassportRows(workspace,scopeId,period,today,passport);
  const selectedPassport=[...new Map(passportRows.filter(row=>GuruPassportPeriods.equal(row.period,period.before)||
    GuruPassportPeriods.equal(row.period,period.after)).map(row=>[JSON.stringify([row.source,row.period,row.revision,row.method]),row])).values()];
  const liveWebmaster=guruPassportSourceViews.get(workspace);
  const webStatus=liveWebmaster?.info?.webmaster;
  const currentWebmaster=(!liveWebmaster?.checked || Boolean(webStatus?.connectionId)) &&
    (!webStatus || webStatus.connectionId===guruPassportSourceRead(workspace).entries?.webmaster?.connectionId &&
    webStatus.status!=="reauthorize" && (!webStatus.binding || webStatus.binding.access==="available"));
  const partial=period.plan && currentWebmaster ? passport.current.filter(row=>row.scope===scopeId && row.source==="webmaster" &&
    row.complete===false && !row.method?.sampled && row.period?.start<=period.before.end && row.period?.end>=period.before.start &&
    (!scopeId || passport.landing?.confirmed && row.method.url===passport.landing.url)) : [];
  const estimates=gsfV14Estimates(passportRows,period,product && analyses[0]);
  const latestFact=passportRows.slice().sort((a,b)=>b.period.end.localeCompare(a.period.end))[0];
  const activities=gsfV14Calendar(workspace,scopeId,period,sourceContext);
  const campaignIds=product?analyses[0]?.context?.campaigns?.map(row=>row.id)||[]:
    (workspace.gate5?.campaignRegistry||[]).map(row=>row.id);
  return {workspace,scopeId,product,data,holder,period,goal,goalCurrent,metric,values,actual,after,reach,
    analyses,stages,sourceContext,partial,missing,campaignIds,selectedPassport,estimates,latestFact,activities,today};
}

function gsfV14GoalTarget(model, field) {
  if (model.product && model.goal.present && !model.goal.directGoalV1 && field!=="budget") {
    const records=model.analyses[0]?.context.projected?.goals || g8ProductDataV3(model.product).projected.goals || [];
    const record=records.slice().sort((a,b)=>g8TextV3(b.updatedAt||b.createdAt).localeCompare(g8TextV3(a.updatedAt||a.createdAt)))[0];
    if(record)return gsfV14Target("gate-5","gate5-goal-v1",model.scopeId,{recordId:record.id});
  }
  if (model.product) return gsfV14Target("gate-0","gsf-product-goal",model.scopeId,{field});
  const primary=model.workspace.project?.companyGoalsV360?.find(row=>row.is_primary&&!row.archived_at);
  return gsfV14Target("gate-0","gate0-company-goal","",{cardId:G8_PROJECT_GOAL_CARD_ID,
    goalId:primary?.id,field:({metric:"goalMetric",target:"goalTargetValue",end:"goalDeadline",budget:"goalBudget"})[field]});
}

function gsfV14Guidance(model) {
  const {scopeId,goal,period}=model;
  const scope=model.product?.name||"компании";
  const goalField=!goal.metric?"metric":!goal.targetRecord?.valid?"target":"end";
  const goalTarget=gsfV14GoalTarget(model,goalField);
  const fields=[!goal.metric&&"показатель",!goal.targetRecord?.valid&&"целевое значение",
    period.plan && goal.deadline!==period.after.end && "срок до "+gsfV14Date(period.after.end)].filter(Boolean);
  const result=[];
  const add=(id,name,action,basis,target)=>result.push({id,stage:"aware",name,action,basis,target,
    decision:"Проверить",effect:"После сохранения Gate 5 повторно проверит расчёт."});
  if(!period.plan) add("set-period","Задать период прогноза",
    "Укажите дату изменений и выберите длительность в блоке «Цель и период».",period.why,
    gsfV14Target("gate-3","gsf-period",scopeId,{field:!GuruPassportPeriods.valid(period.change)?"change":"duration"}));
  if(!goal.valid || period.plan && !model.goalCurrent && period.after.end>=model.today) {
    const multiple=scopeId && !g5DirectBusinessGoal(model.workspace,scopeId) && g5DirectProductGoals(model.workspace,scopeId).length>1;
    add("set-goal","Уточнить бизнес-цель",multiple?"В Gate 0 откройте бизнес-цель продукта и выберите основную запись.":
      "В "+guruGateLabel(goalTarget.gateId)+" откройте цель для «"+scope+"». Выберите показатель, укажите целевое значение и срок"+
        (period.plan?" "+gsfV14Date(period.after.end):"")+". Сохраните цель.",
      multiple?"Сохранено несколько целей продукта.":"Для проверки достижения цели укажите "+(fields.join(", ")||"даты выбранного периода")+".",goalTarget);
  }
  if(!period.plan)return result;
  const analysis=model.analyses[0];
  if(model.product && period.after.end>=model.today && !analysis?.parameters.budget?.valid)
    add("set-budget","Указать бюджет периода",
      "В бизнес-цели продукта задайте начало и срок "+gsfV14Range(period.after)+". Введите согласованную сумму в поле «Допустимый бюджет, ₽» и сохраните цель.",
      "Для бюджетного прогноза продукта нет подтверждённой суммы на этот период.",gsfV14GoalTarget(model,"budget"));
  const needsHistory=!model.analyses.some(item=>item.rows.length) || !Object.values(model.values).some(gsfV14Measure);
  if(needsHistory && !Object.keys(model.estimates).length)
    add("load-measurements","Проверить измерения Паспорта",
      "В Паспорте откройте «Период оценки» для "+scope+". Выберите "+period.n+" дн., укажите дату изменений "+
      gsfV14Date(period.change)+" и сверьте даты и полноту показателей подключённых источников.",
      "Для расчёта нужны показы и клики Директа либо визиты Метрики за "+gsfV14Range(period.before)+
      (period.elapsed?". Для прошедших дней также нужен факт за "+gsfV14Range({start:period.after.start,end:gsfV14Shift(period.after.start,period.elapsed-1)}):"")+"."+
      (model.latestFact?" Последний полный срез Паспорта: "+gsfV14Range(model.latestFact.period)+".":""),
      gsfV14Target("project","passport-metrics-v14",scopeId,{field:"change"}));
  if(["leads","sales","cpl","cpa","revenue","roi","profit"].includes(model.metric) &&
    !gsfV14Measure(model.values[model.metric]) && !model.estimates[model.metric]) {
    const leads=["leads","cpl"].includes(model.metric);
    const fields=leads?"расход, клики и подтверждённые заявки":"расход и оплаченные заказы, для выручки — суммы оплат, для прибыли — также маржу";
    add("measure-outcome","Связать факт с целью",
      "В разделе оценки выберите кампанию для «"+scope+"». Сверьте "+fields+" за "+gsfV14Range(period.before)+
      " и загрузите отчёт для той же кампании и периода.",
      "Для показателя «"+gsfV14Labels[model.metric]+"» нужна единая серия по этой области оценки.",
      gsfV14Target("gate-5","gate5-import-v3",scopeId,{block:"input",campaignId:model.product?analysis?.context.campaignId||"":""}));
  }
  return result;
}

function gsfV14Decisions(model) {
  const productId=model.scopeId;
  const rows=new Map();
  for(const [stage] of gsfV14Stage) rows.set(stage,[]);
  for (const row of gsfV14ContentDecisions(model)) rows.get(row.stage).push(row);
  const analysis=model.product?model.analyses[0]:null;
  const subject=analysis?.context?.campaignId||"";
  const performance=gsfV14Target("gate-5","gate5-import-v3",productId,{block:"input",campaignId:subject});
  const action=gsfV14Target("gate-4",productId?"gate4-product-stage":"gate4-company-stage",productId,{stage:"advocate"});
  const productLimits=model.product?analysis?.goal:model.goal;
  const allowed=productLimits?.allowedCost;
  const key=model.metric==="sales"?"cpa":model.metric==="leads"?"cpl":"";
  if(key&&gsfV14Measure(allowed)&&gsfV14Measure(model.values[key])&&model.values[key]>allowed) {
    rows.get("act").unshift({id:"cost-limit",stage:"act",name:key.toUpperCase()+" выше предела",decision:"Изменить",
      action:"Проверить расходы по группам, убрать расширения, не приносящие подтверждённых целевых действий, и повторно измерить стоимость.",
      basis:`${key.toUpperCase()} ${gsfV14Format(key,model.values[key])}, допустимо ${gsfV14Format(key,allowed)}.`,
      effect:"Эффект требует измерения.",target:performance});
  }
  if(analysis?.correction) rows.get("aware").unshift({id:"adjust-budget",stage:"aware",name:"Бюджет периода",
    decision:"Изменить",action:`Согласовать бюджет не выше ${gsfV14Format("spend",analysis.correction.budget)}.`,
    basis:`План ${gsfV14Format("spend",analysis.parameters.budget.value)} превышает лимит цели того же периода.`,
    effect:gsfV14Measure(model.values[model.metric])&&gsfV14Measure(model.after[model.metric])
      ? `Условный эффект по модели при прежней эффективности: ${gsfV14Delta(model.metric,model.after[model.metric],model.values[model.metric])}.`
      : "Эффект требует измерения.",target:g8SourceTargetV3({key:"budget"},analysisAdapter(analysis))});
  if(!rows.get("advocate").length && (model.sourceContext.facts.repeat?.value || gsfV14Measure(model.values.sales))) rows.get("advocate").push({id:"validate-referrals",stage:"advocate",
    name:"Повторные покупки и рекомендации",decision:"Проверить",action:"Отделить повторные и реферальные покупки в учёте и проверить их связь с объектом.",
    basis:"Нет отдельной сопоставимой серии для реферальных или повторных продаж.",effect:"Эффект требует измерения.",target:action});
  // A diagnostic is not an implemented intervention. Do not call a
  // budget-only calculation a joint result when another change is unmeasured.
  if ([...rows.values()].flat().some(row=>row.decision==="Изменить"&&row.id!=="adjust-budget")) model.after={};
  rows.get("aware").unshift(...gsfV14Guidance(model));
  return rows;
}

function analysisAdapter(analysis) {
  return {context:{...analysis.context,product:analysis.product},parameters:analysis.parameters};
}

function gsfV14Format(key,value) {
  if(!gsfV14Measure(value))return "Недостаточно данных";
  const unit=["ctr","clickToLead","roi"].includes(key)?"%":
    ["spend","revenue","profit","cpl","cpa","cpc","budget"].includes(key)?" ₽":"";
  return new Intl.NumberFormat("ru-RU",{maximumFractionDigits:2}).format(value)+unit;
}
function gsfV14Delta(key, after, before) {
  if(!gsfV14Measure(after)||!gsfV14Measure(before))return "—";
  const delta=after-before;
  if(Math.abs(delta)<1e-8)return "Без изменений";
  return (delta>0?"+":"")+gsfV14Format(key,delta).replace(/%$/," п. п.");
}
function gsfV14Date(value) {
  return GuruPassportPeriods.valid(value)?value.split("-").reverse().join("."):"Не определено";
}
function gsfV14Range(period) {
  return GuruPassportPeriods.length(period)?gsfV14Date(period.start)+" – "+gsfV14Date(period.end):"Не определено";
}
function gsfV14Signature(model,row) {
  return JSON.stringify([model.workspace.project?.id,model.scopeId,model.metric,model.goal?.target,
    model.goal?.deadline,GuruPassportPeriods.signature(model.period.plan),row.id,row.decision,row.basis,row.action,row.effect,
    model.analyses.map(result=>[result.context.campaignId,result.rows.map(fact=>[fact.id,fact.axis,fact.updatedAt]),
      result.actualRows?.map(fact=>[fact.id,fact.axis,fact.updatedAt]), result.parameters.budget?.value,
      Object.values(result.values).map(value=>gsfV14Measure(value)?value:null)])]);
}

function gsfV14HistoryActual(model,row) {
  const period=row.forecastPeriod||row.period;
  if(!GuruPassportPeriods.length(period)||period.end>=model.today)return null;
  const before = row.baselinePeriodV14||period;
  const request = {plan:{},before,after:period};
  const ambiguous=g8CompanyAmbiguousCampaigns(model.workspace.gate5?.campaignRegistry||[]);
  const match=(productId,campaignId,axis,margin)=>{
    const product=guruV194Product(productId,model.workspace);
    if(!product||!campaignId||!axis)return null;
    return gsfV14Product(product,request,model.today,model.workspace,ambiguous,{exactCampaign:campaignId,axis,margin}).values;
  };
  if(model.product) {
    let axis=row.measurementAxisV14;
    if(!axis&&row.campaignId&&row.product_id===model.scopeId&&row.sourceSnapshotIds?.length&&row.tool){
      const ctx=g8CampaignContextV3(model.product,{campaignId:row.campaignId});
      const reports=ctx.campaign?.id===row.campaignId?gsfV14TypedCampaign(model.product,ctx,model.workspace):[];
      const indexed=new Map(reports.map(item=>[item.id,item]));
      const original=row.sourceSnapshotIds.map(id=>indexed.get(id));
      if(original.every(fact=>fact&&fact.axis===original[0].axis&&fact.measurement.tool===row.tool&&
        fact.measurement.currency===row.currency&&fact.measurement.timeZone===row.timeZone&&
        fact.measurement.conversionDefinition===row.metricDefinition))axis=original[0].axis;
    }
    const values=match(row.product_id,row.campaignId,axis,row.inputs?.find(value=>value.key==="margin")?.value);
    return values?.[row.metric];
  }
  const items=row.contributions||[];
  if(!items.length||new Set(items.map(item=>item.product_id)).size!==items.length)return null;
  const values=gsfV14Company(items.map(item=>{
    let axis=item.measurementAxisV14;
    if(!axis&&["spend","clicks","impressions"].includes(row.metric)){
      const product=guruV194Product(item.product_id,model.workspace);
      const context=product&&g8CampaignContextV3(product,{campaignId:item.campaign_id});
      if(context?.campaignId===item.campaign_id)
        axis=gsfV14FactsFor(gsfV14TypedCampaign(product,context,model.workspace),period)[0]?.axis;
    }
    return {product:{id:item.product_id},values:match(item.product_id,item.campaign_id,axis,item.marginPercent)||{}};
  }));
  return values[row.metric];
}

function gsfV14Probability(model, adjusted) {
  const analysis=model.product&&model.analyses[0];
  const budget=adjusted?analysis?.correction?.budget:analysis?.parameters.budget?.value;
  if(!analysis?.rows.length||!model.period.plan||!model.goalCurrent||model.period.after.start<model.today||
    !["leads","sales"].includes(model.metric)||!gsfV14Measure(budget)||budget<=0)return null;
  const axis=analysis.rows[0].axis;
  const comparable=analysis.evidence.filter(row=>row.axis===axis&&row.periodEnd<=model.period.before.end&&
    GuruPassportPeriods.length({start:row.periodStart,end:row.periodEnd})===model.period.n&&row.spend.valid&&
    row.spend.value===budget&&row[model.metric]?.valid);
  const unique=g8NonOverlappingV3(comparable);
  if(unique.length<3)return null;
  const samples=g8OutcomeSamplesV3(unique,model.metric,budget,{});
  if(samples.length<3)return null;
  return {percent:100*samples.filter(value=>g8MetricReachedV3(value,{value:model.goal.target},model.metric)).length/samples.length,count:samples.length};
}

function gsfV14SearchVerdictHtml(last, refs) {
  const blockers = last.blockers || [];
  const followup = last.followup;
  const list = blockers.map(row => `<li>${escapeHtml(row.title)} ${refs.link(row.target,"Открыть место исправления")}</li>`).join("");
  return `<strong>Допуск Aladdin · Поиск</strong>
    <p>${escapeHtml(list ? "Допуск заблокирован." : last.verdict)}</p>
    ${list ? `<ul>${list}</ul>` : ""}${followup ? refs.link(followup.target,followup.title) : ""}`;
}

function gsfV14Command(model, refs, decisions) {
  const {goal,period,goalCurrent,metric}=model;
  const analysis=model.product?model.analyses[0]:null;
  const productId=model.scopeId;
  const searchVerdict = productId && state.ui?.nowGuideV1?.goal === "search-launch" && nowGuideArea().productId === productId
    ? `<div class="method" data-gsf-search-verdict tabindex="-1">${gsfV14SearchVerdictHtml(nowGuidePlainRead(view => nowGuideSearchRoute(view,productId)).at(-1),refs)}</div>` : "";
  const guidance=decisions.get("aware").filter(row=>["set-period","set-goal","set-budget","load-measurements","measure-outcome"].includes(row.id));
  const goalLink=guidance.find(row=>row.id==="set-goal")?.target || gsfV14GoalTarget(model,"metric");
  const passportLink=gsfV14Target("project","passport-metrics-v14",productId);
  const campaignLink=gsfV14Target("gate-4",productId?"gate4-product-stage":"gate4-company-stage",productId,{stage:"act"});
  const calendarLink=gsfV14Target("gate-6","calendar",productId);
  const limit=metric==="leads"&&goal.allowedCostRecord?.valid?goal.allowedCost:NaN;
  const budget=model.product?analysis?.parameters.budget?.value:
    model.analyses.length&&model.analyses.every(row=>row.parameters.budget?.valid)
      ?model.analyses.reduce((sum,row)=>sum+row.parameters.budget.value,0):NaN;
  const past=period.plan&&period.after.end<model.today;
  const goalLabel=gsfV14Labels[metric]||"Не определена";
  const target=goalCurrent?goal.target:NaN;
  const sources=[
    refs.link(passportLink,"Паспорт проекта"), refs.link(analysis?.context?.needsSelection?gsfV14Target("gate-5","gate5-import-v3",productId,{block:"input"}):campaignLink,"Кампании"),refs.link(calendarLink,"Календарь"),
    ...["cpc","cpl","averageCheck","margin"].filter(key=>analysis?.parameters[key]?.valid||["cpc","margin"].includes(key))
      .map(key=>analysis?refs.link(g8SourceTargetV3({key},analysisAdapter(analysis)),gsfV14Labels[key]||"Юнит-экономика"):""),
  ].filter(Boolean);
  const inputRecords=model.product?Object.values(analysis?.parameters||{}).filter(param=>param?.valid&&param.kind==="fact"):
    [];
  const facts=model.selectedPassport.flatMap(row=>[["organicImpressions","Органические показы"],["traffic","Визиты"],["clicks","Рекламные клики"]]
    .flatMap(([key,label])=>gsfV14Measure(row.metrics?.[key])?[{label,value:row.metrics[key],source:row.source,range:gsfV14Range(row.period)}]:[]));
  const hints={target:"Укажите значение и срок в бизнес-цели",budget:"Нужен бюджет на период прогноза",claimed:"Укажите допустимую стоимость заявки в цели"};
  const readout=(label,value,id)=>`<label class="g1-field">${escapeHtml(label)}<input class="g1-input" id="${id}" type="number" readonly value="${gsfV14Measure(value)?escapeAttr(value):""}" placeholder="${hints[id]}"></label>`;
  const total=(after=false)=>{
    const values=after?model.after:model.values;
    const availableKey=["leads","sales","traffic","clicks","targetVisits","pageviews","organicClicks","impressions","organicImpressions","spend","revenue"].find(
      key=>gsfV14Measure(model.values[key]) || model.estimates[key]);
    const key=metric || availableKey;
    const source=!after && !gsfV14Measure(values[key]) && model.estimates[key];
    const value=source?source.value:values[key];
    const state=gsfV14Measure(value)?past?"Фактический результат":source?"Оценка при сохранении темпа":
      !goalCurrent?"Цель не подтверждена на этот период":
        g8MetricReachedV3(value,{value:target},metric)?"Цель достижима по расчёту":"Ниже цели":"Недостаточно данных";
    const probability=!source&&(!after||gsfV14Measure(value))?gsfV14Probability(model,after):null;
    const next=guidance[0];
    const other=!after && !gsfV14Measure(value) && availableKey;
    const otherModel=other && gsfV14Measure(model.values[other]);
    const note=after?gsfV14Measure(value)?gsfV14Delta(key,value,model.values[key]):
      "Численный эффект появится при подтверждённом изменении бюджета и измеренной эффективности.":
      source?source.note:gsfV14Measure(value)?analysis?.calculation?.route||"По подтверждённым данным выбранного объекта.":
      [model.missing,other && (gsfV14Labels[other]+" · "+gsfV14Format(other,otherModel?model.values[other]:model.estimates[other].value)+". "+
        (otherModel?analysis?.calculation?.route||"По подтверждённым данным.":model.estimates[other].note)),next?.basis].filter(Boolean).join(" ");
    return `<div class="global-status ${state==="Ниже цели"?"status-pill status-needs_review":"warn"}">${escapeHtml(state)}</div>
      <div class="kpis"><div class="kpi"><small>${escapeHtml(gsfV14Labels[key]||"Целевой показатель")}</small><b>${escapeHtml(gsfV14Format(key,value))}</b></div>
      <div class="kpi"><small>Вероятность достижения цели</small><b>${probability?escapeHtml(gsfV14Format("ctr",probability.percent)):"Не определена"}</b><small>${probability?`Эмпирическая доля по ${probability.count} периодам с тем же бюджетом.`:"Нет достаточной выборки сопоставимых периодов для этой цели."}</small></div></div>
      ${note?`<div class="sub">${escapeHtml(note)} ${!gsfV14Measure(value)&&next?refs.link(next.target,next.name):""}</div>`:""}`;
  };
  const n=period.plan?period.n:0;
  return `<section class="overview command" id="plan" aria-label="Цель, прогноз и рекомендации">
  <div class="command-part" id="command-goal"><div class="row"><h2>Цель и период</h2><span class="sub">${goal.valid?"Данные GURU":"Цель не подтверждена"}</span></div>
    <div class="goalgrid command-fields"><label class="g1-field">Цель<select class="g1-input" aria-label="Цель" disabled><option>${escapeHtml(goalLabel)}</option></select></label>${readout("Целевой показатель",target,"target")}</div>
    <div class="period-control"><div class="row"><span class="period-label">Период</span><span class="sub">${escapeHtml(period.status)}</span></div>
      <div class="period-fields"><label class="g1-field">Дата изменений<input class="g1-input" data-gsf-period="change" type="date" aria-label="Дата изменений" value="${escapeAttr(period.change)}"></label>
      <div><label class="g1-field">Длительность</label><div class="seg period-options" role="group" aria-label="Продолжительность">
      ${["7","14","28","custom"].map(value=>`<button type="button" class="small-btn" data-gsf-duration="${value}" aria-pressed="${value===period.duration}">${value==="custom"?"Своя":value+" дн."}</button>`).join("")}</div></div>
      <label class="g1-field">Дней<input class="g1-input" data-gsf-period="custom" type="number" min="1" max="550" step="1" ${period.duration==="custom"?"":"readonly"}
        aria-label="Количество дней" value="${escapeAttr(period.duration==="custom"?period.custom:period.duration)}"></label></div>
      <div class="period-pair"><div><small>Исходный период</small><b>${gsfV14Range(period.before)}</b></div><div><small>Период прогноза</small><b>${gsfV14Range(period.after)}</b></div></div>
      ${n?`<div class="track" aria-label="Прошедшие полные дни"><span class="good" style="width:${period.elapsed/n*100}%"></span></div><div class="sub">${period.elapsed} из ${n} дней завершено</div>`:`<div class="sub">${escapeHtml(period.why||"")}</div>`}
    </div><div class="method">${goal.valid?`Сохранённая цель: ${escapeHtml(gsfV14Format(metric,goal.target))} · срок ${gsfV14Date(goal.deadline)}. ${goalCurrent?"":"Сверьте срок с выбранным периодом. "}`:escapeHtml(guidance.find(row=>row.id==="set-goal")?.basis||"Укажите показатель и целевое значение.")+" "}${refs.link(goalLink,"Открыть цель")}</div>
  </div>
  <div class="command-part" id="command-inputs"><h2>Исходные показатели</h2>
    <div class="goalgrid command-fields">${readout("Бюджет на период, ₽",budget,"budget")}${readout("Желаемый CPL, ₽",limit,"claimed")}</div>
    <div class="input-evidence">${inputRecords.map(row=>`<span>${escapeHtml(row.label)} <b>${escapeHtml(g8UnitValueV3(row))}</b> · ${gsfV14Range({start:row.periodStart,end:row.periodEnd})}</span>`).join("")}
    ${facts.map(row=>`<span>${escapeHtml(row.label)} <b>${escapeHtml(gsfV14Format("",row.value))}</b> · ${escapeHtml(row.range)}</span>`).join("")}
    ${!inputRecords.length&&!facts.length?"<span>Нет сопоставимых измерений за точный период.</span>":""}
    <span>Кампании в реестре оценки: ${model.campaignIds.length}${model.product ? " · группы Поиска: закреплено "+model.sourceContext.search.length+", в черновике "+model.sourceContext.drafts.length : ""}</span>
    ${period.plan?`<span>Календарь: запланировано ${model.activities.filter(row=>row.status==="planned"||row.status==="working").length}, выполнено ${model.activities.filter(row=>row.status==="done").length}.</span>`:""}
    <span class="source-links">${sources.join(" · ")}</span></div>
  </div>
  <div class="command-part" id="summary"><h2>Прогноз Aladdin</h2>${searchVerdict}<div class="command-forecast" aria-live="polite">${total()}</div></div>
  <div class="command-part" id="command-recommendations"><div class="row"><h2>Рекомендации Aladdin</h2><button class="mini small-btn" type="button" data-gsf-reset>Сброс подтверждений</button></div>
    <div class="recommendation-links">${[...decisions.values()].flat().filter(row=>row.decision!=="Оставить").slice(0,4)
      .map(row=>refs.link(row.target,row.name)).join(" · ")}</div>
    <div class="command-forecast" aria-live="polite"><div class="forecast-label">После корректировок · совместная модель</div>${total(true)}</div>
  </div>
  </section>`;
}

function gsfV14Refs() {
  const sources=new Map();
  return {sources,link(target,label){
    if(!target?.gateId)return "";
    const key=JSON.stringify(target);
    if(!sources.has(key))sources.set(key,label);
    return `<button type="button" class="g8-link" data-gsf-source="${escapeAttr(key)}">${escapeHtml(label)}</button>`;
  }};
}

function gsfV14Stages(model, refs, decisions) {
  const rail=(stage, keys, adjusted)=>{
    const metrics=adjusted?model.after:model.values;
    const analysis=model.product?model.analyses[0]:null;
    const gap={
      aware:"Нужны показы и расходы за весь период для этого объекта.",
      appeal:"Для CPC и CTR нужны расходы, показы и клики из одного рекламного отчёта. Знаменатель должен быть больше нуля.",
      ask:"Для CPL и конверсии нужны расход, клики и подтверждённые заявки из одной кампании за совпадающие даты.",
      act:"Для расчёта продаж и выручки свяжите оплаченные заказы и выручку с кампанией за тот же период. Для прибыли нужна маржа.",
      advocate:"Выделите в учёте повторные заказы и продажи по рекомендации, укажите продукт и даты.",
    }[stage];
    const missingTarget=stage==="advocate"?gsfV14Target("gate-4",model.product?"gate4-product-stage":"gate4-company-stage",model.scopeId,{stage}):
      ["aware","appeal"].includes(stage)?gsfV14Target("project","passport-metrics-v14",model.scopeId,{field:"change"}):
      gsfV14Target("gate-5","gate5-import-v3",model.scopeId,{block:"input",campaignId:analysis?.context?.campaignId||""});
    const observations=adjusted?[]:keys.filter(key=>!gsfV14Measure(metrics[key])&&model.estimates[key]);
    const missing=keys.some(key=>!gsfV14Measure(metrics[key])&&!observations.includes(key));
    const method=[...new Set(observations.map(key=>model.estimates[key].note))];
    if(missing)method.push(adjusted?"Для оценки изменения нужен измеренный эффект корректировки.":gap);
    return `<div class="forecast-rail${adjusted?" after-result":""}">
      <div class="metric-caption"><span>${adjusted?"После корректировок":"Показатели"}</span><span>${adjusted?"Изменение":""}</span></div>
      <div class="metric-stack">${keys.map(key=>{
        const value=observations.includes(key)?model.estimates[key].value:metrics[key], available=gsfV14Measure(value);
        return `<div class="metric-row" data-gsf-metric="${key}"><span class="metric-name">${escapeHtml(gsfV14Labels[key])}</span>
          <span class="metric-value${available?"":" is-missing"}">${escapeHtml(gsfV14Format(key,value))}</span>
          <span class="metric-change">${adjusted?escapeHtml(gsfV14Delta(key,value,model.values[key])):""}</span></div>`;
      }).join("")}</div>
      ${method.length?`<div class="method">${escapeHtml(method.join(" "))} ${refs.link(missingTarget,"Открыть источник")}</div>`:""}
    </div>`;
  };
  return gsfV14Stage.map(([key,title,keys],index)=>{
    const stage=model.stages.find(row=>row.key===key);
    const list=decisions.get(key);
    const evidence=(stage?.entries||[]).map(entry=>
      `<div class="evidence-line"${entry.archiveId?` data-g3ro-archive-id="${escapeAttr(entry.archiveId)}" tabindex="-1"`:""}>
      <div class="name">${escapeHtml(entry.label)}<span class="tool-meta">${escapeHtml(entry.archive?"Сохранённая запись":entry.ready?"Готовность подтверждена":"Требует проверки")}</span></div>
      <div class="detail">${escapeHtml(entry.value||(!entry.ready&&entry.gap)||entry.source||"")} ${entry.archive?"":refs.link(entry.target,"Источник")}</div></div>`).join("");
    return `<section class="stage" id="stage-${key}" data-g3-product-stage="${key}" tabindex="-1">
      <div class="stagehead"><div class="num">A${index+1}</div><h2>${title}</h2><span class="status status-pill ${stage?.complete?"status-ready":"status-in_progress"}">${stage?.complete?"Готовность подтверждена":"Требует проверки"}</span></div>
      <div class="forecast-part"><h3>Текущий прогноз</h3><div class="forecast-layout"><div class="forecast-content"><div class="evidence-list">${evidence||'<div class="result-none">Нет подтверждённых инструментов.</div>'}</div></div>${rail(key,keys,false)}</div></div>
      <div class="forecast-part"><h3>Рекомендации Aladdin</h3><div class="forecast-layout"><div class="forecast-content"><div class="decision-list">${list.map(row=>{
        const signature=gsfV14Signature(model,row);
        const accepted=Boolean(model.data.recommendationConfirmationsV14?.some(confirmation=>confirmation.signature===signature&&!confirmation.withdrawnAt));
        return `<div class="decision-line"><div class="rec-head"><b>${escapeHtml(row.name)}</b><span class="rec-type ${row.decision==="Оставить"?"good":row.decision==="Изменить"?"bad":"warn"}">${row.decision}</span></div>
          <div class="rec-action">${escapeHtml(row.action)}</div><div class="rec-basis">${escapeHtml(row.basis)}</div><div class="rec-effect">${escapeHtml(row.effect)}</div>
          <div class="rec-foot">${refs.link(row.target,"Открыть источник")} <button type="button" class="rec-confirm small-btn" data-gsf-confirm="${escapeAttr(row.id)}"
          aria-pressed="${accepted}" ${accepted||!model.period.plan?"disabled":""}>${accepted?"Подтверждено ✓":"Подтвердить"}</button></div></div>`;
      }).join("")||'<div class="result-none">Недостаточно данных для рекомендации.</div>'}</div></div>${rail(key,keys,true)}</div></div>
    </section>`;
  }).join("");
}

function gsfV14History(model) {
  const withinProject=row=>!row.project_id||row.project_id===model.workspace.project?.id;
  const scoped=Array.isArray(model.data.history)?model.data.history.filter(row=>withinProject(row)&&
    (model.product?(!row.product_id||row.product_id===model.scopeId):!row.product_id)):[];
  const exports=g7ReportForecasts(model.scopeId).filter(withinProject);
  const known=new Set(scoped.map(row=>row.id).filter(Boolean));
  const history=[...scoped,...exports.filter(row=>!known.has(row.id))];
  return `<section id="history-panel"><h2>Прогноз и факт</h2>
  ${history.length?`<table class="table history"><thead><tr><th>Дата расчёта</th><th>Период</th><th>Цель</th><th>Прогноз</th><th>Факт</th></tr></thead>
  <tbody>${history.slice().reverse().map(row=>{
    const value=row.result?.value??row.forecastValue??row.value;
    const actual=gsfV14HistoryActual(model,row);
    const target=typeof row.target==="number"?row.target:row.target?.value;
    return `<tr data-gsf-history-id="${escapeAttr(row.id||"")}" tabindex="-1"><td>${gsfV14Date(String(row.createdAt||"").slice(0,10))}</td>
      <td>${gsfV14Range(row.forecastPeriod||row.period)}</td><td>${escapeHtml(gsfV14Format(row.metric,target))}</td>
      <td>${escapeHtml(gsfV14Format(row.metric,value))}</td><td>${gsfV14Measure(actual)?escapeHtml(gsfV14Format(row.metric,actual)):"Нет сопоставимого факта"}</td></tr>`;
  }).join("")}</tbody></table>`:'<p class="no-data">Нет сохранённых прогнозов.</p>'}
  </section>`;
}

function gsfV14StateSelection(workspace) {
  const current=guruV194Ui(workspace).selectedProductId||"";
  const prior=gsfV14Scopes.get(workspace);
  if(prior?.productId && prior.globalProduct!==current && activeView==="gate"){
    const productId=guruV194Product(current,workspace)?current:"";
    return {productId,globalProduct:current};
  }
  if(prior&&(!prior.productId||guruV194Product(prior.productId,workspace)))return prior;
  return {productId:activeGateId==="gate-8"&&guruV194Product(current,workspace)?current:"",globalProduct:current};
}

function gsfV14Render(message="") {
  if(!state||!gsfV14Open(activeGateId))return;
  const selection=gsfV14StateSelection(state);
  gsfV14Scopes.set(state,selection);
  const model=gsfV14Model(state,selection);
  const refs=gsfV14Refs(), decisions=gsfV14Decisions(model);
  const command=gsfV14Command(model,refs,decisions), stages=gsfV14Stages(model,refs,decisions);
  const products=guruV194Products(state), categories=guruV185Registry(state);
  const groups=new Map();
  for(const product of products) {
    const category=megaPlatformProductCategoryIds(product,state)[0]||"";
    if(!groups.has(category))groups.set(category,[]);
    groups.get(category).push(product);
  }
  const options=[...groups].map(([category,rows])=>`<optgroup label="${escapeAttr(categories.find(item=>item.id===category)?.name||"Без категории")}">
    ${rows.map(product=>`<option value="${escapeAttr(product.id)}"${model.scopeId===product.id?" selected":""}>${escapeHtml(product.name)}</option>`).join("")}</optgroup>`).join("");
  els.contentArea.innerHTML=`<div class="gsf-v14" data-gsf-workspace>
    <div class="toolbar"><select class="g1-input" data-gsf-context aria-label="Объект анализа"><option value="">Компания</option>${options}</select></div>
    <p class="gsf-message sub" role="status">${escapeHtml(typeof message==="string"?message:"")}</p>
    ${command}<h2 class="section-title">Маркетинговая воронка 5A</h2><p class="method">Подтверждение рекомендации не означает её выполнение.</p>
    <div class="gsf-stages">${stages}</div>${gsfV14History(model)}
    <section class="external" id="sources"><h2>Источники</h2>
      <p><a href="https://www.blackrock.com/aladdin/platforms/products/aladdin-risk" target="_blank" rel="noopener">BlackRock · Aladdin Risk</a> ·
      <a href="https://yandex.ru/support/direct/ru/impressions/budget-estimation" target="_blank" rel="noopener">Яндекс · Прогноз бюджета</a></p>
      ${[...refs.sources].map(([target,label])=>`<div class="source-row"><button type="button" class="g8-link" data-gsf-source="${escapeAttr(target)}">${escapeHtml(label)}</button>
        <span class="source-meta">${escapeHtml(JSON.parse(target).gateId==="project"?"Паспорт проекта":guruGateLabel(JSON.parse(target).gateId))}</span></div>`).join("")}
      <p class="method">${escapeHtml(GATE8_WORKBENCH_VERSION)} · клиентский путь 5A</p>
    </section>
  </div>`;
  els.contentArea.querySelector("[data-gsf-context]").value=model.scopeId;
  guruDebugEnsureToolbarButtonV119();
}

function gsfV14Snapshot(model) {
  const outcome=model.values[model.metric];
  if(!model.period.plan||!model.goalCurrent||model.period.after.end<model.today||!gsfV14Measure(outcome))return null;
  const common={id:makeId("g8-forecast"),project_id:model.workspace.project.id,createdAt:new Date().toISOString(),
    metric:model.metric,target:model.goal.target,period:{...model.period.after},baselinePeriodV14:{...model.period.before},
    modelVersion:GATE8_WORKBENCH_VERSION,value:outcome,complete:true};
  if(model.product) {
    const analysis=model.product?model.analyses[0]:null;
    if(!analysis?.context.campaignId||!analysis.rows.length)return null;
    return {...common,product_id:model.scopeId,productName:model.product.name,campaignId:analysis.context.campaignId,
      forecastValue:outcome,forecastPeriod:common.period,result:{value:outcome,unit:gsfV14Labels[model.metric]},scenario:"base",
      inputs:structuredClone(analysis.calculation.used),assumptions:[],measurementAxisV14:analysis.rows[0].axis,
      sourceSnapshotIds:analysis.rows.map(row=>row.id)};
  }
  if(!model.analyses.length||model.analyses.some(analysis=>!analysis.context.campaignId||!analysis.rows.length))return null;
  return {...common,contributions:model.analyses.map(analysis=>({
    product_id:analysis.product.id,campaign_id:analysis.context.campaignId,measurementAxisV14:analysis.rows[0].axis,
    marginPercent:analysis.parameters.margin?.value??null,value:analysis.values[model.metric],
  }))};
}

async function gsfV14Write(workspace, scope, mutation) {
  const id=String(workspace?.project?.id||"");
  if(!id)return false;
  const owned=()=>state===workspace&&String(activeProjectId)===id&&gsfV14Open(activeGateId)&&
    gsfV14Scopes.get(workspace)?.productId===scope.productId;
  return g6CalendarWithLock(id,async()=>{
    if(!owned())return false;
    await guruWorkspaceIdbWrites.get(id)?.catch(()=>false);
    const expected=await g6CalendarReadStored(id);
    const conflict=()=>{g6CalendarWriteConflicts.add(workspace);return false;};
    if(!owned()||g6CalendarUnconfirmed.has(workspace))return false;
    if(g6CalendarWriteConflicts.has(workspace)||guruPassportStorageConflict(workspace,expected))return conflict();
    const latest=gsfV14Model(workspace,scope);
    const changed=mutation(latest);
    if(!changed)return false;
    const basis=workspace.gate8Forecast;
    const current=()=>owned()&&workspace.gate8Forecast===basis;
    return guruCommitWorkspacePatch({workspace,projectId:id,expected,rejectConflict:conflict,diagnostic:()=>{},canWrite:current,
      snapshot(value){
        const root=value.gate8Forecast||{};
        return {...value,gate8Forecast:scope.productId?{...root,byProduct:{...root.byProduct,[scope.productId]:changed}}:
          {...root,companyForecast:changed}};
      },
      publish(confirmed){workspace.gate8Forecast=confirmed.gate8Forecast;}
    });
  });
}

function gsfV14Navigate(target) {
  if (target.kind==="gate1-unit-calculator-v3" && target.calculatorFieldId)
    return g8NavigateToSourceV3({...target,itemIndex:g8UnitItemIndexV3(target.productId)});
  if (target.kind==="gsf-message") return nowGuideOpen({id:"customer-message",unitId:"customer-message",kind:"gate4-message",
    scope:target.productId ? "product" : "company",productId:target.productId,gateId:"gate-4",
    selector:'[data-g4-message-scope="'+(target.productId ? "product" : "company")+'"] > summary'});
  if (target.kind==="gsf-publication") return g6CalendarRevealPlan(target.productId,"",target.ideaId,target.publicationId);
  if (target.kind==="gsf-article") return nowGuideOpen({id:"gate1-blog-v304-company",unitId:"gate1-blog-v304-company",
    kind:"gate4-blog",scope:"company",productId:"",gateId:"gate-4",
    selector:'[data-gate4-blog-scope="company"] [data-blog-source-v1="planned"][data-blog-id-v1="'+CSS.escape(target.articleId)+'"]'});
  if (target.kind==="search-editor") {
    const channel=nowGuidePlainRead(()=>g4LaunchChannels().find(g4IsYandexSearchChannel));
    if (channel) return nowGuideOpen({gateId:"gate-4",kind:"channel",scope:"product",productId:target.productId,id:channel.key});
    return guruNavigateToGate("gate-4");
  }
  if (target.kind==="gsf-search-tracking") {
    g5DirectOpenScope(target.campaignId || "",target.productId);
    requestAnimationFrame(() => {
      if (activeGateId!=="gate-5") return;
      const owner=els.contentArea.querySelector('[data-g5-direct-workspace][data-product-id="'+CSS.escape(target.productId)+'"]');
      const field=owner?.querySelector('[data-g5-direct-filter="campaignId"]');
      if (field) g3ProductJourneyRevealSource(field);
    });
    return;
  }
  if (["gsf-search-plan","gsf-search-check"].includes(target.kind)) {
    const channel=nowGuidePlainRead(()=>g4LaunchChannels().find(g4IsYandexSearchChannel));
    const key=CSS.escape(target.productId);
    const plan=target.kind==="gsf-search-plan";
    const selector=plan ? `[data-g4sp-product="${key}"][data-g4sp-context="conversionDefinition"]` :
      `[data-g4sb-product="${key}"][data-g4sb-launch-check="${CSS.escape(target.field)}"]`;
    if (channel) return nowGuideOpen({kind:"channel",gateId:"gate-4",scope:"product",productId:target.productId,id:channel.key},
      {selector,step:true,campaignStep:plan?"plan":"launch",campaignStepAttribute:"data-g4sb-step"});
    return g6CalendarOpenRelatedGate("gate-4",target.productId,selector);
  }
  if (target.kind==="gsf-search-group" || target.kind==="gsf-network-group") {
    const group=CSS.escape(target.groupId), key=CSS.escape(target.productId);
    const search=target.kind==="gsf-search-group";
    const selector=search ? '[data-g4sb-product="'+key+'"][data-g4sb-launch-group-toggle="'+group+'"]' :
      '[data-g4rsya-v458-product="'+key+'"][data-g4rsya-v458-group-card="'+group+'"]';
    const channel=nowGuidePlainRead(()=>g4LaunchChannels().find(search ? g4IsYandexSearchChannel : g4IsYandexRsyaChannel));
    if (channel) {
      const item={kind:"channel",gateId:"gate-4",scope:"product",productId:target.productId,id:channel.key,title:channel.channel};
      return nowGuideOpen(item,{selector,step:true,
        campaignStep:search ? "launch" : "groups",campaignStepAttribute:search ? "data-g4sb-step" : "data-g4rsya-v453-step"});
    }
    return g6CalendarOpenRelatedGate("gate-4",target.productId,selector);
  }
  if(target.metric || target.serviceId || target.comparison || target.kind==="gate0-company-segmentation" && target.recordId)
    return g4MessageOpenSource(target,guruV194Product(target.productId,state));
  if(target.kind==="gsf-period") {
    const selector=target.field==="change"?"[data-gsf-period=change]":"[data-gsf-duration]";
    return g3ProductJourneyRevealSource(els.contentArea.querySelector(selector));
  }
  if(target.kind==="passport-metrics-v14"){
    const workspace=state;
    guruPassportOpenMetrics(target.productId,target.field?"fixation":"current");
    if(target.field) {
      const focus=(attempt=0)=>{
        if(state!==workspace||activeView!=="project")return;
        const field=els.contentArea.querySelector(`[data-period-scope="${CSS.escape(target.productId||"")}"] [data-period-key="change"]`);
        if(field)g3ProductJourneyRevealSource(field);
        else if(attempt<20)requestAnimationFrame(()=>focus(attempt+1));
      };
      requestAnimationFrame(()=>focus());
    }
    return;
  }
  if(target.kind==="gsf-product-goal"){
    const product=guruV194Product(target.productId,state);
    if(!product)return;
    const ui=guruV194Ui(state);
    ui.selectedProductId=product.id;ui.selectedCategoryId=megaPlatformProductCategoryIds(product,state)[0]||"__uncategorized__";
    guruV194PersistProductSelectionV1(state);
    guruInvalidateGateViewCache();
    guruNavigateToGate("gate-0");
    g3ProductJourneyFocusSource(target);
    return;
  }
  if(target.gateId==="gate-6"){
    if(target.productId)g3ProductJourneyPrepareSource({gateId:"gate-4",kind:"gate4-product-stage",productId:target.productId,stage:"aware"});
    return guruNavigateToGate("gate-6");
  }
  if(target.gateId==="gate-5"||target.kind==="gate1-unit-calculator-v3"||target.kind==="gate4-forecast-input-v3")
    return g8NavigateToSourceV3(target);
  if(guruPassportOpenLegacyMetricTarget(target))return;
  g3ProductJourneyPrepareSource(target);
  guruInvalidateGateViewCache();
  guruNavigateToGate(target.gateId);
  g3ProductJourneyFocusSource(target);
}

function gsfV14SelectedModel() {
  return gsfV14Model(state,gsfV14Scopes.get(state));
}

function gsfV14Install() {
  renderGate3Redesign=gsfV14Render;
  renderGate8Forecast=gsfV14Render;
  const restore=guruRestoreCachedGateView;
  guruRestoreCachedGateView=function(gateId){
    return gsfV14Open(gateId)?false:restore.apply(this,arguments);
  };
  const lookup=g8FindSourceV3;
  g8FindSourceV3=function(target){
    if(gsfV14Open(activeGateId)&&target?.gateId==="gate-8"){
      const known=target.recordId?els.contentArea.querySelector(`[data-gsf-history-id="${CSS.escape(target.recordId)}"]`):null;
      return known||(target.field==="campaignId"
        ?[...els.contentArea.querySelectorAll(".input-evidence [data-gsf-source]")].find(node=>node.textContent==="Кампании")
        :els.contentArea.querySelector("[data-gsf-period=change]"));
    }
    return lookup.apply(this,arguments);
  };
  const prepare=g3ProductJourneyPrepareSource;
  g3ProductJourneyPrepareSource=function(target){
    const value=prepare.apply(this,arguments);
    if(gsfV14Open(target?.gateId)&&state&&
      (target.productId&&guruV194Product(target.productId,state)||target.kind==="report-forecast"&&!target.productId))
      gsfV14Scopes.set(state,{productId:target.productId||"",globalProduct:guruV194Ui(state).selectedProductId||""});
    return value;
  };
  const source=g3ProductJourneyFindSource;
  g3ProductJourneyFindSource=function(target){
    if(target?.kind==="gsf-product-goal"&&activeGateId==="gate-0"){
      const section=els.contentArea.querySelector(`[data-g5-direct-goal-editor][data-product-id="${CSS.escape(target.productId)}"]`);
      if (section) {
        const field = target.field === "end" && section.querySelector('[data-mode="weekly"]') ? "weeks" : target.field || "metric";
        return section.querySelector(`[name="${CSS.escape(field)}"]`) ||
          section.querySelector("[data-g5-direct-goal-primary], input, textarea, select") || section;
      }
    }
    if(gsfV14Open(activeGateId)&&target?.kind==="gsf-search-verdict")
      return els.contentArea.querySelector("[data-gsf-search-verdict]") || els.contentArea.querySelector("#summary");
    if(gsfV14Open(activeGateId)&&target?.kind==="gate3-journey")
      return els.contentArea.querySelector(target.stage?`#stage-${CSS.escape(target.stage)}`:"[data-gsf-context]");
    if(gsfV14Open(activeGateId)&&target?.kind==="report-forecast"&&target.recordId)
      return els.contentArea.querySelector(`[data-gsf-history-id="${CSS.escape(target.recordId)}"]`);
    return source.apply(this,arguments);
  };
  const nowReveal=nowGuideReveal34;
  nowGuideReveal34=function(item){
    if(gsfV14Open(activeGateId)&&gsfV14Open(item?.gateId)){
      const element=els.contentArea.querySelector(`#stage-${CSS.escape(item.id)}`)||els.contentArea.querySelector("#summary");
      if(element){element.scrollIntoView({block:"start"});return;}
    }
    return nowReveal.apply(this,arguments);
  };

  let inFlight=false;
  async function mutate(scope,callback,focus) {
    if(inFlight)return;
    const workspace=state;
    inFlight=true;
    const root=els.contentArea.querySelector("[data-gsf-workspace]");
    const controls=[...root.querySelectorAll("button[data-gsf-duration],button[data-gsf-confirm],button[data-gsf-reset],input[data-gsf-period],select[data-gsf-context]")].filter(node=>!node.disabled);
    controls.forEach(node=>{node.disabled=true;});
    root.setAttribute("aria-busy","true");
    root.querySelector(".gsf-message").textContent="Сохраняем изменения…";
    try{
      const saved=await gsfV14Write(workspace,scope,callback).catch(()=>false);
      if(state!==workspace||!gsfV14Open(activeGateId)||gsfV14Scopes.get(workspace)?.productId!==scope.productId)return;
      if(saved)guruInvalidateGateViewCache();
      gsfV14Render(saved?"":"Запись не подтверждена. Проверьте актуальную версию проекта и повторите.");
      if(focus)els.contentArea.querySelector(focus)?.focus({preventScroll:true});
    }finally{inFlight=false;root.removeAttribute("aria-busy");controls.forEach(node=>{node.disabled=false;});}
  }
  const inSection=event=>gsfV14Open(activeGateId)&&event.target?.closest?.("[data-gsf-workspace]");
  document.addEventListener("change",event=>{
    if(!inSection(event))return;
    if(event.target.matches("[data-gsf-context]")){
      const productId=event.target.value;
      const product=productId&&guruV194Product(productId,state);
      if(productId&&!product)return;
      if(product){
        const ui=guruV194Ui(state);
        ui.selectedProductId=productId;
        ui.selectedCategoryId=megaPlatformProductCategoryIds(product,state)[0]||"__uncategorized__";
        guruV194PersistProductSelectionV1(state);
      }
      gsfV14Scopes.set(state,{productId,globalProduct:guruV194Ui(state).selectedProductId||""});
      gsfV14Render();
      els.contentArea.querySelector("[data-gsf-context]")?.focus({preventScroll:true});
    }else if(event.target.dataset.gsfPeriod){
      const key=event.target.dataset.gsfPeriod, value=event.target.value;
      void adjust({[key]:value},`[data-gsf-period="${key}"]`);
    }
  },true);
  function adjust(changes,focus) {
    const scope=gsfV14Scopes.get(state);
    return mutate(scope,model=>{
      const settings={change:model.period.change,duration:model.period.duration,custom:model.period.custom,...changes};
      const record={forecastPeriodV14:settings};
      // Legacy dates and calculations remain untouched when editing the
      // evaluation horizon. An approved total never scales with day count.
      return scope.productId?{...model.data,compactV3:{...model.holder,...record}}:{...model.data,...record};
    },focus);
  }
  document.addEventListener("click",event=>{
    if(!inSection(event))return;
    const link=event.target.closest("[data-gsf-source]");
    if(link){gsfV14Navigate(JSON.parse(link.dataset.gsfSource));return;}
    const duration=event.target.closest("[data-gsf-duration]");
    if(duration){void adjust({duration:duration.dataset.gsfDuration},
      duration.dataset.gsfDuration==="custom"?"[data-gsf-period=custom]":`[data-gsf-duration="${duration.dataset.gsfDuration}"]`);return;}
    const button=event.target.closest("[data-gsf-confirm],[data-gsf-reset]");
    if(!button)return;
    const scope=gsfV14Scopes.get(state), requested=button.dataset.gsfConfirm;
    const shown=gsfV14SelectedModel();
    const chosen=[...gsfV14Decisions(shown).values()].flat().find(row=>row.id===requested);
    const shownSignature=chosen?gsfV14Signature(shown,chosen):"";
    void mutate(scope,model=>{
      const previous=model.data.recommendationConfirmationsV14||[];
      const now=new Date().toISOString();
      if(requested===undefined){
        if(!previous.some(row=>!row.withdrawnAt))return null;
        return {...model.data,recommendationConfirmationsV14:previous.map(row=>row.withdrawnAt?row:{...row,withdrawnAt:now})};
      }
      const row=[...gsfV14Decisions(model).values()].flat().find(item=>item.id===requested);
      const signature=row?gsfV14Signature(model,row):"";
      if(!signature||signature!==shownSignature||previous.some(item=>item.signature===signature&&!item.withdrawnAt))return null;
      const history=Array.isArray(model.data.history)?model.data.history:[];
      const snapshot=gsfV14Snapshot(model);
      const duplicate=snapshot&&history.some(item=>item.forecastBasisV14===signature||item.modelVersion===snapshot.modelVersion&&
        item.metric===snapshot.metric&&item.value===snapshot.value&&GuruPassportPeriods.equal(item.period,snapshot.period)&&
        JSON.stringify([item.measurementAxisV14,item.contributions,item.inputs])===JSON.stringify([snapshot.measurementAxisV14,snapshot.contributions,snapshot.inputs]));
      return {...model.data,recommendationConfirmationsV14:[...previous,{signature,unifiedGate:"gate-3",product_id:scope.productId,
        recommendationId:requested,decision:row.decision,period:{...model.period.after},confirmedAt:now}],
        ...(snapshot&&!duplicate?{history:[...history,{...snapshot,forecastBasisV14:signature}]}:{})};
    });
  },true);
  if(state&&activeView==="gate"&&gsfV14Open(activeGateId))gsfV14Render();
}


// The production Strategy renderer and Direct goal adapters are loaded by this point.
document.addEventListener("DOMContentLoaded",gsfV14Install,{once:true});


/* GURU-LEARNING-LOOP-V1 BEGIN
   Цикл обучения Gate 5 «Стратегия и прогнозирование»: 1 фиксация до запуска, 2 журнал исполнения,
   3 разбор промаха, 4 обновление модели, 5 решение, 6 база знаний.
   Данные продукта: gate8Forecast.byProduct[id].learningLoopV1 = {schema, locks[], journal[], reviews[]}.
   Записи только добавляются; существующие поля и история V14 не изменяются. */
const GLL_VERSION = "guru-learning-loop-v1";
const GLL_PRIOR_WEIGHT = 50;
const GLL_LINKS = [
  ["budget", "Бюджет", "money", ""],
  ["impressions", "Показы", "count", "aware"],
  ["ctr", "CTR", "rate", "appeal"],
  ["siteConversion", "Конверсия сайта (клик → заявка)", "rate", "act"],
  ["saleConversion", "Конверсия в продажу (заявка → продажа)", "rate", "act"],
  ["averageCheck", "Средний чек", "money", "act"],
];
const GLL_STAGES = {aware:"Узнал (Aware)", appeal:"Понравился (Appeal)", ask:"Изучает (Ask)", act:"Покупает (Act)"};
const GLL_MISS = {measurement:"Измерение", execution:"Исполнение", volume:"Объём", link:"Звено", external:"Внешний фактор"};
const GLL_JOURNAL_FIELDS = [
  ["date","Дата записи","date"],["spend","Потрачено, ₽","number"],["launchDate","Дата запуска","date"],
  ["publications","Публикаций","number"],["moderation","Объявления прошли модерацию","yesno"],
  ["goalOk","Цель Метрики срабатывает","yesno"],["testLeadOk","Тестовая заявка дошла до CRM","yesno"],
  ["impressions","Показы (если нет отчёта Директа)","number"],["clicks","Клики","number"],["leads","Заявки","number"],
  ["sales","Продажи","number"],["revenue","Выручка, ₽","number"],["bounce","Отказы, %","number"],
  ["external","Внешние факторы: сезонность, ставки конкурентов, спрос Вордстата","text"],["note","Комментарий","text"],
];

const GllMath = (() => {
  const isNum = value => typeof value === "number" && Number.isFinite(value);
  function lgamma(x) {
    const c = [676.5203681218851,-1259.1392167224028,771.32342877765313,-176.61502916214059,
      12.507343278686905,-0.13857109526572012,9.9843695780195716e-6,1.5056327351493116e-7];
    if (x < 0.5) return Math.log(Math.PI / Math.abs(Math.sin(Math.PI * x))) - lgamma(1 - x);
    x -= 1;
    let a = 0.99999999999980993;
    const t = x + 7.5;
    for (let i = 0; i < 8; i++) a += c[i] / (x + i + 1);
    return 0.5 * Math.log(2 * Math.PI) + (x + 0.5) * Math.log(t) - t + Math.log(a);
  }
  function betacf(x, a, b) {
    let c = 1, d = 1 - (a + b) * x / (a + 1);
    if (Math.abs(d) < 1e-300) d = 1e-300;
    d = 1 / d;
    let h = d;
    for (let m = 1; m <= 300; m++) {
      const m2 = 2 * m;
      let aa = m * (b - m) * x / ((a + m2 - 1) * (a + m2));
      d = 1 + aa * d; if (Math.abs(d) < 1e-300) d = 1e-300;
      c = 1 + aa / c; if (Math.abs(c) < 1e-300) c = 1e-300;
      d = 1 / d; h *= d * c;
      aa = -(a + m) * (a + b + m) * x / ((a + m2) * (a + m2 + 1));
      d = 1 + aa * d; if (Math.abs(d) < 1e-300) d = 1e-300;
      c = 1 + aa / c; if (Math.abs(c) < 1e-300) c = 1e-300;
      d = 1 / d;
      const delta = d * c;
      h *= delta;
      if (Math.abs(delta - 1) < 1e-12) break;
    }
    return h;
  }
  // Регуляризованная неполная бета-функция I_x(a,b) = P(p ≤ x) для p ~ Beta(a,b).
  function betaCdf(x, a, b) {
    if (x <= 0) return 0;
    if (x >= 1) return 1;
    const front = Math.exp(lgamma(a + b) - lgamma(a) - lgamma(b) + a * Math.log(x) + b * Math.log(1 - x));
    return x < (a + 1) / (a + b + 2) ? front * betacf(x, a, b) / a : 1 - front * betacf(1 - x, b, a) / b;
  }
  function betaQuantile(q, a, b) {
    let lo = 0, hi = 1;
    for (let i = 0; i < 80; i++) {
      const mid = (lo + hi) / 2;
      if (betaCdf(mid, a, b) < q) lo = mid; else hi = mid;
    }
    return (lo + hi) / 2;
  }
  // Квантиль нормального распределения (Acklam).
  function normQuantile(p) {
    const a = [-39.69683028665376,220.9460984245205,-275.9285104469687,138.357751867269,-30.66479806614716,2.506628277459239];
    const b = [-54.47609879822406,161.5858368580409,-155.6989798598866,66.80131188771972,-13.28068155288572];
    const c = [-0.007784894002430293,-0.3223964580411365,-2.400758277161838,-2.549732539343734,4.374664141464968,2.938163982698783];
    const d = [0.007784695709041462,0.3224671290700398,2.445134137142996,3.754408661907416];
    const low = 0.02425;
    if (p < low) { const q = Math.sqrt(-2 * Math.log(p));
      return (((((c[0]*q+c[1])*q+c[2])*q+c[3])*q+c[4])*q+c[5])/((((d[0]*q+d[1])*q+d[2])*q+d[3])*q+1); }
    if (p > 1 - low) { const q = Math.sqrt(-2 * Math.log(1 - p));
      return -(((((c[0]*q+c[1])*q+c[2])*q+c[3])*q+c[4])*q+c[5])/((((d[0]*q+d[1])*q+d[2])*q+d[3])*q+1); }
    const q = p - 0.5, r = q * q;
    return (((((a[0]*r+a[1])*r+a[2])*r+a[3])*r+a[4])*r+a[5])*q/(((((b[0]*r+b[1])*r+b[2])*r+b[3])*r+b[4])*r+1);
  }
  // P(X ≤ k) для X ~ Binomial(n, p).
  function binomCdf(k, n, p) {
    if (!isNum(k) || !isNum(n) || !isNum(p) || n < 0 || k < 0) return NaN;
    if (k >= n) return 1;
    if (p <= 0) return 1;
    if (p >= 1) return 0;
    let sum = 0;
    for (let i = 0; i <= Math.floor(k); i++)
      sum += Math.exp(lgamma(n + 1) - lgamma(i + 1) - lgamma(n - i + 1) + i * Math.log(p) + (n - i) * Math.log(1 - p));
    return Math.min(1, sum);
  }
  // Сколько кликов нужно, чтобы с вероятностью confidence увидеть хотя бы одно событие.
  const clicksForOne = (p, confidence = 0.95) => isNum(p) && p > 0 && p < 1 ? Math.ceil(Math.log(1 - confidence) / Math.log(1 - p)) : NaN;
  // Диапазон конверсии: Beta по факту исходного периода (или по прежней апостериорной оценке),
  // расширенный калибровкой: эффективный объём делится на factor².
  function rateRange(k, n, factor = 1, prior = null) {
    if (!isNum(k) || !isNum(n) || n < 0 || k < 0 || k > n || (!prior && n <= 0)) return null;
    let a = prior ? prior.a + k : k + 0.5, b = prior ? prior.b + n - k : n - k + 0.5;
    const f = isNum(factor) && factor > 1 ? factor : 1;
    a = Math.max(a / (f * f), 0.05); b = Math.max(b / (f * f), 0.05);
    return {p10:betaQuantile(0.1,a,b), p50:betaQuantile(0.5,a,b), p90:betaQuantile(0.9,a,b), a, b};
  }
  // Байесовское обновление: прежняя оценка p с весом weight наблюдений + k успехов из n.
  function updateRate(p, weight, k, n) {
    if (!isNum(p) || p <= 0 || p >= 1 || !isNum(k) || !isNum(n) || n < 0 || k < 0 || k > n) return null;
    const w = isNum(weight) && weight > 0 ? weight : GLL_PRIOR_WEIGHT;
    const a = p * w + k, b = (1 - p) * w + (n - k);
    return {prior:p, weight:w, k, n, a, b, mean:a / (a + b), p10:betaQuantile(0.1,a,b), p90:betaQuantile(0.9,a,b)};
  }
  // Диапазон объёма по разбросу дневного темпа исходного периода (нужно ≥3 наблюдений).
  function countRange(point, dailyRates, factor = 1) {
    if (!isNum(point)) return null;
    const rows = (dailyRates || []).filter(isNum);
    if (rows.length < 3) return {p10:null, p50:point, p90:null};
    const mean = rows.reduce((s, v) => s + v, 0) / rows.length;
    if (!(mean > 0)) return {p10:null, p50:point, p90:null};
    const sd = Math.sqrt(rows.reduce((s, v) => s + (v - mean) ** 2, 0) / (rows.length - 1));
    const half = 1.2816 * sd / mean * point * (isNum(factor) && factor > 1 ? factor : 1);
    return {p10:Math.max(0, point - half), p50:point, p90:point + half};
  }
  // Калибровка: если факт попадает в 80%-диапазон реже 80%, диапазоны расширяются.
  function calibrationFactor(hits, total) {
    if (!isNum(hits) || !isNum(total) || total < 5) return 1;
    const coverage = hits / total;
    if (coverage >= 0.8) return 1;
    const z = normQuantile((1 + Math.max(coverage, 0.05)) / 2);
    return Math.min(4, 1.2816 / z);
  }
  // Вес источника по числу случаев, когда он ближе к факту (сглаживание Лапласа).
  const sourceWeights = (hyp, aladdin) => { const h = (hyp + 1) / (hyp + aladdin + 2); return {hypothesis:h, aladdin:1 - h}; };
  function hash(text) {
    let h = 0x811c9dc5;
    for (let i = 0; i < text.length; i++) { h ^= text.charCodeAt(i); h = Math.imul(h, 0x01000193) >>> 0; }
    return h.toString(16).padStart(8, "0");
  }
  return {isNum, betaCdf, betaQuantile, normQuantile, binomCdf, clicksForOne, rateRange, updateRate, countRange,
    calibrationFactor, sourceWeights, hash};
})();

const gllRateParts = {ctr:["clicks","impressions"], siteConversion:["leads","clicks"], saleConversion:["sales","leads"]};

function gllPoint(item) {
  return item?.aladdin && GllMath.isNum(item.aladdin.p50) ? item.aladdin.p50 : GllMath.isNum(item?.hypothesis) ? item.hypothesis : null;
}

function gllFactValue(key, fact) {
  if (key === "budget") return fact.spend;
  if (key === "averageCheck") return GllMath.isNum(fact.revenue) && fact.sales > 0 ? fact.revenue / fact.sales : null;
  const parts = gllRateParts[key];
  if (parts) return GllMath.isNum(fact[parts[0]]) && fact[parts[1]] > 0 ? fact[parts[0]] / fact[parts[1]] : null;
  return GllMath.isNum(fact[key]) ? fact[key] : null;
}

// Сводка журнала: последнее непустое значение каждого поля (итог на дату записи).
function gllJournalSummary(entries) {
  const summary = {};
  for (const entry of entries || []) for (const [key] of GLL_JOURNAL_FIELDS)
    if (entry[key] !== undefined && entry[key] !== null && entry[key] !== "") summary[key] = entry[key];
  return summary;
}

// Шаги 3–5 для одного зафиксированного прогноза. Чистая функция: lock, fact, journal → разбор.
function gllDiagnose(lock, fact, journal = {}, options = {}) {
  const chain = lock.chain || {};
  const steps = [];
  const stop = (type, extra = {}) => ({type, ...extra});
  const leadsForecast = lock.derived?.leads || {};
  let outcome = "nodata";
  if (GllMath.isNum(fact.leads) && GllMath.isNum(leadsForecast.p50)) {
    const low = GllMath.isNum(leadsForecast.p10) ? leadsForecast.p10 : leadsForecast.p50;
    const high = GllMath.isNum(leadsForecast.p90) ? leadsForecast.p90 : leadsForecast.p50;
    outcome = fact.leads < low ? "miss" : fact.leads > high ? "above" : "hit";
  }
  let result = null;
  // 1. Данные.
  if (journal.goalOk === "no" || journal.testLeadOk === "no")
    result = stop("measurement", {text: journal.goalOk === "no" ? "Цель Метрики не срабатывает: факт заявок недостоверен." : "Тестовая заявка не дошла до CRM: факт заявок недостоверен."});
  else if (fact.leads === 0 && (journal.goalOk !== "yes" || journal.testLeadOk !== "yes"))
    result = stop("measurement", {text: "Ноль заявок, а работа цели Метрики и доставка тестовой заявки в CRM не подтверждены в журнале."});
  steps.push({key:"data", title:"Данные", status: result ? "problem" : journal.goalOk === "yes" && journal.testLeadOk === "yes" ? "ok" : "unconfirmed",
    text: result?.text || (journal.goalOk === "yes" && journal.testLeadOk === "yes" ? "Цель и доставка заявки подтверждены." : "Проверка цели и тестовой заявки не отмечена в журнале.")});
  if (!result && outcome === "nodata") {
    steps.push({key:"fact", title:"Факт", status:"nodata", text:"Недостаточно данных: нет факта заявок или прогноза заявок."});
    return {outcome, steps, missType:null, brokenStage:null};
  }
  if (!result && (outcome === "hit" || outcome === "above"))
    return {outcome, steps:[...steps, {key:"result", title:"Результат", status:"ok", text: outcome === "above" ? "Факт заявок выше диапазона прогноза." : "Факт заявок в диапазоне прогноза."}], missType:null, brokenStage:null};
  // 2. Исполнение.
  if (!result) {
    const budget = GllMath.isNum(chain.budget?.hypothesis) ? chain.budget.hypothesis : gllPoint(chain.budget);
    const spent = GllMath.isNum(fact.spend) ? fact.spend : null;
    if (journal.moderation === "no") result = stop("execution", {text:"Объявления не прошли модерацию."});
    else if (GllMath.isNum(budget) && budget > 0 && GllMath.isNum(spent) && spent < budget * 0.8)
      result = stop("execution", {text:`Потрачено ${gllFmt(spent,"money")} из ${gllFmt(budget,"money")} (меньше 80% бюджета): рекомендация выполнена не полностью.`});
    steps.push({key:"execution", title:"Исполнение", status: result ? "problem" : GllMath.isNum(spent) ? "ok" : "unconfirmed",
      text: result?.text || (GllMath.isNum(spent) ? `Потрачено ${gllFmt(spent,"money")}.` : "Расход не подтверждён ни отчётом, ни журналом.")});
  }
  // 3. Объём.
  if (!result) {
    const p = gllPoint(chain.siteConversion), n = fact.clicks, k = fact.leads;
    if (GllMath.isNum(p) && GllMath.isNum(n) && GllMath.isNum(k) && p > 0) {
      const chance = GllMath.binomCdf(k, n, p);
      if (chance >= 0.05) {
        const observed = n > 0 ? k / n : 0;
        const need = k === 0 ? GllMath.clicksForOne(p) :
          observed < p ? Math.ceil((1.645 * Math.sqrt(p * (1 - p)) / (p - observed)) ** 2) : NaN;
        result = stop("volume", {clicksNeeded: need, text:`При конверсии ${gllFmt(p,"rate")} и ${gllFmt(n,"count")} кликах получить ${k === 0 ? "ноль" : "не больше " + gllFmt(k,"count")} заявок можно с вероятностью ${gllFmt(chance,"rate")}. Данных мало: это ещё не доказательство, что гипотеза неверна.`});
      }
      steps.push({key:"volume", title:"Объём", status: result ? "problem" : "ok",
        text: result?.text || `Вероятность такого результата случайно — ${gllFmt(chance,"rate")}: объёма достаточно для вывода.`});
    } else steps.push({key:"volume", title:"Объём", status:"nodata", text:"Недостаточно данных: нет кликов или прогноза конверсии сайта."});
  }
  // 4. Звено: первый этап 5A, где факт ниже прогнозного диапазона.
  if (!result) {
    const order = [["impressions","aware"],["ctr","appeal"],["bounce","ask"],["siteConversion","act"],["saleConversion","act"],["averageCheck","act"]];
    for (const [key, stage] of order) {
      if (key === "bounce") {
        steps.push({key:"link-bounce", title:GLL_STAGES.ask, status:"nodata",
          text: GllMath.isNum(journal.bounce) ? `Отказы ${gllFmt(journal.bounce/100,"rate")}: прогнозного диапазона отказов нет, звено проверяется по конверсии сайта.` : "Недостаточно данных: поведение на сайте не измерено."});
        continue;
      }
      const item = chain[key], value = gllFactValue(key, fact);
      const low = item?.aladdin?.p10;
      if (!GllMath.isNum(value) || !GllMath.isNum(low)) {
        steps.push({key:"link-" + key, title:`${GLL_STAGES[stage]} · ${gllLabel(key)}`, status:"nodata", text:"Недостаточно данных: нет факта или прогнозного диапазона."});
        continue;
      }
      if (value < low) {
        result = stop("link", {stage, link:key, text:`${gllLabel(key)}: факт ${gllFmt(value,gllKind(key))} ниже диапазона ${gllFmt(low,gllKind(key))} – ${gllFmt(item.aladdin.p90,gllKind(key))}. Звенья ниже по воронке — следствие.`});
        steps.push({key:"link-" + key, title:`${GLL_STAGES[stage]} · ${gllLabel(key)}`, status:"problem", text:result.text});
        break;
      }
      steps.push({key:"link-" + key, title:`${GLL_STAGES[stage]} · ${gllLabel(key)}`, status:"ok", text:`Факт ${gllFmt(value,gllKind(key))} в диапазоне или выше.`});
    }
  }
  // 5. Внешние факторы.
  if (!result) {
    if (String(journal.external || "").trim()) result = stop("external", {text:`Внешний фактор: ${String(journal.external).trim()}`});
    steps.push({key:"external", title:"Внешние факторы", status: result ? "problem" : "nodata",
      text: result?.text || "Причина не найдена. Отметьте в журнале сезонность, ставки конкурентов или спрос Вордстата за этот период."});
  }
  return {outcome, steps, missType: result?.type || null, brokenStage: result?.stage || null, brokenLink: result?.link || null,
    clicksNeeded: result?.clicksNeeded ?? null, cause: result?.text || ""};
}

// Шаг 4: обновление оценок звеньев, попадание в диапазон, точность гипотезы и Aladdin.
function gllUpdate(lock, fact, diagnosis) {
  const rates = {};
  if (diagnosis.missType !== "measurement") for (const [key, [num, den]] of Object.entries(gllRateParts)) {
    const item = lock.chain?.[key], p = gllPoint(item);
    const weight = item?.aladdin?.a && item?.aladdin?.b ? Math.min(GLL_PRIOR_WEIGHT, item.aladdin.a + item.aladdin.b) : GLL_PRIOR_WEIGHT;
    const updated = GllMath.updateRate(p, weight, fact[num], fact[den]);
    if (updated) rates[key] = updated;
  }
  let hits = 0, total = 0, hypothesisWins = 0, aladdinWins = 0;
  if (diagnosis.missType !== "measurement") for (const [key] of GLL_LINKS) {
    const item = lock.chain?.[key], value = gllFactValue(key, fact);
    if (!GllMath.isNum(value)) continue;
    if (GllMath.isNum(item?.aladdin?.p10) && GllMath.isNum(item?.aladdin?.p90)) {
      total++; if (value >= item.aladdin.p10 && value <= item.aladdin.p90) hits++;
    }
    const h = item?.hypothesis, a = item?.aladdin?.p50;
    if (GllMath.isNum(h) && GllMath.isNum(a)) {
      const dh = Math.abs(h - value), da = Math.abs(a - value);
      if (dh < da) hypothesisWins++; else if (da < dh) aladdinWins++;
    }
  }
  return {rates, coverage:{hits, total}, sources:{hypothesis:hypothesisWins, aladdin:aladdinWins}};
}

// Шаг 5: решение на следующий цикл.
function gllDecision(lock, fact, diagnosis, update, goal = {}) {
  const allowed = goal.allowedCost;
  let stopChance = null;
  const target = goal.metric === "sales" ? "sales" : "leads";
  if (GllMath.isNum(allowed) && allowed > 0 && GllMath.isNum(fact.spend) && fact.clicks > 0 && GllMath.isNum(fact[target])) {
    const site = gllPoint(lock.chain?.siteConversion), sale = gllPoint(lock.chain?.saleConversion);
    const prior = target === "sales" ? (GllMath.isNum(site) && GllMath.isNum(sale) ? site * sale : null) : site;
    const posterior = GllMath.updateRate(prior, GLL_PRIOR_WEIGHT, fact[target], fact.clicks);
    // CPL (CPA) = CPC / p; P(стоимость > допустимой) = P(p < CPC / допустимая).
    if (posterior) stopChance = GllMath.betaCdf(fact.spend / fact.clicks / allowed, posterior.a, posterior.b);
  }
  const enough = diagnosis.missType !== "volume" && diagnosis.missType !== "measurement" && diagnosis.outcome !== "nodata";
  if (enough && GllMath.isNum(stopChance) && stopChance > 0.9)
    return {kind:"stop", title:"Остановить", stopChance, text:`Вероятность, что ${target === "sales" ? "продажа" : "заявка"} стоит дороже допустимых ${gllFmt(allowed,"money")}, — ${gllFmt(stopChance,"rate")}.`};
  if (diagnosis.outcome === "hit" || diagnosis.outcome === "above") if (!diagnosis.missType)
    return {kind:"scale", title:"Масштабировать", stopChance, text:"Факт попал в диапазон прогноза или выше."};
  if (diagnosis.missType === "volume") {
    const add = GllMath.isNum(diagnosis.clicksNeeded) && GllMath.isNum(fact.clicks) ? Math.max(0, diagnosis.clicksNeeded - fact.clicks) : null;
    return {kind:"volume", title:"Добрать объём", stopChance, clicksNeeded:diagnosis.clicksNeeded,
      text: GllMath.isNum(diagnosis.clicksNeeded) ? `Нужно около ${gllFmt(diagnosis.clicksNeeded,"count")} кликов при прежней конверсии${GllMath.isNum(add) ? `, то есть ещё ${gllFmt(add,"count")}` : ""}.` : "Нужно больше кликов при прежних условиях."};
  }
  if (diagnosis.missType === "measurement") return {kind:"fix", title:"Чинить звено: измерение", stopChance, text:"Исправить цель Метрики или передачу заявок в CRM и повторить период."};
  if (diagnosis.missType === "execution") return {kind:"fix", title:"Чинить звено: исполнение", stopChance, text:"Выполнить рекомендацию полностью (бюджет, запуск, модерация) и повторить период."};
  if (diagnosis.missType === "link") return {kind:"fix", title:`Чинить звено: ${GLL_STAGES[diagnosis.brokenStage] || ""}`, stopChance,
    text:`Следующий цикл тестирует только звено «${gllLabel(diagnosis.brokenLink)}».`};
  if (diagnosis.missType === "external") return {kind:"volume", title:"Добрать объём", stopChance, text:"Повторить цикл в сопоставимых внешних условиях."};
  return {kind:"nodata", title:"Недостаточно данных", stopChance, text:"Решение появится после факта заявок и проверки цепочки."};
}

// Шаг 6: нормы по нише и каналу из закрытых циклов проекта.
function gllKnowledge(workspace) {
  const groups = new Map();
  for (const data of Object.values(workspace?.gate8Forecast?.byProduct || {})) {
    for (const review of data?.learningLoopV1?.reviews || []) {
      const key = JSON.stringify([review.niche || "", review.channel || ""]);
      if (!groups.has(key)) groups.set(key, {niche:review.niche || "", channel:review.channel || "", cycles:0, hits:0, total:0,
        hypothesis:0, aladdin:0, misses:{}, sums:{impressions:0, clicks:0, leads:0, sales:0}});
      const group = groups.get(key);
      group.cycles++;
      group.hits += review.update?.coverage?.hits || 0;
      group.total += review.update?.coverage?.total || 0;
      group.hypothesis += review.update?.sources?.hypothesis || 0;
      group.aladdin += review.update?.sources?.aladdin || 0;
      if (review.diagnosis?.missType) group.misses[review.diagnosis.missType] = (group.misses[review.diagnosis.missType] || 0) + 1;
      if (review.diagnosis?.missType !== "measurement") for (const field of Object.keys(group.sums))
        if (GllMath.isNum(review.fact?.[field])) group.sums[field] += review.fact[field];
    }
  }
  return [...groups.values()].map(group => ({...group,
    calibration:GllMath.calibrationFactor(group.hits, group.total),
    weights:GllMath.sourceWeights(group.hypothesis, group.aladdin),
    norms:{ctr:group.sums.impressions > 0 ? group.sums.clicks / group.sums.impressions : null,
      siteConversion:group.sums.clicks > 0 ? group.sums.leads / group.sums.clicks : null,
      saleConversion:group.sums.leads > 0 ? group.sums.sales / group.sums.leads : null}}));
}

function gllLabel(key) { return GLL_LINKS.find(row => row[0] === key)?.[1] || key || ""; }
function gllKind(key) { return GLL_LINKS.find(row => row[0] === key)?.[2] || "count"; }
function gllFmt(value, kind) {
  if (!GllMath.isNum(value)) return "Недостаточно данных";
  const number = (v, digits) => new Intl.NumberFormat("ru-RU", {maximumFractionDigits:digits}).format(v);
  if (kind === "rate") return number(value * 100, value * 100 < 1 ? 2 : 1) + "%";
  if (kind === "money") return number(value, 0) + " ₽";
  return number(value, kind === "count" && value < 10 ? 2 : 0);
}
function gllRangeText(range, kind) {
  if (!range || !GllMath.isNum(range.p50)) return "Недостаточно данных";
  return GllMath.isNum(range.p10) && GllMath.isNum(range.p90)
    ? `${gllFmt(range.p10,kind)} – ${gllFmt(range.p50,kind)} – ${gllFmt(range.p90,kind)}` : `${gllFmt(range.p50,kind)} (диапазон: недостаточно данных)`;
}
function gllParse(value) {
  const text = String(value ?? "").replace(/\s/g, "").replace(",", ".");
  if (!text) return null;
  const number = Number(text);
  return Number.isFinite(number) && number >= 0 ? number : NaN;
}
function gllDate(value) { return GuruPassportPeriods.valid(value) ? value.split("-").reverse().join(".") : "Не определено"; }
function gllPeriodText(period) { return period?.start ? `${gllDate(period.start)} – ${gllDate(period.end)}` : "Не определено"; }
function gllLoop(data) {
  const loop = data?.learningLoopV1 || {};
  return {schema:1, locks:Array.isArray(loop.locks) ? loop.locks : [], journal:Array.isArray(loop.journal) ? loop.journal : [],
    reviews:Array.isArray(loop.reviews) ? loop.reviews : []};
}
function gllLockBody(lock) {
  return {product_id:lock.product_id, period:lock.period, goal:lock.goal, chain:lock.chain, derived:lock.derived, decisionPlan:lock.decisionPlan};
}

function gllContext(model) {
  const analysis = model.analyses?.[0] || null;
  const categoryId = typeof megaPlatformProductCategoryIds === "function" ? megaPlatformProductCategoryIds(model.product, model.workspace)[0] || "" : "";
  const niche = (typeof guruV185Registry === "function" ? guruV185Registry(model.workspace).find(row => row.id === categoryId)?.name : "") || "Без категории";
  const channel = analysis?.context?.campaign?.evaluation?.tool || "Канал не указан";
  return {analysis, niche, channel};
}

// Прогноз Aladdin по звеньям: исходный период + последняя апостериорная оценка + калибровка ниши и канала.
function gllAladdin(model, loop, knowledge) {
  const {analysis, niche, channel} = gllContext(model);
  const group = knowledge.find(row => row.niche === niche && row.channel === channel);
  const factor = group?.calibration || 1;
  const rows = analysis?.rows || [];
  const sum = key => rows.length && rows.every(row => row[key]?.valid) ? rows.reduce((s, row) => s + row[key].value, 0) : null;
  const totals = {impressions:sum("impressions"), clicks:sum("clicks"), leads:sum("leads"), sales:sum("sales"), revenue:sum("revenue")};
  const lastReview = loop.reviews.at(-1);
  const days = row => GuruPassportPeriods.length({start:row.periodStart, end:row.periodEnd}) || 1;
  const values = analysis?.values || {};
  const chain = {};
  chain.budget = GllMath.isNum(analysis?.parameters?.budget?.value) ? {p10:null, p50:analysis.parameters.budget.value, p90:null} : null;
  chain.impressions = GllMath.countRange(values.impressions, rows.map(row => row.impressions?.valid ? row.impressions.value / days(row) : NaN), factor);
  for (const [key, [num, den]] of Object.entries(gllRateParts)) {
    const posterior = lastReview?.update?.rates?.[key];
    const prior = posterior ? {a:posterior.a, b:posterior.b} : null;
    chain[key] = prior ? GllMath.rateRange(0, 0, factor, prior) : GllMath.rateRange(totals[num], totals[den], factor);
  }
  const checks = rows.filter(row => row.revenue?.valid && row.sales?.valid && row.sales.value > 0).map(row => row.revenue.value / row.sales.value);
  chain.averageCheck = GllMath.isNum(totals.revenue) && totals.sales > 0 ? GllMath.countRange(totals.revenue / totals.sales, checks, factor) : null;
  const site = chain.siteConversion;
  const clicks = values.clicks;
  const derived = {
    clicks:{p50:GllMath.isNum(clicks) ? clicks : null},
    leads:{p50:GllMath.isNum(values.leads) ? values.leads : null,
      p10:GllMath.isNum(clicks) && site ? clicks * site.p10 : null, p90:GllMath.isNum(clicks) && site ? clicks * site.p90 : null},
    sales:{p50:GllMath.isNum(values.sales) ? values.sales : null},
    revenue:{p50:GllMath.isNum(values.revenue) ? values.revenue : null},
  };
  return {chain, derived, factor, group, niche, channel, analysis};
}

function gllBuildLock(model, input, loop, knowledge) {
  if (!model.product) return "Выберите продукт.";
  if (!model.goal?.valid) return "Нельзя зафиксировать прогноз без цели: укажите показатель и целевое значение в цели продукта.";
  if (!model.period?.plan) return "Нельзя зафиксировать прогноз без точного периода.";
  if (model.period.after.start < model.today) return "Период прогноза уже начался: фиксация возможна только до запуска.";
  const forecast = gllAladdin(model, loop, knowledge);
  const chain = {};
  for (const [key, , kind] of GLL_LINKS) {
    const raw = input[key];
    if (Number.isNaN(raw)) return `Проверьте значение «${gllLabel(key)}».`;
    const hypothesis = raw === null || raw === undefined ? null : kind === "rate" ? raw / 100 : raw;
    if (kind === "rate" && hypothesis !== null && hypothesis > 1) return `«${gllLabel(key)}» не может быть больше 100%.`;
    const aladdin = forecast.chain[key] ? {...forecast.chain[key]} : null;
    chain[key] = {hypothesis, aladdin};
  }
  if (!Object.values(chain).some(item => GllMath.isNum(item.hypothesis) || GllMath.isNum(item.aladdin?.p50)))
    return "Недостаточно данных: нет ни гипотезы, ни прогноза Aladdin ни по одному звену.";
  const weights = forecast.group?.weights || GllMath.sourceWeights(0, 0);
  const lock = {id:makeId("gll-lock"), schema:1, modelVersion:`${GATE8_WORKBENCH_VERSION} + ${GLL_VERSION}`,
    lockedAt:new Date().toISOString(), project_id:model.workspace.project?.id || "", product_id:model.product.id, productName:model.product.name,
    campaignId:forecast.analysis?.context?.campaignId || "", axis:forecast.analysis?.rows?.[0]?.axis || "",
    niche:forecast.niche, channel:forecast.channel, calibrationFactor:forecast.factor, weights,
    goal:{metric:model.goal.metric || "", target:GllMath.isNum(model.goal.target) ? model.goal.target : null,
      deadline:model.goal.deadline || "", allowedCost:GllMath.isNum(model.goal.allowedCost) ? model.goal.allowedCost : null},
    period:{...model.period.after}, baselinePeriod:{...model.period.before},
    chain, derived:forecast.derived, decisionPlan:String(input.decisionPlan || "").trim()};
  lock.contentHash = GllMath.hash(JSON.stringify(gllLockBody(lock)));
  if (loop.locks.some(row => row.contentHash === lock.contentHash)) return "Такой прогноз уже зафиксирован.";
  return lock;
}

function gllFacts(model, lock, journal) {
  const fact = {spend:null, impressions:null, clicks:null, leads:null, sales:null, revenue:null};
  const source = {};
  try {
    const ambiguous = g8CompanyAmbiguousCampaigns(model.workspace.gate5?.campaignRegistry || []);
    const result = gsfV14Product(model.product, {plan:{}, before:lock.baselinePeriod, after:lock.period}, model.today, model.workspace, ambiguous,
      lock.campaignId ? {exactCampaign:lock.campaignId, axis:lock.axis || undefined} : {});
    const rows = result.actualRows || [];
    for (const key of Object.keys(fact)) if (rows.length && rows.every(row => row[key]?.valid)) {
      fact[key] = rows.reduce((s, row) => s + row[key].value, 0); source[key] = "Отчёт Директа";
    }
  } catch (error) { /* Факт отчёта недоступен: используется журнал. */ }
  for (const key of Object.keys(fact)) if (fact[key] === null && GllMath.isNum(journal[key])) { fact[key] = journal[key]; source[key] = "Журнал"; }
  return {fact, source};
}

function gllReview(model, lock, loop) {
  const journal = gllJournalSummary(loop.journal.filter(row => row.lockId === lock.id));
  const {fact, source} = gllFacts(model, lock, journal);
  const diagnosis = gllDiagnose(lock, fact, journal);
  const update = gllUpdate(lock, fact, diagnosis);
  const decision = gllDecision(lock, fact, diagnosis, update, lock.goal || {});
  return {journal, fact, source, diagnosis, update, decision};
}

function gllSection(model) {
  if (!model.product) return `<section id="learning-loop" class="gll"><h2>Цикл обучения</h2><p class="no-data">Выберите продукт: цикл обучения ведётся по продукту.</p></section>`;
  const loop = gllLoop(model.data);
  const knowledge = gllKnowledge(model.workspace);
  const forecast = gllAladdin(model, loop, knowledge);
  const block = !model.goal?.valid ? "Нет цели продукта (показатель и целевое значение)." : !model.period?.plan ? "Нет точного периода прогноза." :
    model.period.after.start < model.today ? "Период прогноза уже начался." : "";
  const weights = forecast.group?.weights || GllMath.sourceWeights(0, 0);
  const formRows = GLL_LINKS.map(([key, label, kind, stage]) => `<tr><td>${escapeHtml(label)}</td><td>${escapeHtml(GLL_STAGES[stage] || "—")}</td>
    <td><input class="g1-input" inputmode="decimal" data-gll-field="${key}" aria-label="${escapeAttr("Моя гипотеза: " + label + (kind === "rate" ? ", %" : ""))}" placeholder="${kind === "rate" ? "%" : kind === "money" ? "₽" : "шт."}"></td>
    <td>${escapeHtml(gllRangeText(forecast.chain[key], kind))}</td></tr>`).join("");
  const lockForm = `<details class="gll-step" data-gll-step="lock"${loop.locks.length ? "" : " open"}><summary><b>1. Фиксация до запуска</b></summary>
    <p class="method">Период: ${escapeHtml(gllPeriodText(model.period?.after))}. Цель: ${escapeHtml(model.goal?.valid ? `${model.goal.metric || ""} ${gllFmt(model.goal.target,"count")}` : "Недостаточно данных")}.
    Прогноз Aladdin: P10 – P50 – P90 (80%-диапазон)${forecast.factor > 1 ? `, расширен калибровкой ×${gllFmt(forecast.factor,"count")}` : ""}. Вес в нише «${escapeHtml(forecast.niche)}» / ${escapeHtml(forecast.channel)}: гипотеза ${gllFmt(weights.hypothesis,"rate")}, Aladdin ${gllFmt(weights.aladdin,"rate")}.</p>
    <div data-gll-form="lock"><table class="table"><thead><tr><th>Звено</th><th>Этап 5A</th><th>Моя гипотеза</th><th>Прогноз Aladdin</th></tr></thead><tbody>${formRows}</tbody></table>
    <label class="method">Что решили делать<textarea class="g1-input" data-gll-field="decisionPlan" rows="2"></textarea></label>
    <p><button type="button" class="small-btn" data-gll-action="lock" ${block ? "disabled" : ""}>Зафиксировать прогноз до запуска</button>
    ${block ? `<span class="method">${escapeHtml(block)}</span>` : `<span class="method">После фиксации прогноз нельзя изменить.</span>`}</p></div></details>`;
  const locks = loop.locks.slice().reverse().map(lock => gllLockView(model, lock, loop)).join("");
  return `<section id="learning-loop" class="gll" data-gll-root><h2>Цикл обучения</h2>
    <p class="method">Прогноз фиксируется до запуска по каждому звену и больше не редактируется. Разбор, обновление модели и решение считаются после окончания периода.</p>
    ${lockForm}${locks || '<p class="no-data">Нет зафиксированных прогнозов.</p>'}${gllKnowledgeView(knowledge)}</section>`;
}

function gllLockView(model, lock, loop) {
  const intact = GllMath.hash(JSON.stringify(gllLockBody(lock))) === lock.contentHash;
  const ended = lock.period?.end < model.today;
  const closed = loop.reviews.find(row => row.lockId === lock.id);
  const live = closed || (ended ? gllReview(model, lock, loop) : null);
  const fact = live?.fact || {};
  const rows = GLL_LINKS.map(([key, label, kind, stage]) => {
    const item = lock.chain?.[key] || {};
    const value = live ? gllFactValue(key, fact) : null;
    return `<tr><td>${escapeHtml(label)}</td><td>${escapeHtml(GLL_STAGES[stage] || "—")}</td><td>${escapeHtml(GllMath.isNum(item.hypothesis) ? gllFmt(item.hypothesis, kind) : "—")}</td>
      <td>${escapeHtml(gllRangeText(item.aladdin, kind))}</td><td>${escapeHtml(live ? gllFmt(value, kind) : "После периода")}</td></tr>`;
  }).join("");
  const leads = lock.derived?.leads;
  const journal = loop.journal.filter(row => row.lockId === lock.id);
  const journalRows = journal.map(entry => `<li>${escapeHtml(gllDate(entry.date || String(entry.at).slice(0,10)))}: ${escapeHtml(GLL_JOURNAL_FIELDS
    .filter(([key]) => key !== "date" && entry[key] !== null && entry[key] !== undefined && entry[key] !== "")
    .map(([key, label, type]) => `${label} — ${type === "yesno" ? (entry[key] === "yes" ? "да" : "нет") : entry[key]}`).join("; "))}</li>`).join("");
  const journalForm = `<div data-gll-form="journal" data-gll-lock="${escapeAttr(lock.id)}">${GLL_JOURNAL_FIELDS.map(([key, label, type]) =>
    `<label class="method">${escapeHtml(label)} ${type === "yesno" ? `<select class="g1-input" data-gll-field="${key}"><option value="">Не проверено</option><option value="yes">Да</option><option value="no">Нет</option></select>`
      : `<input class="g1-input" data-gll-field="${key}" ${type === "date" ? 'type="date"' : type === "number" ? 'inputmode="decimal"' : ""}>`}</label>`).join("")}
    <p><button type="button" class="small-btn" data-gll-action="journal" data-gll-lock="${escapeAttr(lock.id)}">Добавить запись</button></p></div>`;
  let review = `<p class="method">Разбор, обновление модели и решение будут доступны после ${escapeHtml(gllDate(lock.period?.end))}.</p>`;
  if (live) {
    const d = live.diagnosis, u = live.update, decision = live.decision;
    review = `<ol>${d.steps.map(step => `<li><b>${escapeHtml(step.title)}</b> — ${escapeHtml(step.status === "problem" ? "найдена причина" : step.status === "ok" ? "в порядке" : step.status === "unconfirmed" ? "не подтверждено" : "недостаточно данных")}. ${escapeHtml(step.text)}</li>`).join("")}</ol>
      <p><b>Тип промаха:</b> ${escapeHtml(d.missType ? GLL_MISS[d.missType] : d.outcome === "hit" || d.outcome === "above" ? "нет промаха" : "не определён")}</p>
      <p><b>4. Обновление модели:</b> ${escapeHtml(Object.entries(u.rates).map(([key, row]) => `${gllLabel(key)}: было ${gllFmt(row.prior,"rate")} (вес ${gllFmt(row.weight,"count")}), факт ${gllFmt(row.k,"count")} из ${gllFmt(row.n,"count")} → ${gllFmt(row.mean,"rate")} (${gllFmt(row.p10,"rate")} – ${gllFmt(row.p90,"rate")})`).join("; ") || "Недостаточно данных")}.
        Попадание в 80%-диапазон: ${u.coverage.hits} из ${u.coverage.total}. Ближе к факту: гипотеза — ${u.sources.hypothesis}, Aladdin — ${u.sources.aladdin}.</p>
      <p><b>5. Решение:</b> ${escapeHtml(decision.title)}. ${escapeHtml(decision.text)}</p>
      ${closed ? `<p class="method">Цикл закрыт ${escapeHtml(gllDate(String(closed.closedAt).slice(0,10)))}. Что изменили: ${escapeHtml(closed.changed || "—")}</p>`
        : `<div data-gll-form="close" data-gll-lock="${escapeAttr(lock.id)}"><label class="method">Что изменили в следующем цикле<textarea class="g1-input" data-gll-field="changed" rows="2"></textarea></label>
        <p><button type="button" class="small-btn" data-gll-action="close" data-gll-lock="${escapeAttr(lock.id)}">Закрыть цикл и сохранить в базу знаний</button></p></div>`}`;
  }
  return `<details class="gll-lock" data-gll-lock-id="${escapeAttr(lock.id)}"><summary><b>Прогноз от ${escapeHtml(gllDate(String(lock.lockedAt).slice(0,10)))}</b> · ${escapeHtml(gllPeriodText(lock.period))}
    · заявки ${escapeHtml(gllRangeText(leads, "count"))} · ${escapeHtml(closed ? "цикл закрыт" : ended ? "период завершён" : "ожидает факта")}</summary>
    ${intact ? "" : '<p class="method">Внимание: содержимое снимка не совпадает с контрольной суммой.</p>'}
    <p class="method">Зафиксирован ${escapeHtml(new Date(lock.lockedAt).toLocaleString("ru-RU"))} · ${escapeHtml(lock.modelVersion)} · ${escapeHtml(lock.niche)} / ${escapeHtml(lock.channel)}. Что решили делать: ${escapeHtml(lock.decisionPlan || "—")}</p>
    <table class="table"><thead><tr><th>Звено</th><th>Этап 5A</th><th>Гипотеза</th><th>Aladdin P10 – P50 – P90</th><th>Факт</th></tr></thead><tbody>${rows}</tbody></table>
    <h3>2. Журнал исполнения</h3>${journalRows ? `<ul>${journalRows}</ul>` : '<p class="no-data">Записей нет.</p>'}${closed ? "" : journalForm}
    <h3>3–5. Разбор, обновление, решение</h3>${review}</details>`;
}

function gllKnowledgeView(knowledge) {
  if (!knowledge.length) return `<details class="gll-step" data-gll-step="knowledge"><summary><b>6. База знаний</b></summary><p class="no-data">Закрытых циклов пока нет.</p></details>`;
  return `<details class="gll-step" data-gll-step="knowledge"><summary><b>6. База знаний</b></summary>
    <table class="table"><thead><tr><th>Ниша / канал</th><th>Циклов</th><th>Попадание в 80%</th><th>Калибровка</th><th>Вес гипотезы / Aladdin</th><th>CTR</th><th>Конверсия сайта</th><th>Конверсия в продажу</th><th>Промахи</th></tr></thead>
    <tbody>${knowledge.map(row => `<tr><td>${escapeHtml(row.niche)} / ${escapeHtml(row.channel)}</td><td>${row.cycles}</td>
      <td>${escapeHtml(row.total ? `${row.hits} из ${row.total}` : "Недостаточно данных")}</td><td>×${escapeHtml(gllFmt(row.calibration,"count"))}</td>
      <td>${escapeHtml(gllFmt(row.weights.hypothesis,"rate"))} / ${escapeHtml(gllFmt(row.weights.aladdin,"rate"))}</td>
      <td>${escapeHtml(gllFmt(row.norms.ctr,"rate"))}</td><td>${escapeHtml(gllFmt(row.norms.siteConversion,"rate"))}</td><td>${escapeHtml(gllFmt(row.norms.saleConversion,"rate"))}</td>
      <td>${escapeHtml(Object.entries(row.misses).map(([type, count]) => `${GLL_MISS[type]} — ${count}`).join(", ") || "—")}</td></tr>`).join("")}</tbody></table>
    <p class="method">Нормы считаются по закрытым циклам этого проекта.</p></details>`;
}

function gllReadForm(form) {
  const values = {};
  for (const node of form.querySelectorAll("[data-gll-field]")) {
    const key = node.dataset.gllField;
    const type = GLL_JOURNAL_FIELDS.find(row => row[0] === key)?.[2];
    values[key] = node.tagName === "TEXTAREA" || node.tagName === "SELECT" || type === "text" || type === "date" ? node.value.trim() : gllParse(node.value);
  }
  return values;
}

let gllBusy = false;
async function gllSave(apply, success) {
  if (gllBusy || !state) return;
  const workspace = state, scope = gsfV14Scopes.get(workspace);
  if (!scope?.productId) return;
  gllBusy = true;
  let refusal = "";
  try {
    const saved = await gsfV14Write(workspace, scope, model => {
      const next = apply(model, gllLoop(model.data), gllKnowledge(model.workspace));
      if (!next || typeof next === "string") { refusal = next || ""; return null; }
      return {...model.data, learningLoopV1:next};
    }).catch(() => false);
    if (saved) guruInvalidateGateViewCache();
    if (state === workspace && gsfV14Open(activeGateId)) {
      gsfV14Render(saved ? success : refusal || "Запись не подтверждена. Проверьте актуальную версию проекта и повторите.");
      els.contentArea.querySelector("#learning-loop")?.scrollIntoView({block:"start"});
    }
  } finally { gllBusy = false; }
}

function gllInject() {
  if (!state || activeView !== "gate" || !gsfV14Open(activeGateId)) return;
  const root = els.contentArea.querySelector("[data-gsf-workspace]");
  if (!root || root.querySelector("#learning-loop")) return;
  const model = gsfV14SelectedModel();
  const html = gllSection(model);
  const anchor = root.querySelector("#history-panel");
  if (anchor) anchor.insertAdjacentHTML("beforebegin", html); else root.insertAdjacentHTML("beforeend", html);
}

if (typeof gsfV14Render === "function") {
  const gllPreviousRender = gsfV14Render;
  gsfV14Render = function () {
    const result = gllPreviousRender.apply(this, arguments);
    try { gllInject(); } catch (error) { console.error("Цикл обучения Gate 5:", error); }
    return result;
  };
}

if (typeof document !== "undefined") document.addEventListener("click", event => {
  const button = event.target?.closest?.("[data-gll-action]");
  if (!button || !state || !gsfV14Open(activeGateId)) return;
  const action = button.dataset.gllAction, lockId = button.dataset.gllLock || "";
  const form = button.closest("[data-gll-form]");
  if (!form) return;
  const input = gllReadForm(form);
  if (action === "lock") {
    void gllSave((model, loop, knowledge) => {
      const lock = gllBuildLock(model, input, loop, knowledge);
      return typeof lock === "string" ? lock : {...loop, locks:[...loop.locks, lock]};
    }, "Прогноз зафиксирован. Изменить его нельзя.");
  } else if (action === "journal") {
    const filled = Object.entries(input).filter(([, value]) => value !== null && value !== "");
    if (filled.some(([, value]) => Number.isNaN(value))) { gsfV14Render("Проверьте числа в журнале."); return; }
    if (!filled.length) { gsfV14Render("Журнал: заполните хотя бы одно поле."); return; }
    void gllSave((model, loop) => {
      if (!loop.locks.some(row => row.id === lockId)) return "Прогноз не найден.";
      if (loop.reviews.some(row => row.lockId === lockId)) return "Цикл закрыт: журнал не дополняется.";
      return {...loop, journal:[...loop.journal, {id:makeId("gll-journal"), lockId, at:new Date().toISOString(), ...Object.fromEntries(filled)}]};
    }, "Запись журнала сохранена.");
  } else if (action === "close") {
    void gllSave((model, loop) => {
      const lock = loop.locks.find(row => row.id === lockId);
      if (!lock) return "Прогноз не найден.";
      if (!(lock.period?.end < model.today)) return "Период прогноза ещё не закончился.";
      if (loop.reviews.some(row => row.lockId === lockId)) return "Цикл уже закрыт.";
      const review = gllReview(model, lock, loop);
      return {...loop, reviews:[...loop.reviews, {id:makeId("gll-cycle"), lockId, closedAt:new Date().toISOString(), version:GLL_VERSION,
        niche:lock.niche, channel:lock.channel, product_id:lock.product_id, changed:input.changed || "", ...structuredClone(review)}]};
    }, "Цикл закрыт и сохранён в базу знаний.");
  }
});
/* GURU-LEARNING-LOOP-V1 END */
