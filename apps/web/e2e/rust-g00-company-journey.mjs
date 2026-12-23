// G00a behavior journey on the React reference and the Rust candidate against
// one isolated local API. The same steps run on both; the observed requests,
// statuses and rendered values must be identical.
// - serial blur saves: two quick edits send If-Match 0 then 1, no conflict;
// - project invalidation: the block status pill and the company foundation
//   preview refresh after a save;
// - reload: saved values and the remembered open blocks survive;
// - first goal: POST on the first saved field, then PATCH of the created goal;
// - segment conflict: the server value replaces the draft with the alert;
// - refetch stability: elements the user focuses or presses while a blur save
//   refreshes the project stay the same elements, so the click lands;
// - leaving the gate: a save queued behind a running one is still sent after
//   the form unmounts.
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
  // API requests in flight; a refresh has ended after a quiet half second.
  let inFlight = 0;
  let lastChange = Date.now();
  const track = (delta) => (request) => {
    if (!request.url().includes('/api/')) return;
    inFlight += delta;
    lastChange = Date.now();
  };
  page.on('request', track(1));
  page.on('requestfinished', track(-1));
  page.on('requestfailed', track(-1));
  const quiet = async () => {
    while (inFlight > 0 || Date.now() - lastChange < 500)
      await page.waitForTimeout(50);
  };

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

  // A slow click starts with the blur of an edited field; the save
  // and the refresh it causes finish before the button is released.
  const slowClick = async (locator) => {
    const refreshed = page.waitForResponse(
      (r) =>
        r.request().method() === 'GET' &&
        r.url().endsWith(root + '/company-foundation'),
    );
    await locator.scrollIntoViewIfNeeded();
    // «→ Gate 0 · …» links scroll smoothly; press only once that has ended.
    await page.evaluate(async () => {
      for (let last; last !== scrollY;) {
        last = scrollY;
        await new Promise((resolve) => setTimeout(resolve, 150));
      }
    });
    const box = await locator.boundingBox();
    await locator.evaluate((node) => {
      window.g00Pressed = node;
    });
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await refreshed;
    await quiet();
    const same = await locator.evaluate((node) => node === window.g00Pressed);
    const focused = await locator.evaluate(
      (node) => node === document.activeElement,
    );
    await page.mouse.up();
    return { same, focused };
  };
  await positioning.getByLabel('Категория', { exact: true }).fill('Ателье 2');
  const details = page.getByRole('button', { name: 'Показать подробности' });
  observed.pressDetails = await slowClick(details);
  observed.detailsOpened = await page
    .getByRole('button', { name: 'Свернуть подробности' })
    .waitFor({ timeout: 3000 })
    .then(
      () => true,
      () => false,
    );
  if (!observed.detailsOpened) await details.click();
  // The same for a link of an open foundation row and for a goal's button.
  const row = page
    .locator('article')
    .filter({ hasText: '→ Gate 0 · Позиционирование' })
    .getByRole('button')
    .last();
  await positioning.getByLabel('Категория', { exact: true }).fill('Ателье 3');
  observed.pressRow = await slowClick(row);
  // Economics: text typed while the refresh of the previous save is running
  // stays in its field and is saved with the next version.
  await goal
    .locator('summary')
    .filter({ hasText: 'Экономические параметры компании' })
    .click();
  await goal.getByLabel('Средний чек').fill('4500');
  const economicsRefreshed = page.waitForResponse(
    (r) =>
      r.request().method() === 'GET' && r.url().endsWith(root + '/economics'),
  );
  await goal.getByLabel('Целевой CPA').focus();
  await page.keyboard.type('90');
  await economicsRefreshed;
  await quiet();
  await page.keyboard.type('0');
  await blur();
  await quiet();
  const economics = await api(root + '/economics');
  observed.economics = {
    average_check: economics.average_check,
    target_cpa: economics.target_cpa,
    version: economics.version,
  };
  await goal.getByLabel('Допустимый бюджет, ₽').fill('90000');
  observed.pressArchive = await slowClick(
    goal.getByRole('button', { name: 'Архивировать' }),
  );
  const archivedGoals = goal
    .locator('summary')
    .filter({ hasText: /^Архив целей/ });
  observed.goalArchived = await archivedGoals.waitFor({ timeout: 3000 }).then(
    () => true,
    () => false,
  );
  if (!observed.goalArchived)
    await goal.getByRole('button', { name: 'Архивировать' }).click();
  observed.archived = await archivedGoals.innerText();
  // An archive list keeps its focused summary through a refresh.
  await positioning.getByLabel('Категория', { exact: true }).fill('Ателье 4');
  observed.pressArchiveSummary = await slowClick(archivedGoals);

  // «Удалить УТП» after another edit; the confirmation is dismissed.
  await block('usp').locator(':scope > summary').click();
  const usp = block('usp');
  const unified = usp.getByLabel('Единая формулировка УТП');
  await unified.fill('Платье за неделю');
  await blur();
  const remove = usp.getByRole('button', { name: 'Удалить УТП' });
  await remove.waitFor();
  const dialogs = [];
  page.once('dialog', (dialog) => {
    dialogs.push(dialog.message());
    return dialog.dismiss();
  });
  await unified.fill('Платье за 7 дней');
  observed.pressRemove = await slowClick(remove);
  await page.waitForTimeout(200);
  observed.dialogs = dialogs;
  // The passport link of the basic information stays the same element too.
  await block('basic-info').locator(':scope > summary').click();
  const passport = block('basic-info').getByRole('link');
  await passport.waitFor();
  await passport.evaluate((node) => {
    window.g00Pressed = node;
  });
  const refreshed = page.waitForResponse(
    (r) =>
      r.request().method() === 'GET' && r.url().endsWith(root + '/profile'),
  );
  await unified.fill('Платье за 5 дней');
  await blur();
  await refreshed;
  await quiet();
  observed.passportKept = await passport.evaluate(
    (node) => node === window.g00Pressed,
  );

  // Leaving: the first save is held, the second is queued by the blur of the
  // click on a link that unmounts the gate.
  let release;
  const held = new Promise((resolve) => (release = resolve));
  let first = true;
  await page.route('**/api' + root + '/positioning', async (route) => {
    if (route.request().method() === 'PUT' && first) {
      first = false;
      await held;
    }
    await route.continue();
  });
  await positioning.getByLabel('Категория', { exact: true }).fill('Первая');
  await blur();
  await positioning.getByLabel('Основание').fill('Вторая');
  await passport.click();
  await page.waitForURL('**' + root + '/passport');
  await block('positioning').waitFor({ state: 'detached' });
  release();
  for (let attempt = 0; attempt < 40; attempt++) {
    observed.left = await api(root + '/positioning');
    if (observed.left.basis === 'Вторая') break;
    await page.waitForTimeout(100);
  }
  const { category, basis, version } = observed.left;
  observed.left = { category, basis, version };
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
  // The reference itself must show the behavior these steps look for.
  for (const press of [
    'pressDetails',
    'pressRow',
    'pressArchive',
    'pressRemove',
  ])
    assert.equal(react[press].same, true, press);
  assert(react.detailsOpened && react.goalArchived && react.passportKept);
  assert.equal(react.dialogs.length, 1);
  assert.equal(react.left.basis, 'Вторая');
  assert.equal(react.economics.version, 2);
  assert.deepEqual(rust, react);
  console.log('G00a journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
