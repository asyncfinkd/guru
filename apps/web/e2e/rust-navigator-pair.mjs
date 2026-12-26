// Paired React/Rust verification of the navigator routes (X01a): the goal
// route, both quick routes, «Не хватает:», the product sidebar lists and the
// deep links. Production React preview vs optimized Trunk build against one
// disposable API. Exact decoded RGBA comparison; no masks or tolerance.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, request } from 'playwright';

import {
  FIXED_VISUAL_TIME,
  capturePair,
  localVisualOrigin,
  settleVisualPage,
  trackApi,
} from './visual-browser.mjs';

assert(process.env.GURU_NAVIGATOR_OUTPUT, 'Set GURU_NAVIGATOR_OUTPUT');
const output = process.env.GURU_NAVIGATOR_OUTPUT;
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
const jobs = Number(process.env.GURU_NAVIGATOR_JOBS ?? 4);
assert(Number.isInteger(jobs) && jobs > 0, 'Invalid GURU_NAVIGATOR_JOBS');
// A scenario name, or «behavior» for the journey alone.
const only = process.env.GURU_NAVIGATOR_SCENARIO;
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
  email: `navigator-${Date.now()}@example.test`,
  name: 'Navigator fixture',
  password: 'navigator-fixture-password',
});
const cookies = (await client.storageState()).cookies;
async function createProject() {
  const { id } = await call('POST', '/api/projects', { name: 'Ромашка' });
  const category = await call('POST', `/api/projects/${id}/categories`, {
    name: 'Керамика',
  });
  const products = [];
  for (const name of ['Ваза', 'Кружка'])
    products.push(
      await call('POST', `/api/projects/${id}/products`, {
        name,
        primary_category_id: category.id,
      }),
    );
  return {
    id,
    vase: products[0].id,
    mug: products[1].id,
    category: category.id,
  };
}
const main = await createProject();
const gate = (project, slug) => `/projects/${project.id}/gates/${slug}`;
const storageKey = (project) => `guru.navigator.v1:${project.id}`;
const state = (change) => ({
  view: 'form',
  form: { direction: null, goal: null, level: null, productId: null },
  active: null,
  viewed: {},
  quick: {},
  quickProductId: null,
  ...change,
});
const goalState = (goal, productId, viewed) => {
  const level = productId ? 'product' : 'company';
  const key = `${goal}:${level}${productId ? `:${productId}` : ''}`;
  return state({
    view: 'route',
    active: { goal, level, productId: productId ?? null },
    viewed: viewed === undefined ? {} : { [key]: viewed },
  });
};
const companyState = (step) =>
  state({ view: 'company', quick: step ? { company: step } : {} });
const productState = (productId, step) =>
  state({
    view: 'product',
    quickProductId: productId,
    quick: step ? { [`product:${productId}`]: step } : {},
  });

/** Stores the navigator state before the first load only. */
const seed = (context, project, value) =>
  context.addInitScript(
    ([key, value]) => {
      if (localStorage.getItem(key) === null) localStorage.setItem(key, value);
    },
    [storageKey(project), JSON.stringify(value)],
  );
/** Changes the real navigator response: states that need a finished project. */
const patched = (page, change) =>
  page.route(/\/api\/projects\/[^/]+\/navigator(\?|$)/, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    change(json);
    await route.fulfill({ response, json });
  });
const everyRoute = (data) =>
  data.directions.flatMap((direction) =>
    direction.goals.flatMap((goal) =>
      [goal.company, goal.product].filter(Boolean),
    ),
  );
function finishRoutes(data) {
  for (const route of everyRoute(data)) {
    for (const step of route.steps)
      if (step.state === 'open')
        Object.assign(step, { state: 'done', status: 'ready' });
    Object.assign(route, {
      complete: true,
      current: null,
      done: route.total,
      percent: 100,
    });
  }
}
/** Two steps done: the third is current, the rest is blocked. */
function advanceRoutes(data) {
  for (const route of everyRoute(data)) {
    if (route.steps.length < 4) continue;
    for (const step of route.steps.slice(0, 2))
      Object.assign(step, { state: 'done', status: 'ready' });
    Object.assign(route, { current: 2, done: 2, percent: 50 });
  }
}
function finishPaths(data) {
  for (const path of [data.company_path, data.product_path].filter(Boolean)) {
    for (const step of path.steps) step.status = 'ready';
    Object.assign(path, {
      done: path.total,
      launch_readiness: 100,
      next: null,
      percent: 100,
    });
  }
}

const mobile = (page) => page.viewportSize().width < 1024;
const notFound = (page) =>
  page
    .locator('main')
    .getByText('Страница не найдена.', { exact: true })
    .waitFor({ timeout: 60000 });
const aside = (page) => page.locator('aside');
const button = (page, name) =>
  aside(page).getByRole('button', { name, exact: true });
const summary = (page, text) =>
  aside(page).locator('summary').filter({ hasText: text });

const trees = {};
/** One state of the panel next to the «Страница не найдена» page. */
const panel = (name, seeded, ready, { change, act } = {}) => ({
  name,
  async action(side, { page, context }, theme) {
    await context.addCookies(cookies);
    await seed(context, main, seeded);
    if (change) await patched(page, change);
    await page.goto(new URL(gate(main, 'unknown'), origins[side]).href);
    await notFound(page);
    if (mobile(page)) await button(page, 'Ворота').click();
    await aside(page).getByText(ready).first().waitFor({ timeout: 60000 });
    await settleVisualPage(page);
    await act?.(page);
    await settleVisualPage(page);
    await page.mouse.move(0, 0);
    const hidden = await aside(page)
      .locator('> div')
      .evaluate((panel) => panel.scrollHeight - panel.clientHeight);
    assert(hidden <= 0, `${name}: ${hidden}px of the panel are not captured`);
    trees[`${theme}-${page.viewportSize().width}-${name}-${side}`] =
      await aside(page).ariaSnapshot();
  },
});
const openAll = (...names) =>
  async function (page) {
    for (const name of names) await summary(page, name).click();
  };
const GOAL_LISTS = ['Маршрут цели', 'Как считается готовность'];

const scenarios = [
  panel('goal-company', goalState('economics'), 'Шаг 1 из', {
    act: openAll('Маршрут цели', 'Что требует доработки', GOAL_LISTS[1]),
  }),
  panel('goal-product', goalState('direct', main.vase), 'Шаг 2 из', {
    act: openAll(...GOAL_LISTS),
  }),
  panel('goal-advanced', goalState('site', null, 1), 'Шаг 2 из', {
    change: advanceRoutes,
    act: openAll('Маршрут цели'),
  }),
  panel('goal-unavailable', goalState('tgads', main.vase), 'Недоступно в'),
  panel('goal-external', goalState('gsc', main.vase, 1), 'Внешний шаг'),
  panel(
    'goal-source-gate',
    goalState('optimization', main.vase, 1),
    'Исходный гейт',
    {
      act: (page) =>
        aside(page)
          .locator('label', { hasText: 'Исходный гейт' })
          .locator('select')
          .selectOption('analytics'),
    },
  ),
  panel('goal-complete', goalState('business'), 'Маршрут завершён', {
    change: finishRoutes,
    act: openAll('Маршрут цели'),
  }),
  panel(
    'goal-product-missing',
    goalState('market', '00000000-0000-4000-8000-000000000000'),
    'Позиция удалена из каталога',
  ),
  panel('goal-loading', goalState('business'), '…', {
    change: (data) => (data.directions = []),
  }),
  panel('quick-company', companyState(), 'Шаг 1 из 61', {
    act: openAll('Что заполнить', 'Как считается готовность', 'Вне расчёта'),
  }),
  panel(
    'quick-fields',
    companyState('starting-point:project-goal'),
    'Шаг 2 из 61',
    { act: openAll('Что заполнить') },
  ),
  panel(
    'quick-steps',
    companyState('traffic-readiness:company-ga4'),
    'Что заполнить',
    { act: openAll('Что заполнить') },
  ),
  panel(
    'quick-blocking',
    companyState('analytics:site-audit:footer'),
    'Что мешает готовности',
  ),
  panel(
    'quick-decision',
    companyState('implementation:message'),
    'Что заполнить',
    { act: openAll('Что заполнить') },
  ),
  panel(
    'quick-no-product',
    productState(null),
    'Выберите продукт или услугу в',
  ),
  panel('quick-product-loading', productState(main.vase), '…', {
    change: (data) => (data.product_path = null),
  }),
  panel(
    'quick-product',
    productState(main.vase, 'traffic-readiness:product-landing'),
    'Шаг 6 из 29',
    {
      async act(page) {
        await openAll('Что заполнить')(page);
        for (const title of ['0. Точка отсчёта', '2. '])
          await aside(page)
            .getByRole('button', { name: `Показать блоки гейта «${title}` })
            .click();
      },
    },
  ),
  panel('quick-finished', companyState(), 'Все шаги области выполнены', {
    change: finishPaths,
  }),
].filter((scenario) => !only || scenario.name === only);

// Full-tile raster on both sides makes the capture deterministic (see
// rust-project-shell-pair.mjs).
const launch = () => chromium.launch({ args: ['--disable-partial-raster'] });
const results = [];
let browserVersion;
/** Every state is captured once and must be exact; there are no retries. */
async function capture(browser, theme, viewport, scenario) {
  const name = `${theme}-${viewport.width}-${scenario.name}`;
  const side = (key) => ({
    origin: origins[key].origin,
    action: (opened) => scenario.action(key, opened, theme).then(() => ({})),
  });
  const pair = await capturePair(browser, {
    theme,
    viewport,
    reference: side('react'),
    candidate: side('rust'),
    screenshotOptions: { fullPage: true },
  });
  assert(pair.candidate.wasmAssets.length > 0, `${name}: no WASM`);
  const { diff, ...comparison } = pair.comparison;
  const tree = (key) => trees[`${name}-${key}`];
  const sameTree = tree('react') === tree('rust');
  const exact =
    comparison.differingPixels === 0 &&
    pair.stateDifferences.length === 0 &&
    sameTree;
  await writeFile(join(output, `${name}-react.png`), pair.reference.bytes);
  await writeFile(join(output, `${name}-rust.png`), pair.candidate.bytes);
  if (diff) await writeFile(join(output, `${name}-diff.png`), diff);
  results.push({
    name,
    exact,
    sameTree,
    tree: { react: tree('react'), rust: tree('rust') },
    react: {
      sha256: digest(pair.reference.bytes),
      dimensions: pair.reference.dimensions,
    },
    rust: {
      sha256: digest(pair.candidate.bytes),
      dimensions: pair.candidate.dimensions,
      wasmAssets: pair.candidate.wasmAssets,
    },
    stateDifferences: pair.stateDifferences,
    comparison,
  });
  console.log(
    `${exact ? 'EXACT' : 'DIFF '} ${name}` +
      (exact
        ? ''
        : ` pixels=${comparison.differingPixels} max=${comparison.maxChannelDelta} tree=${sameTree} state=${JSON.stringify(pair.stateDifferences)}`),
  );
}

// ---- Behavior: identical texts, focus, URLs, requests and browser storage. ----
const behavior = {};
const failures = [];
async function runBehavior(key) {
  const project = await createProject();
  const browser = await launch();
  try {
    const context = await browser.newContext({
      viewport: { width: 1440, height: 900 },
      locale: 'ru-RU',
      timezoneId: 'Europe/Moscow',
      reducedMotion: 'reduce',
    });
    await context.addCookies(cookies);
    const page = await context.newPage();
    // Queries never become stale, so a slow machine sends no extra requests.
    await page.clock.setFixedTime(new Date(FIXED_VISUAL_TIME));
    const errors = [];
    const requests = [];
    page.on('pageerror', (error) => errors.push(error.message));
    const quiet = trackApi(page, (req, url) => {
      if (url.pathname.endsWith('/navigator') || req.method() !== 'GET')
        requests.push(`${req.method()} ${url.pathname}${url.search}`);
    });
    const steps = [];
    const focus = () =>
      page.evaluate(() => {
        const e = document.activeElement;
        return {
          tag: e?.tagName,
          // Generated field ids differ between the frameworks.
          id: e?.id.replace(/^(_r_|guru-field-).*/, ''),
          field: e?.closest('[data-field]')?.getAttribute('data-field'),
          text: e?.tagName === 'BUTTON' ? e.textContent : undefined,
        };
      });
    /** Records what the user sees and what is stored after an action. */
    async function record(name, { ported = true } = {}) {
      await quiet();
      steps.push({
        name,
        path: await page.evaluate(() => location.pathname + location.hash),
        // A page that is not ported yet has nothing to focus.
        ...(ported && { focus: await focus() }),
        // Parallel requests have no defined order.
        requests: requests.splice(0).sort(),
        navigator: await page.evaluate(
          (key) => JSON.parse(localStorage.getItem(key)),
          storageKey(project),
        ),
        tree: await aside(page).ariaSnapshot(),
      });
    }
    const goto = async (slug) => {
      await page.goto(new URL(gate(project, slug), origins[key]).href);
      await aside(page)
        .locator('nav[aria-label="Ворота"] a')
        .first()
        .waitFor({ timeout: 60000 });
      await quiet();
    };
    const settled = (predicate, argument) =>
      page.waitForFunction(predicate, argument, { timeout: 60000 });
    const focusInside = (selector) =>
      settled(
        (selector) => document.activeElement?.closest(selector) != null,
        selector,
      );

    // A goal route from the form.
    await goto('unknown');
    await notFound(page);
    const selects = page
      .getByRole('form', { name: 'Выбор маршрута' })
      .locator('select');
    await selects.nth(0).selectOption('practice');
    await selects.nth(1).selectOption('direct');
    await selects.nth(2).selectOption('product');
    await selects.nth(3).selectOption({ label: 'Кружка' });
    await button(page, 'Открыть маршрут').click();
    await aside(page).getByText('Шаг 2 из').waitFor({ timeout: 60000 });
    await record('goal opened');
    // The controls keep focus while the viewed step changes.
    await button(page, '◀ Назад').click();
    await record('goal previous');
    await button(page, 'Далее ▶').click();
    await record('goal next is disabled at the current step');
    await button(page, '◀ Назад').click();
    await button(page, 'К текущему').click();
    await record('goal current');
    await summary(page, 'Маршрут цели').click();
    await aside(page).locator('ol button').first().click();
    await record('goal list');
    await page.reload();
    await aside(page).getByText('Шаг 1 из').waitFor({ timeout: 60000 });
    await record('goal after reload');
    await button(page, 'Сменить цель').click();
    await record('goal form with the return button');
    await button(page, 'Вернуться к текущей цели').click();
    await record('goal returned');
    // The step's block opens on its gate page.
    const stepLink = aside(page).locator('button.text-sm.font-semibold');
    await stepLink.click();
    await page.waitForURL(`**${gate(project, 'starting-point')}`);
    await focusInside('main [id]');
    await record('goal step opened');
    // A step without a gate: the chosen source gate opens.
    await page.evaluate(
      ([key, productId]) => {
        const state = JSON.parse(localStorage.getItem(key));
        state.active = { goal: 'optimization', level: 'product', productId };
        state.viewed[`optimization:product:${productId}`] = 1;
        localStorage.setItem(key, JSON.stringify(state));
      },
      [storageKey(project), project.mug],
    );
    await goto('unknown');
    await notFound(page);
    const source = aside(page)
      .locator('label', { hasText: 'Исходный гейт' })
      .locator('select');
    await source.waitFor({ timeout: 60000 });
    const openGate = button(page, 'Открыть гейт');
    const withoutGate = await openGate.isDisabled();
    await source.selectOption('starting-point');
    await openGate.click();
    await page.waitForURL(`**${gate(project, 'starting-point')}`);
    await focusInside('main h1');
    await record('goal source gate opened');
    await goto('unknown');
    await notFound(page);

    // «Компания целиком»: moving, the deep links and the sidebar memory.
    await summary(page, 'Быстрые маршруты').click();
    await button(page, 'Компания целиком').click();
    await aside(page).getByText('Шаг 1 из 61').waitFor({ timeout: 60000 });
    await button(page, 'Далее ▶').click();
    await record('company next');
    await summary(page, 'Что заполнить').click();
    const missing = aside(page)
      .locator('details', { hasText: 'Не хватает:' })
      .locator('li button');
    await missing.nth(1).click();
    await page.waitForURL(`**${gate(project, 'starting-point')}`);
    await focusInside('#gate0-block-project-goal [data-field]');
    await record('company missing field');
    await aside(page).getByRole('button', { name: /→$/ }).click();
    await focusInside('#gate0-block-basic-info');
    await record('company next action');
    await aside(page)
      .getByRole('button', {
        name: 'Показать блоки гейта «0. Точка отсчёта»',
      })
      .click();
    await aside(page)
      .getByRole('list', { name: 'Блоки гейта «0. Точка отсчёта»' })
      .getByRole('link')
      .nth(4)
      .click();
    await aside(page).getByText('Шаг 5 из 61').waitFor({ timeout: 60000 });
    // A company list click opens the block and leaves the focus on the link.
    await page.locator('#gate0-block-positioning[open]').waitFor();
    await record('company sidebar step');
    await button(page, 'К текущему').click();
    await record('company current');
    await button(page, 'Закрыть').click();
    await record('company closed to the active goal');

    // «Продукт или услуга целиком»: product lists and product deep links.
    await button(page, 'Продукт или услуга целиком').click();
    await record('product not chosen');
    const picker = aside(page)
      .locator('label', { hasText: 'Продукт или услуга' })
      .locator('select');
    await picker.focus();
    await picker.selectOption({ label: 'Кружка' });
    await aside(page).getByText('Шаг 1 из 29').waitFor({ timeout: 60000 });
    await record('product chosen');
    await aside(page)
      .getByRole('button', {
        name: 'Показать блоки гейта «0. Точка отсчёта»',
      })
      .click();
    await record('product list');
    await goto('unknown');
    await notFound(page);
    // Until the product's steps have loaded the lists show the company blocks.
    await aside(page).getByText('Шаг 1 из 29').waitFor({ timeout: 60000 });
    await aside(page)
      .getByRole('list', { name: 'Блоки гейта «0. Точка отсчёта»' })
      .getByRole('link')
      .first()
      .click();
    await page.waitForURL(`**${gate(project, 'starting-point')}`);
    await focusInside('#gate0-block-product');
    await record('product sidebar step');
    const selected = await page
      .locator('main select')
      .evaluateAll((selects) =>
        selects.map((select) => select.selectedOptions[0]?.textContent),
      );
    // The company and each product remember their own expanded gates.
    await picker.selectOption({ label: 'Ваза' });
    await aside(page).getByText('Шаг 1 из 29').waitFor({ timeout: 60000 });
    await record('another product');

    const openQuickStep = async (step, target, productId) => {
      await page.evaluate(
        ([key, id, step]) => {
          const state = JSON.parse(localStorage.getItem(key));
          state.view = id ? 'product' : 'company';
          if (id) state.quickProductId = id;
          state.quick[id ? `product:${id}` : 'company'] = step;
          localStorage.setItem(key, JSON.stringify(state));
        },
        [storageKey(project), productId, step],
      );
      await goto('unknown');
      await notFound(page);
      await stepLink.click({ timeout: 60000 });
      const slug = step.split(':')[0];
      await page.waitForURL(`**${gate(project, slug)}*`);
      if (target) await focusInside(target);
    };

    // The other gates. Without a target the Rust page is not ported yet: only
    // the route, the stored state and the sidebar are compared.
    for (const [name, step, target] of [
      [
        'Gate 1 company',
        'analytics:company-demand',
        '#analytics-company-demand',
      ],
      ['Gate 1 product', 'analytics:unit-economics', '#unit-economics-block'],
      ['Gate 1 demand', 'analytics:product-demand', '#product-demand-block'],
      [
        'Gate 1 comparison',
        'analytics:product-comparison',
        '#product-comparison-block',
      ],
      ['Gate 2', 'traffic-readiness:product-lead', '#g2-product-lead'],
      ...['product-landing', 'product-yandex-metrika', 'product-vk'].map(
        (tool) => [
          `Gate 2 ${tool}`,
          `traffic-readiness:${tool}`,
          `#g2-${tool}`,
        ],
      ),
      [
        'Gate 3 message',
        'implementation:product-message',
        '#g4-product-message',
      ],
      ...[
        'direct-search',
        'direct-rsya',
        'direct-master',
        'vk-target',
        'vk-retargeting',
      ].map((tool) => [
        `Gate 3 ${tool}`,
        `implementation:${tool}`,
        `#g4-product-${tool}`,
      ]),
      ['Gate 4 finance', 'evaluation:finance'],
      ['Gate 5 awareness company', 'forecasting:aware', '#stage-aware'],
      ['Gate 5 awareness product', 'forecasting:aware', '#stage-aware'],
    ]) {
      const productId = name.endsWith('company') ? null : project.vase;
      await openQuickStep(step, target, productId);
      if (step === 'forecasting:aware') {
        const funnel = page.locator('#forecast-details-funnel[open]');
        await funnel.waitFor();
        const stage = funnel.locator('#stage-aware');
        await stage
          .getByRole('heading', { name: 'Рекомендации Aladdin', exact: true })
          .waitFor();
        const object = page.getByLabel('Объект анализа', { exact: true });
        assert.equal(await object.inputValue(), productId ?? '', name);
        if (productId) await checkProductSelection(productId);
      }
      await record(name, { ported: Boolean(target) });
    }

    // Only the route prerequisites are synthetic. Each destination and the
    // selected product come from the isolated API and the mounted gate page.
    await patched(page, finishRoutes);
    async function openGoalStep({ goal, productId, index, slug, target }) {
      await page.evaluate(
        ([key, value]) => localStorage.setItem(key, JSON.stringify(value)),
        [storageKey(project), goalState(goal, productId, index)],
      );
      await goto('unknown');
      await notFound(page);
      await stepLink.click({ timeout: 60000 });
      await page.waitForURL(`**${gate(project, slug)}*`);
      await focusInside(target);
    }
    async function checkProductSelection(productId) {
      const selection = await context.request.get(
        new URL(`/api/projects/${project.id}/product-selection`, api).href,
      );
      assert(selection.ok(), await selection.text());
      assert.equal((await selection.json()).product_id, productId);
    }

    const companyEvaluation = 'section[data-gate-scope="company"]';
    const productEvaluation = 'section[data-gate-scope="product"]';
    const rsya = `${productEvaluation} [data-evaluation-tool="yandex_rsya"]`;
    for (const [name, goal, productId, index, target] of [
      ['company import scope', 'results', null, 0, companyEvaluation],
      ['product import scope', 'results', project.mug, 2, productEvaluation],
      ['product РСЯ report import', 'rsya', project.mug, 4, rsya],
      [
        'product Search card',
        'direct',
        project.mug,
        7,
        `${productEvaluation} [data-evaluation-tool="yandex_search"]`,
      ],
    ]) {
      await openGoalStep({
        goal,
        productId,
        index,
        target,
        slug: 'evaluation',
      });
      if (productId) await checkProductSelection(productId);
      await record(`Gate 4 ${name}`);
      if (target === rsya) {
        const chooser = page.waitForEvent('filechooser');
        await page
          .locator(rsya)
          .getByRole('button', { name: 'Импортировать отчёт', exact: true })
          .click();
        await chooser;
      }
    }

    for (const [name, goal, productId, index, target] of [
      ['product overview', 'strategy', project.mug, 5, '#summary'],
      [
        'company Aladdin recommendations',
        'optimization',
        null,
        1,
        '#command-recommendations',
      ],
      [
        'product Aladdin recommendations',
        'direct',
        project.mug,
        5,
        '#command-recommendations',
      ],
    ]) {
      await openGoalStep({
        goal,
        productId,
        index,
        target,
        slug: 'forecasting',
      });
      const object = page.getByLabel('Объект анализа', { exact: true });
      assert.equal(
        await object.locator('option:checked').innerText(),
        productId ? 'Кружка' : 'Компания',
      );
      await record(`Gate 5 ${name}`);
    }

    for (const [name, productId, index, report] of [
      ['product comparison', project.mug, 2, 'comparison'],
      ['company journal', null, 2, 'journal'],
      ['product journal', project.mug, 3, 'journal'],
    ]) {
      const scope = productId ? 'product' : 'company';
      const target = `#report-${scope}-${report}`;
      await openGoalStep({
        goal: 'calendar',
        productId,
        index,
        target,
        slug: 'reports',
      });
      await page.locator(`${target}[open]`).waitFor();
      if (productId) await checkProductSelection(productId);
      await record(`Gate 6 ${name}`);
    }

    // Gate 1 comparison needs a confirmed phrase. The service page is a
    // different catalog continuum and should save that product selection.
    const projectApi = `/api/projects/${project.id}`;
    await call('POST', `${projectApi}/keywords/import`, {
      mode: 'add',
      entries: [{ value: 'керамика', source: 'manual', status: 'confirmed' }],
    });
    await call('POST', `${projectApi}/company-comparison/competitors`, {
      key: 'керамика',
      domain: 'workshop.example.test',
      title: 'Керамическая мастерская',
      name: 'Мастерская',
      kind: 'close',
    });
    const service = await call('POST', `${projectApi}/products`, {
      name: 'Консультация',
      primary_category_id: project.category,
      continuum: 'pure_service',
    });
    const auditCards = [
      'home',
      'catalog-hub',
      'about',
      'delivery',
      'contacts',
      'privacy',
      'data-consent',
      'cookie',
      'header',
      'footer',
      'thank-you',
      'not-found',
      'landing',
    ];
    const companyTraffic = [
      ['domain', 'company-domain'],
      ['counter', 'company-yandex-metrika-s12-title'],
      ['goal', 'company-yandex-metrika-section-3'],
      ['webmaster', 'company-webmaster'],
      ['yandex-business', 'company-yandex-business'],
      ['yandex-direct', 'company-yandex-direct'],
      ['vk', 'group-vk'],
      ['telegram-ads', 'company-telegram-ads'],
      ['meta-ads', 'company-meta-ads'],
      ['ga4', 'company-ga4'],
      ['gsc', 'company-gsc'],
      ['google-ads', 'company-google-ads'],
      ['leads', 'company-leads'],
      ['safety', 'company-safety'],
    ];
    for (const [step, target, productId = null] of [
      ['analytics:company-comparison', '#analytics-company-comparison'],
      ['analytics:target-audience', '#gate1-target-audience'],
      ...auditCards.map((card) => [
        `analytics:site-audit:${card}`,
        `#site-audit-${card}`,
      ]),
      ['analytics:product-card', '#product-card-block', project.vase],
      ['analytics:service-page', '#service-page-block', service.id],
      ...companyTraffic.map(([unit, anchor]) => [
        `traffic-readiness:company-${unit}`,
        `#g2-${anchor}`,
      ]),
      ...['product-yandex-webmaster', 'product-yandex-direct'].map((unit) => [
        `traffic-readiness:${unit}`,
        `#g2-${unit}`,
        project.vase,
      ]),
    ]) {
      await openQuickStep(step, target, productId);
      if (productId) await checkProductSelection(productId);
      await record(`Destination ${step}`);
    }

    await call(
      'POST',
      `${projectApi}/site-audit/product-pages/${project.vase}`,
    );
    await openQuickStep(
      'analytics:product-card:hero',
      '#product-card-block',
      project.vase,
    );
    await checkProductSelection(project.vase);
    await record('Gate 1 product card section');

    await openGoalStep({
      goal: 'seo',
      productId: null,
      index: 0,
      target: '#site-audit-blog',
      slug: 'analytics',
    });
    await page.locator('#site-audit-blog[open]').waitFor();
    await record('Gate 1 blog from the SEO route');

    const disclosures = await page.evaluate(() =>
      Object.fromEntries(
        Object.keys(localStorage)
          .filter((k) => /^guru:disclosure:.*\/sidebar\//.test(k))
          .sort()
          .map((k) => [k, localStorage.getItem(k)]),
      ),
    );
    behavior[key] = JSON.parse(
      JSON.stringify({ steps, withoutGate, selected, disclosures, errors })
        .replaceAll(project.id, '<project>')
        .replaceAll(project.vase, '<vase>')
        .replaceAll(project.mug, '<mug>')
        .replaceAll(service.id, '<service>'),
    );
  } catch (error) {
    const page = browser.contexts()[0]?.pages()[0];
    const tree = await page?.locator('aside').ariaSnapshot();
    throw new Error(`${key} at ${page?.url()}\n${tree}`, { cause: error });
  } finally {
    await browser.close();
  }
}

const queue = [];
if (!only || only === 'behavior')
  queue.push(
    // A failed journey does not hide the results of the pairs.
    () => runBehavior('react').catch((error) => failures.push(error)),
    () => runBehavior('rust').catch((error) => failures.push(error)),
  );
for (const theme of ['light', 'dark'])
  // The panel scrolls inside itself (the full height on the desktop, half of it
  // on a phone); these heights show all of it in one capture.
  for (const viewport of [
    { width: 1440, height: 2000 },
    { width: 390, height: 4000 },
  ])
    if (scenarios.length)
      queue.push(async () => {
        const browser = await launch();
        browserVersion = browser.version();
        try {
          for (const scenario of scenarios)
            await capture(browser, theme, viewport, scenario);
        } finally {
          await browser.close();
        }
      });
try {
  await Promise.all(
    Array.from({ length: jobs }, async () => {
      for (let job = queue.shift(); job; job = queue.shift()) await job();
    }),
  );
  results.sort((a, b) => a.name.localeCompare(b.name));
  const failed = results.filter((result) => !result.exact);
  await writeFile(
    join(output, 'manifest.json'),
    `${JSON.stringify(
      {
        generatedAt: new Date().toISOString(),
        browser: browserVersion,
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
  if (failures.length) throw new AggregateError(failures, 'Journey failed');
  if (behavior.react) {
    assert.deepEqual(behavior.react.errors, []);
    assert.equal(behavior.react.withoutGate, true);
    assert.deepEqual(behavior.rust, behavior.react);
    console.log(`BEHAVIOR identical, ${behavior.react.steps.length} steps`);
  }
} finally {
  await client.dispose();
}
