// Confirm an imported landing and write, edit, then delete a real iteration.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import {
  installClock,
  openGate0,
  origins,
  register,
} from './rust-g00-gate0-page.mjs';
import { reportFile, scopeOf } from './rust-g04-fixture.mjs';

const account = {
  email: `g04ae-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка журнала Gate 4',
};
const browser = await chromium.launch();
const pageUrl = 'https://atelier.example.com/';
const campaignName = 'Платья в сетях';

async function seed(api, root) {
  await api(root + '/profile', 'PUT', { website: pageUrl }, '0');
  const rows = reportFile()
    .buffer.toString()
    .replace(/^\uFEFF/, '')
    .split('\r\n')
    .map((line) => line.split(';'));
  rows[8].push('Landing URL');
  rows[9].push(pageUrl);
  const draft = {
    file_name: 'rsya.csv',
    entry: { tool: 'yandex_rsya', product_id: null },
    sheets: [{ name: 'rsya', rows }],
  };
  const prefix = root + '/evaluation';
  const checked = await api(prefix + '/imports/preview', 'POST', draft);
  assert(checked.report, JSON.stringify(checked));
  const result = await api(prefix + '/imports', 'POST', {
    ...draft,
    meta: {
      ...checked.report.meta,
      currency: 'RUB',
      time_zone: 'Europe/Moscow',
      confirmed: true,
    },
  });
  assert.equal(result.outcome?.kind, 'imported');
  const data = await api(prefix + '/data');
  const campaign = data.registry.find((row) => row.external_id === '7123457');
  assert(campaign?.id);
  return campaign.id;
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
    const campaign = await seed(api, root);
    const path = `${root}/evaluation/registry/${campaign}/landings?placement=yandex_rsya`;
    const initial = await api(path);
    assert(
      initial.targets.some(
        (target) => target.level === 'ad' && target.id === '9001',
      ),
    );
    assert.equal(initial.results.length, 0);
    const data = () => api(root + '/evaluation/data');
    const tool = scopeOf(page, 'company');
    const card = tool.card('yandex_rsya');
    const visit = async () => {
      await page.goto(
        origin + root + '/gates/evaluation#g4-direct-ad-registry-company',
      );
      await card.locator('[data-evaluation-block=registry][open]').waitFor();
      await card
        .locator('[data-evaluation-block=registry]')
        .getByRole('row')
        .filter({ hasText: campaignName })
        .waitFor();
    };
    await visit();
    const registry = card.locator('[data-evaluation-block=registry]');
    const landing = registry.locator('table details').first();
    await landing.locator('summary').click();
    const targets = landing.getByLabel('Объект привязки');
    await targets.selectOption('ad:9001');
    await landing
      .getByLabel('Страница проекта из Gate 0')
      .selectOption('fixed:home');
    await landing.getByRole('button', { name: 'Подтвердить страницу' }).click();
    await landing
      .getByText(`Подтверждённая страница ${pageUrl}`, { exact: false })
      .waitFor();
    const stored = await api(path);
    assert.equal(
      stored.targets.find((target) => target.id === '9001').confirmed.page_key,
      'fixed:home',
    );
    assert.equal(stored.results[0].spend, '3000');
    assert.equal(stored.results[0].page_url, pageUrl);

    const journal = card.locator('[data-evaluation-block=journal]');
    await journal.locator(':scope > summary').click();
    await journal.locator('[data-evaluation-iteration-add]').click();
    const form = journal.locator('[data-evaluation-iteration-form]');
    const rows = journal.locator('[data-evaluation-journal=iteration]');
    const write = async (after, metric) => {
      await form.getByLabel('Стало').fill(after);
      await form.getByLabel('Метрика').selectOption(metric);
      await form
        .getByRole('button', { name: 'Сохранить', exact: true })
        .click();
      await rows.getByText(after, { exact: true }).waitFor();
      await quiet();
      const entries = (await data()).journal.filter((row) => row.iteration);
      assert.equal(entries.length, 1);
      assert.equal(entries[0].after, after);
      assert.equal(entries[0].iteration.target_metric, metric);
      return entries[0].iteration.id;
    };
    await form.getByLabel('Кампания', { exact: true }).selectOption(campaign);
    await form.getByLabel('Дата изменения').fill('2026-11-15');
    await form.getByLabel('Дата проверки').fill('2026-11-28');
    const change = await write('Уточнили объявление', 'cpa');
    await rows.getByRole('button', { name: 'Изменить' }).click();
    await form.getByLabel('Статус').selectOption('applied');
    assert.equal(await write('Уточнили заголовок', 'ctr'), change);

    const compare = card.locator('[data-evaluation-block=compare]');
    await compare.locator(':scope > summary').click();
    await compare
      .locator(`a[href="#evaluation-iteration-${change}"]`)
      .waitFor();
    await page.reload();
    await rows.getByText('Уточнили заголовок', { exact: true }).waitFor();
    const reloaded = (await data()).journal.find(
      (row) => row.iteration?.id === change,
    );
    assert.equal(reloaded.iteration.status, 'applied');

    page.once('dialog', (dialog) => dialog.dismiss());
    await rows.getByRole('button', { name: 'Удалить' }).click();
    assert((await data()).journal.some((row) => row.iteration?.id === change));
    page.once('dialog', (dialog) => dialog.accept());
    await rows.getByRole('button', { name: 'Удалить' }).click();
    await rows.waitFor({ state: 'detached' });
    assert(!(await data()).journal.some((row) => row.iteration?.id === change));
    assert.deepEqual(errors, []);
    return writes
      .filter(
        (write) =>
          /\/evaluation\/(registry|iterations)\//.test(write.path) ||
          write.path.endsWith('/evaluation/iterations'),
      )
      .map((write) => [write.method, write.status]);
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
  assert.deepEqual(react, [
    ['PUT', 200],
    ['POST', 201],
    ['PUT', 200],
    ['DELETE', 204],
  ]);
  assert.deepEqual(rust, react);
  console.log(
    'G04Ae journey: Direct registry link, persisted landing, iteration create, edit, reload, and deletion.',
  );
} finally {
  await browser.close();
}
