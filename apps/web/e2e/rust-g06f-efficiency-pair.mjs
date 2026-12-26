// G06f compares the complete Gate 6 page, with the confirmed business facts
// in company and product scope. API variants keep report and ledger IDs stable.
import assert from 'node:assert/strict';
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  fixTimes,
  routeResults,
  seedReport,
  seedSnapshots,
} from './rust-g06-fixture.mjs';

const path = ['/evaluation/business'];
const id = (n) => `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
const summary = (page, scope) => page.locator(`#report-${scope}-efficiency`);
const open = (page, scope) =>
  summary(page, scope)
    .locator(':scope > summary')
    .click({ position: { x: 5, y: 5 } });

function period(index, acquisition, sold, scoped) {
  const target = {
    campaign_id: id(index),
    report_id: id(10 + index),
    page_key: `landing:${index}`,
    placement: index === 1 ? 'yandex_search' : 'yandex_rsya',
  };
  const date = '2026-02-02';
  const sales = {
    paid_orders: 2,
    quantity: '3',
    received: '12500.5',
    paid_order_cost: '1000',
    unallocated_paid_orders: 3,
    unknown_composition_orders: 1,
  };
  const record = (n, order) => ({
    confirmed_at: '2026-02-06T09:30:00Z',
    target,
    version: 1,
    lead: {
      date,
      lead_id: `заявка-${n}`,
      qualification: 'qualified',
      source: 'workshop',
      closed_without_sale: !order,
      orders: order ? [order] : [],
    },
  });
  return {
    accepts_new: true,
    context: {
      target,
      account_id: '42',
      attribution: 'last',
      campaign: `Кампания ${index}`,
      coverage: 'full',
      currency: 'RUB',
      external_campaign_id: String(100 + index),
      page_url: 'https://example.test/atelier',
      product_id: acquisition,
      period_start: '2026-02-01',
      period_end: '2026-02-28',
      time_zone: 'Europe/Moscow',
      vat: 'included',
    },
    report_source: 'file',
    report_status: 'imported',
    metrics: {
      qualified_leads: 2,
      orders: 1,
      paid_orders: 1,
      payment_events: 1,
      refund_events: 1,
      excluded_leads: 0,
      unverified_leads: 1,
      payments: '14000',
      refunds: '1500',
      received: '12500',
      paid_order_cost: '2000',
      qualified_cpl: '1000',
      verified_costs: '4000',
    },
    spend: '2000',
    net_profit: null,
    period_costs: null,
    profit_basis: null,
    scope_sales: scoped ? sales : null,
    sold_products: { [sold]: sales },
    records: [
      record(1, {
        id: 'заказ-1',
        date,
        status: 'confirmed',
        items_complete: true,
        costs: { goods: '4000' },
        items: [
          {
            id: 'позиция-1',
            product_id: sold,
            quantity: '3',
            amount: '14000',
            received: '12500',
          },
        ],
        payments: [
          {
            id: 'оплата-1',
            date,
            amount: '14000',
            refunds: [{ id: 'возврат-1', date: '2026-02-04', amount: '1500' }],
          },
        ],
      }),
      record(2),
    ],
  };
}

const respond =
  (crossProduct) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, path, (route) => {
      const selected = new URL(route.request().url()).searchParams.get(
        'product_id',
      );
      const acquisition = selected && crossProduct ? seeded.second : selected;
      return route.fulfill({
        json: [
          period(1, acquisition, seeded.first, !!selected),
          period(2, acquisition, seeded.first, !!selected),
        ],
      });
    });

async function seed(context, origin, scenario) {
  const call = (...args) => api(context, origin, ...args);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  const seeded = await seedReport(call, `/projects/${project.id}`);
  if (scenario.filled) await seedSnapshots(call, seeded);
  return seeded;
}

const scenarios = [
  { name: 'closed' },
  {
    name: 'empty',
    act: async (page) => {
      await open(page, 'company');
      await summary(page, 'company')
        .getByText(/пока нет подтверждённых бизнес-результатов/)
        .waitFor();
    },
  },
  {
    name: 'cohorts',
    filled: true,
    setup: respond(false),
    act: async (page) => {
      await open(page, 'company');
      await open(page, 'product');
      await summary(page, 'company')
        .getByRole('combobox')
        .selectOption({ index: 1 });
      await summary(page, 'company')
        .locator(`[data-business-report-id="${id(12)}"]`)
        .waitFor();
    },
  },
  {
    name: 'history',
    filled: true,
    setup: respond(false),
    act: async (page) => {
      await open(page, 'company');
      const history = summary(page, 'company').getByText(
        'Подтверждённые заявки, заказы, оплаты и возвраты',
        { exact: true },
      );
      await history.click();
      await history
        .locator('xpath=..')
        .getByRole('combobox')
        .selectOption({ index: 1 });
      await summary(page, 'company').getByText('Закрыта без продажи').waitFor();
    },
  },
  {
    name: 'cross-product',
    filled: true,
    setup: respond(true),
    act: async (page) => {
      await open(page, 'product');
      await summary(page, 'product')
        .getByText('Подтверждённые заявки, заказы, оплаты и возвраты', {
          exact: true,
        })
        .click();
      await summary(page, 'product')
        .getByText('Подтверждённые проданные товары')
        .waitFor();
      assert.equal(
        await summary(page, 'product')
          .getByText('Подтверждённый результат кампании')
          .count(),
        0,
      );
    },
  },
  {
    name: 'loading',
    pending: true,
    setup: ({ page, seeded }) => routeGets(page, seeded, path, hold),
    act: (page) => open(page, 'company'),
  },
  {
    name: 'error',
    setup: ({ page, seeded }) => routeGets(page, seeded, path, serverError),
    act: (page) => open(page, 'company'),
  },
];

await runPairs({
  gate: 'reports',
  seed,
  ready: (page) => page.locator('#report-product-journal'),
  section: (page) => page.locator('main'),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      if (scenario.filled) await routeResults(opened.page);
      else await fixTimes(opened.page);
      await scenario.setup?.(opened);
    },
    action: async ({ page }) => {
      await scenario.act?.(page);
      await blur(page);
    },
  })),
});
