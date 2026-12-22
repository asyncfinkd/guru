import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { writeFile } from 'node:fs/promises';
import { chromium, request } from 'playwright';

const apiOrigin = new URL(
  process.env.GURU_CONTRACT_API_ORIGIN ?? 'http://127.0.0.1:58206',
);
const browserOrigin = new URL(
  process.env.GURU_CONTRACT_BROWSER_ORIGIN ?? 'http://127.0.0.1:58207',
);
for (const url of [apiOrigin, browserOrigin])
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));

// Seed the actual backend through its existing APIs. These writes are fixture
// setup for the selected read contracts and need no Yandex connections.
async function seed() {
  const context = await request.newContext({ baseURL: apiOrigin.origin });
  const api = async (method, path, data, version) => {
    const response = await context.fetch(`/api${path}`, {
      method,
      data,
      headers: version === undefined ? {} : { 'If-Match': String(version) },
    });
    assert(response.ok(), `${method} ${path}: ${response.status()}`);
    return response.json();
  };
  try {
    const email = `f02-support-${randomUUID()}@example.test`;
    const password = randomUUID();
    await api('POST', '/auth/register', {
      email,
      password,
      name: 'F02 synthetic economics',
    });
    const { id: project } = await api('POST', '/projects', {
      name: 'Synthetic economics contract',
    });
    const root = `/projects/${project}`;
    const { id: segment } = await api('POST', `${root}/segments`, {
      name: 'Seasonal gifts',
    });
    const { id: product } = await api('POST', `${root}/products`, {
      name: 'Fixture gift',
      continuum: 'pure_product',
    });
    const { id: control } = await api('POST', `${root}/products`, {
      name: 'Control gift',
    });
    await api(
      'PUT',
      `${root}/marketing-system`,
      {
        platform: {
          fixed: { catalog: 'https://fixture.invalid/catalog' },
          products: { [product]: 'https://fixture.invalid/gift' },
        },
        infra: [],
        channels: [],
      },
      0,
    );
    await api(
      'PUT',
      `${root}/products/${product}/goal`,
      {
        metric: 'sales',
        mode: 'range',
        start: '2026-01-01',
        end: '2026-01-31',
        target: '100',
      },
      0,
    );
    const calculator = await api(
      'PUT',
      `${root}/products/${product}/unit-economics`,
      {
        budgets: [
          { id: 'ads', category: 'Реклама и продажи', amount: '10000' },
        ],
        product: {
          individual: [{ id: 'goods', name: 'Состав заказа', amount: '600' }],
        },
        pricing: {
          actual: '2000',
          fees: '10',
          order_units: '1',
          order_refunds: '0',
          target_order_profit: '400',
        },
      },
      0,
    );
    assert.equal(calculator.calc.order_economics.allowed_cpa, 800);
    await api(
      'PUT',
      `${root}/customer-lifecycle?product_id=${product}`,
      {
        segment_id: segment,
        jtbd_id: null,
        trigger: 'Holiday',
        source: 'Synthetic interview',
        source_date: '2026-01-01',
        kind: 'hypothesis',
        confidence: 'low',
        need_to_purchase: { min: 1, max: 10 },
        contact_to_purchase: null,
        accelerators: 'Delivery',
        barriers: 'Price',
        season_or_deadline: 'Holiday',
        actions: [],
        cohort_start: '2026-01-01',
        cohort_end: '2026-01-10',
        horizon_days: 90,
        forecast: {
          expected_orders: '2',
          expected_net_revenue_per_order: '1000',
          expected_contribution_per_order: '400',
          acquisition_cost: '100',
          followup_cost: '50',
          source: 'Synthetic assumption',
          source_date: '2026-01-01',
          confidence: 'low',
        },
      },
      0,
    );
    const base = `${root}/evaluation`;
    const external = '7123457';
    const sheets = [
      {
        name: 'Отчёт',
        rows: [
          ['Отчёт: Статистика по кампании · Размещение в поиске'],
          ['Клиент: Тестовый кабинет (qa-cabinet)'],
          ['Период: 05.01.2026 - 08.01.2026'],
          ['Часовой пояс: Europe/Moscow'],
          ['Атрибуция: Последний значимый переход'],
          ['Цель: Заявка'],
          ['НДС: без НДС'],
          ['Фильтры отчёта: Тип площадки = Поиск'],
          [
            '№ Кампании',
            'Кампания',
            '№ Группы',
            '№ Объявления',
            'Тип площадки',
            'Показы',
            'Клики',
            'CTR, %',
            'Расход, ₽',
            'Конверсии',
            'CPA',
          ],
          [
            external,
            'Тест',
            '551',
            '9001',
            'Поиск',
            '1200',
            '60',
            '5',
            '2000',
            '3',
            '666,67',
          ],
          [
            external,
            'Тест',
            '552',
            '9002',
            'Поиск',
            '800',
            '20',
            '2,5',
            '1500',
            '0',
            '-',
          ],
          ['Итого', '', '', '', '', '2000', '80', '4', '3500', '3', '1166,67'],
        ],
      },
    ];
    const entry = { tool: 'yandex_search', product_id: null };
    const file_name = 'synthetic-economics-source.xlsx';
    const preview = await api('POST', `${base}/imports/preview`, {
      file_name,
      sheets,
      entry,
    });
    const saved = await api('POST', `${base}/imports`, {
      file_name,
      sheets,
      entry,
      meta: { ...preview.report.meta, confirmed: true },
      mode: 'skip',
    });
    assert.equal(saved.outcome.kind, 'imported');
    const { registry } = await api('GET', `${base}/data`);
    const campaign = registry.find((row) => row.external_id === external).id;
    const page_key = `product:${product}`;
    await api(
      'PUT',
      `${base}/registry/${campaign}/landings?placement=yandex_search`,
      {
        level: 'campaign',
        entity_id: '',
        page_key,
        checked_url: 'https://fixture.invalid/gift',
        same_destination: true,
      },
    );
    const report = saved.import_id;
    await api(
      'PUT',
      `${base}/business?product_id=${product}`,
      {
        target: {
          campaign_id: campaign,
          placement: 'yandex_search',
          report_id: report,
          page_key,
        },
        lead: {
          source: 'workshop',
          lead_id: 'SYNTHETIC-ECO-LEAD',
          date: '2026-01-06',
          qualification: 'qualified',
          customer_link: {
            anonymous_id: 'synthetic-customer',
            first_contact_at: '2026-01-05T10:00:00Z',
            first_channel: 'yandex_search',
            segment_id: segment,
            source: 'Synthetic local fixture',
            observed_through: '2026-04-10',
          },
          orders: [
            {
              id: 'SYNTHETIC-ECO-ORDER',
              date: '2026-01-06',
              status: 'confirmed',
              costs: {
                goods: '200',
                packaging: '10',
                commission: '0',
                seller_shipping: '0',
                fixed: '0',
                taxes: '0',
                other: '0',
              },
              payments: [
                {
                  id: 'PAYMENT',
                  date: '2026-01-07',
                  amount: '1500',
                  refunds: [],
                },
              ],
              items_complete: true,
              items: [
                {
                  id: 'LINE',
                  product_id: product,
                  quantity: '1',
                  amount: '1500',
                  received: '1500',
                },
              ],
            },
          ],
        },
      },
      0,
    );
    return {
      email,
      password,
      project,
      product,
      control,
      segment,
      campaign,
      report,
    };
  } finally {
    await context.dispose();
  }
}

const fixture = await seed();
if (process.env.GURU_ECONOMICS_FIXTURE_OUTPUT)
  await writeFile(
    process.env.GURU_ECONOMICS_FIXTURE_OUTPUT,
    JSON.stringify(fixture),
    { mode: 0o600, flag: 'wx' },
  );
if (process.env.GURU_ECONOMICS_SEED_ONLY === '1') {
  console.log('Seeded disposable economics fixture');
} else {
  const browser = await chromium.launch();
  try {
    const context = await browser.newContext();
    const page = await context.newPage();
    const requests = [];
    const exceptions = [];
    const transportFailures = [];
    const badResponses = [];
    page.on('request', (request) => {
      if (
        new URL(request.url()).origin === apiOrigin.origin &&
        new URL(request.url()).pathname.startsWith('/api/')
      )
        requests.push({
          method: request.method(),
          path: new URL(request.url()).pathname,
          query: new URL(request.url()).search,
        });
    });
    page.on('response', (response) => {
      if (
        new URL(response.url()).origin === apiOrigin.origin &&
        response.status() >= 400
      )
        badResponses.push(response.status());
    });
    page.on('pageerror', (error) => exceptions.push(error.message));
    page.on('requestfailed', (request) =>
      transportFailures.push(request.failure()?.errorText),
    );
    await page.goto(browserOrigin.href, { waitUntil: 'domcontentloaded' });
    await page.evaluate(
      async ({ origin, moduleUrl, fixture, sameOrigin }) => {
        const probe = await import(moduleUrl);
        await probe.default();
        await probe.verify_economics_support(
          origin,
          JSON.stringify(fixture),
          sameOrigin,
        );
      },
      {
        origin: apiOrigin.origin,
        moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
        fixture,
        sameOrigin: apiOrigin.origin === browserOrigin.origin,
      },
    );
    const business = requests.filter(({ path }) =>
      path.endsWith('/evaluation/business'),
    );
    assert(business.some(({ query }) => query === ''));
    assert(
      business.some(
        ({ query }) =>
          new URLSearchParams(query).get('product_id') === fixture.product,
      ),
    );
    assert(
      business.some(
        ({ query }) => new URLSearchParams(query).get('variants') === 'true',
      ),
    );
    assert(
      business.some(
        ({ query }) => new URLSearchParams(query).get('variants') === 'false',
      ),
    );
    assert.deepEqual(badResponses.sort(), [401, 404, 404]);
    assert.deepEqual(exceptions, []);
    assert.deepEqual(transportFailures, []);
    console.log(
      `PASS Chromium ${browser.version()}: ${requests.length} real API requests; typed economics sources, lifecycle, journal, attachment bytes and scope isolation, zero unexpected errors.`,
    );
  } finally {
    await browser.close();
  }
}
