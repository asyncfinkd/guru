// Full Gate 4 page through the analytical disclosures, using fixed report evidence.
import assert from 'node:assert/strict';
import { api, blur, routeGets, runPairs } from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import { scopeOf, UNPORTED } from './rust-g04-fixture.mjs';

const unported = [
  UNPORTED.split(', ')[0],
  '[data-evaluation-tool=yandex_rsya] :is([data-evaluation-block=bridge], [data-evaluation-block=finance]) > div',
].join(', ');
const id = (n) => `0198a000-0000-7000-8000-${String(n).padStart(12, '0')}`;
const registered = id(1);
const iteration = id(2);
const pageUrl = 'https://atelier.example.com/';
const createdAt = '2026-11-14T08:30:00Z';
const start = '2026-11-01';
const end = '2026-11-14';
const scope = { period_start: start, period_end: end };
const campaign = 'Платья в сетях';
const initialCampaign = {
  ...scope,
  account_id: 'synthetic-shop',
  ads: 3,
  campaign_type: 'ЕПК',
  conversion_definition: 'Запрос на примерку',
  direct_placements: ['yandex_rsya', 'yandex_search'],
  external_id: '7123457',
  groups: 2,
  id: registered,
  landings: 1,
  last_import_at: createdAt,
  name: campaign,
  phrases: 4,
  regions: ['Казань'],
  source: 'Файл Мастера отчётов',
  status: 'ready',
  tool: 'yandex_rsya',
};
const savedChange = {
  after: 'Сократили расход',
  before: 'Нецелевые переходы',
  campaign,
  campaign_type: 'ЕПК',
  change: null,
  created_at: createdAt,
  iteration: {
    campaign_id: registered,
    change_date: end,
    check_date: '2026-11-28',
    hypothesis: 'Снизить стоимость заявки',
    id: iteration,
    level: 'placement',
    outcome: 'Подтверждён результат',
    product_id: null,
    reason: 'Несопоставимые площадки',
    status: 'worked',
    target_metric: 'cpa',
  },
  level: null,
  source: '',
};
const event = {
  after: 'Примерка в ателье',
  before: 'Пошив на заказ',
  campaign,
  campaign_type: 'ЕПК',
  change: 'title_changed',
  created_at: createdAt,
  iteration: null,
  level: 'ad',
  source: 'Директ',
};
const iterationComparison = {
  after: { start: '2026-11-15', end: '2026-11-28' },
  before: { start, end },
  campaign,
  change_date: end,
  delta: {
    absolute: '-150',
    before: '500',
    after: '350',
    relative_percent: '-30',
  },
  evidence: {
    after_report: id(3),
    after_source: 'Прямой отчёт API',
    before_report: id(4),
    before_source: 'Файл Мастера отчётов',
    business_records: true,
    currency: 'RUB',
    goal: 'Запрос на примерку',
    page_url: pageUrl,
  },
  iteration_id: iteration,
  metric: 'cpa',
  overlapping_changes: [id(6)],
  reason: null,
};
const coverage = {
  campaign,
  clicks: '60',
  cpa: '500',
  ctr: '5',
  impressions: '1200',
  leads: '6',
  period_end: end,
  period_start: start,
  source: 'Директ',
  spend: '3000',
};
const data = ({ loaded }, fixture) => {
  if (!loaded) return fixture;
  return {
    ...fixture,
    ad_rows: [{ ...coverage, cr: '10', status: 'in_progress' }],
    compare: [
      {
        after_cpa: '350',
        after_end: iterationComparison.after.end,
        after_leads: '8',
        after_spend: '2800',
        after_start: iterationComparison.after.start,
        before_cpa: '500',
        before_end: end,
        before_leads: '6',
        before_spend: '3000',
        before_start: start,
        campaign,
        change: '-0.3',
        conclusion: 'better',
      },
    ],
    decisions: [
      {
        ...scope,
        campaign,
        campaign_id: registered,
        cpa: '500',
        placement: 'yandex_rsya',
        recommendation: 'continue',
        report_id: null,
        spend: '3000',
      },
    ],
    input: {
      loaded: ['perf', 'search_placement'],
      snapshots: [{ ...coverage, report_type: 'perf', canonical: true }],
      structure_loaded: true,
    },
    iteration_comparisons: [iterationComparison],
    journal: [event, savedChange],
    problems: [
      {
        ...coverage,
        condition: 'Сети',
        conversions: '6',
        cr: '10',
        report_type: 'placement',
        verdict: 'check',
      },
    ],
    registry: [
      initialCampaign,
      {
        ...initialCampaign,
        account_id: '',
        direct_placements: [],
        external_id: '7123458',
        id: null,
        last_import_at: null,
        name: 'Показ структуры',
        status: null,
        tool: 'yandex_search',
      },
    ],
    setup: {
      ads: 3,
      campaigns: 1,
      groups: 2,
      phrases: 4,
      total_rows: 2,
      rows: [
        {
          campaign_id: '7123457',
          campaign_name: campaign,
          group_id: '551',
          group_name: 'Пошив',
          ad_id: '9001',
          title: 'Платья на заказ',
          phrase_id: '801',
          phrase: 'платье на заказ',
        },
      ],
    },
  };
};
const target = (level, id, source_urls, more = {}) => ({
  confirmed: null,
  group_id: '551',
  id,
  level,
  source_urls,
  suggested_page: null,
  ...more,
});
const fixture =
  (options = {}) =>
  async ({ page, seeded }) => {
    await routeGets(page, seeded, ['/evaluation/data'], async (route) => {
      const response = await route.fetch();
      await route.fulfill({ json: data(options, await response.json()) });
    });
    await routeGets(
      page,
      seeded,
      [`/evaluation/registry/${registered}/landings`],
      (route) => {
        const query = new URL(route.request().url()).searchParams;
        return route.fulfill({
          json: {
            account_id: 'synthetic-shop',
            external_id: '7123457',
            placement: query.get('placement'),
            pages: [
              {
                key: 'fixed:home',
                name: 'Главная',
                product_id: null,
                url: pageUrl,
              },
            ],
            results: [
              {
                ...scope,
                clicks: '29',
                conversions: '3',
                currency: 'RUB',
                impressions: '580',
                page_url: pageUrl,
                product_id: null,
                report_id: id(4),
                source: 'Подтверждённый отчёт',
                spend: '1600',
              },
            ],
            targets: [
              target('campaign', '7123457', [pageUrl], {
                suggested_page: 'fixed:home',
              }),
              target(
                'group',
                '551',
                options.ambiguous ? [pageUrl, pageUrl + 'catalog'] : [],
              ),
              target('ad', '9001', [pageUrl], {
                confirmed: {
                  confirmed_at: createdAt,
                  effective_from: start,
                  id: id(5),
                  page_key: 'fixed:home',
                  page_url: pageUrl,
                  product_id: null,
                },
              }),
            ],
          },
        });
      },
    );
  };
let project;
let productProject;
const seed = (context, origin, scenario) => {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const create = () => seedProject(call, 'Ателье «Нить»');
  if (scenario.name !== 'product-analysis') return (project ??= create());
  return (productProject ??= create().then(async (seeded) => ({
    ...seeded,
    ...(await seedProducts(call, seeded.root)),
  })));
};
async function open(page, scope) {
  const tool = scopeOf(page, scope);
  for (const summary of [
    tool.platform('yandex'),
    tool.direct,
    tool.tool('yandex_rsya'),
  ]) {
    await summary.waitFor();
    if (!(await summary.evaluate((node) => node.parentElement.open)))
      await summary.click();
  }
  return tool.card('yandex_rsya');
}
const block = (card, name) => card.locator(`[data-evaluation-block=${name}]`);
async function show(card, name) {
  const details = block(card, name);
  await details.locator(':scope > summary').click();
  return details;
}
const scenarios = [
  {
    name: 'empty-analysis',
    before: fixture(),
    action: async (card) => {
      for (const name of [
        'registry',
        'setup',
        'input',
        'ad',
        'journal',
        'compare',
        'decision',
      ])
        await show(card, name);
    },
  },
  {
    name: 'readouts',
    before: fixture({ loaded: true }),
    action: async (card) => {
      for (const name of ['setup', 'input', 'ad', 'decision'])
        await show(card, name);
      await block(card, 'ad')
        .getByText(campaign, { exact: true })
        .first()
        .waitFor();
    },
  },
  {
    name: 'registry-filter',
    before: fixture({ loaded: true }),
    action: async (card) => {
      const registry = await show(card, 'registry');
      await registry.locator('select').first().selectOption('7123458');
      assert.equal(
        await registry
          .locator('tbody')
          .getByRole('row')
          .filter({ hasText: campaign })
          .count(),
        0,
      );
    },
  },
  ...[false, true].map((ambiguous) => ({
    name: ambiguous ? 'registry-multiple-destinations' : 'registry-landing',
    before: fixture({ loaded: true, ambiguous }),
    action: async (card) => {
      const registry = await show(card, 'registry');
      await registry.locator('table details > summary').first().click();
      await registry
        .locator('select:has(option[value="group:551"])')
        .selectOption('group:551');
      if (!ambiguous) {
        await registry.locator('input[type=url]').fill(pageUrl);
        await registry
          .locator('select:has(option[value="fixed:home"])')
          .selectOption('fixed:home');
        await registry.locator('input[type=checkbox]').check();
        assert(
          await registry
            .getByRole('button', { name: 'Подтвердить страницу' })
            .isEnabled(),
        );
      } else {
        assert.equal(await registry.locator('input[type=url]').count(), 0);
      }
    },
  })),
  {
    name: 'journal-edit',
    before: fixture({ loaded: true }),
    action: async (card) => {
      const journal = await show(card, 'journal');
      await journal
        .locator('[data-evaluation-journal=iteration] button')
        .first()
        .click();
      await journal
        .locator('[data-evaluation-iteration-form] textarea')
        .first()
        .fill('Уточнили исходную гипотезу');
    },
  },
  {
    name: 'product-analysis',
    scope: 'product',
    before: fixture({ loaded: true }),
    action: async (card) => {
      await show(card, 'registry');
      const journal = await show(card, 'journal');
      await journal.locator('[data-evaluation-iteration-add]').click();
      await journal
        .locator('[data-evaluation-iteration-form] textarea')
        .first()
        .fill('Новая заявка по товару');
    },
  },
  {
    name: 'journal-comparison',
    before: fixture({ loaded: true }),
    action: async (card) => {
      await show(card, 'journal');
      const comparison = await show(card, 'compare');
      await comparison
        .locator(`a[href="#evaluation-iteration-${iteration}"]`)
        .waitFor();
    },
  },
];

await runPairs({
  gate: 'evaluation',
  seed,
  unported,
  ready: (page) => page.locator('main header').first(),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios.map(({ name, before, action, scope = 'company' }) => ({
    name,
    before,
    async action({ page }) {
      await action(await open(page, scope));
      await blur(page);
    },
  })),
});
