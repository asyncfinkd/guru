// G01Ab paired React/Rust verification of «Объём рынка» and «Период принятия
// решения и жизненный цикл клиента» of the company and the selected product.
// Complete Gate 1 pages are compared; the React blocks which are not ported yet
// are hidden with `display: none`. Environment and output as in
// rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  ASSESSMENT,
  estimate,
  research,
  seedChoices,
  seedProject,
  UNPORTED,
} from './rust-g01ab-fixture.mjs';

const MARKET = '/market-assessment';
const LIFECYCLE = '/customer-lifecycle';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const seeded = await seedProject(call, 'Ателье «Нить»', {
    selected: !scenario.unselected,
  });
  if (scenario.unselected) return seeded;
  Object.assign(seeded, await seedChoices(call, seeded));
  if (!scenario.filled) return seeded;
  const [brides, mothers] = seeded.segments;
  const scoped = (path) => `${seeded.root}${path}?product_id=${seeded.product}`;
  await call(seeded.root + MARKET, 'PUT', ASSESSMENT);
  await call(scoped(MARKET), 'PUT', {
    ...ASSESSMENT,
    unit: 'revenue',
    forecast_matches_market: false,
    tam: null,
    capacity: estimate('5', '5', { confidence: 'low' }),
  });
  await call(seeded.root + LIFECYCLE, 'PUT', research(brides), 0);
  await call(
    seeded.root + LIFECYCLE,
    'PUT',
    research(mothers, { actions: [], forecast: null }),
    0,
  );
  await call(
    scoped(LIFECYCLE),
    'PUT',
    research(brides, { jtbd_id: seeded.job }),
    0,
  );
  return seeded;
}

const market = (page, scope = 'company') =>
  scope === 'company'
    ? page.locator('#market-assessment-company')
    : page.locator('[id^="market-assessment-"]:not([id$="company"])');
const lifecycle = (page, scope = 'company') =>
  page.locator(`#${scope}-customer-lifecycle`);
const openAll = (block) =>
  block.evaluate((node) => {
    for (const details of [node, ...node.querySelectorAll('details')])
      if (details.matches('details')) details.open = true;
  });
const field = (form, name) =>
  form.locator(`[name="${name}"]:not([type=hidden])`);
async function fill(form, values) {
  for (const [name, value] of Object.entries(values)) {
    const input = field(form, name);
    if (await input.evaluate((e) => e.matches('select')))
      await input.selectOption(value);
    else await input.fill(value);
  }
}
const CONTEXT = {
  category: 'Платья',
  segment: 'Невесты',
  geography: 'Москва',
  service_conditions: 'Доставка',
  start: '2026-12-01',
  end: '2026-12-31',
};
const RESEARCH = {
  trigger: 'Сезон',
  source: 'Опрос',
  source_date: '2026-11-01',
  cohort_start: '2026-10-01',
  cohort_end: '2026-10-31',
  horizon_days: '60',
};
const measures = {
  'sam.low': '10',
  'sam.high': '20',
  'sam.source': 'Отчёт',
  'sam.source_date': '2026-11-01',
  'sam.method': 'Подсчёт',
  'sam.assumptions': 'Нет',
};
const save = (form) => form.getByRole('button', { name: /^Сохранить/ }).click();
const newResearch = async (page, scope) => {
  await lifecycle(page, scope).getByText('Добавить исследование').click();
  return lifecycle(page, scope).locator('details').last().locator('form');
};
const alert = (form) => form.getByRole('alert').waitFor();

const distribution = (sample_size, p50_days, p75_days) => ({
  p50_days,
  p75_days,
  sample_size,
  same_day: Math.min(sample_size, 1),
  days_1_to_3: Math.max(sample_size - 3, 0),
  days_4_to_7: Math.min(Math.max(sample_size - 1, 0), 2),
  days_8_to_30: 0,
  over_30: 0,
});
/** Linked customers come from confirmed sales, which this page cannot create. */
const measurement = (channel, more) => ({
  channel,
  cohort_start: '2026-10-01',
  cohort_end: '2026-10-31',
  horizon_days: 90,
  linked_customers: 12,
  incomplete_customers: 1,
  pending_customers: 2,
  oldest_pending_days: 5,
  latest_first_paid: '2026-10-30',
  first_contact_to_lead: distribution(12, '2.5', '4'),
  first_contact_to_order: distribution(7, '3', null),
  first_contact_to_payment: distribution(3, '3', null),
  first_to_repeat: distribution(0, null, null),
  contacts_per_customer: '2.25',
  observed_customers: 9,
  currency: 'RUB',
  repeat_customers: 3,
  repeat_rate: '0.3333333333',
  historical_revenue_ltv: '51234.50',
  historical_contribution_ltv: null,
  source_labels: ['CRM', 'Касса'],
  ...more,
});

const scenarios = [
  {
    name: 'company-empty',
    unselected: true,
    action: async ({ page }) => {
      await openAll(market(page));
      await newResearch(page, 'company');
    },
  },
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [MARKET, LIFECYCLE], hold),
    action: async ({ page }) => {
      await market(page).locator(':scope > summary').click();
      await market(page, 'product').locator(':scope > summary').click();
    },
  },
  {
    name: 'load-error',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [MARKET, LIFECYCLE], serverError),
    action: async ({ page }) => {
      for (const scope of ['company', 'product']) {
        await openAll(market(page, scope));
        await alert(market(page, scope));
        await alert(lifecycle(page, scope));
      }
    },
  },
  {
    name: 'empty-open',
    action: async ({ page }) => {
      for (const scope of ['company', 'product']) {
        await openAll(market(page, scope));
        await newResearch(page, scope);
      }
    },
  },
  { name: 'filled-collapsed', filled: true, action: async () => {} },
  {
    name: 'filled-open',
    filled: true,
    action: async ({ page }) => {
      for (const scope of ['company', 'product']) {
        await openAll(market(page, scope));
        await openAll(lifecycle(page, scope));
      }
    },
  },
  {
    name: 'measured',
    filled: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [LIFECYCLE], async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        const segment_id = json.entries[0].research.segment_id;
        json.entries[0].measurements = [
          measurement('yandex_search', { segment_id }),
          measurement('vk_ads', {
            segment_id,
            contacts_per_customer: null,
            currency: null,
            repeat_rate: null,
            source_labels: [],
          }),
        ];
        await route.fulfill({ response, json });
      }),
    action: async ({ page }) => {
      await openAll(lifecycle(page));
      await openAll(lifecycle(page, 'product'));
    },
  },
  {
    name: 'saved',
    action: async ({ page }) => {
      await openAll(market(page, 'product'));
      await fill(market(page, 'product'), { ...CONTEXT, ...measures });
      await save(market(page, 'product'));
      await market(page, 'product').getByRole('status').waitFor();
      const form = await newResearch(page, 'product');
      await fill(form, RESEARCH);
      await save(form);
      await lifecycle(page, 'product').getByText('Невесты · Сезон').waitFor();
      await openAll(lifecycle(page, 'product'));
    },
  },
  {
    // The API's own texts: SAM above TAM, and research which already exists.
    name: 'refused',
    filled: true,
    action: async ({ page }) => {
      await openAll(market(page));
      await fill(market(page), { 'sam.high': '99000' });
      await save(market(page));
      await alert(market(page));
      const form = await newResearch(page, 'company');
      await fill(form, RESEARCH);
      await save(form);
      await alert(form);
    },
  },
  {
    // The generic text: an estimate without its date, half of a range.
    name: 'incomplete',
    action: async ({ page }) => {
      await openAll(market(page));
      await fill(market(page), { ...CONTEXT, 'tam.low': '5' });
      await save(market(page));
      await alert(market(page));
      const form = await newResearch(page, 'product');
      await fill(form, { ...RESEARCH, 'need.min': '3' });
      await save(form);
      await alert(form);
    },
  },
  {
    name: 'follow-ups',
    filled: true,
    action: async ({ page }) => {
      await openAll(lifecycle(page));
      const forms = lifecycle(page).locator('form');
      const button = (form, name) => form.getByRole('button', { name });
      for (let i = 2; i < 20; i++)
        await button(forms.first(), 'Добавить сценарий').click();
      await button(forms.nth(1), 'Добавить сценарий').click();
      await button(forms.nth(1), 'Добавить сценарий').click();
      await button(forms.nth(1), 'Удалить последний сценарий').click();
    },
  },
  {
    name: 'saving',
    pending: true,
    before: ({ page, seeded }) =>
      page.route('**/api' + seeded.root + '/**', (route) =>
        route.request().method() === 'PUT' ? hold() : route.fallback(),
      ),
    action: async ({ page }) => {
      await openAll(market(page));
      await fill(market(page), CONTEXT);
      await save(market(page));
      const form = await newResearch(page, 'company');
      await fill(form, RESEARCH);
      await save(form);
      await page.waitForFunction(
        () => document.querySelectorAll('main form button:disabled').length > 1,
      );
    },
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed,
  ready: (page) => lifecycle(page).locator('h3'),
  section: (page) => market(page),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
