// Confirmed outcomes in the company and product reports of the real API.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';

const account = {
  email: `g06f-${randomUUID()}@example.test`,
  password: randomUUID(),
  name: 'Подтверждённый результат',
};
const landing = 'https://atelier.example.test/';
const placement = 'yandex_search';

async function seedBusiness(api, root) {
  const { first: product } = await seedProducts(api, root);
  await api(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        fixed: { catalog: 'https://atelier.example.test/catalog' },
        products: { [product]: landing },
      },
      infra: [],
      channels: [],
    },
    0,
  );
  const input = {
    entry: { tool: placement },
    file_name: 'search.csv',
    mode: 'skip',
    placement_confirmed: false,
    revision_confirmed: false,
    sheets: [
      {
        name: 'Отчёт',
        rows: [
          ['Отчёт: Статистика по кампании · Размещение в поиске'],
          ['Клиент: ООО Лавка (synthetic-shop)'],
          ['Период: 01.11.2026 - 14.11.2026'],
          ['Часовой пояс: Europe/Moscow'],
          ['Атрибуция: Последний значимый переход'],
          ['Цель: Заявка'],
          ['НДС: без НДС'],
          [
            'Фильтры отчёта: API Директа, все кампании кабинета, Тип площадки = Поиск',
          ],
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
            '7123456',
            'Ателье на поиске',
            '551',
            '9001',
            'Поиск',
            '1200',
            '60',
            '5',
            '2000',
            '3',
            '1000',
          ],
          ['Итого', '', '', '', '', '1200', '60', '5', '2000', '3', '1000'],
        ],
      },
    ],
  };
  const path = root + '/evaluation';
  const preview = await api(path + '/imports/preview', 'POST', input);
  assert.equal(preview.report.rows, 1);
  const imported = await api(path + '/imports', 'POST', {
    ...input,
    meta: { ...preview.report.meta, confirmed: true },
  });
  assert.equal(imported.outcome.kind, 'imported');
  const { registry } = await api(path + '/data');
  assert.equal(registry.length, 1);
  await api(
    `${path}/registry/${registry[0].id}/landings?placement=${placement}`,
    'PUT',
    {
      checked_url: landing,
      entity_id: '551',
      level: 'group',
      page_key: `product:${product}`,
      same_destination: true,
    },
  );
  const business = `${path}/business?product_id=${product}`;
  const [unconfirmed] = await api(business);
  const target = unconfirmed.context.target;
  assert.equal(target.report_id, imported.import_id);
  const date = '2026-11-03';
  const lead = {
    date,
    qualification: 'qualified',
    source: 'crm',
  };
  const paid = await api(
    business,
    'PUT',
    {
      target,
      lead: {
        ...lead,
        lead_id: 'fixture-paid',
        orders: [
          {
            id: 'fixture-order',
            date,
            status: 'confirmed',
            items_complete: true,
            costs: { goods: '200' },
            items: [
              {
                id: 'fixture-item',
                product_id: product,
                quantity: '1',
                amount: '1500',
              },
            ],
            payments: [
              {
                id: 'fixture-payment',
                date,
                amount: '1500',
                refunds: [
                  { id: 'fixture-refund', date: '2026-11-04', amount: '100' },
                ],
              },
            ],
          },
        ],
      },
    },
    0,
  );
  assert.equal(paid.version, 1);
  const closed = await api(
    business,
    'PUT',
    {
      target,
      lead: {
        ...lead,
        lead_id: 'fixture-closed',
        orders: [],
        closed_without_sale: true,
      },
    },
    0,
  );
  assert.equal(closed.version, 1);
  const [confirmed] = await api(business);
  assert.equal(confirmed.metrics.qualified_leads, 2);
  assert.equal(confirmed.metrics.paid_orders, 1);
  assert.equal(confirmed.metrics.refund_events, 1);
  return { target, product };
}

async function journey(browser, origin) {
  const { context, page, errors, writes, api, root } = await openGate0(
    browser,
    origin,
    account,
    'Ателье для подтверждённого отчёта',
  );
  try {
    const { target, product } = await seedBusiness(api, root);
    await page.goto(origin + root + '/gates/reports');
    const texts = [];
    for (const scope of ['company', 'product']) {
      const section = page.locator(`#report-${scope}-efficiency`);
      await section
        .locator(':scope > summary')
        .click({ position: { x: 5, y: 5 }, timeout: 60000 });
      const confirmed = section.locator(
        `[data-business-report-id="${target.report_id}"]`,
      );
      await confirmed.getByText('Подтверждённые проданные товары').waitFor();
      const toggle = confirmed.getByText(
        'Подтверждённые заявки, заказы, оплаты и возвраты',
        { exact: true },
      );
      await toggle.click();
      const history = toggle.locator('xpath=..');
      const picker = history.getByRole('combobox');
      const options = await picker.locator('option').allTextContents();
      assert.equal(options.length, 2);
      await picker.selectOption({
        label: options.find((option) => option.includes('fixture-paid')),
      });
      for (const id of [
        'fixture-order',
        'fixture-item',
        'fixture-payment',
        'fixture-refund',
      ]) {
        await history.getByText(new RegExp(id)).first().waitFor();
      }
      const paid = await history.innerText();
      await picker.selectOption({
        label: options.find((option) => option.includes('fixture-closed')),
      });
      await history.getByText('Закрыта без продажи', { exact: true }).waitFor();
      const closed = await history.innerText();
      texts.push({
        scope,
        paid,
        closed,
        text: (await confirmed.innerText())
          .replaceAll(target.report_id, ':report')
          .replaceAll(product, ':product'),
      });
    }
    assert.deepEqual(errors, []);
    assert.deepEqual(writes, []);
    return texts;
  } finally {
    await context.close();
  }
}

const browser = await chromium.launch();
try {
  await register(browser, account);
  const react = await journey(browser, origins.react);
  const rust = await journey(browser, origins.rust);
  assert.deepEqual(rust, react);
  console.log(
    'Company and product Gate 6 reports show the same confirmed cohort, paid item, payment, refund and closed lead without browser writes.',
  );
} finally {
  await browser.close();
}
