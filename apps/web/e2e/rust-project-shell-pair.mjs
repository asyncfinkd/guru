// Paired React/Rust verification of the project shell (F05.2b3): production
// React preview vs optimized Trunk build against one disposable API. Exact
// decoded RGBA comparison; no masks or tolerance.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, request } from 'playwright';

import {
  capturePair,
  comparePng,
  localVisualOrigin,
  openVisualPage,
  settleVisualPage,
} from './visual-browser.mjs';

assert(process.env.GURU_SHELL_OUTPUT, 'Set GURU_SHELL_OUTPUT');
const output = process.env.GURU_SHELL_OUTPUT;
const api = localVisualOrigin(
  process.env.GURU_SHELL_API_ORIGIN ?? 'http://127.0.0.1:5351',
);
const origins = {
  react: localVisualOrigin(
    process.env.GURU_SHELL_REACT_ORIGIN ?? 'http://127.0.0.1:5354/',
  ),
  rust: localVisualOrigin(
    process.env.GURU_SHELL_RUST_ORIGIN ?? 'http://127.0.0.1:5355/',
  ),
};
const jobs = Number(process.env.GURU_SHELL_JOBS ?? 3);
assert(Number.isInteger(jobs) && jobs > 0, 'Invalid GURU_SHELL_JOBS');
const only = process.env.GURU_SHELL_SCENARIO;
const onlyCombination = process.env.GURU_SHELL_COMBINATION;
await mkdir(output, { recursive: true });
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');

// ---- Disposable fixture through the real API. ----
const client = await request.newContext({ baseURL: api.origin });
async function call(method, path, data) {
  const response = await client.fetch(path, { method, data });
  assert(
    response.ok(),
    `${method} ${path}: ${response.status()} ${await response.text()}`,
  );
  return response.status() === 204 ? null : response.json();
}
await call('POST', '/api/auth/register', {
  email: `shell-${Date.now()}@example.test`,
  name: 'Shell fixture',
  password: 'shell-fixture-password',
});
const me = await call('GET', '/api/auth/me');
const cookies = (await client.storageState()).cookies;
async function createProject(name) {
  const project = await call('POST', '/api/projects', { name });
  const category = await call(
    'POST',
    `/api/projects/${project.id}/categories`,
    { name: 'Керамика' },
  );
  for (const product of ['Ваза', 'Кружка'])
    await call('POST', `/api/projects/${project.id}/products`, {
      name: product,
      primary_category_id: category.id,
    });
  return project;
}
const main = await createProject('Ромашка');
const bare = await call('POST', '/api/projects', { name: 'Без каталога' });
// The behavior pass writes tasks, so each side has its own identical project;
// its id is replaced by a placeholder before the results are compared.
const written = {
  react: await createProject('Ромашка'),
  rust: await createProject('Ромашка'),
};
const missing = '00000000-0000-4000-8000-000000000000';
const gate = (project, slug) => `/projects/${project}/gates/${slug}`;

async function open(side, { page, context }, path, routes) {
  await context.addCookies(cookies);
  await routes?.(page);
  await page.goto(new URL(path, origins[side]).href);
}
const shellReady = (page) =>
  page
    .locator('nav[aria-label="Ворота"] a')
    .first()
    .waitFor({ state: 'attached', timeout: 60000 });
const notFound = (page) =>
  page
    .locator('main')
    .getByText('Страница не найдена.', { exact: true })
    .waitFor({ timeout: 60000 });
const mobile = (page) => page.viewportSize().width < 1024;
async function openNavigation(page) {
  if (mobile(page))
    await page.getByRole('button', { name: 'Ворота', exact: true }).click();
}
const SELECTS = ['Направление', 'Цель', 'Уровень', 'Продукт или услуга'];
// Each label wraps its select, so the accessible name includes the option.
const navigatorSelect = (page, label) =>
  page
    .getByRole('form', { name: 'Выбор маршрута' })
    .locator('select')
    .nth(SELECTS.indexOf(label));
async function chooseGoal(page, level) {
  await navigatorSelect(page, 'Направление').selectOption({ index: 1 });
  await navigatorSelect(page, 'Цель').selectOption({ index: 1 });
  await navigatorSelect(page, 'Уровень').selectOption(level);
}

const scenarios = [
  {
    name: 'gate-not-found',
    async action(side, opened) {
      await open(side, opened, gate(main.id, 'unknown'));
      await shellReady(opened.page);
      await notFound(opened.page);
    },
  },
  {
    name: 'navigation-expanded',
    async action(side, opened) {
      const { page } = opened;
      await open(side, opened, gate(main.id, 'unknown'));
      await notFound(page);
      await openNavigation(page);
      await page
        .getByRole('button', {
          name: 'Показать блоки гейта «0. Точка отсчёта»',
        })
        .click();
      await page.mouse.move(0, 0);
    },
  },
  {
    name: 'navigator-product-goal',
    async action(side, opened) {
      const { page } = opened;
      await open(side, opened, gate(main.id, 'unknown'));
      await notFound(page);
      await openNavigation(page);
      await chooseGoal(page, 'product');
      await navigatorSelect(page, 'Продукт или услуга').selectOption({
        label: 'Кружка',
      });
      await page.getByText('Результат:').waitFor({ timeout: 60000 });
      await page.locator('main').click({ position: { x: 1, y: 1 } });
      await page.mouse.move(0, 0);
    },
  },
  {
    name: 'navigator-no-products',
    async action(side, opened) {
      const { page } = opened;
      await open(side, opened, gate(bare.id, 'unknown'));
      await notFound(page);
      await openNavigation(page);
      await chooseGoal(page, 'product');
      await page.getByText('Открыть каталог продуктов').waitFor();
      await page.locator('main').click({ position: { x: 1, y: 1 } });
      await page.mouse.move(0, 0);
    },
  },
  {
    name: 'quick-task-open',
    async action(side, opened) {
      const { page } = opened;
      await open(side, opened, gate(main.id, 'unknown'));
      await notFound(page);
      await openNavigation(page);
      await page.getByRole('button', { name: '+ Новая задача' }).click();
      await page
        .getByLabel('Новая задача', { exact: true })
        .fill('Позвонить поставщику');
      await page.mouse.move(0, 0);
    },
  },
  {
    name: 'quick-task-error',
    async action(side, opened) {
      const { page } = opened;
      await open(side, opened, gate(main.id, 'unknown'), (page) =>
        page.route('**/api/projects/*/journal/tasks', (route) =>
          route.fulfill({
            status: 500,
            contentType: 'application/json',
            body: JSON.stringify({
              error: { code: 'internal', message: 'Журнал недоступен' },
            }),
          }),
        ),
      );
      await notFound(page);
      await openNavigation(page);
      await page.getByRole('button', { name: '+ Новая задача' }).click();
      await page.getByLabel('Новая задача', { exact: true }).fill('Задача');
      await page.getByRole('button', { name: 'Создать задачу' }).click();
      await page.getByText('Журнал недоступен').waitFor({ timeout: 60000 });
      await page.mouse.move(0, 0);
    },
  },
  {
    name: 'project-error',
    async action(side, opened) {
      await open(side, opened, gate(missing, 'starting-point'));
      await opened.page
        .locator('main [role=alert]')
        .waitFor({ timeout: 60000 });
    },
  },
  {
    name: 'project-invalid-id',
    async action(side, opened) {
      const { page } = opened;
      await open(side, opened, gate('invalid', 'starting-point'));
      await page.locator('main [role=alert]').waitFor({ timeout: 60000 });
      await openNavigation(page);
      await page.getByRole('button', { name: '+ Новая задача' }).click();
      await page.getByLabel('Новая задача', { exact: true }).fill('Задача');
      await page.getByRole('button', { name: 'Создать задачу' }).click();
      await page.locator('aside [role=alert]').waitFor({ timeout: 60000 });
      await page.mouse.move(0, 0);
    },
  },
  {
    name: 'unknown-project-path',
    async action(side, opened) {
      await open(side, opened, `/projects/${main.id}/unknown/page`);
      await opened.page
        .getByText('Страница не найдена.', { exact: true })
        .waitFor({ timeout: 60000 });
    },
  },
].filter((scenario) => !only || scenario.name === only);

// The sidebar on real gate/passport routes, whose main content belongs to the
// gate workstreams: the navigation panel element is captured.
const sidebarScenarios = [
  ['sidebar-starting-point', gate(main.id, 'starting-point')],
  ['sidebar-passport', `/projects/${main.id}/passport`],
].filter(([name]) => !only || name === only);

// Chromium's partial raster repaints only the invalidated part of an existing
// tile, so anti-aliased corners depend on paint timing: each frontend alone
// alternates between two rasters (up to 2/255 per channel) of the same page.
// Full-tile raster on both sides makes the capture deterministic.
const launch = () => chromium.launch({ args: ['--disable-partial-raster'] });
const results = [];
let browserVersion;
/** Every state is captured once and must be exact; there are no retries. */
async function verified(browser, name, capture) {
  const pair = await capture(browser);
  const { diff, ...comparison } = pair.comparison;
  const exact =
    comparison.differingPixels === 0 && pair.stateDifferences.length === 0;
  await writeFile(join(output, `${name}-react.png`), pair.reference.bytes);
  await writeFile(join(output, `${name}-rust.png`), pair.candidate.bytes);
  if (diff) await writeFile(join(output, `${name}-diff.png`), diff);
  results.push({
    name,
    exact,
    react: {
      sha256: digest(pair.reference.bytes),
      dimensions: pair.reference.dimensions,
      state: pair.reference.state,
    },
    rust: {
      sha256: digest(pair.candidate.bytes),
      dimensions: pair.candidate.dimensions,
      state: pair.candidate.state,
      wasmAssets: pair.candidate.wasmAssets,
    },
    stateDifferences: pair.stateDifferences,
    comparison,
  });
  console.log(
    `${exact ? 'EXACT' : 'DIFF '} ${name}` +
      (exact
        ? ''
        : ` pixels=${comparison.differingPixels} max=${comparison.maxChannelDelta} state=${JSON.stringify(pair.stateDifferences)}`),
  );
}

async function captureCombination(theme, viewport) {
  const combination = `${theme}-${viewport.width}`;
  const browser = await launch();
  browserVersion = browser.version();
  try {
    for (const scenario of scenarios) {
      const name = `${combination}-${scenario.name}`;
      const side = (key) => ({
        origin: origins[key].origin,
        action: (opened) => scenario.action(key, opened).then((x) => x ?? {}),
      });
      await verified(browser, name, async (browser) => {
        const pair = await capturePair(browser, {
          theme,
          viewport,
          reference: side('react'),
          candidate: side('rust'),
          screenshotOptions: { fullPage: true },
        });
        assert(pair.candidate.wasmAssets.length > 0, `${name}: no WASM`);
        return pair;
      });
    }
    for (const [scenario, path] of sidebarScenarios) {
      const name = `${combination}-${scenario}`;
      await verified(browser, name, async (browser) => {
        const shots = {};
        for (const key of ['react', 'rust']) {
          const opened = await openVisualPage(browser, {
            origin: origins[key].origin,
            theme,
            viewport,
          });
          try {
            await open(key, opened, path);
            await shellReady(opened.page);
            await openNavigation(opened.page);
            await opened.page.mouse.move(0, 0);
            await settleVisualPage(opened.page);
            const panel = opened.page.locator('aside > div');
            await opened.page.evaluate(() => window.scrollTo(0, 0));
            const box = await panel.boundingBox();
            const clip = {
              x: box.x,
              y: box.y,
              width: box.width,
              height: Math.min(box.height, viewport.height - box.y),
            };
            shots[key] = {
              bytes: await opened.page.screenshot({
                clip,
                animations: 'disabled',
                caret: 'hide',
                scale: 'css',
              }),
              box: clip,
            };
            assert.deepEqual(opened.errors, []);
          } finally {
            await opened.context.close();
          }
        }
        const page = await browser.newPage();
        const comparison = await comparePng(
          page,
          shots.react.bytes,
          shots.rust.bytes,
        );
        await page.close();
        return {
          comparison,
          reference: { ...shots.react, state: { box: shots.react.box } },
          candidate: { ...shots.rust, state: { box: shots.rust.box } },
          stateDifferences:
            JSON.stringify(shots.react.box) === JSON.stringify(shots.rust.box)
              ? []
              : ['box'],
        };
      });
    }
  } finally {
    await browser.close();
  }
}

// ---- Behavior: identical URLs, requests and browser storage. ----
const behavior = {};
async function runBehavior(key) {
  const project = written[key];
  const browser = await launch();
  try {
    const context = await browser.newContext({
      viewport: { width: 1440, height: 900 },
      locale: 'ru-RU',
      timezoneId: 'Europe/Moscow',
    });
    const page = await context.newPage();
    const errors = [];
    const posts = [];
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('request', (req) => {
      if (req.method() === 'POST' && req.url().includes('/journal/tasks'))
        posts.push(req.postDataJSON());
    });
    const storage = () =>
      page.evaluate(() =>
        Object.fromEntries(
          Object.keys(localStorage)
            // Shell-owned state only; gate pages (for example the
            // implementation calendar after the redirect) keep their own.
            .filter((k) =>
              /^(guru\.navigator\.v1:|guru\.journal\.open\.|guru:disclosure:)/.test(
                k,
              ),
            )
            .sort()
            .map((k) => [k, localStorage.getItem(k)]),
        ),
      );
    const path = () => page.evaluate(() => location.pathname + location.hash);
    // Accessible tree plus link targets/current state of the whole sidebar.
    const sidebar = async () => ({
      tree: await page.locator('aside').ariaSnapshot(),
      links: await page.locator('aside a').evaluateAll((links) =>
        links.map((link) => ({
          href: link.getAttribute('href'),
          current: link.getAttribute('aria-current'),
          title: link.getAttribute('title'),
        })),
      ),
    });
    const composer = page.getByLabel('Новая задача', { exact: true });
    const openComposer = page.getByRole('button', { name: '+ Новая задача' });
    const closeComposer = page
      .locator('aside')
      .getByRole('button', { name: 'Закрыть', exact: true });
    const createTask = page.getByRole('button', { name: 'Создать задачу' });
    await open(key, { page, context }, `/projects/${project.id}`);
    await page.waitForURL(`**${gate(project.id, 'starting-point')}`);
    await shellReady(page);
    const redirected = await path();
    await page.goto(new URL(gate(project.id, 'calendar'), origins[key]).href);
    await page.waitForURL(/implementation/);
    const calendar = await path();
    await page.goto(new URL(gate(project.id, 'unknown'), origins[key]).href);
    await notFound(page);
    // Gate list toggle, step click (navigator memory) and passport link.
    await page
      .getByRole('button', {
        name: 'Показать блоки гейта «0. Точка отсчёта»',
      })
      .click();
    const steps = page.getByRole('list', {
      name: 'Блоки гейта «0. Точка отсчёта»',
    });
    const expandedSidebar = await sidebar();
    const stepTitles = await steps.getByRole('link').allTextContents();
    await steps.getByRole('link').first().click();
    await page.waitForURL(`**${gate(project.id, 'starting-point')}`);
    const afterStep = await path();
    const stepSidebar = await sidebar();
    // Typed text survives gate navigation, and a window-focus refetch of
    // stale queries (30 s) leaves the text and the focused field in place.
    await openComposer.click();
    await composer.fill('Черновик');
    await page
      .locator(`aside a[href="${gate(project.id, 'reports')}"]`)
      .first()
      .click();
    await page.waitForURL(`**${gate(project.id, 'reports')}`);
    const draftAfterNavigation = await composer.inputValue();
    await composer.focus();
    await page.waitForTimeout(31000);
    const refetch = page.waitForResponse((response) =>
      response.url().endsWith(`/api/projects/${project.id}`),
    );
    await page.evaluate(() => {
      window.dispatchEvent(new Event('visibilitychange'));
      window.dispatchEvent(new Event('focus'));
    });
    await refetch;
    await page.waitForLoadState('networkidle');
    const draftAfterRefetch = {
      value: await composer.inputValue(),
      focused: await page.evaluate(() => document.activeElement?.id),
    };
    await closeComposer.click();
    // Closing during a save detaches the composer from that save.
    let release;
    const held = new Promise((resolve) => (release = resolve));
    await page.route('**/journal/tasks', async (route) => {
      await held;
      await route.continue();
    });
    await openComposer.click();
    await composer.fill('Закрытая');
    await createTask.click();
    const pendingDisabled = await createTask.isDisabled();
    await closeComposer.click();
    await openComposer.click();
    await composer.fill('Следующая');
    const saved = page.waitForResponse('**/journal/tasks');
    release();
    await saved;
    await page.waitForLoadState('networkidle');
    const closedDuringSave = {
      pendingDisabled,
      value: await composer.inputValue(),
      enabled: await createTask.isEnabled(),
      sections: Object.entries(await storage()).filter(([key]) =>
        key.startsWith('guru.journal.open.'),
      ),
    };
    await page.unroute('**/journal/tasks');
    await closeComposer.click();
    // Navigator: open a company route. Editing keeps the focused control.
    await navigatorSelect(page, 'Направление').focus();
    await chooseGoal(page, 'company');
    const focusedSelect = await page
      .getByRole('form', { name: 'Выбор маршрута' })
      .locator('select')
      .evaluateAll((selects) => selects.indexOf(document.activeElement));
    const outcome = await page
      .getByRole('form', { name: 'Выбор маршрута' })
      .locator('p')
      .allTextContents();
    await page.getByRole('button', { name: 'Открыть маршрут' }).click();
    // Quick task save.
    await page.getByRole('button', { name: '+ Новая задача' }).click();
    const focused = await page.evaluate(() => document.activeElement?.id);
    await page.getByRole('button', { name: 'Создать задачу' }).click();
    const stillOpen = await page
      .getByLabel('Новая задача', { exact: true })
      .isVisible();
    await page.getByLabel('Новая задача', { exact: true }).fill('Новая');
    await page.getByRole('button', { name: 'Создать задачу' }).click();
    await page.getByRole('button', { name: '+ Новая задача' }).waitFor();
    await page.waitForLoadState('networkidle');
    await page
      .getByRole('link', { name: 'Паспорт проекта', exact: true })
      .click();
    await page.waitForURL('**/passport');
    const passportCurrent = await page
      .getByRole('link', { name: 'Паспорт проекта', exact: true })
      .getAttribute('aria-current');
    await page.getByRole('link', { name: /Все проекты/ }).click();
    await page.waitForURL((url) => url.pathname === '/');
    const result = {
      redirected,
      calendar,
      expandedSidebar,
      stepTitles,
      afterStep,
      stepSidebar,
      draftAfterNavigation,
      draftAfterRefetch,
      closedDuringSave,
      focusedSelect,
      outcome,
      focused,
      stillOpen,
      posts,
      passportCurrent,
      storage: await storage(),
      errors,
    };
    behavior[key] = JSON.parse(
      JSON.stringify(result).replaceAll(project.id, '<project>'),
    );
  } finally {
    await browser.close();
  }
}

const queue = [];
if (!only && !onlyCombination)
  queue.push(
    () => runBehavior('react'),
    () => runBehavior('rust'),
  );
for (const theme of ['light', 'dark'])
  for (const viewport of [
    { width: 1440, height: 900 },
    { width: 390, height: 844 },
  ])
    if (!onlyCombination || onlyCombination === `${theme}-${viewport.width}`)
      queue.push(() => captureCombination(theme, viewport));
try {
  await Promise.all(
    Array.from({ length: jobs }, async () => {
      for (let job = queue.shift(); job; job = queue.shift()) await job();
    }),
  );
  results.sort((a, b) => a.name.localeCompare(b.name));
  if (behavior.react) {
    // The navigator store and quick-task section memory use the same keys.
    assert.deepEqual(behavior.rust, behavior.react);
    assert.deepEqual(behavior.react.posts, [
      { section: 'new', task: 'Закрытая' },
      { section: 'new', task: 'Новая' },
    ]);
    assert.equal(behavior.react.draftAfterNavigation, 'Черновик');
    assert.deepEqual(behavior.react.draftAfterRefetch, {
      value: 'Черновик',
      focused: 'quick-task-input',
    });
    assert.deepEqual(behavior.react.closedDuringSave, {
      pendingDisabled: true,
      value: 'Следующая',
      enabled: true,
      sections: [],
    });
    assert.equal(behavior.react.stillOpen, true);
    console.log('BEHAVIOR identical', JSON.stringify(behavior.react));
  }
  const failed = results.filter((result) => !result.exact);
  await writeFile(
    join(output, 'manifest.json'),
    `${JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        browser: browserVersion,
        origins: Object.fromEntries(
          Object.entries(origins).map(([k, v]) => [k, v.href]),
        ),
        exact: results.length - failed.length,
        total: results.length,
        results,
        behavior,
      },
      null,
      2,
    )}\n`,
  );
  console.log(`${results.length - failed.length}/${results.length} exact`);
  if (failed.length) process.exitCode = 1;
} finally {
  await client.dispose();
}
