// Confirm a lead and its sale, payments, refunds and costs in the РСЯ workspace.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedBusiness } from './rust-g04-business-fixture.mjs';
import { scopeOf } from './rust-g04-fixture.mjs';

const account = {
  email: `g04ag-${randomUUID()}@example.test`,
  password: randomUUID(),
  name: 'Проверка бизнес-результатов',
};

async function journey(browser, origin) {
  const { context, page, errors, writes, api, root } = await openGate0(
    browser,
    origin,
    account,
    'Ателье для бизнес-результатов',
  );
  try {
    const { target, product, anotherReport } = await seedBusiness(
      api,
      root,
      'yandex_rsya',
    );
    const endpoint = root + '/evaluation/business?product_id=' + product;
    const segment = await api(root + '/segments', 'POST', {
      name: 'Покупатели ателье',
    });
    await page.goto(origin + root + '/gates/evaluation');
    const scope = scopeOf(page, 'product');
    await scope.platform('yandex').click({ timeout: 60000 });
    await scope.direct.click();
    await scope.tool('yandex_rsya').click();
    const card = scope.card('yandex_rsya');
    const bridge = card.locator('[data-evaluation-block=bridge]');
    const finance = card.locator('[data-evaluation-block=finance]');
    const open = (details) =>
      details.locator(':scope > summary').click({ position: { x: 5, y: 5 } });
    await open(bridge);
    const acquisition = bridge.locator(
      `[data-business-report-id="${target.report_id}"]`,
    );
    const editor = acquisition.locator('details').filter({
      has: page.getByText('Подтвердить заявку или операцию', { exact: true }),
    });
    await open(editor);
    const form = editor.locator('form').last();
    const field = (name) => form.locator(`[name="${name}"]`);
    const save = async (version, edit = form, button = 'Сохранить') => {
      const confirmed = page.waitForResponse(
        (response) =>
          response.request().method() === 'PUT' &&
          response.url().endsWith(endpoint) &&
          response.request().headers()['if-match'] === String(version),
      );
      await edit.getByRole('button', { name: button, exact: true }).click();
      const response = await confirmed;
      assert(response.ok(), await response.text());
      const saved = await response.json();
      assert.equal(saved.version, version + 1);
      await editor
        .getByRole('status')
        .filter({ hasText: 'Подтверждение сохранено.' })
        .waitFor();
      return saved.lead;
    };
    const action = (value) =>
      form
        .getByRole('combobox', { name: 'Операция', exact: true })
        .selectOption(value);
    const id = 'journey-qualified';
    const date = '2026-11-06';
    await field('id').fill(id);
    await field('date').fill(date);
    await field('qualification').selectOption('qualified');
    await form.getByRole('checkbox').check();
    let lead = await save(0);
    assert.deepEqual([lead.lead_id, lead.qualification], [id, 'qualified']);

    await action('order');
    await field('id').fill('journey-order');
    await field('date').fill(date);
    lead = await save(1);
    assert.equal(lead.orders[0].status, 'awaiting_payment');

    await action('payment');
    await field('id').fill('journey-payment');
    await field('date').fill(date);
    await field('amount').fill('2000');
    lead = await save(2);
    assert.equal(lead.orders[0].status, 'confirmed');
    assert.equal(Number(lead.orders[0].payments[0].amount), 2000);

    await action('refund');
    await field('id').fill('journey-refund');
    await field('date').fill(date);
    await field('amount').fill('100');
    lead = await save(3);
    assert.equal(Number(lead.orders[0].payments[0].refunds[0].amount), 100);

    await action('item');
    await field('id').fill('journey-item');
    await field('product').selectOption(product);
    await field('amount').fill('2000');
    await field('received').fill('1900');
    lead = await save(4);
    assert.equal(lead.orders[0].items[0].product_id, product);

    await action('itemsComplete');
    await field('complete').selectOption('yes');
    lead = await save(5);
    assert.equal(lead.orders[0].items_complete, true);

    await action('cost');
    await field('category').selectOption('goods');
    await field('amount').fill('125');
    lead = await save(6);
    assert.equal(Number(lead.orders[0].costs.goods), 125);
    assert.equal(lead.orders[0].items_complete, true);

    const customerTitle = editor
      .getByText('Подтверждённая связь с клиентом', { exact: true })
      .last();
    await customerTitle.click();
    const linkForm = customerTitle.locator('xpath=..').locator('form');
    const customer = (name) => linkForm.locator(`[name="${name}"]`);
    await customer('anonymous_id').fill('journey-anonymous-customer');
    await customer('first_contact_at').fill('2026-11-02T10:00');
    await customer('first_channel').selectOption('yandex_rsya');
    await customer('segment_id').selectOption(segment.id);
    await customer('source').fill('Проверено в CRM');
    await customer('contact_count').fill('2');
    lead = await save(7, linkForm);
    assert.equal(lead.customer_link.anonymous_id, 'journey-anonymous-customer');
    assert.equal(lead.customer_link.segment_id, segment.id);
    assert.equal(lead.customer_link.contact_count, 2);
    const savedLinkTitle = editor
      .getByText(
        'Подтверждённая связь с клиентом · journey-anonymous-customer',
        { exact: true },
      )
      .last();
    await savedLinkTitle.click();
    lead = await save(
      8,
      savedLinkTitle.locator('xpath=..').locator('form'),
      'Удалить связь',
    );
    assert.equal(lead.customer_link ?? null, null);

    const noCosts = [
      'packaging',
      'commission',
      'seller_shipping',
      'fixed',
      'taxes',
      'other',
    ];
    for (const [index, category] of noCosts.entries()) {
      await action('cost');
      await field('category').selectOption(category);
      await field('amount').fill('0');
      lead = await save(9 + index);
      assert.equal(Number(lead.orders[0].costs[category]), 0);
    }

    const readCohort = async () =>
      (await api(endpoint)).find(
        (period) => period.context.target.report_id === target.report_id,
      );
    const persisted = await readCohort();
    const saved = persisted.records.find(({ lead }) => lead.lead_id === id);
    assert.deepEqual(saved.lead, lead);
    assert.equal(persisted.metrics.qualified_leads, 3);
    assert.equal(persisted.metrics.refund_events, 2);
    assert(persisted.profit_basis);
    const profitTitle = acquisition.getByText(
      'Подтвердить полноту финансового результата',
      { exact: true },
    );
    await profitTitle.click();
    const profit = profitTitle.locator('xpath=..').locator('form');
    await profit.locator('[name=period_costs]').fill('90');
    await profit.getByRole('checkbox').check();
    const closePath = root + '/evaluation/business/close?product_id=' + product;
    const confirming = page.waitForResponse(
      (response) =>
        response.request().method() === 'PUT' &&
        response.url().endsWith(closePath),
    );
    await profit
      .getByRole('button', { name: 'Сохранить', exact: true })
      .click();
    const closed = await confirming;
    assert(closed.ok(), await closed.text());
    const closedPeriod = await readCohort();
    assert.equal(Number(closedPeriod.period_costs), 90);
    assert.notEqual(closedPeriod.net_profit, null);

    await open(finance);
    const balance = finance.locator(
      `[data-business-report-id="${target.report_id}"]`,
    );
    await balance.getByText('885 RUB', { exact: true }).waitFor();
    await balance.getByRole('link', { name: /заявк/i }).click();
    await editor.getByText(/journey-refund/).waitFor();

    const financeText = await balance.innerText();
    const picker = acquisition.getByRole('combobox', {
      name: 'Кампания, посадочная страница и период заявок',
    });
    const another = await picker
      .locator('option')
      .filter({ hasText: anotherReport })
      .getAttribute('value');
    assert(another);
    const original = await picker.inputValue();
    await action('cost');
    await field('amount').fill('77');
    let choice = 'dismiss';
    const dialogs = [];
    page.on('dialog', async (dialog) => {
      dialogs.push(dialog.message());
      await dialog[choice]();
    });
    await picker.selectOption(another);
    assert.equal(await picker.inputValue(), original);
    assert.equal(await field('amount').inputValue(), '77');
    choice = 'accept';
    await picker.selectOption(another);
    await bridge
      .locator(`[data-business-report-id="${anotherReport}"]`)
      .waitFor();
    assert.equal(dialogs.length, 2);
    assert.equal(dialogs[0], dialogs[1]);

    assert.deepEqual(errors, []);
    assert.deepEqual(
      writes.map(({ ifMatch, status }) => [Number(ifMatch), status]),
      [...Array.from({ length: 15 }, (_, index) => [index, 200]), [0, 204]],
    );
    return JSON.parse(
      JSON.stringify({
        lead,
        finance: financeText,
        requests: writes,
      })
        .replaceAll(target.report_id, ':report')
        .replaceAll(product, ':product'),
    );
  } finally {
    await context.close();
  }
}

async function searchJourney(browser, origin) {
  const { context, page, errors, writes, api, root } = await openGate0(
    browser,
    origin,
    account,
    'Ателье для связи поиска с бизнесом',
  );
  try {
    const { target, product } = await seedBusiness(api, root);
    const endpoint = root + '/evaluation/business?product_id=' + product;
    const financeHash = `g4-report-fact/yandex_search/${product}/finance`;
    const financeUrl = `${origin}${root}/gates/evaluation#${financeHash}`;
    const finance = page.locator(`details[id="${financeHash}"]`);
    const matchingReport = `section[data-business-report-id="${target.report_id}"]`;
    const link = finance
      .locator(matchingReport)
      .getByRole('link', { name: 'К заявкам' });
    await page.goto(financeUrl);
    const anchor = (await link.getAttribute('href')).slice(1);
    await link.click();
    const period = page.locator(
      `section[id="${anchor}"][data-business-report-id="${target.report_id}"]`,
    );
    await period.getByText('Подтвердить заявку или операцию').click();
    const form = period.locator('form').last();
    await form.locator('[name=id]').fill('search-journey-lead');
    await form.locator('[name=date]').fill('2026-11-06');
    await form.locator('[name=qualification]').selectOption('qualified');
    await form.getByRole('checkbox').check();
    const saved = page.waitForResponse(
      (response) =>
        response.request().method() === 'PUT' &&
        response.url().endsWith(endpoint),
    );
    await form.getByRole('button', { name: 'Сохранить', exact: true }).click();
    const confirmed = await saved;
    assert(confirmed.ok(), await confirmed.text());
    const record = await confirmed.json();
    assert.equal(record.version, 1);
    assert.deepEqual(record.target, target);
    await period
      .getByText('Подтверждение сохранено.', { exact: true })
      .waitFor();
    await page.goto(financeUrl);
    await link.waitFor();
    const paid = (await api(endpoint)).find(
      (candidate) => candidate.context.target.report_id === target.report_id,
    );
    assert(paid);
    assert.equal(paid.metrics.qualified_leads, 3);
    assert.equal(
      paid.records.find((row) => row.lead.lead_id === 'search-journey-lead')
        .version,
      1,
    );
    assert.deepEqual(errors, []);
    assert.deepEqual(
      writes.map(({ ifMatch, status }) => [Number(ifMatch), status]),
      [[0, 200]],
    );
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
  await searchJourney(browser, origins.react);
  await searchJourney(browser, origins.rust);
  console.log(
    'Search and РСЯ persist the same business writes and share the selected report with finance in both frontends.',
  );
} finally {
  await browser.close();
}
