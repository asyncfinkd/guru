// An exact Direct link opens its own report, product and period.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedBusiness } from './rust-g04-business-fixture.mjs';

const account = {
  email: `g04af-${randomUUID()}@example.test`,
  password: randomUUID(),
  name: 'Проверка точного отчёта Директа',
};

async function journey(browser, origin) {
  const { context, page, errors, writes, api, root } = await openGate0(
    browser,
    origin,
    account,
    'Ателье для точного отчёта',
  );
  try {
    const { target, product, anotherReport } = await seedBusiness(
      api,
      root,
      'yandex_rsya',
      true,
    );
    const { products } = await api(root + '/catalog');
    const control = products.find((entry) => entry.id !== product);
    assert(control);
    await api(root + '/product-selection', 'PUT', {
      product_id: control.id,
      category_id: control.primary_category_id,
      uncategorized: !control.primary_category_id,
    });
    const dates = ['2026-11-01', '2026-11-14'];
    const prefix = `g4-report-fact/${target.placement}/${product}`;
    const fragment = (report) =>
      `${prefix}/report/${[target.campaign_id, target.page_key, report, ...dates].map(encodeURIComponent).join('/')}`;
    const route = origin + root + '/gates/evaluation';
    const load = async (id) => {
      const reading = page.waitForResponse(
        (response) =>
          new URL(response.url()).pathname ===
          `/api${root}/evaluation/direct-report/${id}`,
      );
      await page.goto(`${route}#${fragment(id)}`);
      const response = await reading;
      const params = new URL(response.url()).searchParams;
      assert.deepEqual(Object.fromEntries(params), {
        campaign_id: target.campaign_id,
        product_id: product,
        placement: target.placement,
        page_key: target.page_key,
        period_start: dates[0],
        period_end: dates[1],
      });
      return response;
    };
    const currentResponse = await load(anotherReport);
    assert(currentResponse.ok(), await currentResponse.text());
    assert.equal((await currentResponse.json()).historical, false);
    await page
      .locator(`[data-exact-direct-report="${anotherReport}"]`)
      .waitFor();
    const exact = await load(target.report_id);
    assert(exact.ok(), await exact.text());
    assert.equal((await exact.json()).historical, true);
    const card = page.locator(
      `[data-exact-direct-report="${target.report_id}"]`,
    );
    await card.getByText(/Архивная версия/).waitFor({ timeout: 60000 });
    assert.equal(
      await card.getAttribute('data-exact-campaign-id'),
      target.campaign_id,
    );
    assert.equal(await card.getAttribute('data-exact-period-start'), dates[0]);
    assert.equal(await card.getAttribute('data-exact-period-end'), dates[1]);
    const picker = page
      .getByRole('combobox', { name: /позици|продукт/i })
      .first();
    assert.equal(await picker.inputValue(), product);
    assert.equal(
      (await api(root + '/product-selection')).product_id,
      control.id,
    );
    assert.deepEqual(writes, []);
    const observation = (await card.innerText())
      .replaceAll(target.report_id, ':report')
      // The import's real server timestamp is not part of the link identity.
      .replace(/\d{2}\.\d{2}\.\d{4}, \d{1,2}:\d{2}:\d{2}/g, ':imported-time');

    await card
      .locator('xpath=../..')
      .locator(':scope > summary')
      .click({ position: { x: 5, y: 5 } });
    await page.waitForURL((url) => url.hash === '');
    assert.equal(await picker.inputValue(), control.id);
    assert.deepEqual(writes, []);

    const missing = await load(randomUUID());
    assert.equal(missing.status(), 404);
    const unavailable = page.getByRole('status').filter({
      has: page.getByRole('button', { name: 'Открыть историю отчётов' }),
    });
    await unavailable.waitFor();
    assert.equal(await picker.inputValue(), control.id);
    assert.equal(await card.count(), 0);
    assert.deepEqual(errors, []);
    assert.deepEqual(writes, []);
    return { observation, unavailable: await unavailable.innerText() };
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
    'The exact and unavailable Direct links show matching reports and preserve the saved product.',
  );
} finally {
  await browser.close();
}
