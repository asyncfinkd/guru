// Paired React/Rust verification of the project passport (X01b): company,
// assortment, Yandex sources and project metrics. Production React preview vs
// optimized Trunk build against one disposable API whose Yandex is the loopback
// stub. Exact decoded RGBA comparison; no masks or tolerance.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';

import {
  FIXED_VISUAL_TIME,
  capturePair,
  localVisualOrigin,
  settleVisualPage,
  trackApi,
} from './visual-browser.mjs';
import { yandexSeeder } from './rust-yandex-seed.mjs';
import {
  MANAGED_LOGIN,
  REPORTS_SITE,
  SETUP_SITE,
  startYandexStub,
} from './rust-yandex-stub.mjs';

assert(process.env.GURU_PASSPORT_OUTPUT, 'Set GURU_PASSPORT_OUTPUT');
const output = process.env.GURU_PASSPORT_OUTPUT;
const local = (name, fallback) =>
  localVisualOrigin(process.env[name] ?? fallback);
// The API must have been started with YANDEX_API_BASE at the stub's port.
const api = local('GURU_PASSPORT_API_ORIGIN', 'http://127.0.0.1:5356');
const stubOrigin = local('YANDEX_API_BASE', 'http://127.0.0.1:5357');
const origins = {
  react: local('GURU_PASSPORT_REACT_ORIGIN', 'http://127.0.0.1:5358'),
  rust: local('GURU_PASSPORT_RUST_ORIGIN', 'http://127.0.0.1:5359'),
};
const jobs = Number(process.env.GURU_PASSPORT_JOBS ?? 4);
assert(Number.isInteger(jobs) && jobs > 0, 'Invalid GURU_PASSPORT_JOBS');
// A scenario name, or «behavior» for the journey alone.
const only = process.env.GURU_PASSPORT_SCENARIO;
await mkdir(output, { recursive: true });
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');

// ---- Disposable fixture through the real API and its real worker. ----
const stub = await startYandexStub(Number(stubOrigin.port));
const seeder = await yandexSeeder(api, 'passport-pair');
const call = seeder.api;
/** The Moscow date `offset` days from today. */
const day = (offset) =>
  new Date(Date.now() + (offset * 24 + 3) * 3_600_000)
    .toISOString()
    .slice(0, 10);

async function catalogProject(name, site) {
  const id = await seeder.project(name, site);
  const root = `/projects/${id}`;
  const category = (name) => call('POST', `${root}/categories`, { name });
  const coffee = await category('Кофе');
  const tea = await category('Чай');
  const product = (body) => call('POST', `${root}/products`, body);
  const blend = await product({
    name: 'Эфиопия 250 г',
    continuum: 'pure_product',
    description: 'Зерно светлой обжарки.\nСладкая чашка.',
    primary_category_id: coffee.id,
    additional_category_ids: [tea.id],
  });
  const course = await product({
    name: 'Курс бариста',
    additional_category_ids: [],
  });
  return {
    id,
    coffee: coffee.id,
    tea: tea.id,
    blend: blend.id,
    course: course.id,
  };
}
const { id: emptyId } = await call('POST', '/projects', { name: 'Новый' });
const empty = { id: emptyId };
const [setup, reports] = await Promise.all([
  catalogProject('Кофейня', SETUP_SITE),
  catalogProject('Отчёты', REPORTS_SITE),
]);
await call(
  'PUT',
  `/projects/${setup.id}/profile`,
  {
    niche: 'Кофе и чай',
    website: SETUP_SITE,
    geography: 'Москва',
    description: 'Обжариваем кофе.\nПродаём чай.',
    timezone: 'Europe/Moscow',
  },
  1,
);
for (const source of ['webmaster', 'metrika', 'direct'])
  await seeder.authorize(setup.id, source);
await seeder.discover(setup.id, 'webmaster');
for (const source of ['metrika', 'direct']) {
  await seeder.authorize(reports.id, source);
  await seeder.discover(reports.id, source);
}
await call('PUT', `/projects/${reports.id}/passport-metrics/period`, {
  scope: '',
  key: 'change',
  value: day(-5),
});
await seeder.importDirect(reports.id);
for (const source of ['metrika', 'direct'])
  await call('POST', `/projects/${reports.id}/passport-metrics/fetch`, {
    source,
  });
for (const project of [setup, reports])
  await seeder.until(
    `/projects/${project.id}/passport-metrics`,
    ({ fetching }) => !fetching,
  );

const loginTo = async (context, origin) => {
  const { email, password } = seeder;
  const response = await context.request.post(
    new URL('/api/auth/login', origin).href,
    { data: { email, password } },
  );
  assert(response.ok(), await response.text());
};
const passport = (project) => `/projects/${project.id}/passport`;

// ---- Changed answers of the real API, the same for both sides. ----
const READS = {
  project: /\/api\/projects\/[^/]+$/,
  profile: /\/profile$/,
  catalog: /\/catalog$/,
  metrics: /\/passport-metrics$/,
  sources: /\/yandex$/,
  import: /\/yandex\/direct\/import$/,
  summary: /\/webmaster\/summary$/,
};
const on = (page, pattern, method, handler) =>
  page.route(
    (url) => pattern.test(url.pathname),
    (route) =>
      route.request().method() === method ? handler(route) : route.fallback(),
  );
const closing = new WeakSet();
const patched = (page, read, change) =>
  on(page, READS[read], 'GET', async (route) => {
    try {
      const response = await route.fetch();
      const json = await response.json();
      change(json);
      await route.fulfill({ response, json });
    } catch (error) {
      // A polled read may still be running when the captured page closes.
      if (!page.isClosed() && !closing.has(page)) throw error;
    }
  });
const problem = (status, code, message, details) => ({
  status,
  json: { error: { code, message, details } },
});
const refused = (page, pattern, method, answer) =>
  on(page, pattern, method, (route) => route.fulfill(answer));
const held = (page, pattern, method) => on(page, pattern, method, () => {});
const source = (data, name) =>
  data.sources.find((view) => view.source === name);

// ---- Page helpers. ----
const main = (page) => page.locator('main');
const card = (page, name) => page.locator(`#passport-source-${name}`);
const button = (root, name) => root.getByRole('button', { name, exact: true });
const summary = (page, text) =>
  main(page).locator('summary').filter({ hasText: text });
/** Opens every closed disclosure that shows, the nested ones too. */
async function openEverything(page) {
  const closed = main(page).locator('details:not([open]) > summary:visible');
  while (await closed.count()) await closed.first().click();
}
const panels = (kind) =>
  async function (page) {
    for (const name of ['webmaster', 'metrika', 'wordstat', 'direct'])
      await button(
        card(page, name),
        kind === 'guide' ? 'Как предоставить доступ' : 'Подробности',
      ).click();
  };
const metricsTitle = (page) =>
  main(page).getByRole('heading', { name: 'Показатели проекта' });

const trees = {};
const scene = (
  name,
  project,
  { change = {}, setup: prepare, act, ready = metricsTitle, pending } = {},
) => ({
  name,
  async action(side, { page, context }, theme) {
    await loginTo(context, origins[side]);
    for (const [read, patch] of Object.entries(change))
      await patched(page, read, patch);
    await prepare?.(page);
    const wait = { waitForNetworkIdle: !pending };
    await page.goto(new URL(passport(project), origins[side]).href);
    await ready(page).first().waitFor({ timeout: 60000 });
    await page
      .locator('aside')
      .getByText(/прогресс \d+%/)
      .first()
      .waitFor({ state: 'attached' });
    await settleVisualPage(page, wait);
    await act?.(page);
    await settleVisualPage(page, wait);
    await page.mouse.move(0, 0);
    await page.evaluate(() => window.scrollTo(0, 0));
    trees[`${theme}-${page.viewportSize().width}-${name}-${side}`] =
      await main(page).ariaSnapshot();
    return { ...wait, cleanup: () => closing.add(page) };
  },
});

const allSources = (change) => (data) => data.sources.forEach(change);
const importJob = (change) => ({
  import: (data) => change(data.job, data),
});
const importScene = (name, change, options) =>
  scene(`import-${name}`, reports, { change: importJob(change), ...options });
const report = (kind, status, more) => ({
  kind,
  status,
  campaign_id: '7101',
  placement: 'yandex_search',
  goal_id: null,
  from: '2026-12-05',
  to: '2026-12-18',
  reason: null,
  http_status: null,
  retained: false,
  ...more,
});
const eachScope = (change) => (data) =>
  [data.company, ...data.scopes].forEach(change);

const scenarios = [
  scene('empty', empty),
  scene('filled', setup),
  scene('company-error', setup, {
    async act(page) {
      await page.getByLabel('Сайт', { exact: true }).fill('не адрес');
      await page.keyboard.press('Tab');
    },
  }),
  scene('company-refused', setup, {
    setup: (page) =>
      refused(page, READS.profile, 'PUT', problem(500, 'internal', 'Сбой.')),
    async act(page) {
      await main(page).locator('textarea').nth(1).fill('Другая ниша');
      await page.keyboard.press('Tab');
    },
  }),
  scene('company-conflict', setup, {
    setup: (page) =>
      refused(
        page,
        READS.profile,
        'PUT',
        problem(409, 'version_conflict', 'Данные изменились.'),
      ),
    async act(page) {
      await main(page).locator('textarea').nth(1).fill('Другая ниша');
      await page.keyboard.press('Tab');
      await main(page).getByRole('alert').waitFor();
    },
  }),
  scene('create-category', empty, {
    async act(page) {
      await button(main(page), 'Добавить категорию').click();
      await button(main(page), 'Отмена').waitFor();
    },
  }),
  scene('create-product-error', setup, {
    async act(page) {
      await button(main(page), 'Добавить продукт/услугу').click();
      await main(page).locator('form button[type=submit]').first().click();
    },
  }),
  scene('assortment-open', setup, {
    async act(page) {
      for (const text of ['Кофе', 'Чай', 'Без категории'])
        await summary(page, text).first().click();
      await summary(page, 'Эфиопия 250 г').first().click();
      for (const edit of await button(main(page), 'Редактировать').all())
        if (await edit.isVisible()) await edit.click();
      await summary(page, /^Категории/)
        .first()
        .click();
    },
  }),
  scene('guides', setup, { act: panels('guide') }),
  scene('details', setup, { act: panels('details') }),
  scene('reports-guides', reports, { act: panels('guide') }),
  scene('reports-details', reports, { act: panels('details') }),
  scene('sources-not-configured', setup, {
    change: {
      sources: allSources((view) =>
        Object.assign(view, {
          state: 'not_configured',
          account: null,
          resource: null,
          checked_at: null,
        }),
      ),
    },
    act: panels('details'),
  }),
  scene('sources-reauthorize', reports, {
    change: {
      sources: allSources((view) =>
        Object.assign(view, {
          state: view.source === 'wordstat' ? view.state : 'reauthorize',
          note: 'denied',
          error: null,
        }),
      ),
    },
    act: panels('guide'),
  }),
  scene('sources-denied', setup, {
    change: {
      sources(data) {
        Object.assign(source(data, 'webmaster'), {
          state: 'authorized',
          note: 'denied',
          error: 'host_not_found',
          access: 'forbidden',
        });
        Object.assign(source(data, 'metrika'), {
          note: 'denied',
          error: 'permission_missing',
          metrika_read_scope: true,
        });
        Object.assign(source(data, 'direct'), {
          note: 'denied',
          error: 'never_seen_code',
          account: {
            id: '1',
            login: 'agency',
            role: 'AGENCY',
            representative: '',
          },
        });
      },
    },
    act: panels('details'),
  }),
  scene('direct-roles', reports, {
    change: {
      sources: (data) =>
        Object.assign(source(data, 'direct').resource, {
          unverified_campaign_count: 3,
        }),
    },
    async act(page) {
      await button(card(page, 'direct'), 'Подробности').click();
      await button(card(page, 'metrika'), 'Подробности').click();
    },
  }),
  scene('source-choice', setup, {
    setup: (page) =>
      on(page, /\/yandex\/metrika\/discover$/, 'POST', async (route) => {
        const view = {
          source: 'metrika',
          state: 'authorized',
          account: null,
          resource: null,
          access: null,
          checked_at: null,
          error: null,
          note: 'not_checked',
          advertiser: '',
          metrika_read_scope: true,
        };
        const option = (id, name) => ({
          id,
          name,
          owner: 'synthetic-owner',
          site: 'setup.example.test',
          client_login: '',
          campaigns: [],
          unverified_campaign_count: 0,
        });
        await route.fulfill({
          json: {
            view,
            error: null,
            options: [option('2001', 'Setup main'), option('2002', '')],
          },
        });
      }),
    async act(page) {
      await button(card(page, 'metrika'), 'Подключить').click();
      const choice = page.locator('#passport-metrika-choice');
      await choice.waitFor();
      await choice.selectOption('2002');
    },
  }),
  scene('source-busy', setup, {
    pending: true,
    setup: (page) => held(page, /\/yandex\/webmaster\/check$/, 'POST'),
    async act(page) {
      await button(card(page, 'webmaster'), 'Подробности').click();
      await button(card(page, 'webmaster'), 'Проверить права').click();
      await button(card(page, 'webmaster'), 'Проверяем…').first().waitFor();
    },
  }),
  scene('wordstat', setup, {
    act: (page) => button(card(page, 'wordstat'), 'Подключить').click(),
  }),
  scene('summary-error', setup, {
    setup: (page) =>
      refused(page, READS.summary, 'GET', problem(502, 'x', 'Сбой.')),
  }),
  scene('summary-loading', setup, {
    pending: true,
    setup: (page) => held(page, READS.summary, 'GET'),
  }),
  importScene(
    'running',
    (job) =>
      Object.assign(job, { status: 'running', imports: [], auxiliary: null }),
    { pending: true },
  ),
  importScene(
    'waiting',
    (job) =>
      Object.assign(job, {
        status: 'queued',
        note: 'report_pending',
        auxiliary: [
          report('gallery', 'pending'),
          report('goal', 'not_applicable', { reason: 'search_only' }),
        ],
      }),
    { pending: true },
  ),
  importScene('failed', (job) =>
    Object.assign(job, {
      status: 'failed',
      error: 'api_unavailable',
      exhausted: true,
      main_reports_ready: false,
    }),
  ),
  importScene('partial', (job) =>
    Object.assign(job, {
      note: 'partial_auxiliary',
      main_reports_ready: true,
      window: {
        from: '2026-12-07',
        to: '2026-12-11',
        requested_to: '2026-12-13',
      },
      auxiliary: [
        report('gallery', 'received'),
        report('goal', 'incomplete', {
          goal_id: '501',
          reason: 'missing_goal_row',
          retained: true,
        }),
        report('goal', 'unavailable', {
          campaign_id: '7302',
          goal_id: '502',
          reason: 'invalid_goal_report',
        }),
        report('goal', 'unavailable', {
          campaign_id: '7303',
          goal_id: '503',
          reason: 'goal_scope_unconfirmed',
        }),
      ],
    }),
  ),
  scene('metrics-open', reports, { act: openEverything }),
  scene('metrics-states', reports, {
    change: {
      metrics: eachScope((scope) => {
        scope.settings.duration = 'custom';
        scope.shifted = true;
        scope.status = 'final';
        scope.goal_evidence = 'Цель «Заказ» подтверждена.';
        scope.source_coverage = [
          {
            provider: 'metrika',
            baseline_days: 4,
            current_days: 3,
            last_success_at: '2026-12-21T10:05:00Z',
          },
          {
            provider: 'webmaster',
            baseline_days: 0,
            current_days: 0,
            last_success_at: null,
          },
        ];
        const kinds = ['money', 'pct', 'position', 'duration', 'count'];
        const why = [
          ['fetch_failed', 'rate_limit'],
          ['notice', 'no_statistics'],
          ['shared_url', null],
          ['fetching', null],
        ];
        scope.rows.forEach((row, i) => {
          const fact = (value, partial) => ({
            value,
            partial,
            currency: ['RUB', 'USD', ''][i % 3],
            period: { start: '2026-12-01', end: '2026-12-04' },
            provider: 'direct',
            received_at: '2026-12-21T10:05:00Z',
          });
          row.kind = kinds[i % 5];
          if (i % 3 === 2) {
            const [phase, code] = why[i % 4];
            Object.assign(row, { left: null, right: null, change: null });
            Object.assign(row, { phase, code, why: phase });
            row.right_missing = i % 2 === 0;
            return;
          }
          const trend = ['rise', 'fall', 'same'][i % 3];
          Object.assign(row, {
            left: fact(1234.567, i % 2 === 0),
            right: fact(987654.3, false),
            phase: null,
            why: null,
            compare_why: i % 2 ? 'volume' : null,
            change: {
              n: 4,
              change: [12.345, -6.5, 0][i % 3],
              relative: [10.25, -33.333, 0][i % 3],
              headline: ['percent', 'not_calculated', 'unchanged'][i % 3],
              trend,
              tone: ['good', 'bad', 'neutral'][i % 3],
            },
          });
        });
      }),
    },
    act: openEverything,
  }),
  scene('metrics-refused', reports, {
    setup: (page) =>
      refused(
        page,
        /\/passport-metrics\/period$/,
        'PUT',
        problem(422, 'validation_failed', 'Дата не подходит.', {
          field: 'value',
        }),
      ),
    act: (page) => button(main(page), '7 дн.').first().click(),
  }),
  scene('loading', setup, {
    pending: true,
    ready: (page) => main(page).getByRole('link'),
    setup: async (page) => {
      for (const read of ['profile', 'catalog', 'metrics', 'sources'])
        await held(page, READS[read], 'GET');
    },
  }),
  scene('refused', setup, {
    ready: (page) => main(page).getByRole('alert').nth(3),
    setup: async (page) => {
      // 404 is not repeated by either client.
      const answer = problem(404, 'not_found', 'Не найдено.');
      for (const read of ['profile', 'catalog', 'metrics', 'sources'])
        await refused(page, READS[read], 'GET', answer);
    },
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
    action: (opened) => scenario.action(key, opened, theme),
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
  const shot = (key, captured) => ({
    sha256: digest(captured.bytes),
    dimensions: captured.dimensions,
    tree: tree(key),
  });
  results.push({
    name,
    exact,
    sameTree,
    react: shot('react', pair.reference),
    rust: {
      ...shot('rust', pair.candidate),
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
/**
 * The two journeys run at different minutes, and the server stamps a connection
 * with its own clock. Only a Moscow time within the last ten minutes is replaced;
 * the pairs compare the format with fixed times.
 */
function serverNow(tree) {
  return tree.replace(
    /(\d{2})\.(\d{2})\.(\d{4}), (\d{2}):(\d{2})/g,
    (text, day, month, year, hour, minute) => {
      const at = Date.parse(
        `${year}-${month}-${day}T${hour}:${minute}:00+03:00`,
      );
      const age = Date.now() - at;
      return age >= 0 && age < 600_000 ? '<server time>' : text;
    },
  );
}

const behavior = {};
const failures = [];
async function runBehavior(key) {
  const project = await catalogProject('Кофейня', SETUP_SITE);
  const browser = await launch();
  let step = 'start';
  try {
    const context = await browser.newContext({
      viewport: { width: 1440, height: 900 },
      locale: 'ru-RU',
      timezoneId: 'Europe/Moscow',
      reducedMotion: 'reduce',
    });
    await context.grantPermissions(['clipboard-read', 'clipboard-write'], {
      origin: origins[key].origin,
    });
    await loginTo(context, origins[key]);
    const page = await context.newPage();
    // Queries never become stale, so a slow machine sends no extra requests.
    await page.clock.setFixedTime(new Date(FIXED_VISUAL_TIME));
    // Playwright's timer ids start at 1e12. Rust keeps an id as i32, so clearing
    // one would miss and a poll would never stop; a browser's own ids are small.
    await page.addInitScript(() => {
      const base = 1e12;
      for (const kind of ['Timeout', 'Interval']) {
        const set = window[`set${kind}`].bind(window);
        const clear = window[`clear${kind}`].bind(window);
        window[`set${kind}`] = (...args) => set(...args) - base;
        window[`clear${kind}`] = (id) =>
          clear(typeof id === 'number' ? id + base : id);
      }
      const probe = setTimeout(() => {}, 0);
      if (probe < 0 || probe > 1e9) throw new Error(`timer id ${probe}`);
      clearTimeout(probe);
    });
    const errors = [];
    const requests = [];
    const dialogs = [];
    let accept = false;
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('dialog', (dialog) => {
      dialogs.push(dialog.message());
      return accept ? dialog.accept() : dialog.dismiss();
    });
    const quiet = trackApi(page, (req, url) => {
      if (req.method() === 'GET') return;
      const version = req.headers()['if-match'];
      // The API reads an absent key and null alike; the key order is free.
      const body = Object.entries(req.postDataJSON() ?? {})
        .filter(([, value]) => value !== null)
        .sort(([a], [b]) => a.localeCompare(b));
      requests.push(
        [req.method(), url.pathname, version, JSON.stringify(body)]
          .filter(Boolean)
          .join(' '),
      );
    });
    // Yandex itself: the page only shows that the browser went there.
    const authorizations = [];
    await page.route(
      (url) => url.origin === stubOrigin.origin,
      (route) => {
        authorizations.push(new URL(route.request().url()));
        return route.fulfill({ contentType: 'text/html', body: 'Yandex' });
      },
    );
    const steps = [];
    const focus = () =>
      page.evaluate(() => {
        const e = document.activeElement;
        const label = e?.id && document.querySelector(`label[for="${e.id}"]`);
        return {
          tag: e?.tagName,
          label: label ? label.textContent : undefined,
          text: ['BUTTON', 'SUMMARY', 'A'].includes(e?.tagName)
            ? e.textContent
            : undefined,
        };
      });
    /** Records what the user sees, what was sent and where the focus is. */
    async function record(name) {
      await quiet();
      steps.push({
        name,
        path: await page.evaluate(
          () => location.pathname + location.search + location.hash,
        ),
        focus: await focus(),
        requests: requests.splice(0),
        dialogs: dialogs.splice(0),
        tree: serverNow(await main(page).ariaSnapshot()),
      });
      step = `after «${name}»`;
    }
    const go = async (path) => {
      await page.goto(new URL(path, origins[key]).href);
      await metricsTitle(page).waitFor({ timeout: 60000 });
      await quiet();
    };
    const root = `/projects/${project.id}`;
    const status = (text) =>
      main(page)
        .locator('[role=status]')
        .filter({ hasText: text })
        .first()
        .waitFor({ timeout: 60000 });

    /** Holds a write until `act` has run: what a slow answer does to a field. */
    const during = async (pattern, send, act) => {
      let release;
      const gate = new Promise((resolve) => (release = resolve));
      const hold = async (route) => {
        if (route.request().method() !== 'GET') await gate;
        await route.fallback();
      };
      const matches = (url) => pattern.test(url.pathname);
      await page.route(matches, hold);
      const sent = page.waitForRequest(
        (req) => matches(new URL(req.url())) && req.method() !== 'GET',
      );
      await send();
      await sent;
      await act();
      release();
      await quiet();
      await page.unroute(matches, hold);
    };

    // From the sidebar.
    await page.goto(new URL(`${root}/gates/unknown`, origins[key]).href);
    await main(page)
      .getByText('Страница не найдена.', { exact: true })
      .waitFor({ timeout: 60000 });
    await page
      .locator('aside')
      .getByRole('link', { name: /Паспорт/ })
      .click();
    await metricsTitle(page).waitFor({ timeout: 60000 });
    await record('opened from the sidebar');

    // Company: each field on blur, one request after another.
    const field = (n) => main(page).locator('textarea').nth(n);
    await field(0).fill('Кофейня №1');
    await page.keyboard.press('Tab');
    await record('name');
    const website = field(2);
    await field(1).fill('Обжарка кофе');
    await page.keyboard.press('Tab');
    await website.fill('не адрес');
    await page.keyboard.press('Tab');
    await record('niche, then a refused website');
    await website.fill(SETUP_SITE);
    await page.keyboard.press('Tab');
    await record('website corrected');
    const profile = await call('GET', `${root}/profile`);
    await call(
      'PUT',
      `${root}/profile`,
      { ...profile, geography: 'Казань' },
      profile.version,
    );
    await field(1).fill('Потерянная правка');
    await page.keyboard.press('Tab');
    await main(page).getByRole('alert').waitFor({ timeout: 60000 });
    await record('company conflict');
    await field(1).fill('Кофе в зёрнах');
    await record('the conflict is hidden by an edit');
    await page.keyboard.press('Tab');
    await record('saved after the conflict');

    // A conflict replaces the form, also the field that is being edited.
    const latest = await call('GET', `${root}/profile`);
    await call(
      'PUT',
      `${root}/profile`,
      { ...latest, geography: 'Тула' },
      latest.version,
    );
    await field(1).fill('Ещё одна правка');
    await during(
      READS.profile,
      () => page.keyboard.press('Tab'),
      () => field(3).fill('Недописанный гор'),
    );
    await record('a conflict during typing');

    // Assortment.
    const actions = main(page).locator('button[aria-expanded]');
    await actions.nth(0).click();
    await record('category form takes the focus');
    await page.keyboard.press('Enter');
    await record('empty category name');
    await page.keyboard.type('Какао');
    await page.keyboard.press('Enter');
    await main(page).locator('form').waitFor({ state: 'detached' });
    await record('category created');
    await actions.nth(1).click();
    await page.keyboard.type('Какао 1 кг');
    const selects = main(page).locator('form select');
    await selects.nth(0).selectOption('hybrid');
    await selects.nth(1).selectOption({ label: 'Какао' });
    await actions.nth(0).click();
    await actions.nth(1).click();
    await record('another form starts empty');
    await page.keyboard.type('Какао 1 кг');
    await selects.nth(0).selectOption('hybrid');
    await selects.nth(1).selectOption({ label: 'Какао' });
    await main(page).locator('form button[type=submit]').first().click();
    await main(page).locator('form').waitFor({ state: 'detached' });
    await record('product created');

    const group = (text) =>
      main(page)
        .locator('details.group')
        .filter({ has: page.locator('summary > strong', { hasText: text }) });
    await group('Чай').locator('> summary').click();
    await button(group('Чай'), 'Редактировать').click();
    const teaName = group('Чай').locator('textarea').first();
    await teaName.fill('Чай листовой');
    await page.keyboard.press('Tab');
    await record('category renamed');
    const { categories } = await call('GET', `${root}/catalog`);
    const tea = categories.find((category) => category.id === project.tea);
    await call(
      'PATCH',
      `${root}/categories/${tea.id}`,
      { name: 'Чай и травы' },
      tea.version,
    );
    await teaName.fill('Чай 2');
    await page.keyboard.press('Tab');
    await main(page).getByRole('alert').waitFor({ timeout: 60000 });
    await record('category conflict');
    await button(group('Чай'), 'Закрыть').click();
    await record('category editor closed');

    // The link under an additional category opens the product and its parents.
    await group('Чай').getByRole('button', { name: /↗$/ }).click();
    const blend = page.locator(`#passport-product-${project.blend}`);
    await record('product opened by its link');
    await button(blend, 'Редактировать').click();
    await blend.locator('textarea').nth(0).fill('Эфиопия 1 кг');
    await page.keyboard.press('Tab');
    await blend.locator('select').selectOption('service_with_product');
    await blend.locator('textarea').nth(1).fill('');
    await page.keyboard.press('Tab');
    await record('product fields saved in order');
    await blend.locator('summary', { hasText: 'Категории' }).click();
    await blend.locator('input[type=checkbox]').nth(2).click();
    await record('membership added');
    // The product moves to another category while its name is being edited.
    await during(
      /\/products\/[^/]+$/,
      () => blend.locator('input[type=checkbox]').nth(0).click(),
      () => blend.locator('textarea').nth(0).fill('Недописанное наз'),
    );
    await record('primary category removed');
    // The product now has its full entry under another category.
    await button(group('Кофе'), 'Удалить').first().click();
    await record('delete dismissed');
    accept = true;
    await button(group('Кофе'), 'Удалить').first().click();
    await record('category deleted');
    await group('Без категории').locator('> summary').click();
    const course = page.locator(`#passport-product-${project.course}`);
    await course.locator('> summary').click();
    await button(course, 'Удалить').click();
    await record('product deleted');

    // Metrics before any provider: its worker would change the rows meanwhile.
    // A date on blur, lengths, own days, the automatic dates.
    const dates = main(page).locator('input[type=date]');
    await dates.first().fill('2026-12-10');
    await record('a typed date is not saved yet');
    await dates.first().blur();
    await record('change date saved');
    // A click that ends the editing: the lengths are disabled while the date is
    // being saved, so a person's click does nothing.
    const period = /\/passport-metrics\/period$/;
    await dates.first().fill('2026-12-11');
    const lengths = button(main(page), '14 дн.').first();
    const { x, y, width, height } = await lengths.boundingBox();
    await page.mouse.move(x + width / 2, y + height / 2);
    await during(
      period,
      () => page.mouse.down(),
      async () => {
        await page.waitForTimeout(100);
        await page.mouse.up();
      },
    );
    await record('a click during the save');
    // The saved date replaces the input, also while the next one is typed.
    await dates.first().fill('2026-12-09');
    await during(
      period,
      () => dates.first().blur(),
      () => dates.first().fill('0002-12-08'),
    );
    await record('a date typed during the save');
    await dates.first().fill('2026-12-11');
    await dates.first().blur();
    await record('date corrected');
    await button(main(page), '14 дн.').first().click();
    await record('14 days');
    await button(main(page), 'Своя').first().click();
    const days = main(page).locator('input[type=number]').first();
    await days.waitFor();
    await days.fill('900');
    await page.keyboard.press('Tab');
    await record('too many days');
    await days.fill('9');
    await page.keyboard.press('Tab');
    await record('nine days');
    await summary(page, 'Уточнить периоды').first().click();
    await dates.nth(2).fill('2026-12-13');
    await dates.nth(2).blur();
    await record('shifted start');
    await button(main(page), 'Восстановить автоматические даты')
      .first()
      .click();
    await record('automatic dates');
    const metricGroup = main(page)
      .locator('details')
      .filter({ has: page.locator('summary > strong') })
      .last();
    await metricGroup.locator('> summary').click();
    const scopeLink = main(page).locator('button.self-start:visible');
    const links = await scopeLink.count();
    if (links) await scopeLink.first().click();
    await record('metrics group');

    // Yandex: authorization, the return, a choice of two counters.
    const metrika = card(page, 'metrika');
    const connect = async (name, path) => {
      await button(card(page, name), 'Подключить').click();
      await page.waitForURL(`${stubOrigin.origin}/**`);
      const url = authorizations.at(-1);
      const state = url.searchParams.get('state');
      for (const secret of ['state', 'code_challenge'])
        url.searchParams.set(secret, 'random');
      const answer = await context.request.get(
        new URL(path(state), origins[key]).href,
        { maxRedirects: 0 },
      );
      const back = new URL(answer.headers().location);
      steps.push({
        name: `${name} authorization`,
        url: url.href,
        requests: requests.splice(0),
        back: back.pathname + back.search,
      });
      await page.goto(new URL(back.pathname + back.search, origins[key]).href);
      await metricsTitle(page).waitFor({ timeout: 60000 });
    };
    const granted = (state) =>
      `/api/integrations/yandex/callback?state=${state}&code=synthetic`;
    const denied = (state) =>
      `/api/integrations/yandex/callback?state=${state}&error=access_denied`;
    await connect('metrika', denied);
    await record('metrika denied');
    await connect('metrika', granted);
    const choice = page.locator('#passport-metrika-choice');
    await choice.waitFor({ timeout: 60000 });
    await record('metrika returned with two counters');
    await button(metrika, 'Подключить').click();
    await record('connect without a choice focuses the list');
    await choice.selectOption('2001');
    await button(metrika, 'Подключить').click();
    await status('Подключение подтверждено.');
    await record('counter bound');
    await button(metrika, 'Проверить права').click();
    await record('rights checked');
    // The worker reads the statistics; the page polls until they are in.
    const updated = async (name) => {
      const root = card(page, name);
      await button(root, 'Обновить').click();
      await quiet();
      await seeder.until(
        `/projects/${project.id}/passport-metrics`,
        (data) => !data.fetching,
      );
      await seeder.until(
        `/projects/${project.id}/yandex/direct/import`,
        ({ job }) => !['queued', 'running'].includes(job?.status),
      );
      // One more poll of each kind reads the final state.
      await page.waitForTimeout(3500);
      await button(root, 'Обновить').waitFor({ timeout: 60000 });
      await main(page)
        .getByText('Получение данных')
        .first()
        .waitFor({ state: 'detached', timeout: 60000 });
      await record(`${name} updated`);
    };
    await updated('metrika');
    await button(metrika, 'Как предоставить доступ').click();
    await button(metrika, 'Скопировать логин').click();
    await status('Логин скопирован.');
    await record('login copied');
    const copied = await page.evaluate(() => navigator.clipboard.readText());
    await button(card(page, 'wordstat'), 'Подключить').click();
    await record('wordstat explains the setup');

    // Direct: another advertiser's campaigns, then the import by the worker.
    const direct = card(page, 'direct');
    await connect('direct', granted);
    await direct.locator('form').waitFor({ timeout: 60000 });
    await record('direct returned without campaigns');
    await direct.locator('input').fill(` ${MANAGED_LOGIN} `);
    await page.keyboard.press('Enter');
    await status('Подключение подтверждено.');
    await record('advertiser found');
    await updated('direct');
    await button(direct, 'Отключить').click();
    await status('Подключение удалено.');
    await record('direct disconnected');

    await page.reload();
    await metricsTitle(page).waitFor({ timeout: 60000 });
    await record('remembered after reload');

    // Links into the page: the card from Gate 4 and the navigator's steps.
    await go(`${root}/passport#passport-source-direct`);
    await page.waitForTimeout(1200);
    const cardTop = await direct.evaluate((node) =>
      Math.round(node.getBoundingClientRect().top),
    );
    // The first steps are finished, so that both passport steps can be opened.
    await on(page, /\/navigator$/, 'GET', async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      for (const goal of json.directions.flatMap(({ goals }) => goals))
        if (goal.company?.steps.length > 3) {
          for (const done of goal.company.steps.slice(0, 3))
            Object.assign(done, { state: 'done', status: 'ready' });
          goal.company.current = 3;
        }
      await route.fulfill({ response, json });
    });
    for (const [name, level, productId, viewed] of [
      ['navigator metrics', 'company', null, 3],
      ['navigator product', 'product', project.blend, 0],
    ]) {
      const route = ['business', level, productId].filter(Boolean).join(':');
      await page.evaluate(
        ([key, value]) => localStorage.setItem(key, value),
        [
          `guru.navigator.v1:${project.id}`,
          JSON.stringify({
            view: 'route',
            form: { direction: null, goal: null, level: null, productId: null },
            active: { goal: 'business', level, productId },
            viewed: { [route]: viewed },
            quick: {},
            quickProductId: null,
          }),
        ],
      );
      await page.goto(new URL(`${root}/gates/unknown`, origins[key]).href);
      await page
        .locator('aside button.text-sm.font-semibold')
        .click({ timeout: 60000 });
      await page.waitForURL(`**${root}/passport`);
      await metricsTitle(page).waitFor({ timeout: 60000 });
      await page.waitForTimeout(1200);
      await record(name);
    }
    await main(page)
      .getByRole('link', { name: /Gate 0/ })
      .click();
    await page.waitForURL(`**${root}/gates/starting-point`);

    const disclosures = await page.evaluate(() =>
      Object.fromEntries(
        Object.keys(localStorage)
          .filter((k) => k.startsWith('guru:disclosure:'))
          .sort()
          .map((k) => [decodeURIComponent(k), localStorage.getItem(k)]),
      ),
    );
    let text = JSON.stringify({
      steps,
      copied,
      links,
      cardTop,
      disclosures,
      errors,
    });
    const known = Object.entries(project);
    const { products, categories: own } = await call('GET', `${root}/catalog`);
    for (const entry of [...products, ...own])
      if (!known.some(([, id]) => id === entry.id))
        known.push([entry.name, entry.id]);
    for (const [name, id] of known) text = text.replaceAll(id, `<${name}>`);
    behavior[key] = JSON.parse(text);
  } catch (error) {
    const page = browser.contexts()[0]?.pages()[0];
    const tree = await page
      ?.locator('main')
      .ariaSnapshot({ timeout: 2000 })
      .catch(() => '');
    throw new Error(`${key} ${step} at ${page?.url()}\n${tree}`, {
      cause: error,
    });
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
  for (const viewport of [
    { width: 1440, height: 900 },
    { width: 390, height: 844 },
  ])
    // Half of the states per browser keeps every worker busy to the end.
    for (const half of [0, 1]) {
      const own = scenarios.filter((_, i) => i % 2 === half);
      if (own.length)
        queue.push(async () => {
          const browser = await launch();
          browserVersion = browser.version();
          try {
            for (const scenario of own)
              await capture(browser, theme, viewport, scenario).catch(
                (error) => {
                  const name = `${theme}-${viewport.width}-${scenario.name}`;
                  console.log(`FAIL  ${name}`);
                  failures.push(new Error(name, { cause: error }));
                },
              );
          } finally {
            await browser.close();
          }
        });
    }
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
  if (failures.length) throw new AggregateError(failures, 'Passport failed');
  assert.deepEqual(stub.unexpected, []);
  if (behavior.react) {
    assert.deepEqual(behavior.react.errors, []);
    assert.deepEqual(behavior.rust, behavior.react);
    console.log(`BEHAVIOR identical, ${behavior.react.steps.length} steps`);
  }
} finally {
  await seeder.dispose();
  await stub.close();
}
