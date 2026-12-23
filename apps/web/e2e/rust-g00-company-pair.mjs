// G00a paired React/Rust verification of the Gate 0 «Компания» section against
// one isolated local API. Every capture seeds its own project with identical
// data, so server-side writes (saves, conflicts) never leak between sides.
// The company `<section>` is compared with exact decoded RGBA; the gate header
// and the product section around it belong to F05.2b and G00b.
import { chromium, request } from 'playwright';
import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import {
  comparePng,
  localVisualOrigin,
  openVisualPage,
  settleVisualPage,
} from './visual-browser.mjs';

const reactOrigin = localVisualOrigin(
  process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5402',
).origin;
const rustOrigin = localVisualOrigin(
  process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5403',
).origin;
assert(process.env.GURU_G00_OUTPUT, 'Set GURU_G00_OUTPUT.');
const dir = process.env.GURU_G00_OUTPUT;
await mkdir(dir, { recursive: true });
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');

// Partial raster re-rasterizes only invalidated tile areas, so anti-aliased
// edges near late React re-renders varied between identical React captures.
// Full raster on both sides makes the reference reproducible.
const launch = () => chromium.launch({ args: ['--disable-partial-raster'] });
const account = {
  email: `g00a-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 0',
};
const results = { account: account.email, pairs: [] };

async function api(context, origin, path, method = 'GET', data, version) {
  const response = await context.request.fetch(origin + '/api' + path, {
    method,
    data,
    headers: version === undefined ? {} : { 'If-Match': String(version) },
  });
  assert(response.ok(), `${method} ${path}: ${await response.text()}`);
  return response.status() === 204 ? null : response.json();
}

/** A fresh project; with `filled`, every migrated company block has data. */
async function seed(context, origin, { filled, offer }) {
  const project = await api(context, origin, '/projects', 'POST', {
    name: 'Ателье «Нить»',
  });
  const root = `/projects/${project.id}`;
  if (offer) {
    const created = await api(context, origin, root + '/offers', 'POST');
    await api(
      context,
      origin,
      `${root}/offers/${created.id}`,
      'PATCH',
      {
        unified: 'Платье по фигуре за 7 дней',
        rational: 'Примерка на дому',
        cta_primary: 'Записаться на примерку',
      },
      created.version,
    );
  }
  if (!filled) return { root };
  const profile = await api(context, origin, root + '/profile');
  await api(
    context,
    origin,
    root + '/profile',
    'PUT',
    {
      niche: 'Пошив одежды',
      website: 'https://example.com',
      geography: null,
      description: 'Индивидуальный пошив и ремонт',
      timezone: profile.timezone,
    },
    profile.version,
  );
  const primary = await api(context, origin, root + '/goals', 'POST', {
    description: 'Получить заявки с действующим контактом',
    metric: 'leads',
    target_value: '155',
    deadline: '2027-03-31',
    budget: '150000',
    allowed_cost: '900',
  });
  await api(context, origin, root + '/goals', 'POST', {
    description: 'Выручка с повторных заказов',
    metric: 'revenue',
  });
  const old = await api(context, origin, root + '/goals', 'POST', {
    description: 'Старая цель',
  });
  await api(context, origin, `${root}/goals/${old.id}/archive`, 'POST');
  assert(primary.is_primary);
  await api(
    context,
    origin,
    root + '/economics',
    'PUT',
    { average_check: '4500', target_cpa: '900' },
    0,
  );
  await api(
    context,
    origin,
    root + '/brand-purpose',
    'PUT',
    {
      functional: 'Шить по фигуре',
      higher: null,
      unified: 'Одежда, в которой удобно',
    },
    0,
  );
  await api(
    context,
    origin,
    root + '/positioning',
    'PUT',
    {
      category: 'Ателье',
      key_difference: 'Примерка на дому',
      basis: '12 лет опыта',
      unified: null,
    },
    0,
  );
  const usp = await api(
    context,
    origin,
    root + '/usp',
    'PUT',
    {
      client_gets: 'Платье за неделю',
      client_change: null,
      uniqueness: 'Свои лекала',
      strength: null,
      unified: 'Платье по фигуре за 7 дней',
    },
    0,
  );
  await api(
    context,
    origin,
    root + '/usp/archive',
    'POST',
    undefined,
    usp.version,
  );
  await api(
    context,
    origin,
    root + '/usp',
    'PUT',
    {
      client_gets: 'Ремонт за день',
      client_change: null,
      uniqueness: null,
      strength: null,
      unified: null,
    },
    0,
  );
  await api(context, origin, root + '/segments', 'POST', {
    name: 'Частные покупатели',
    geography: 'Москва',
    unified: 'Женщины 25–40 лет',
  });
  // An archived segment whose name an active one took again, and a free one.
  const wholesale = await api(context, origin, root + '/segments', 'POST', {
    name: 'Опт',
    unified: 'Оптовые заказы',
  });
  await api(
    context,
    origin,
    `${root}/segments/${wholesale.id}/archive`,
    'POST',
  );
  await api(context, origin, root + '/segments', 'POST', {
    name: 'Опт',
    demographics: 'Малый бизнес',
  });
  await api(context, origin, root + '/segments', 'POST', {
    demographics: 'Студии дизайна',
  });
  const studios = await api(context, origin, root + '/segments', 'POST', {
    name: 'Студии',
  });
  await api(context, origin, `${root}/segments/${studios.id}/archive`, 'POST');
  return { root };
}

const section = (page) =>
  page
    .getByRole('heading', { level: 2, name: 'Компания', exact: true })
    .locator('xpath=../..');
const block = (page, key) => page.locator(`#gate0-block-${key}`);
const MIGRATED = [
  'basic-info',
  'project-goal',
  'brand-purpose',
  'segmentation',
  'positioning',
  'usp',
];

async function loaded(page) {
  await page.waitForFunction(
    () => document.querySelectorAll('main [aria-busy="true"]').length === 0,
  );
}

async function open(page, keys = MIGRATED) {
  for (const key of keys) {
    const details = block(page, key);
    if (!(await details.evaluate((d) => d.open)))
      await details.locator(':scope > summary').click();
    // The toggle event mounts the body; until then nothing is busy yet.
    await details.locator(':scope > div > *').first().waitFor();
  }
  await loaded(page);
}

async function openNested(page) {
  for (const name of [
    'Экономические параметры компании',
    /^Архив целей/,
    /^Архив сегментов/,
    'Сохранённые варианты УТП',
  ]) {
    const summary = section(page).locator('summary').filter({ hasText: name });
    if (!(await summary.evaluate((s) => s.parentElement.open)))
      await summary.click();
  }
  await section(page)
    .getByRole('button', { name: 'Показать подробности' })
    .click();
  await loaded(page);
}

async function blur(page) {
  await page.evaluate(() => document.activeElement?.blur());
}

const isPut = (path) => (request) =>
  request.method() === 'PUT' && request.url().endsWith(path);

const isGet = (path) => (url, request) =>
  request.method() === 'GET' && url.pathname.endsWith(path);

/** Route matching GETs of this project to `handler`. */
async function routeGets(page, seeded, paths, handler) {
  await page.route('**/api' + seeded.root + '/**', async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (paths.some((path) => isGet(seeded.root + path)(url, request)))
      return handler(route);
    return route.fallback();
  });
}
const hold = () => new Promise(() => {});
const serverError = (route) =>
  route.fulfill({
    status: 500,
    json: { error: { code: 'internal', message: 'Внутренняя ошибка.' } },
  });
const BODIES = [
  '/profile',
  '/goals',
  '/brand-purpose',
  '/segments',
  '/positioning',
  '/usp',
];

const scenarios = [
  {
    // The status is pending: the section shows its block placeholders.
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/starting-point/status'], hold),
    ready: (page) => section(page).getByRole('status').first(),
    action: async () => {},
  },
  {
    // Every block body and the foundation panel are pending.
    name: 'bodies-loading',
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [...BODIES, '/company-foundation'], hold),
    ready: (page) => block(page, 'usp'),
    action: async ({ page }) => {
      for (const key of MIGRATED)
        await block(page, key).locator(':scope > summary').click();
      await page.waitForFunction(
        () => document.querySelectorAll('main [aria-busy="true"]').length >= 5,
      );
    },
  },
  {
    name: 'economics-loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, ['/economics'], hold),
    action: async ({ page }) => {
      await open(page, ['project-goal']);
      await block(page, 'project-goal')
        .locator('summary')
        .filter({ hasText: 'Экономические параметры компании' })
        .click();
      await section(page).locator('[aria-busy="true"]').waitFor();
    },
  },
  {
    // Every block body and the foundation panel fail after the retries.
    name: 'load-error',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [...BODIES, '/company-foundation'], serverError),
    ready: (page) => section(page).getByRole('alert').first(),
    action: async ({ page }) => {
      for (const key of MIGRATED)
        await block(page, key).locator(':scope > summary').click();
      await page.waitForFunction(
        () => document.querySelectorAll('main [role="alert"]').length >= 7,
        undefined,
        { timeout: 30000 },
      );
    },
  },
  {
    // Offer and CTA histories. Approval times differ between the seeds, saves
    // close together form one version, and the Gate 1 fields need a portrait,
    // so both sides get the same fixed history and confirmed keywords.
    name: 'offer-history',
    offer: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/company-foundation'], async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        const { history } = json.offers[0];
        const first = history.find((v) => v.field === 'unified');
        history.unshift({ ...first, value: 'Платье за неделю' });
        history.forEach((version, i) => {
          version.approved_at = `2026-12-0${i + 1}T09:05:07.123456Z`;
        });
        Object.assign(
          history.findLast((v) => v.field === 'unified'),
          {
            origin: 'gate1-target-audience',
            reason: 'Уточнено в Целевой аудитории',
            jtbd: 'Прийти на праздник\nв новом платье',
            objections: 'Долго ждать',
            social: 'Подруги спросят, где сшито',
          },
        );
        json.keywords = ['пошив платья', 'ателье на дому'];
        json.keyword_count = '2 ключевых слова';
        await route.fulfill({ response, json });
      }),
    action: async ({ page }) => {
      const s = section(page);
      await s.getByRole('button', { name: 'Показать подробности' }).click();
      await s
        .getByRole('button', { name: 'История оффера', exact: true })
        .click();
      await s.getByRole('button', { name: /^История: / }).click();
      // Both evidence lists share one remembered preference.
      await s
        .locator('ol summary')
        .filter({ hasText: 'Потребность на момент' })
        .click();
      await s.locator('ol details[open]').nth(1).waitFor();
      await s
        .locator('details > summary')
        .filter({ hasText: '2 ключевых слова' })
        .click();
      assert.equal(await s.locator('ol').count(), 2);
      await s.getByText('Было: Платье за неделю').waitFor();
    },
  },
  {
    // React does not show an error response to «Сделать основной», but does
    // show one to «+ Добавить цель», under the goals.
    name: 'action-error',
    filled: true,
    action: async ({ page, seeded }) => {
      const answered = (path) =>
        page.waitForResponse(
          (r) => r.url().endsWith(path) && r.request().method() === 'POST',
        );
      await page.route(
        '**/api' + seeded.root + '/goals/*/primary',
        serverError,
      );
      await page.route('**/api' + seeded.root + '/goals', (route) =>
        route.request().method() === 'POST'
          ? serverError(route)
          : route.fallback(),
      );
      await open(page, ['project-goal']);
      const goal = block(page, 'project-goal');
      await Promise.all([
        answered('/primary'),
        goal.getByRole('button', { name: 'Сделать основной' }).click(),
      ]);
      await settleVisualPage(page);
      assert.equal(await goal.getByRole('alert').count(), 0);
      await Promise.all([
        answered('/goals'),
        goal.getByRole('button', { name: '+ Добавить цель' }).click(),
      ]);
      await goal.getByRole('alert').waitFor();
    },
  },
  {
    name: 'economics-conflict',
    filled: true,
    action: async ({ page, context, origin, seeded }) => {
      await open(page, ['project-goal']);
      const goal = block(page, 'project-goal');
      await goal
        .locator('summary')
        .filter({ hasText: 'Экономические параметры компании' })
        .click();
      await goal.getByLabel('Средний чек').waitFor();
      const current = await api(context, origin, seeded.root + '/economics');
      await api(
        context,
        origin,
        seeded.root + '/economics',
        'PUT',
        { average_check: '7000', target_cpa: '1100' },
        current.version,
      );
      await goal.getByLabel('Средний чек').fill('5000');
      await blur(page);
      await goal.getByRole('alert').waitFor();
    },
  },
  { name: 'collapsed', filled: false, action: async () => {} },
  { name: 'empty-open', filled: false, action: ({ page }) => open(page) },
  {
    name: 'filled-open',
    filled: true,
    action: async ({ page }) => {
      await open(page);
      await openNested(page);
    },
  },
  {
    name: 'segment-filter',
    filled: true,
    action: async ({ page }) => {
      await open(page, ['segmentation']);
      const chips = block(page, 'segmentation').getByRole('group');
      await chips.getByRole('button', { name: 'Опт', exact: true }).click();
    },
  },
  {
    name: 'validation',
    filled: false,
    action: async ({ page, seeded }) => {
      await open(page, ['project-goal']);
      const goal = block(page, 'project-goal');
      await goal.getByLabel('Целевое значение').fill('-5');
      await Promise.all([
        page.waitForResponse(
          (r) =>
            r.url().endsWith(seeded.root + '/goals') &&
            r.request().method() === 'POST',
        ),
        blur(page),
      ]);
      await goal.locator('[aria-invalid="true"]').first().waitFor();
    },
  },
  {
    name: 'saved',
    filled: false,
    action: async ({ page, seeded }) => {
      await open(page, ['positioning']);
      const positioning = block(page, 'positioning');
      await positioning.getByLabel('Категория', { exact: true }).fill('Ателье');
      await Promise.all([
        page.waitForResponse((r) =>
          isPut(seeded.root + '/positioning')(r.request()),
        ),
        blur(page),
      ]);
      await positioning.getByRole('status').getByText('Сохранено').waitFor();
    },
  },
  {
    name: 'conflict',
    filled: true,
    action: async ({ page, context, origin, seeded }) => {
      await open(page, ['brand-purpose']);
      const brand = block(page, 'brand-purpose');
      const current = await api(
        context,
        origin,
        seeded.root + '/brand-purpose',
      );
      await api(
        context,
        origin,
        seeded.root + '/brand-purpose',
        'PUT',
        {
          functional: 'Изменено в другом окне',
          higher: 'Красота',
          unified: null,
        },
        current.version,
      );
      await brand.getByLabel('Высшая цель').fill('Моя правка');
      await Promise.all([
        page.waitForResponse(
          (r) =>
            isPut(seeded.root + '/brand-purpose')(r.request()) &&
            r.status() === 409,
        ),
        blur(page),
      ]);
      await brand.getByText(/Цель бренда изменили в другом окне/).waitFor();
    },
  },
  {
    name: 'failed-request',
    filled: true,
    action: async ({ page, seeded }) => {
      await page.route('**/api' + seeded.root + '/brand-purpose', (route) =>
        isPut(seeded.root + '/brand-purpose')(route.request())
          ? route.abort()
          : route.continue(),
      );
      await open(page, ['brand-purpose']);
      const brand = block(page, 'brand-purpose');
      await brand.getByLabel('Высшая цель').fill('Не сохранится');
      await blur(page);
      await brand.getByRole('alert').waitFor();
    },
  },
];

async function capture(
  browser,
  origin,
  theme,
  viewport,
  scenario,
  rust,
  alignTo,
) {
  const opened = await openVisualPage(browser, { origin, theme, viewport });
  const wasm = new Set();
  opened.page.on('response', (response) => {
    const url = new URL(response.url());
    if (
      url.origin === origin &&
      url.pathname.endsWith('.wasm') &&
      response.ok()
    )
      wasm.add(url.pathname);
  });
  try {
    const login = await opened.context.request.post(
      origin + '/api/auth/login',
      {
        data: { email: account.email, password: account.password },
      },
    );
    assert(login.ok(), await login.text());
    const seeded = await seed(opened.context, origin, scenario);
    await scenario.before?.({ ...opened, origin, seeded });
    const settle = () =>
      settleVisualPage(opened.page, {
        waitForNetworkIdle: !scenario.pending,
      });
    await opened.page.goto(origin + seeded.root + '/gates/starting-point');
    if (scenario.ready)
      await scenario.ready(opened.page).waitFor({ timeout: 60000 });
    else {
      await block(opened.page, 'segmentation').waitFor({ timeout: 60000 });
      await section(opened.page)
        .getByText('Стратегическая основа · Компания')
        .waitFor();
    }
    await settle();
    await scenario.action({ ...opened, origin, seeded });
    if (!scenario.pending) await loaded(opened.page);
    await settle();
    const element = section(opened.page);
    const offset = () =>
      element.evaluate((node) => node.getBoundingClientRect().top + scrollY);
    if (alignTo !== undefined) {
      // The React page renders the app header above the project row and the
      // gate header (title, exports, progress) above the section; both belong
      // to F05.2b, as does the sidebar content. Chromium rasterizes
      // anti-aliased edges relative to the document and composites content
      // beside the sticky sidebar scroller, so the candidate gets empty
      // spacers for the header heights and its empty sticky scroller gets the
      // React scroller's height. The section and its pixels are untouched.
      const { rowTop, sidebarHeight, offset: target } = alignTo;
      await opened.page.evaluate(
        ({ rowTop, sidebarHeight }) => {
          const sidebar = document.querySelector('aside > div.overflow-y-auto');
          const row = sidebar.parentElement.parentElement;
          const spacer = document.createElement('div');
          spacer.dataset.g00Alignment = '';
          spacer.style.height = `${rowTop - (row.getBoundingClientRect().top + scrollY)}px`;
          row.before(spacer);
          if (getComputedStyle(sidebar).display !== 'none')
            sidebar.style.height = `${sidebarHeight}px`;
        },
        { rowTop, sidebarHeight },
      );
      const delta = target - (await offset());
      assert(delta >= 0, `React section is above the candidate by ${-delta}px`);
      await element.evaluate((node, height) => {
        const spacer = document.createElement('div');
        spacer.dataset.g00Alignment = '';
        spacer.style.height = `${height}px`;
        node.closest('main').prepend(spacer);
      }, delta);
      await settle();
      assert.equal(await offset(), target);
    }
    await opened.page.mouse.move(0, 0);
    await opened.page.evaluate(() => window.scrollTo(0, 0));
    await settle();
    const documentOffset = await offset();
    const box = await element.boundingBox();
    const bytes = await element.screenshot({
      animations: 'disabled',
      caret: 'hide',
      scale: 'css',
    });
    const state = await element.evaluate((node) => ({
      theme: document.documentElement.dataset.theme,
      font: getComputedStyle(document.body).fontFamily,
      open: [...node.querySelectorAll('details[open] > summary')].map((e) =>
        e.innerText.trim(),
      ),
      inputs: [...node.querySelectorAll('input, select, textarea')].map(
        (e) => e.value,
      ),
      invalid: [...node.querySelectorAll('[aria-invalid="true"]')].length,
      pressed: [...node.querySelectorAll('[aria-pressed="true"]')].map((e) =>
        e.innerText.trim(),
      ),
      disabled: [...node.querySelectorAll('button:disabled')].map((e) =>
        e.innerText.trim(),
      ),
      text: node.innerText,
    }));
    assert.equal(state.theme, theme);
    assert.deepEqual(opened.errors, [], 'Browser page errors');
    if (rust) assert(wasm.size > 0, 'Rust candidate must load its WASM.');
    return {
      bytes,
      box,
      state,
      wasm: [...wasm],
      documentOffset,
      shell: await opened.page.evaluate(() => {
        const sidebar = document.querySelector('aside > div.overflow-y-auto');
        return {
          rowTop:
            sidebar.parentElement.parentElement.getBoundingClientRect().top +
            scrollY,
          sidebarHeight: sidebar.getBoundingClientRect().height,
        };
      }),
    };
  } finally {
    await opened.context.close();
  }
}

try {
  {
    const context = await request.newContext();
    const response = await context.post(reactOrigin + '/api/auth/register', {
      data: account,
    });
    assert(response.ok(), await response.text());
    await context.dispose();
  }
  const only = (name, value) =>
    !process.env[name] || process.env[name] === value;
  const jobs = ['light', 'dark'].flatMap((theme) =>
    [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ].flatMap((viewport) =>
      scenarios
        .filter(
          (scenario) =>
            only('GURU_G00_COMBINATION', `${theme}-${viewport.width}`) &&
            only('GURU_G00_SCENARIO', scenario.name),
        )
        .map((scenario) => ({ theme, viewport, scenario })),
    ),
  );
  // Captures mostly wait for the page to settle, so several run side by side,
  // each worker in its own browser.
  const workers = Math.min(
    Number(process.env.GURU_G00_WORKERS ?? 10),
    jobs.length,
  );
  const failures = [];
  await Promise.all(
    Array.from({ length: workers }, async () => {
      const browser = await launch();
      try {
        const comparer = await browser.newPage();
        for (let job; (job = jobs.shift());)
          await comparePair(browser, comparer, job).catch((error) => {
            const name = `${job.theme}-${job.viewport.width}-${job.scenario.name}`;
            failures.push(name);
            console.error(`${name}: FAILED`, error);
          });
      } finally {
        await browser.close();
      }
    }),
  );
  assert.deepEqual(failures, [], 'Pairs that could not be captured');
} finally {
  await writeFile(
    join(dir, 'manifest.json'),
    JSON.stringify(results, null, 2) + '\n',
  );
}

async function comparePair(browser, comparer, { theme, viewport, scenario }) {
  const name = `${theme}-${viewport.width}-${scenario.name}`;
  // The reference must be reproducible: capture it twice at once, then again
  // until two consecutive captures are byte-identical.
  const reference = () =>
    capture(browser, reactOrigin, theme, viewport, scenario, false);
  const attempts = await Promise.all([reference(), reference()]);
  const hashes = () => attempts.map((attempt) => digest(attempt.bytes));
  const repeated = () => hashes().at(-1) === hashes().at(-2);
  while (!repeated() && attempts.length < 4) attempts.push(await reference());
  const reproducible = repeated();
  const referenceAttempts = hashes();
  const react = attempts.at(-1);
  const rust = await capture(
    browser,
    rustOrigin,
    theme,
    viewport,
    scenario,
    true,
    process.env.GURU_G00_UNALIGNED
      ? undefined
      : { ...react.shell, offset: react.documentOffset },
  );
  const { diff, ...comparison } = await comparePng(
    comparer,
    react.bytes,
    rust.bytes,
  );
  await writeFile(join(dir, name + '-react.png'), react.bytes);
  await writeFile(join(dir, name + '-rust.png'), rust.bytes);
  if (diff) await writeFile(join(dir, name + '-diff.png'), diff);
  const stateEqual =
    JSON.stringify(react.state) === JSON.stringify(rust.state) &&
    react.box.width === rust.box.width &&
    react.box.height === rust.box.height;
  const entry = {
    name,
    theme,
    viewport,
    scenario: scenario.name,
    react: {
      sha256: digest(react.bytes),
      box: react.box,
      documentOffset: react.documentOffset,
    },
    rust: {
      sha256: digest(rust.bytes),
      box: rust.box,
      documentOffset: rust.documentOffset,
      wasm: rust.wasm,
    },
    comparison,
    stateEqual,
    reproducible,
    referenceAttempts,
  };
  if (!stateEqual)
    entry.stateDifference = { react: react.state, rust: rust.state };
  results.pairs.push(entry);
  console.log(
    `${name}: ${comparison.differingPixels === 0 ? 'exact' : `DIFF ${comparison.differingPixels} px, max delta ${comparison.maxChannelDelta}`} state=${stateEqual}${reproducible ? '' : ' REFERENCE NOT REPRODUCIBLE'}`,
  );
}

const failed = results.pairs.filter(
  (p) => p.comparison.differingPixels !== 0 || !p.stateEqual || !p.reproducible,
);
assert.equal(failed.length, 0, `${failed.length} differing pairs`);
console.log(`${results.pairs.length} exact pairs.`);
