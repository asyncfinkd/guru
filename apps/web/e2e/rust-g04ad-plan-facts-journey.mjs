// Confirm a real Gate 3 plan link and read the resulting Gate 4 facts.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import {
  installClock,
  openGate0,
  origins,
  register,
} from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import { scopeOf } from './rust-g04-fixture.mjs';

const account = {
  email: `g04ad-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка фактов Gate 4',
};
const browser = await chromium.launch();

async function seed(api, root, product) {
  for (const [field, value] of [
    ['campaign_name', 'Мастер · Ателье'],
    ['launch_status', 'ready'],
    ['budget', '30 000'],
  ]) {
    await api(
      `${root}/products/${product}/implementation/master/field`,
      'PUT',
      {
        field,
        value,
      },
    );
  }
  const entry = { tool: 'yandex_rsya', product_id: product };
  const draft = {
    file_name: 'rsya.csv',
    entry,
    sheets: [
      {
        name: 'rsya',
        rows: [
          [
            'ID кампании',
            'Дата',
            'Показы',
            'Клики',
            'Расход',
            'Конверсия по цели «Заявка»',
            'product_id',
          ],
          ['7200001', '01.11.2026', '1000', '40', '2000', '2', product],
          ['7200001', '02.11.2026', '800', '20', '1000', '1', product],
        ],
      },
    ],
  };
  const prefix = root + '/evaluation';
  const preview = await api(prefix + '/imports/preview', 'POST', draft);
  assert(preview.report, JSON.stringify(preview));
  const result = await api(prefix + '/imports', 'POST', {
    ...draft,
    meta: {
      ...preview.report.meta,
      account_id: 'rsya-1',
      currency: 'RUB',
      time_zone: 'Europe/Moscow',
      confirmed: true,
    },
  });
  assert.equal(result.outcome?.kind, 'imported');
}

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  try {
    await installClock(page);
    const { first } = await seedProducts(api, root);
    await seed(api, root, first);
    const data = async () => {
      const current = await api(root + '/evaluation/data?product_id=' + first);
      const entry = current.tools.find((item) => item.tool === 'yandex_rsya');
      assert(entry?.observations.length === 1);
      return entry.observations[0];
    };
    const plan = `master:${first}`;
    const tool = scopeOf(page, 'product');
    const card = tool.card('yandex_rsya');
    const details = card.locator('[data-evaluation-plan]');
    const picker = details.locator('select');
    const snapshot = () =>
      card.evaluate((card) =>
        [...card.querySelectorAll(':scope > div > section:has(> h4)')].map(
          (section) => section.innerText,
        ),
      );
    const waitForValue = (value) =>
      page.waitForFunction(
        (expected) =>
          document.querySelector(
            '[data-gate-scope=product] [data-evaluation-plan] select',
          )?.value === expected,
        value,
      );
    const visit = async () => {
      await page.goto(origin + root + '/gates/evaluation');
      const show = async (summary) => {
        await summary.waitFor();
        if (!(await summary.evaluate((node) => node.parentElement.open)))
          await summary.click();
      };
      await show(tool.platform('yandex'));
      await show(tool.direct);
      await show(tool.tool('yandex_rsya'));
      await show(details.locator('summary'));
      await quiet();
    };
    await visit();
    const before = await snapshot();
    assert.equal((await data()).plan_reason, 'no_link');
    await picker.selectOption(plan);
    await waitForValue(plan);
    await quiet();
    const linked = await snapshot();
    assert.equal((await data()).plan_key, plan);
    assert.equal((await data()).plan_reason, 'mismatch');

    await page.route('**/evaluation/plan-links', (route) =>
      route.fulfill({
        status: 422,
        json: { error: { code: 'validation', message: 'Связь не принята.' } },
      }),
    );
    await picker.selectOption('');
    await card
      .getByRole('alert')
      .filter({ hasText: 'Что-то пошло не так. Попробуйте ещё раз.' })
      .waitFor();
    await waitForValue(plan);
    const refused = await snapshot();
    assert.equal((await data()).plan_key, plan);
    await page.unroute('**/evaluation/plan-links');

    await page.reload();
    await picker.waitFor();
    await waitForValue(plan);
    await quiet();
    const reloaded = await snapshot();
    await picker.selectOption('');
    await waitForValue('');
    await quiet();
    const removed = await snapshot();
    assert.equal((await data()).plan_key, null);
    assert.equal((await data()).plan_reason, 'no_link');
    assert.deepEqual(errors, []);
    return JSON.parse(
      JSON.stringify({ before, linked, refused, reloaded, removed, writes })
        .replaceAll(first, ':product')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  } finally {
    await context.close();
  }
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  assert.deepEqual(
    react.writes
      .filter((write) => write.path.endsWith('/evaluation/plan-links'))
      .map((write) => write.status),
    [204, 422, 204],
  );
  assert.deepEqual(rust, react);
  console.log(
    'G04Ad journey: identical facts, successful plan links, refused removal, reload and unlink.',
  );
} finally {
  await browser.close();
}
