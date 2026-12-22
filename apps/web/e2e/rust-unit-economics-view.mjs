import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { chromium } from 'playwright';
import {
  addRow,
  amount,
  complete,
  csv,
  markupFactor,
  money,
  viewState,
} from '../src/features/analytics/unit-economics-view.ts';

const origin = new URL(
  process.env.GURU_UNIT_VIEW_PROBE_ORIGIN || 'http://127.0.0.1:58209',
);
const api = new URL(
  process.env.GURU_UNIT_VIEW_API_ORIGIN || 'http://127.0.0.1:58206',
);
for (const url of [origin, api])
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));
const browser = await chromium.launch();
const context = await browser.newContext({ acceptDownloads: true });
const page = await context.newPage();
try {
  const request = async (path, method, data) => {
    const response = await context.request.fetch(new URL(path, api).href, {
      method,
      data,
    });
    assert(
      response.ok(),
      `${method} ${path}: ${response.status()} ${await response.text()}`,
    );
    return response.json();
  };
  await request('/api/auth/register', 'POST', {
    name: 'View model fixture',
    email: `unit-view-${Date.now()}@example.test`,
    password: 'fixture-only-password',
  });
  const project = await request('/api/projects', 'POST', {
    name: 'Unit view fixture',
  });
  const category = await request(
    `/api/projects/${project.id}/categories`,
    'POST',
    { name: 'Fixture category' },
  );
  const product = await request(
    `/api/projects/${project.id}/products`,
    'POST',
    {
      name: 'Fixture product',
      continuum: 'pure_product',
      primary_category_id: category.id,
      additional_category_ids: [],
    },
  );
  const data = await request(
    `/api/projects/${project.id}/products/${product.id}/unit-economics`,
    'GET',
  );
  // Escaping, empty values and large/small fractions in the actual API response shape.
  data.model.product.name = 'Коза "тест"; строка';
  data.calc.volume = 1e-7;
  data.calc.total_buy = 1e21;
  data.calc.markup_margin = 1234.567;
  data.calc.recommended = null;
  await page.goto(origin.origin);
  await page.evaluate(async () => {
    const probe = await import(new URL('probe.js', location.href).href);
    await probe.default();
    window.viewProbe = probe;
  });
  for (const value of [
    undefined,
    NaN,
    Infinity,
    -Infinity,
    -0,
    0,
    1234.5,
    1.005,
    -1.005,
    1234567890.125,
    1e-7,
    1e21,
  ]) {
    const result = await page.evaluate(
      (value) => JSON.parse(window.viewProbe.format_number(value)),
      value,
    );
    assert.deepEqual(result, { money: money(value), amount: amount(value) });
  }
  for (const value of [
    '',
    ' ',
    '1,5',
    '20',
    '12,5,4',
    '0x10',
    'foo',
    '1e3',
    '-0',
    'Infinity',
  ]) {
    const expected = markupFactor(complete({ pricing: { markup: value } }));
    const actual = await page.evaluate(
      (value) => JSON.parse(window.viewProbe.format_markup(value)),
      value,
    );
    assert.deepEqual(actual, expected);
  }
  for (const [ready, errors] of [
    [true, []],
    [false, []],
    [
      false,
      [
        {
          code: 'fees',
          max: 95,
          number: null,
          path: 'pricing.fees',
          positive: false,
        },
      ],
    ],
  ]) {
    const model = { ...data, calc: { ...data.calc, ready, errors } };
    assert.equal(
      await page.evaluate(
        (encoded) => window.viewProbe.status(encoded),
        JSON.stringify(model),
      ),
      viewState(model.calc),
    );
  }
  let reference = complete({});
  const kinds = [
    'materials',
    'labor',
    'budgets',
    'base_materials',
    'work',
    'extra_materials',
    'individual',
  ];
  for (const kind of kinds) reference = addRow(reference, kind);
  const actual = await page.evaluate(() => JSON.parse(window.viewProbe.rows()));
  const ids = new Set();
  for (const kind of kinds) {
    const target = kind in reference ? reference : reference.product;
    const actualTarget = kind in actual ? actual : actual.product;
    const [expectedRow] = target[kind];
    const [actualRow] = actualTarget[kind];
    assert.equal(actualTarget[kind].length, 1);
    assert.match(
      actualRow.id,
      new RegExp(`^${expectedRow.id.split('-')[0]}-[0-9a-z]+-[0-9a-z]+$`),
    );
    assert(!ids.has(actualRow.id));
    ids.add(actualRow.id);
    actualRow.id = expectedRow.id;
  }
  assert.deepEqual(actual, reference);
  const encoded = JSON.stringify(data);
  const expectedCsv = csv(data, (key) => key, 'p');
  const actualCsv = await page.evaluate(
    (encoded) => window.viewProbe.export_csv(encoded),
    encoded,
  );
  assert.equal(actualCsv, expectedCsv);
  const download = page.waitForEvent('download');
  await page.evaluate(
    (encoded) => window.viewProbe.download_csv(encoded),
    encoded,
  );
  const file = await download;
  assert.equal(file.suggestedFilename(), 'unit-economics.csv');
  assert.equal(await readFile(await file.path(), 'utf8'), expectedCsv);
  console.log(
    'Unit Economics view: exact React/Chromium number and markup formatting, all row defaults, CSV bytes and downloaded file verified',
  );
} finally {
  await browser.close();
}
