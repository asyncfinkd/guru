// Real Direct report, confirmed landing and business outcomes in a fresh project.
import assert from 'node:assert/strict';
import { seedProducts } from './rust-g02-fixture.mjs';

const landing = 'https://atelier.example.test/';

export async function seedBusiness(
  api,
  root,
  placement = 'yandex_search',
  revision = false,
  acquisitionProduct,
) {
  const search = placement === 'yandex_search';
  const channel = search ? 'Поиск' : 'Сети';
  const product = acquisitionProduct ?? (await seedProducts(api, root)).first;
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
          [
            `Отчёт: Статистика по кампании · ${search ? 'Размещение в поиске' : 'Сети'}`,
          ],
          ['Клиент: ООО Лавка (synthetic-shop)'],
          ['Период: 01.11.2026 - 14.11.2026'],
          ['Часовой пояс: Europe/Moscow'],
          ['Атрибуция: Последний значимый переход'],
          ['Цель: Заявка'],
          ['НДС: без НДС'],
          [
            `Фильтры отчёта: API Директа, все кампании кабинета, Тип площадки = ${channel}`,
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
            search ? 'Ателье на поиске' : 'Ателье в РСЯ',
            '551',
            '9001',
            channel,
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
            costs: {
              goods: '200',
              packaging: '0',
              commission: '0',
              seller_shipping: '0',
              fixed: '0',
              taxes: '0',
              other: '0',
            },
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
  if (search) return { target, product };

  const another = structuredClone(input);
  if (revision) {
    another.mode = 'update';
    another.revision_confirmed = true;
    for (const row of another.sheets[0].rows) {
      if (row[0] === '7123456' || row[0] === 'Итого') row[8] = '2700';
    }
  } else {
    const dateRow = another.sheets[0].rows.find((row) =>
      row[0].startsWith('Период:'),
    );
    dateRow[0] = 'Период: 15.11.2026 - 28.11.2026';
  }
  const next = await api(path + '/imports/preview', 'POST', another);
  const nextImport = await api(path + '/imports', 'POST', {
    ...another,
    meta: { ...next.report.meta, confirmed: true },
  });
  assert.equal(nextImport.outcome.kind, revision ? 'updated' : 'imported');
  return { target, product, anotherReport: nextImport.import_id };
}
