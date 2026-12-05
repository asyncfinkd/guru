/* Gate 8 company view. Product forecasts and company totals share the
 * g8ScenarioSetV3 / g8ComputeV3 calculation engine. Company state is separate
 * from gate8Forecast.byProduct and never allocates a company budget implicitly. */
const G8_COMPANY_SCENARIOS_V4 = ["base", "favorable", "unfavorable", "stress", "custom"];
const G8_COMPANY_TOTAL_KEYS_V4 = ["spend", "impressions", "clicks", "leads", "sales", "revenue", "profit"];
const G8_COMPANY_LABELS_V4 = {
  spend: "Расходы на рекламу", impressions: "Показы", clicks: "Клики",
  leads: "Заявки", sales: "Продажи", revenue: "Выручка", profit: "Прибыль",
  cpl: "CPL", cpa: "CPA", roi: "ROI", clickToLead: "Клик → заявка",
  leadToSale: "Заявка → продажа", averageCheck: "Средний чек",
};

function g8CompanyStateV4(root = ensureGate8Workspace()) {
  const base = state.gate8Forecast;
  base.companyForecast = base.companyForecast && typeof base.companyForecast === "object"
    ? base.companyForecast : {};
  const company = base.companyForecast;
  const defaults = g8DefaultPeriodV3(g8StrictGoalV3());
  company.periodStart = g8DateOnlyV3(company.periodStart) || defaults.start;
  company.periodEnd = g8DateOnlyV3(company.periodEnd) || defaults.end;
  company.resultMetric = GATE8_RESULTS.some(([key]) => key === company.resultMetric)
    ? company.resultMetric : "goal";
  company.open = { ...GATE8_SECTION_DEFAULTS, ...(company.open || {}) };
  company.manual = company.manual && typeof company.manual === "object" ? company.manual : {};
  company.history = Array.isArray(company.history) ? company.history : [];
  return company;
}

function g8CompanyContributionV4(product, period, base, ambiguousCampaigns) {
  // The company analysis normalizes Gate 8 once before iterating products.
  // Repeating that migration here also rebuilds the entire product catalogue
  // for every product, making an unrelated autosave block the main thread.
  const data = gate8EnsureProductStateV230(base, product.id);
  // A product-wide budget is counted once. With several campaigns there is no
  // implicit choice of one campaign's facts or allocation of the total budget.
  const context = g8CampaignContextV3(product, { campaignId: "" });
  const productData = context;
  const ambiguousCampaign = context.campaign && ambiguousCampaigns.has(context.campaign.id);
  const observations = ambiguousCampaign ? [] : g8ObservationsV3(product, context);
  const bundle = g8ParameterBundleV3(product, context, observations);
  const actual = g8ActualForPeriodV3(observations, period.start, period.end);
  const scenarios = g8ScenarioSetV3(bundle.parameters, observations, data, product, context.campaignId);
  const scenarioResults = Object.fromEntries(G8_COMPANY_SCENARIOS_V4.map((key) => {
    const definition = scenarios[key];
    const calculation = definition.available && !ambiguousCampaign
      ? g8ComputeV3(definition.parameters, actual, period) : null;
    if (calculation && !bundle.parameters.budget.valid && !actual.rows.length)
      G8_COMPANY_TOTAL_KEYS_V4.forEach((metric) => { calculation.values[metric] = NaN; });
    if (calculation) {
      const ctr = g8RatioRecordV3(observations, "clicks", "impressions", {
        key: "ctr", label: "CTR", unit: "%", multiplier: 100,
      });
      const recordedImpressions = actual.rows.length && actual.rows.every((row) => row.impressions.valid)
        ? actual.rows.reduce((sum, row) => sum + row.impressions.value, 0) : NaN;
      calculation.values.impressions = calculation.past ? recordedImpressions
        : !calculation.current && Number.isFinite(calculation.values.clicks) && ctr?.valid && ctr.value > 0
          ? calculation.values.clicks / (ctr.value / 100) : NaN;
    }
    return [key, {
      available: Boolean(calculation),
      values: calculation?.values || {},
      used: calculation?.used || [],
      route: calculation?.route || "",
      errors: calculation?.errors || [],
      missing: calculation?.missing || [],
      changes: definition.changes || [],
      basis: definition.basis,
    }];
  }));
  return {
    project_id: activeProjectId || "",
    category_id: megaPlatformProductCategoryIds(product, state)[0] || "",
    product_id: product.id,
    productName: product.name || product.title || product.id,
    campaign_id: context.campaignId,
    campaignCount: productData.campaigns.length,
    campaignIds: productData.campaigns.map((campaign) => campaign.id),
    period,
    source: `${guruGateLabel("gate-4")} → план; ${guruGateLabel("gate-5")} → факты; ${guruGateLabel("gate-1")} → экономика`,
    updatedAt: [bundle.parameters.budget.updatedAt, ...observations.map((row) => row.updatedAt)]
      .filter(Boolean).sort().at(-1) || "",
    observations: observations.length,
    budget: bundle.parameters.budget,
    parameters: bundle.parameters,
    scenarios: scenarioResults,
    coverageIssue: ambiguousCampaign ? "Один источник связан с несколькими записями кампаний. Нужна сверка принадлежности." : context.needsSelection
      ? "Несколько кампаний: без правила распределения учитывается только бюджет продукта и доступные общие допущения. Факты кампаний не смешиваются."
      : "",
  };
}

function g8CompanyTotalsV4(contributions, scenarioKey) {
  const totals = {};
  for (const key of G8_COMPANY_TOTAL_KEYS_V4) {
    const included = contributions.filter((row) => Number.isFinite(row.scenarios[scenarioKey]?.values[key]));
    totals[key] = {
      value: included.length ? included.reduce((sum, row) => sum + row.scenarios[scenarioKey].values[key], 0) : NaN,
      included: included.map((row) => row.product_id),
      missing: contributions.filter((row) => !included.includes(row) || row.coverageIssue).map((row) => row.product_id),
      complete: Boolean(contributions.length && included.length === contributions.length &&
        contributions.every((row) => !row.coverageIssue)),
      source: "Сумма неповторяющихся прогнозов по product_id",
    };
  }
  const ratio = (key, numerator, denominator, multiplier = 1) => {
    const included = contributions.filter((row) => [numerator, denominator].every((metric) =>
      Number.isFinite(row.scenarios[scenarioKey]?.values[metric])));
    const top = included.reduce((sum, row) => sum + row.scenarios[scenarioKey].values[numerator], 0);
    const bottom = included.reduce((sum, row) => sum + row.scenarios[scenarioKey].values[denominator], 0);
    totals[key] = {
      value: included.length && bottom > 0 ? top / bottom * multiplier : NaN,
      included: included.map((row) => row.product_id),
      missing: contributions.filter((row) => !included.includes(row) || row.coverageIssue).map((row) => row.product_id),
      complete: Boolean(contributions.length && included.length === contributions.length && bottom > 0 &&
        contributions.every((row) => !row.coverageIssue)),
      source: `${G8_COMPANY_LABELS_V4[numerator]} ÷ ${G8_COMPANY_LABELS_V4[denominator]}`,
    };
  };
  ratio("cpl", "spend", "leads");
  ratio("cpa", "spend", "sales");
  ratio("roi", "profit", "spend", 100);
  ratio("clickToLead", "leads", "clicks", 100);
  ratio("leadToSale", "sales", "leads", 100);
  ratio("averageCheck", "revenue", "sales");
  return totals;
}

function g8CompanyAmbiguousCampaigns(campaigns) {
  const bySource = new Map();
  const ambiguous = new Set();
  for (const campaign of campaigns) {
    const identity = campaign.sourceKey || (campaign.evaluation?.accountId && campaign.cabinetId
      ? JSON.stringify([typeof g5EvalFamily === "function" && campaign.evaluation.tool ? g5EvalFamily(campaign.evaluation.tool) : campaign.platform, campaign.evaluation.accountId, campaign.cabinetId]) : "");
    if (!identity) continue;
    const previous = bySource.get(identity);
    if (previous) { ambiguous.add(previous.id); ambiguous.add(campaign.id); }
    else bySource.set(identity, campaign);
  }
  return ambiguous;
}

function g8CompanyExpensesV5(campaigns, ambiguous, period) {
  const today = new Date().toISOString().slice(0, 10);
  const snapshots = new Map();
  const campaignIds = new Set(campaigns.map((campaign) => campaign.id));
  const source = (state.gate5?.periodSnapshots || []).filter((row) => campaignIds.has(row.campaignId));
  for (const row of g5CanonicalPeriodSnapshots(state.gate5, "", source)) {
    const end = row.periodEnd || row.date;
    if (row.periodStart < period.start || end > period.end || end > today) continue;
    if (row.evaluation && row.evaluation.currency !== "RUB") continue;
    if (!snapshots.has(row.campaignId)) snapshots.set(row.campaignId, []);
    snapshots.get(row.campaignId).push({ ...row, periodEnd: end, updatedAt: row.updatedAt || row.createdAt || "" });
  }
  let known = 0;
  let covered = 0;
  const periods = [];
  for (const campaign of campaigns) {
    if (ambiguous.has(campaign.id)) continue;
    const rows = g8NonOverlappingV3(snapshots.get(campaign.id) || []);
    const measured = rows.map((row) => g8OwnNumericV3(row, ["spend", "cost"])).filter((record) => record.valid);
    if (!measured.length) continue;
    covered++;
    known += measured.reduce((sum, record) => sum + record.value, 0);
    periods.push(...rows.map((row) => row.updatedAt).filter(Boolean));
  }
  return {
    unassignedSpend: covered ? known : NaN,
    unassignedCampaigns: campaigns.length,
    covered,
    updatedAt: periods.sort().at(-1) || "",
    source: `${guruGateLabel("gate-5")} → кампании без точной привязки к product_id`,
    includedInForecast: false,
    rule: "Расходы показаны отдельно. Для объединения нужны подтверждённые границы покрытия и отсутствие пересечений с продуктовыми отчётами.",
  };
}

function g8CompanyCustomV5(data, goal, period) {
  const budget = g8DerivedRecordV3("budget", "Плановый бюджет компании", "₽", goal.budget, {
    kind: "plan", source: goal.source, updatedAt: goal.updatedAt,
  });
  const parameters = { budget };
  const definition = g8CustomParametersV3(parameters, data, null, "");
  const future = period.start <= period.end && period.start > new Date().toISOString().slice(0, 10);
  const calculation = definition.available && future
    ? g8ComputeV3(definition.parameters, g8ActualForPeriodV3([], period.start, period.end), period) : null;
  return { parameters, definition, calculation, future };
}

function g8CompanyAnalysisV4(root = ensureGate8Workspace()) {
  const data = g8CompanyStateV4(root);
  const goal = g8StrictGoalV3();
  const period = { start: data.periodStart, end: data.periodEnd };
  const metric = g8ResolvedMetric(data.resultMetric, goal) || goal.metric || "sales";
  const products = guruV194Products(state);
  const campaigns = state?.gate5?.campaignRegistry || [];
  const ambiguousCampaigns = g8CompanyAmbiguousCampaigns(campaigns);
  const contributions = products.map((product) =>
    g8CompanyContributionV4(product, period, state.gate8Forecast, ambiguousCampaigns));
  const companyCustom = g8CompanyCustomV5(data, goal, period);
  const scenarioResults = Object.fromEntries(G8_COMPANY_SCENARIOS_V4.map((key) =>
    [key, g8CompanyTotalsV4(contributions, key)]));
  const totals = scenarioResults.base;
  const selected = totals[metric] || { value: NaN, complete: false, included: [], missing: [] };
  const targetAligned = goal.valid && goal.metric === metric && goal.deadline === period.end;
  const reached = selected.complete && targetAligned
    ? g8MetricReachedV3(selected.value, { value: goal.target }, metric) : null;
  const productBudgets = contributions.filter((row) => row.budget.valid);
  const plannedProductBudgets = productBudgets.length
    ? productBudgets.reduce((sum, row) => sum + row.budget.value, 0) : NaN;
  const missing = [];
  if (!products.length) missing.push({ label: "В проекте нет продуктов", gateId: "gate-0", key: "product" });
  if (period.start > period.end) missing.push({ label: "Дата начала позже окончания", gateId: "gate-8", key: "period" });
  contributions.forEach((row) => {
    if (!row.budget.valid) missing.push({ label: "Бюджет продукта", reason: row.budget.present ? row.budget.error : "Бюджет продукта не указан", gateId: "gate-4", key: "budget", productId: row.product_id, campaignId: row.campaign_id });
    if (row.coverageIssue) missing.push({ label: "Принадлежность данных кампании", reason: row.coverageIssue, gateId: "gate-5", key: "campaign", productId: row.product_id });
    const calculation = row.scenarios.base;
    const issues = g8MissingForMetricV3(metric, calculation, row.parameters, { needsSelection: Boolean(row.coverageIssue) });
    issues.filter((item) => item.key !== "budget" && item.key !== "campaign").forEach((item) =>
      missing.push({ ...item, label: item.label || item.reason, productId: row.product_id, campaignId: row.campaign_id }));
  });
  if (!goal.valid) missing.push({ label: "Измеримая цель компании", gateId: "gate-0", key: "goal" });
  const recommendations = [];
  const risks = [];
  if (!selected.complete) risks.push("Не по всем продуктам есть сопоставимый результат: итог частичный.");
  if (goal.budgetRecord.valid && plannedProductBudgets > goal.budget)
    risks.push(`Планы продуктов превышают бюджет компании на ${g8Money(plannedProductBudgets - goal.budget)}.`);
  const costMetric = metric === "leads" ? "cpl" : metric === "sales" ? "cpa" : "";
  const actualCost = costMetric ? totals[costMetric] : null;
  if (costMetric && goal.allowedCostRecord.valid && actualCost?.complete && actualCost.value > goal.allowedCost) {
    risks.push(`${G8_COMPANY_LABELS_V4[costMetric]} ${g8Money(actualCost.value)} выше ограничения компании ${g8Money(goal.allowedCost)}.`);
    recommendations.push({ id: "company-cost-limit", what: `Снизить общий ${G8_COMPANY_LABELS_V4[costMetric]} до допустимого уровня`,
      basis: `Текущий прогноз: ${g8Money(actualCost.value)}; предел ${guruGateLabel("gate-0")}: ${g8Money(goal.allowedCost)}.`,
      effect: `Для выполнения ограничения требуется снижение минимум на ${g8Money(actualCost.value - goal.allowedCost)} на результат.`,
      where: `${guruGateLabel("gate-4")} → планы продуктов и кампаний`, gateId: "gate-4" });
  }
  if (goal.budgetRecord.valid && plannedProductBudgets > goal.budget) recommendations.push({
    id: "company-budget-overrun", what: "Согласовать планы продуктов с общим бюджетом",
    basis: `Планы продуктов: ${g8Money(plannedProductBudgets)}; бюджет компании: ${g8Money(goal.budget)}.`,
    effect: `Устранить превышение ${g8Money(plannedProductBudgets - goal.budget)} без повторного учёта общего бюджета.`,
    where: `${guruGateLabel("gate-4")} → бюджеты продуктов`, gateId: "gate-4",
  });
  const comparable = contributions.filter((row) => row.observations >= 3 &&
    Number.isFinite(row.scenarios.base.values.cpa) && row.scenarios.base.values.sales > 0);
  if (comparable.length >= 2) {
    const ordered = comparable.slice().sort((a, b) => a.scenarios.base.values.cpa - b.scenarios.base.values.cpa);
    if (ordered.at(-1).scenarios.base.values.cpa > ordered[0].scenarios.base.values.cpa * 1.2)
      recommendations.push({
        id: "company-cost-comparison", what: "Проверить перераспределение тестового бюджета между продуктами",
        basis: `${ordered[0].productName}: CPA ${g8Money(ordered[0].scenarios.base.values.cpa)}; ${ordered.at(-1).productName}: ${g8Money(ordered.at(-1).scenarios.base.values.cpa)}. У обоих есть не менее трёх наблюдений.`,
        effect: "Потенциальное снижение общего CPA; величина эффекта не рассчитана без данных о предельном спросе.",
        where: `${guruGateLabel("gate-4")} → планы кампаний; затем проверить факт в ${guruGateLabel("gate-5")}`, gateId: "gate-4",
      });
  }
  const assignedCampaignIds = new Set(contributions.flatMap((row) => row.campaignIds));
  const unassignedCampaigns = campaigns.filter((campaign) =>
    !assignedCampaignIds.has(campaign.id) && !gate5CampaignProductIdV230(campaign));
  return {
    scope: "company", data, goal, period, metric, contributions, scenarioResults, companyCustom,
    contributionById: new Map(contributions.map((row) => [row.product_id, row])),
    totals, selected, reached, targetAligned, missing, recommendations, risks,
    plannedProductBudgets, plannedProductBudgetCount: productBudgets.length,
    budgetGap: goal.budgetRecord.valid ? goal.budget - plannedProductBudgets : NaN,
    probability: { available: false, reason: "Для оценки вероятности нужна сопоставимая совместная история компании." },
    commonExpenses: g8CompanyExpensesV5(unassignedCampaigns, ambiguousCampaigns, period),
    method: "Прогноз каждого product_id рассчитан единым движком; абсолютные значения суммируются один раз на продукт, отношения пересчитываются из итоговых числителей и знаменателей.",
  };
}

function g8CompanyValueV4(metric, value) {
  if (!Number.isFinite(value)) return "Недостаточно данных";
  if (["spend", "revenue", "profit", "cpl", "cpa", "averageCheck"].includes(metric)) return g8Money(value);
  if (["roi", "clickToLead", "leadToSale"].includes(metric)) return g8Percent(value);
  return g8FormatValueV3(metric, value);
}

function g8CompanySourceV4(item, analysis) {
  if (item.key === "goal") {
    const target = { gateId: "gate-0", kind: "gate0-company-goal", cardId: G8_PROJECT_GOAL_CARD_ID,
      goalId: guruCompanyPrimaryGoalV360(state)?.id || "",
      field: item.field || (analysis.goal.metric ? "goalTargetValue" : "goalMetric") };
    return `<button type="button" class="g8-link" data-g8-v3-source="${escapeAttr(JSON.stringify(target))}">${item.field === "goalBudget" ? "Открыть бюджет" : "Указать цель"} →</button>`;
  }
  if (item.key === "product") return g8JumpButton("gate-0", "Добавить продукт");
  if (item.key === "period") return `<button type="button" class="g8-link" data-g8-company-focus-period>Исправить период →</button>`;
  const contribution = analysis.contributionById.get(item.productId);
  const product = contribution ? { id: contribution.product_id } : null;
  const target = item.key === "campaign"
    ? { gateId: "gate-5", kind: "gate5-import-v3", block: "input", productId: item.productId }
    : g8SourceTargetV3(item, { context: { product, campaignId: item.campaignId || "" }, parameters: contribution?.parameters || {} });
  return `<button type="button" class="g8-link" data-g8-v3-source="${escapeAttr(JSON.stringify(target))}">Открыть источник →</button>`;
}

function g8CompanyResultHtmlV4(analysis) {
  const selected = analysis.selected;
  const coverage = `${selected.included.length} из ${analysis.contributions.length} продуктов`;
  const result = Number.isFinite(selected.value)
    ? `${g8CompanyValueV4(analysis.metric, selected.value)}${selected.complete ? "" : " · частичный результат"}`
    : "Пока не рассчитан";
  const comparison = analysis.reached === null
    ? analysis.targetAligned ? "Сравнение с целью требует полного продуктового охвата." : "Для сравнения нужны совпадающие метрика и срок цели компании."
    : analysis.reached ? "Сумма прогнозов продуктов достигает целевого значения." : "Сумма прогнозов продуктов ниже целевого значения.";
  const funnel = ["spend", "impressions", "clicks", "leads", "sales", "revenue", "profit"];
  return `<div class="g8-company-result">
    <div class="g8-company-result-main"><span>${escapeHtml(G8_COMPANY_LABELS_V4[analysis.metric] || g8MetricLabel(analysis.metric))} · ${escapeHtml(g8DateLabel(analysis.period.start))} — ${escapeHtml(g8DateLabel(analysis.period.end))}</span><strong>${escapeHtml(result)}</strong><b>Итог по продуктам · ${escapeHtml(comparison)}</b><small>Покрытие: ${escapeHtml(coverage)}. ${escapeHtml(analysis.method)}</small></div>
    <div class="g8-company-funnel">${funnel.map((key) => {
      const row = analysis.totals[key];
      return `<div><span>${escapeHtml(G8_COMPANY_LABELS_V4[key])}</span><b>${escapeHtml(g8CompanyValueV4(key, row.value))}</b><small>${row.complete ? "Все продукты" : `Частично · ${row.included.length} из ${analysis.contributions.length}`}</small></div>`;
    }).join("")}</div>
    <div class="g8-company-ratios">${["cpl", "cpa", "roi", "clickToLead", "leadToSale", "averageCheck"].map((key) => {
      const row = analysis.totals[key];
      return `<span>${escapeHtml(G8_COMPANY_LABELS_V4[key])}: <b>${escapeHtml(g8CompanyValueV4(key, row.value))}</b>${row.complete ? "" : " · частично"}</span>`;
    }).join("")}</div>
    <p class="g8-company-note">Бюджет компании: ${escapeHtml(g8CompanyValueV4("spend", analysis.goal.budget))}. Планы продуктов: ${escapeHtml(g8CompanyValueV4("spend", analysis.plannedProductBudgets))} · ${analysis.plannedProductBudgetCount} из ${analysis.contributions.length}. Общий бюджет служит ограничением для свода.</p>
    <p class="g8-company-note">Неразнесённые расходы: ${escapeHtml(g8CompanyValueV4("spend", analysis.commonExpenses.unassignedSpend))} · подтверждены по ${analysis.commonExpenses.covered} из ${analysis.commonExpenses.unassignedCampaigns} кампаний. ${escapeHtml(analysis.commonExpenses.rule)}</p>
  </div>`;
}

function g8CompanyContributionsHtmlV4(analysis) {
  if (!analysis.contributions.length) return "";
  return `<div class="g8-company-contributions"><h4>Вклад продуктов</h4><div class="g8-company-filter" role="group" aria-label="Фильтр вклада продуктов">
    ${[["all", "Все продукты"], ["selected", "Выбранный продукт"], ["available", "С расчётом"], ["missing", "Требуют данных"]].map(([key, label]) => `<button type="button" class="secondary-btn" data-g8-company-filter="${key}" aria-pressed="${key === "all"}">${label}</button>`).join("")}
  </div><div class="g8-company-contribution-list">${analysis.contributions.map((row) => {
    const value = row.scenarios.base.values[analysis.metric];
    const status = row.coverageIssue || (Number.isFinite(value) ? "Прогноз по выбранному периоду" : "Для этой метрики данных пока недостаточно");
    return `<div class="g8-company-contribution" data-g8-company-match="${escapeAttr(row.product_id)}" data-g8-company-covered="${Number.isFinite(value) && !row.coverageIssue}"><div><strong>${escapeHtml(row.productName)}</strong><small>product_id: ${escapeHtml(row.product_id)} · ${row.campaignCount} кампаний · ${row.observations} периодов</small></div><div><b>${escapeHtml(g8CompanyValueV4(analysis.metric, value))}</b><small>${escapeHtml(status)}</small></div><button type="button" class="g8-link" data-g8-company-product="${escapeAttr(row.product_id)}">Открыть продукт →</button></div>`;
  }).join("")}</div><p data-g8-company-no-match hidden>Продукты не найдены</p></div>`;
}

function g8CompanyDataHtmlV4(analysis) {
  return `<div class="g8-company-data">
    ${guruPassportMetricLink("", "current", "Фактические показатели компании")}
    <div class="g8-data-row"><div><strong>Бюджет компании</strong><span>Цель · ₽</span></div><div><b>${escapeHtml(g8CompanyValueV4("spend", analysis.goal.budget))}</b><small>${escapeHtml(analysis.goal.source)}${analysis.goal.updatedAt ? ` · ${escapeHtml(g8DateLabel(analysis.goal.updatedAt))}` : ""}</small></div>${g8CompanySourceV4({ key: "goal", field: "goalBudget" }, analysis)}</div>
    <div class="g8-data-row"><div><strong>Неразнесённые расходы</strong><span>${analysis.commonExpenses.covered ? "Факт" : "Нет данных"} · ₽</span></div><div><b>${escapeHtml(g8CompanyValueV4("spend", analysis.commonExpenses.unassignedSpend))}</b><small>${escapeHtml(analysis.commonExpenses.source)} · ${escapeHtml(analysis.period.start)} — ${escapeHtml(analysis.period.end)}${analysis.commonExpenses.updatedAt ? ` · ${escapeHtml(g8DateLabel(analysis.commonExpenses.updatedAt))}` : ""}</small></div>${g8JumpButton("gate-5", "Открыть факты")}</div>
    ${g8CompanyContributionsHtmlV4(analysis)}
    <details class="g8-scenario-detail" data-ui-keeper-key="g8-company-sources"><summary>Контекст и происхождение данных продуктов</summary>${analysis.contributions.map((row) => `<article><strong>${escapeHtml(row.productName)}</strong><span>${escapeHtml(row.source)}</span><span>project_id: ${escapeHtml(row.project_id)} · category_id: ${escapeHtml(row.category_id || "—")} · product_id: ${escapeHtml(row.product_id)} · campaign_id: ${escapeHtml(row.campaign_id || "—")}</span><span>Период расчёта: ${escapeHtml(row.period.start)} — ${escapeHtml(row.period.end)}</span><span>Бюджет: ${escapeHtml(g8UnitValueV3(row.budget))} · ${row.budget.valid ? "План" : "Нет данных"} · ${escapeHtml(row.budget.source)}</span><span>Метод: ${escapeHtml(row.scenarios.base.route || "Расчёт недоступен")}</span></article>`).join("")}</details>
  </div>`;
}

function g8CompanySnapshotActualV4(snapshot) {
  if (!snapshot?.period?.end || snapshot.period.end >= new Date().toISOString().slice(0, 10))
    return { available: false, reason: "Период ещё не завершён" };
  const ambiguous = g8CompanyAmbiguousCampaigns(state.gate5?.campaignRegistry || []);
  const contributions = [...new Map((snapshot.contributions || []).filter((row) => row.product_id)
    .map((row) => [row.product_id, row])).values()].map((saved) => {
    const product = guruV194Product(saved.product_id, state);
    const projected = product && g8ProductDataV3(product);
    const campaign = projected?.campaigns.find((row) => row.id === saved.campaign_id);
    const context = { ...(projected || {}), campaign, campaignId: campaign?.id || "" };
    const observations = campaign && !ambiguous.has(campaign.id) ? g8ObservationsV3(product, context) : [];
    const rows = g8ActualForPeriodV3(observations, snapshot.period.start, snapshot.period.end);
    const values = Object.fromEntries(G8_COMPANY_TOTAL_KEYS_V4.map((key) => [key, NaN]));
    for (const key of ["spend", "clicks", "leads", "sales", "revenue"])
      if (rows[key]?.present) values[key] = rows[key].value;
    const impressions = rows.rows.filter((row) => row.impressions?.valid);
    if (rows.rows.length && impressions.length === rows.rows.length)
      values.impressions = impressions.reduce((sum, row) => sum + row.impressions.value, 0);
    if (Number.isFinite(values.revenue) && Number.isFinite(values.spend) &&
        Number.isFinite(saved.marginPercent))
      values.profit = values.revenue * saved.marginPercent / 100 - values.spend;
    return { product_id: saved.product_id, coverageIssue: !campaign || !rows.rows.length ? "Нет точного факта" : "",
      scenarios: { base: { values } } };
  });
  const result = g8CompanyTotalsV4(contributions, "base")[snapshot.metric];
  return result && Number.isFinite(result.value)
    ? { available: true, value: result.value, complete: result.complete,
      included: result.included.length, total: contributions.length }
    : { available: false, reason: "Нет подтверждённых данных для этой метрики и периода" };
}

function g8CompanyHistoryHtmlV4(analysis) {
  const rows = analysis.data.history.slice().reverse();
  return `<div class="g8-company-history">${rows.map((row) => {
    const actual = g8CompanySnapshotActualV4(row);
    return `<article><strong>${escapeHtml(g8DateLabel(row.createdAt))} · ${escapeHtml(G8_COMPANY_LABELS_V4[row.metric] || row.metric)}</strong><span>Прогноз: ${escapeHtml(g8CompanyValueV4(row.metric, Number.isFinite(row.value) ? row.value : NaN))} · ${row.complete ? "полный" : "частичный"}</span><span>Факт: ${actual.available ? `${escapeHtml(g8CompanyValueV4(row.metric, actual.value))}${actual.complete ? "" : ` · частично (${actual.included} из ${actual.total})`}` : escapeHtml(actual.reason)}</span><small>${escapeHtml(row.period?.start || "")} — ${escapeHtml(row.period?.end || "")} · ${row.contributions?.length || 0} продуктов</small></article>`;
  }).join("")}</div>`;
}

function g8CompanyRiskGroups(analysis) {
  const groups = new Map();
  for (const item of analysis.missing) {
    const key = JSON.stringify([item.key, item.gateId, item.reason || item.label]);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(item);
  }
  return [...groups.entries()];
}

function g8CompanyRisksHtmlV5(analysis) {
  const scopeMetric = g8MetricLabel(analysis.metric);
  const groups = g8CompanyRiskGroups(analysis);
  return `<div class="g8-company-risks"><ul>${[...analysis.risks, analysis.commonExpenses.rule, analysis.probability.reason].map((risk) => `<li>${escapeHtml(risk)}</li>`).join("")}</ul></div>
    ${groups.map(([key, items]) => {
      const issue = items[0];
      const title = issue.reason || (issue.productId ? g8IssueCopyV3(issue) : issue.label);
      if (!issue.productId) return `<div class="g8-required-row"><span>${escapeHtml(title)}</span>${g8CompanySourceV4(issue, analysis)}</div>`;
      const products = new Map(items.map((item) => [item.productId, item]));
      return `<details class="g8-scenario-detail" data-g8-company-risk-group data-ui-keeper-key="g8-risk-${escapeAttr(key)}"><summary>${escapeHtml(title)} · ${products.size} из ${analysis.contributions.length}</summary><p>Затрагивает полноту расчёта «${escapeHtml(scopeMetric)}».</p>${[...products.values()].map((item) => `<div class="g8-required-row"><span>${escapeHtml(analysis.contributionById.get(item.productId)?.productName || item.productId)}</span>${g8CompanySourceV4(item, analysis)}</div>`).join("")}</details>`;
    }).join("")}`;
}

function g8CompanyActionsHtmlV4(analysis) {
  if (!analysis.recommendations.length) return `<div class="g8-empty"><strong>Обоснованных рекомендаций по распределению пока нет.</strong><span>Сначала нужны сопоставимые результаты продуктов. Недостающие источники перечислены в разделе «Риски и ограничения».</span></div>`;
  return `<div class="g8-recommendations">${analysis.recommendations.map((item) => `<article class="g8-recommendation"><div class="g8-recommendation-copy"><strong>${escapeHtml(item.what)}</strong><dl><div><dt>Почему</dt><dd>${escapeHtml(item.basis)}</dd></div><div><dt>Ожидаемый эффект</dt><dd>${escapeHtml(item.effect)}</dd></div><div><dt>Где реализовать</dt><dd>${escapeHtml(item.where)}</dd></div></dl></div>${g8JumpButton(item.gateId, "Открыть Gate")}</article>`).join("")}</div>`;
}

function g8CompanyScenariosHtmlV4(analysis) {
  const rows = ["base", "favorable", "stress", "custom", "unfavorable"].map((key) => {
    const totals = analysis.scenarioResults[key];
    const result = totals[analysis.metric] || { value: NaN, included: [] };
    const count = result.included.length;
    const changed = analysis.contributions.filter((row) => row.scenarios[key].changes.length);
    if (key === "custom") {
      const scenario = analysis.companyCustom;
      const values = scenario.calculation?.values;
      return { key, value: values?.[analysis.metric], profit: values?.profit, spend: values?.spend,
        basis: scenario.future ? scenario.definition.basis : "Доступен для будущего периода", changed };
    }
    return { key, value: result.value,
      delta: result.included.length === analysis.selected.included.length &&
        result.included.every((id, index) => id === analysis.selected.included[index])
        ? result.value - analysis.selected.value : NaN,
      profit: totals.profit.value, spend: totals.spend.value, changed,
      basis: `Продукты: ${count} из ${analysis.contributions.length}${!count ? " · нет сопоставимого расчёта" : ""}` };
  });
  const custom = analysis.companyCustom;
  const oldCustom = analysis.scenarioResults.custom[analysis.metric];
  const fields = g8ScenarioCustomFieldsV4({ parameters: custom.parameters,
    data: analysis.data, scenarioResults: { custom } }).replaceAll("data-g8-v3-manual", "data-g8-company-manual")
    .replaceAll("data-g8-v3-reset-scenario", "data-g8-company-reset");
  return `${g8ForecastComparisonV5(rows, analysis.metric)}
    <details class="g8-scenario-detail" data-ui-keeper-key="g8-company-custom" data-g8-company-custom><summary>Пользовательский сценарий компании</summary>
      <p>Самостоятельный расчёт по бюджету компании и её допущениям. Отклонение от свода продуктов несопоставимо. Для текущего и прошедшего периода нужны сопоставимые факты всей компании.</p>
      ${fields}
      <div class="g8-scenario-conditions">${g8ScenarioConditionsV4({ key: "custom", definition: custom.definition })}</div>
      <p>${escapeHtml(custom.calculation?.route || custom.definition.basis)}</p>
    </details>
    <details class="g8-scenario-detail" data-ui-keeper-key="g8-company-scenario-basis"><summary>Основания сценариев и свод пользовательских сценариев продуктов</summary>
      <div class="g8-company-scenarios">${rows.map((row) => {
        const totals = analysis.scenarioResults[row.key];
        const result = totals[analysis.metric];
        const targetDelta = analysis.targetAligned && result?.complete
          ? g8DeltaLabelV3(analysis.metric, result.value - analysis.goal.target) : "Сравнение недоступно";
        return `<article class="g8-scenario-card" data-g8-company-scenario="${row.key}">
          <strong>${escapeHtml(row.key === "custom" ? "Свод пользовательских сценариев продуктов" : G8_SCENARIO_LABELS_V4[row.key])}</strong>
          <span>${row.key === "base" ? "Подтверждённые факты и планы продуктов" : `Условия изменены у ${row.changed.length} продуктов`} · к цели: ${escapeHtml(targetDelta)}</span>
          ${row.key === "custom" ? `<span>${escapeHtml(g8CompanyValueV4(analysis.metric, oldCustom?.value))} · ${oldCustom?.included.length || 0} из ${analysis.contributions.length}</span>` : ""}
          ${row.changed.map((item) => `<details class="g8-scenario-detail"><summary>${escapeHtml(item.productName)}</summary>${g8ScenarioConditionsV4({ key: row.key, definition: item.scenarios[row.key] })}<button type="button" class="g8-link" data-g8-company-product="${escapeAttr(item.product_id)}">Открыть продукт →</button></details>`).join("")}
        </article>`;
      }).join("")}</div>
    </details>`;
}

function g8CompanySectionV4(key, body, analysis, status = "", ready = false) {
  return `<details class="g2sb-block g2u-block g2vk-service g8-forecast-section" data-g8-company-section="${key}" ${analysis.data.open[key] ? "open" : ""}><summary class="g2vk-service-header">${g8ForecastSectionHeading(key, status, ready)}</summary><div class="g2vk-service-body g8-workbench-section-body">${body}</div></details>`;
}

function g8CompanyHtmlV4(analysis) {
  const status = Number.isFinite(analysis.selected.value)
    ? `Рассчитано ${analysis.selected.included.length} из ${analysis.contributions.length} продуктов` : "Недостаточно данных";
  const context = `<div class="g8-company-context">
    <div><span>Период прогноза</span><div class="g8-period-inputs"><input type="date" data-g8-company-period="periodStart" value="${escapeAttr(analysis.period.start)}" aria-label="Начало периода компании"><span>—</span><input type="date" data-g8-company-period="periodEnd" value="${escapeAttr(analysis.period.end)}" aria-label="Конец периода компании"></div></div>
    <label><span>Показатель прогноза</span><select data-g8-company-metric>${GATE8_RESULTS.map(([key, label]) => `<option value="${escapeAttr(key)}" ${analysis.data.resultMetric === key ? "selected" : ""}>${escapeHtml(label)}</option>`).join("")}</select></label>
  </div>`;
  return `${gate0SectionHeadingHtml("Компания", "Цель компании, сценарии и охват продуктового портфеля.")}
    <section class="g8-model" data-g8-model-scope="company" aria-label="Прогноз и моделирование компании">
      <div class="g8-primary-stack">
        ${g8CompanySectionV4("goal", g8GoalCardV5("company", analysis.goal) + context, analysis, analysis.goal.valid ? "Цель задана" : "Цель не задана", analysis.goal.valid)}
        ${g8CompanySectionV4("data", g8CompanyDataHtmlV4(analysis), analysis)}
        ${g8CompanySectionV4("expect", `<p class="g8-company-note">${g8PeriodModeLabel(analysis.period)}</p>` + g8CompanyResultHtmlV4(analysis), analysis, status, analysis.selected.complete)}
        ${g8CompanySectionV4("scenario", g8CompanyScenariosHtmlV4(analysis), analysis)}
        ${g8CompanySectionV4("risks", g8CompanyRisksHtmlV5(analysis), analysis, analysis.missing.length ? "Требуется уточнение" : "")}
        ${g8CompanySectionV4("action", g8CompanyActionsHtmlV4(analysis) + g8AuditHtmlV1("company", analysis) + `<details class="g8-scenario-detail" data-g8-company-subdetail="history" ${analysis.data.open.history ? "open" : ""}><summary>История: прогноз и факт</summary><div class="g8-history-actions"><button type="button" class="secondary-btn" data-g8-company-snapshot ${Number.isFinite(analysis.selected.value) ? "" : "disabled"}>Зафиксировать прогноз компании</button><small>Снимок сохраняет результат и основания. Изменение сценария не меняет прошлые записи.</small></div><div data-g8-company-history-slot>${analysis.data.open.history ? g8CompanyHistoryHtmlV4(analysis) : ""}</div></details>`, analysis)}
      </div>
    </section>`;
}

function g8CompanyRefreshV4() {
  if (activeView !== "gate" || activeGateId !== "gate-8") return;
  const section = els.contentArea.querySelector('.g8-workbench [data-gate-scope="company"]');
  if (!section) return;
  const analysis = g8CompanyAnalysisV4();
  const filter = section.querySelector('[data-g8-company-filter][aria-pressed="true"]')?.dataset.g8CompanyFilter;
  const customOpen = section.querySelector("[data-g8-company-custom]")?.open;
  section.innerHTML = g8CompanyHtmlV4(analysis);
  const filterButton = filter && section.querySelector(`[data-g8-company-filter="${CSS.escape(filter)}"]`);
  if (filterButton) g8CompanyFilterV5(filterButton);
  if (customOpen) section.querySelector("[data-g8-company-custom]").open = true;
  const open = state?.ui?.gateScopeOpenV526?.["gate-8"]?.company !== false;
  gate0SetSectionOpen("company", open);
}

function g8CombinedStatusV4(company = g8CompanyAnalysisV4(), product = g8AnalysisV3()) {
  if (company.period.start > company.period.end)
    return { key: "invalid", label: "Требуется исправить период", systemStatus: "problem" };
  const companyReady = company.selected.complete && Number.isFinite(company.selected.value);
  const productReady = Number.isFinite(product.value);
  if (companyReady && productReady && company.goal.valid)
    return { key: "calculated", label: "Рассчитано", systemStatus: "ready" };
  if (companyReady && !productReady)
    return { key: "company-only", label: "Компания рассчитана", systemStatus: "in_progress" };
  if (companyReady || productReady)
    return { key: "partial", label: "Частичный прогноз", systemStatus: "in_progress" };
  return { key: "missing", label: "Не хватает данных", systemStatus: "not_started" };
}

// The navigation only needs the selected product's base result. Keep its
// inputs and calculation identical to g8AnalysisV3, without collecting the
// entire Gate 0–7 fact report and all five presentation scenarios.
function g8ProductStatusV4(data = ensureGate8Workspace()) {
  const product = data?.product_id
    ? guruV194Product(data.product_id, state)
    : null;
  const goal = g8ProductGoalV4(product);
  const compact = g8CompactStateV3(product, goal, data);
  const context = g8CampaignContextV3(product, compact);
  const observations = g8ObservationsV3(product, context);
  const parameters = g8ParameterBundleV3(product, context, observations).parameters;
  const period = { start: compact.periodStart, end: compact.periodEnd };
  const periodValid = Boolean(period.start && period.end && period.start <= period.end);
  const actual = periodValid
    ? g8ActualForPeriodV3(observations, period.start, period.end)
    : g8ActualForPeriodV3([], "", "");
  const base = g8PresetParametersV3("base", parameters, observations);
  const metric = g8ResolvedMetric(data.resultMetric, goal) || goal.metric || "sales";
  const calculation = g8ComputeV3(base.parameters, actual, period);
  return { value: calculation.values[metric], calculation };
}

g8BlockStatuses = function (analysis = null) {
  const root = ensureGate8Workspace();
  return [g8CombinedStatusV4(g8CompanyAnalysisV4(root), analysis || g8ProductStatusV4(root)).systemStatus];
};

const __g8CompanyPreviousRenderForecastV4 = renderGate8Forecast;
renderGate8Forecast = function () {
  __g8CompanyPreviousRenderForecastV4.apply(this, arguments);
  g8CompanyRefreshV4();
  // The shared export control is part of the Gate, including this custom view.
  guruDebugEnsureToolbarButtonV119();
};

document.addEventListener("change", (event) => {
  const period = event.target?.dataset?.g8CompanyPeriod;
  const metric = event.target?.matches?.("[data-g8-company-metric]");
  const field = event.target?.dataset?.g8CompanyManual;
  if (!period && !metric && !field) return;
  const company = g8CompanyStateV4();
  if (field) company.manual[field] = event.target.value;
  if (period) company[period] = event.target.value;
  if (metric) company.resultMetric = event.target.value;
  company.updatedAt = new Date().toISOString();
  guruPersistStateFast({ durable: true });
  g8CompanyRefreshV4();
  if (field) els.contentArea.querySelector(`[data-g8-company-manual="${CSS.escape(field)}"]`)?.focus();
}, true);

function g8CompanyFilterV5(button) {
  const choice = button.dataset.g8CompanyFilter;
  const selected = choice === "selected" ? guruV194SelectedProduct(state)?.id : "";
  const container = button.closest(".g8-company-contributions");
  for (const option of container.querySelectorAll("[data-g8-company-filter]"))
    option.setAttribute("aria-pressed", String(option === button));
  let matches = 0;
  for (const row of container.querySelectorAll("[data-g8-company-match]")) {
    row.hidden = !(choice === "all" || (choice === "selected"
      ? row.dataset.g8CompanyMatch === selected
      : (row.dataset.g8CompanyCovered === "true") === (choice === "available")));
    if (!row.hidden) matches++;
  }
  container.querySelector("[data-g8-company-no-match]").hidden = matches > 0;
}

document.addEventListener("toggle", (event) => {
  const disclosure = event.target;
  if (!els.contentArea?.contains(disclosure) ||
      !disclosure.matches?.("[data-g8-company-section], [data-g8-company-subdetail]")) return;
  const key = disclosure.dataset.g8CompanySection || disclosure.dataset.g8CompanySubdetail;
  const company = g8CompanyStateV4();
  if (company.open[key] === disclosure.open) return;
  company.open[key] = disclosure.open;
  if (key === "history" && disclosure.open) {
    const slot = disclosure.querySelector("[data-g8-company-history-slot]");
    if (!slot.firstElementChild) slot.innerHTML = g8CompanyHistoryHtmlV4({ data: company });
  }
  guruScheduleUiPreferenceSave();
}, true);

document.addEventListener("click", (event) => {
  const filter = event.target?.closest?.("[data-g8-company-filter]");
  if (filter) { g8CompanyFilterV5(filter); return; }
  if (event.target?.closest?.("[data-g8-company-reset]")) {
    g8CompanyStateV4().manual = {};
    guruPersistStateFast({ durable: true });
    g8CompanyRefreshV4();
    return;
  }
  const productButton = event.target?.closest?.("[data-g8-company-product]");
  if (productButton) {
    const product = guruV194Product(productButton.dataset.g8CompanyProduct, state);
    if (!product) return;
    const ui = guruV194Ui(state);
    ui.selectedProductId = product.id;
    ui.selectedCategoryId = megaPlatformProductCategoryIds(product, state)[0] || "__uncategorized__";
    guruScheduleUiPreferenceSave();
    renderGate();
    requestAnimationFrame(() => els.contentArea.querySelector('[data-gate-scope="product"]')
      ?.scrollIntoView({ behavior: "smooth", block: "start" }));
    return;
  }
  if (event.target?.closest?.("[data-g8-company-focus-period]")) {
    els.contentArea.querySelector('[data-g8-company-section="goal"]').open = true;
    els.contentArea.querySelector('[data-g8-company-period="periodStart"]')?.focus();
    return;
  }
  if (event.target?.closest?.("[data-g8-company-snapshot]")) {
    const analysis = g8CompanyAnalysisV4();
    if (!Number.isFinite(analysis.selected.value)) return;
    analysis.data.history.push({
      id: makeId("g8-company-snapshot"),
      createdAt: new Date().toISOString(),
      project_id: activeProjectId || "",
      period: { ...analysis.period }, metric: analysis.metric,
      value: analysis.selected.value, complete: analysis.selected.complete,
      target: analysis.targetAligned ? analysis.goal.target : null,
      contributions: analysis.contributions.map((row) => ({
        product_id: row.product_id, campaign_id: row.campaign_id,
        value: row.scenarios.base.values[analysis.metric],
        marginPercent: row.parameters.margin?.valid ? row.parameters.margin.value : null,
        method: row.scenarios.base.route, source: row.source,
      })),
      modelVersion: GATE8_WORKBENCH_VERSION,
    });
    guruPersistStateFast({ durable: true });
    g8CompanyRefreshV4();
  }
}, true);

function g8ResolvedForecastExportV4() {
  const live = state;
  try {
    state = guruExportDiagnosticCloneV223(live);
    const company = g8CompanyAnalysisV4();
    const product = g8AnalysisV3();
    return {
      modelVersion: GATE8_WORKBENCH_VERSION,
      generatedAt: new Date().toISOString(),
      company: {
        project_id: activeProjectId || "", period: company.period, goal: company.goal,
        metric: company.metric, selected: company.selected, reached: company.reached,
        totals: company.totals, scenarioResults: company.scenarioResults, companyCustom: company.companyCustom,
        contributions: company.contributions, missing: company.missing,
        recommendations: company.recommendations, risks: company.risks, commonExpenses: company.commonExpenses,
        budgetGap: company.budgetGap, method: company.method,
        probability: company.probability,
        history: company.data.history,
        audit: typeof g8AuditQuestionsV1 === "function" ? g8AuditQuestionsV1("company", company) : [],
      },
      product: {
        project_id: activeProjectId || "",
        category_id: product.context.product
          ? megaPlatformProductCategoryIds(product.context.product, state)[0] || "" : "",
        product_id: product.context.product?.id || "",
        campaign_id: product.context.campaignId,
        period: product.period, goal: product.goal, metric: product.metric,
        value: product.value, reached: product.reached,
        calculation: product.calculation, parameters: product.parameters,
        scenarioResults: product.scenarioResults,
        missing: product.missingData, recommendations: product.recommendations,
        probability: product.probability, history: product.data.history,
        audit: typeof g8AuditQuestionsV1 === "function" ? g8AuditQuestionsV1("product", product) : [],
      },
    };
  } finally {
    state = live;
  }
}

const __g8CompanyPreviousGatePayloadV4 = guruGateContentPayloadV120;
guruGateContentPayloadV120 = function (gateId = activeGateId) {
  const payload = __g8CompanyPreviousGatePayloadV4.apply(this, arguments);
  if (gateId === "gate-8") payload.resolvedForecast = g8ResolvedForecastExportV4();
  return payload;
};
window.guruGateContentPayload = guruGateContentPayloadV120;

const __g8CompanyPreviousProjectPayloadV4 = guruExportProjectPayloadV223;
guruExportProjectPayloadV223 = function () {
  const payload = __g8CompanyPreviousProjectPayloadV4.apply(this, arguments);
  const gate8 = payload.gates.find((gate) => gate.exportedGateId === "gate-8");
  if (gate8) gate8.resolvedForecast = g8ResolvedForecastExportV4();
  return payload;
};
window.guruExportProjectPayload = guruExportProjectPayloadV223;

if (GURU_EXPORT_CODE_REFERENCES_V223?.["gate-8"]) {
  GURU_EXPORT_CODE_REFERENCES_V223["gate-8"].push({
    file: "gate8-company.js", line: 1, symbol: "g8CompanyAnalysisV4",
    role: "Company aggregation and resolved Gate 8 export over the shared product forecast engine",
  });
}
