import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';

import { chromium } from 'playwright';

const url = new URL(process.env.GURU_JOURNEY_ORIGIN ?? 'http://127.0.0.1:5187');
assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));
const origin = url.origin;
const browser = await chromium.launch();

try {
  const context = await browser.newContext();
  async function api(path, method = 'GET', data) {
    const response = await context.request.fetch(origin + '/api' + path, {
      method,
      data,
      headers: method === 'PUT' ? { 'If-Match': '0' } : {},
    });
    assert(response.ok(), await response.text());
    return response.json();
  }

  await api('/auth/register', 'POST', {
    email: `unit-autosave-${randomUUID()}@example.com`,
    name: 'Проверка автосохранения',
    password: randomUUID(),
  });
  const project = await api('/projects', 'POST', {
    name: 'Проверка автосохранения',
  });
  const root = `/projects/${project.id}`;
  const category = await api(root + '/categories', 'POST', {
    name: 'Категория',
  });
  const product = await api(root + '/products', 'POST', {
    name: 'Товар',
    primary_category_id: category.id,
    continuum: 'pure_product',
  });
  await api(root + '/product-selection', 'PUT', {
    category_id: category.id,
    product_id: product.id,
    uncategorized: false,
  });
  const calculator = `${root}/products/${product.id}/unit-economics`;
  const block = (page) => page.locator('#unit-economics-block');
  const price = (page) =>
    block(page).getByRole('spinbutton', { name: /Ваша плановая цена/ });
  const fees = (page) =>
    block(page).getByRole('spinbutton', { name: /Комиссии и налоги/ });
  const conflict = (page) =>
    block(page).getByText(/Расчёт обновлён в другом окне/);
  const isSave = (request) =>
    request.method() === 'PUT' && request.url().endsWith(calculator);
  const save = (page, status) =>
    page.waitForResponse(
      (response) => isSave(response.request()) && response.status() === status,
    );
  async function openCalculator(page) {
    await page.goto(origin + root + '/gates/analytics');
    await price(page).waitFor({ state: 'attached' });
    for (const summary of await price(page)
      .locator('xpath=ancestor::details[not(@open)]/summary')
      .all()) {
      await summary.click();
    }
    await price(page).waitFor();
  }

  const first = await context.newPage();
  await openCalculator(first);
  await price(first).fill('1700');
  await Promise.all([
    save(first, 200),
    first.reload({ waitUntil: 'domcontentloaded' }),
  ]);
  assert.equal((await api(calculator)).model.pricing.actual, '1700');
  console.log('Immediate reload recovered and saved the price.');

  const second = await context.newPage();
  await openCalculator(second);
  await Promise.all([save(first, 200), price(first).fill('1890')]);
  await Promise.all([save(second, 409), fees(second).fill('12')]);
  await conflict(second).waitFor();
  let stored = await api(calculator);
  assert.equal(stored.model.pricing.actual, '1890');
  assert.equal(stored.model.pricing.fees, '');
  assert.equal(await fees(second).inputValue(), '12');

  await Promise.all([
    save(second, 409),
    second.reload({ waitUntil: 'domcontentloaded' }),
  ]);
  await conflict(second).waitFor();
  assert.equal(await fees(second).inputValue(), '12');
  await block(second)
    .getByRole('button', { name: /Отбросить черновик/ })
    .click();
  assert.equal(await price(second).inputValue(), '1890');
  assert.equal(await fees(second).inputValue(), '');
  await Promise.all([save(second, 200), fees(second).fill('12')]);
  stored = await api(calculator);
  assert.equal(stored.model.pricing.actual, '1890');
  assert.equal(stored.model.pricing.fees, '12');
  console.log(
    'Two tabs kept the saved price and the conflicting draft across reload.',
  );

  await second.route(`**/api${calculator}`, async (route) => {
    if (isSave(route.request())) await route.abort();
    else await route.continue();
  });
  await fees(second).fill('14');
  const retry = block(second).getByRole('button', {
    name: 'Повторить сохранение',
  });
  await retry.waitFor();
  assert.equal((await api(calculator)).model.pricing.fees, '12');
  await second.unroute(`**/api${calculator}`);
  await Promise.all([save(second, 200), retry.click()]);
  assert.equal((await api(calculator)).model.pricing.fees, '14');
  console.log('Retry after a failed request saved the local edit.');

  let release;
  const hold = new Promise((resolve) => {
    release = resolve;
  });
  let held = false;
  await second.route(`**/api${calculator}`, async (route) => {
    if (!isSave(route.request()) || held) {
      await route.continue();
      return;
    }
    held = true;
    const response = await route.fetch();
    await hold;
    await route.fulfill({ response });
  });
  await Promise.all([
    second.waitForRequest(isSave),
    price(second).fill('2000'),
  ]);
  await fees(second).fill('15');
  const newer = second.waitForResponse(
    (response) =>
      isSave(response.request()) &&
      response.ok() &&
      response.request().postDataJSON().pricing.fees === '15',
  );
  release();
  await newer;
  stored = await api(calculator);
  assert.equal(stored.model.pricing.actual, '2000');
  assert.equal(stored.model.pricing.fees, '15');
  console.log(
    'An in-flight response did not discard a newer edit in the same tab.',
  );
} finally {
  await browser.close();
}
