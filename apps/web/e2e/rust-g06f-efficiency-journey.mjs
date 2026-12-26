// Confirmed outcomes in the company and product reports of the real API.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedConfirmedBusiness } from './rust-g06-fixture.mjs';

const account = {
  email: `g06f-${randomUUID()}@example.test`,
  password: randomUUID(),
  name: 'Подтверждённый результат',
};
async function journey(browser, origin) {
  const { context, page, errors, writes, api, root } = await openGate0(
    browser,
    origin,
    account,
    'Ателье для подтверждённого отчёта',
  );
  try {
    const { target, product } = await seedConfirmedBusiness(api, root);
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
