// Search readouts use fixed report versions; a historical report is read by its saved ID.
import assert from 'node:assert/strict';
import { api, blur, routeGets, runPairs } from './rust-g00-pair-runner.mjs';
import { seedProject } from './rust-g02-fixture.mjs';
import { scopeOf } from './rust-g04-fixture.mjs';

const id = (n) => `0198a200-0000-7000-8000-${String(n).padStart(12, '0')}`;
const campaign = id(1);
const other = id(2);
const saved = id(3);
const historical = id(4);
const search = 'yandex_search';
const reportsOnly = process.env.GURU_G04AF_REPORTS_ONLY === '1';
const createdAt = '2026-12-12T10:00:00Z';
const period = { period_start: '2026-12-08', period_end: '2026-12-11' };
const account = 'synthetic-shop';
const totals = {
  impressions: '1020',
  clicks: '60',
  spend: '2400',
  ctr: '5.88',
  cpc: '40',
  conversions: '6',
  cr: '10',
  cpa: '400',
};
const receipt = (id, fields = {}) => ({
  id,
  ...period,
  account_id: account,
  created_at: createdAt,
  file_name: 'Отчёт API Директа',
  campaign_name: 'Ателье · Поиск',
  campaign_id: '7130234',
  registry_campaign_id: campaign,
  requested_period_end: null,
  from_api: true,
  superseded: false,
  ...fields,
});
const older = receipt(historical, {
  file_name: 'Сохранённая редакция.xlsx',
  period_start: '2026-11-24',
  period_end: '2026-11-27',
  requested_period_end: null,
  from_api: false,
  superseded: true,
});
const metrics = (fields = {}) => ({
  delta: { spend: '100' },
  detail: {},
  group: null,
  metrics: totals,
  previous: historical,
  total_used: true,
  trend_reason: null,
  trend: [
    {
      metric: 'clicks',
      before: '50',
      after: '60',
      absolute: '10',
      relative: '0.2',
    },
  ],
  ...fields,
});
const report = (item, count = 3) => ({
  import: item,
  columns: ['Фраза', 'Показы', 'Клики'],
  rows: Array.from({ length: count }, (_, n) => [
    `платье № ${n + 1}`,
    String(60 + n),
    '3',
  ]),
  rows_without_query: 1,
  total: ['Итого', '1020', '60'],
  levels: [
    metrics(),
    metrics({
      group: '551',
      metrics: { ...totals, spend: '1200', clicks: '24' },
      trend: [],
      trend_reason: 'not_confirmed',
      previous: null,
    }),
  ],
  proof: null,
});
const goal = {
  attribution: 'Последний переход',
  conversions: '4',
  selection: {
    campaign: '7130234',
    counter_id: '9001',
    goal_id: '13',
    product_id: null,
    registry_campaign: campaign,
  },
};
const observation = (fields = {}) => ({
  ...period,
  campaign_id: campaign,
  campaign: 'Ателье · Поиск',
  conversion_definition: 'Запрос цены',
  currency: 'RUB',
  direct_api: true,
  direct_gallery: { clicks: 0, impressions: 0, spend: '0' },
  dynamics: null,
  external_id: '7130234',
  finance: {},
  kind: 'paid',
  metrics: { conversions: '6' },
  plan_key: null,
  plan_reason: null,
  product_id: null,
  requested_period_end: null,
  rows: [],
  selected_goal: { cpa: '600', result: goal },
  source: 'Директ',
  time_zone: 'Europe/Moscow',
  ...fields,
});
const importHistory = {
  ...period,
  id: saved,
  file_name: 'Отчёт API Директа',
  kind: 'report',
  report_type: 'perf',
  search_kind: 'search',
  status: 'imported',
  source: 'Директ',
  campaigns: ['Ателье · Поиск'],
  tool: search,
  created_at: createdAt,
  error: null,
  ads: 3,
  phrases: 2,
  groups: 1,
  rows: 4,
  direct_goals: [goal],
};

const businessPeriod = (item, allowedCpl) => ({
  accepts_new: !item.superseded,
  clicks: '60',
  context: {
    account_id: item.account_id,
    attribution: 'Последний переход',
    campaign: item.campaign_name,
    coverage: 'Подтверждённый отчёт',
    currency: 'RUB',
    external_campaign_id: item.campaign_id,
    page_url: 'https://atelier.example.com/catalog',
    period_end: item.period_end,
    period_start: item.period_start,
    product_id: null,
    target: {
      campaign_id: campaign,
      page_key: 'fixed:catalog',
      placement: search,
      report_id: item.id,
    },
    time_zone: 'Europe/Moscow',
    vat: 'без НДС',
  },
  economics: {
    allowed_cpc: '45',
    allowed_cpl: allowedCpl,
    budget_risk: true,
    conversion: {
      multiple_orders: 0,
      paid: 2,
      pending: 1,
      qualified: 4,
      ratio: '0.5',
      unverified: 0,
    },
    cpa_difference: '125',
    cpl_difference: '-23',
    over_limit: true,
    remaining_approved_budget: '750',
  },
  metrics: {
    excluded_leads: 0,
    qualified_leads: 4,
    paid_orders: 2,
    unverified_leads: 0,
  },
  read_only_variant: item.superseded,
  records: [],
  sold_products: {},
  spend: '2400',
});

let project;
const seed = (context, origin) =>
  (project ??= seedProject(
    (path, method, data, version) =>
      api(context, origin, path, method, data, version),
    'Ателье «Нить»',
  ));
const fixture =
  ({ populated, partial, gallery, economics } = {}) =>
  async ({ page, seeded }) => {
    if (!populated) return;
    const item = receipt(saved, {
      requested_period_end: partial ? '2026-12-14' : null,
    });
    const query = receipt(id(5), {
      requested_period_end: item.requested_period_end,
    });
    const others = gallery
      ? [
          receipt(id(7), {
            campaign_name: 'Каталог',
            campaign_id: '7130235',
            registry_campaign_id: other,
          }),
        ]
      : [];
    await routeGets(page, seeded, ['/evaluation/data'], async (route) => {
      const response = await route.fetch();
      const data = await response.json();
      await route.fulfill({
        json: {
          ...data,
          search: [
            { kind: 'queries', imports: [query], current: report(query) },
            {
              kind: 'search',
              imports: [item, older, ...others],
              current: report(item, 52),
            },
          ],
          tools: gallery
            ? [
                ...data.tools.filter((tool) => tool.tool !== search),
                {
                  tool: search,
                  loaded: true,
                  last_import_at: createdAt,
                  imports: [saved],
                  observations: [
                    observation(),
                    observation({
                      campaign_id: other,
                      campaign: 'Каталог',
                      external_id: '7130235',
                      direct_gallery: null,
                      selected_goal: null,
                    }),
                  ],
                  totals: [],
                },
              ]
            : data.tools,
          history: gallery ? [importHistory] : data.history,
        },
      });
    });
    if (economics) {
      await routeGets(page, seeded, ['/evaluation/business'], (route) =>
        route.fulfill({
          json: [businessPeriod(item, '746'), businessPeriod(older, '321')],
        }),
      );
    }
    await routeGets(
      page,
      seeded,
      [`/evaluation/search/${historical}`],
      (route) => {
        assert.equal(
          new URL(route.request().url()).searchParams.get('campaign_id'),
          campaign,
        );
        return route.fulfill({ json: report(older) });
      },
    );
  };
const workspace = (page) => page.locator('[data-evaluation-search-workspace]');
async function open(page) {
  const scope = scopeOf(page, 'company');
  for (const summary of [
    scope.platform('yandex'),
    scope.direct,
    scope.tool(search),
  ]) {
    await summary.waitFor();
    if (!(await summary.evaluate((node) => node.parentElement.open)))
      await summary.click();
  }
  await workspace(page).waitFor();
  return workspace(page);
}
const panelOf = (workspace, kind) =>
  workspace.locator(`[data-search-panel=${kind}]`);
async function disclosure(parent, label) {
  await parent.locator('summary').filter({ hasText: label }).first().click();
}

async function openSavedRevision(workspace) {
  const panel = panelOf(workspace, 'search');
  await panel.locator('[data-search-loaded]').waitFor();
  await disclosure(panel, 'История загрузок');
  await panel.locator(`[data-search-history="${historical}"] button`).click();
  await panel
    .locator('[data-search-loaded] > div')
    .first()
    .getByText(/Сохранённая редакция\.xlsx/)
    .waitFor();
  return panel;
}

const scenarios = [
  {
    name: 'empty-search-panels',
    before: fixture(),
    action: async (scope) => {
      const panel = panelOf(scope, 'search');
      await disclosure(panel, 'Как получить отчёт');
      await disclosure(panel, 'История загрузок');
    },
  },
  {
    name: 'partial-api',
    before: fixture({ populated: true, partial: true }),
    action: async (scope) => {
      const panel = panelOf(scope, 'search');
      await panel.locator('[data-search-loaded]').waitFor();
      await disclosure(panel, 'Результаты анализа');
      await panel.getByText('API Директа', { exact: false }).first().waitFor();
      assert.equal(
        await panel.locator('[data-approved-comparisons]').count(),
        0,
      );
    },
  },
  {
    name: 'saved-revision',
    before: fixture({ populated: true }),
    action: async (scope) => {
      await openSavedRevision(scope);
    },
  },
  {
    name: 'saved-revision-economics',
    integrated: true,
    before: fixture({ populated: true, economics: true }),
    action: async (scope) => {
      const panel = await openSavedRevision(scope);
      const analysis = panel
        .getByText('Результаты анализа', { exact: true })
        .locator('xpath=..');
      await analysis.getByText('321 RUB', { exact: true }).waitFor();
      assert.equal(
        await analysis.getByText('746 RUB', { exact: true }).count(),
        0,
      );
    },
  },
  {
    name: 'level-and-metrics',
    before: fixture({ populated: true }),
    action: async (scope) => {
      const panel = panelOf(scope, 'search');
      await panel.locator('[data-search-loaded]').waitFor();
      await panel.locator('[data-search-loaded] select').selectOption('1');
      await disclosure(panel, 'Все показатели');
      await panel.getByRole('button', { name: 'Дальше' }).click();
      await panel
        .getByRole('cell', { name: 'платье № 52', exact: true })
        .waitFor();
      await disclosure(panel, 'Динамика');
    },
  },
  {
    name: 'gallery-and-goal',
    before: fixture({ populated: true, gallery: true }),
    action: async (scope) => {
      const campaignPicker = scope.locator(
        'select:has(option[value="latest"])',
      );
      await campaignPicker.selectOption('latest');
      await disclosure(scope, 'Фактические результаты · Товарная галерея');
      await scope.getByText(/Показы 0 · клики 0/).waitFor();
      await scope
        .getByText('Статистика галереи недоступна', { exact: false })
        .first()
        .waitFor();
    },
  },
];

await runPairs({
  gate: 'evaluation',
  seed,
  ready: (page) => page.locator('main header').first(),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios
    .filter(({ integrated }) => !reportsOnly || !integrated)
    .map(({ name, before, action }) => ({
      name,
      before,
      async action({ page }) {
        const scope = await open(page);
        await action(scope);
        if (reportsOnly) {
          await scope
            .getByText(
              'Проверьте полноту связи с оплатой, экономику и остаток бюджета перед изменением стратегии.',
              { exact: true },
            )
            .evaluateAll((notes) =>
              notes.forEach((note) =>
                note.setAttribute('data-g04af-business-diagnostics', 'true'),
              ),
            );
        }
        await blur(page);
      },
    })),
});
