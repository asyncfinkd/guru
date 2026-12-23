// G00a behavior journey on the React reference and the Rust candidate against
// one isolated local API. The same steps run on both; the observed requests,
// statuses and rendered values must be identical.
// - serial blur saves: two quick edits send If-Match 0 then 1, no conflict;
// - project invalidation: the block status pill and the company foundation
//   preview refresh after a save;
// - reload: saved values and the remembered open blocks survive;
// - first goal: POST on the first saved field, then PATCH of the created goal;
// - segment conflict: the server value replaces the draft with the alert.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { localVisualOrigin } from './visual-browser.mjs';

const origins = {
  react: localVisualOrigin(
    process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5402',
  ).origin,
  rust: localVisualOrigin(
    process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5403',
  ).origin,
};
const account = {
  email: `g00a-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 0',
};
const browser = await chromium.launch();

async function journey(origin) {
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  const writes = [];
  page.on('requestfinished', async (request) => {
    if (!['PUT', 'PATCH', 'POST'].includes(request.method())) return;
    const url = new URL(request.url());
    if (!url.pathname.startsWith('/api/projects/')) return;
    const response = await request.response();
    writes.push({
      method: request.method(),
      path: url.pathname.replace(/[0-9a-f-]{36}/g, ':id'),
      ifMatch: request.headers()['if-match'] ?? null,
      status: response?.status() ?? null,
    });
  });
  const api = async (path, method = 'GET', data, version) => {
    const response = await context.request.fetch(origin + '/api' + path, {
      method,
      data,
      headers: version === undefined ? {} : { 'If-Match': String(version) },
    });
    assert(response.ok(), `${method} ${path}: ${await response.text()}`);
    return response.json();
  };
  const login = await context.request.post(origin + '/api/auth/login', {
    data: { email: account.email, password: account.password },
  });
  assert(login.ok(), await login.text());
  const project = await api('/projects', 'POST', { name: 'Журнал Gate 0' });
  const root = `/projects/${project.id}`;
  const blur = () => page.evaluate(() => document.activeElement?.blur());
  const block = (key) => page.locator(`#gate0-block-${key}`);
  const pill = (key) =>
    block(key).locator(':scope > summary > span').last().innerText();
  const settle = () =>
    page.waitForFunction(
      () => document.querySelectorAll('main [aria-busy="true"]').length === 0,
    );
  const observed = {};

  await page.goto(origin + root + '/gates/starting-point');
  await block('positioning').waitFor({ timeout: 60000 });
  observed.pillBefore = await pill('positioning');
  await block('positioning').locator(':scope > summary').click();
  await settle();
  const positioning = block('positioning');
  await positioning.getByLabel('Категория', { exact: true }).fill('Ателье');
  await blur();
  await positioning
    .getByLabel('Единая формулировка позиционирования')
    .fill('Ателье с примеркой на дому');
  await blur();
  await positioning.getByRole('status').getByText('Сохранено').waitFor();
  await page.waitForFunction(
    () =>
      document.querySelector(
        '#gate0-block-positioning > summary > span:last-child',
      )?.textContent !== 'Не начато',
  );
  observed.pillAfter = await pill('positioning');
  await page
    .getByText('Ателье с примеркой на дому', { exact: true })
    .last()
    .waitFor();
  observed.preview = await page
    .locator('dl')
    .filter({ hasText: 'Позиционирование' })
    .first()
    .innerText();

  await page.reload();
  await positioning.getByLabel('Категория', { exact: true }).waitFor();
  await settle();
  observed.afterReload = {
    open: await positioning.evaluate((d) => d.open),
    category: await positioning
      .getByLabel('Категория', { exact: true })
      .inputValue(),
  };

  await block('project-goal').locator(':scope > summary').click();
  await settle();
  const goal = block('project-goal');
  await goal
    .getByLabel('Какой результат нужно получить')
    .fill('Заявки с контактом');
  await blur();
  await goal.getByRole('status').getByText('Сохранено').waitFor();
  await page.waitForFunction(() =>
    [...document.querySelectorAll('#gate0-block-project-goal button')].some(
      (b) => b.textContent === '+ Добавить цель',
    ),
  );
  await goal.getByLabel('Целевое значение').fill('1 500,5');
  await blur();
  await goal.getByRole('status').getByText('Сохранено').waitFor();
  const goals = await api(root + '/goals');
  observed.goal = {
    description: goals.active[0].description,
    target: goals.active[0].target_value,
    version: goals.active[0].version,
  };

  await block('segmentation').locator(':scope > summary').click();
  await settle();
  const segmentation = block('segmentation');
  await segmentation
    .getByRole('button', { name: '+ Добавить сегмент' })
    .click();
  await segmentation.getByLabel('Название сегмента').waitFor();
  const [segment] = (await api(root + '/segments')).active;
  await api(
    `${root}/segments/${segment.id}`,
    'PATCH',
    { name: 'Из другого окна' },
    segment.version,
  );
  await segmentation.getByLabel('Название сегмента').fill('Моя правка');
  await blur();
  await segmentation.getByText(/Сегмент изменили в другом окне/).waitFor();
  // The project refresh after the attempt brings the new name to the title.
  await segmentation
    .locator('article strong')
    .getByText('Из другого окна', { exact: true })
    .waitFor();
  observed.conflict = {
    name: await segmentation.getByLabel('Название сегмента').inputValue(),
    title: await segmentation.locator('article strong').first().innerText(),
  };
  // The next edit is sent with the server version from the conflict.
  await segmentation.getByLabel('География').fill('Москва');
  await blur();
  await segmentation.getByRole('status').getByText('Сохранено').waitFor();
  observed.writes = writes;
  assert.deepEqual(errors, []);
  await context.close();
  return observed;
}

try {
  const context = await browser.newContext();
  const registered = await context.request.post(
    origins.react + '/api/auth/register',
    {
      data: account,
    },
  );
  assert(registered.ok(), await registered.text());
  await context.close();
  const react = await journey(origins.react);
  const rust = await journey(origins.rust);
  console.log(JSON.stringify({ react, rust }, null, 2));
  assert.deepEqual(rust, react);
  console.log('G00a journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
