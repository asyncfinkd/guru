import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join, relative, resolve } from 'node:path';
import { createRequire } from 'node:module';
import { chromium, request } from 'playwright';

// Capture the real reference application against a dedicated seeded test account.
// This file deliberately uses the same browser interactions as future Rust captures.
const require = createRequire(import.meta.url);
const { version: playwrightVersion } = require('playwright/package.json');
const origin = new URL(
  process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5187',
);
assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
assert(
  process.env.GURU_REFERENCE_FIXTURE,
  'Set GURU_REFERENCE_FIXTURE to a disposable account fixture JSON file.',
);
assert(
  process.env.GURU_REFERENCE_OUTPUT,
  'Set GURU_REFERENCE_OUTPUT to an evidence directory.',
);
const fixture = JSON.parse(
  await readFile(process.env.GURU_REFERENCE_FIXTURE, 'utf8'),
);
for (const key of [
  'email',
  'password',
  'projectId',
  'categoryId',
  'productId',
  'controlProductId',
]) {
  assert(
    typeof fixture[key] === 'string' && fixture[key],
    `Missing fixture field: ${key}`,
  );
}
assert.notEqual(fixture.productId, fixture.controlProductId);
const output = resolve(process.env.GURU_REFERENCE_OUTPUT);
await mkdir(output, { recursive: true });
const fixedTime = '2026-12-22T12:00:00.000Z';
const root = `/projects/${fixture.projectId}`;
const gates = [
  'starting-point',
  'analytics',
  'traffic-readiness',
  'implementation',
  'evaluation',
  'forecasting',
  'reports',
];
const viewports = [
  { width: 1440, height: 900 },
  { width: 390, height: 844 },
];
const themes = ['light', 'dark'];
const images = [];
const journeys = [];
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const versionProbe = await chromium.launch();
const browserVersion = versionProbe.version();
await versionProbe.close();
const manifest = {
  version: 1,
  reference: '0757f439681b8b280b9328cd1d8dd28463d22a03',
  browser: browserVersion,
  playwright: playwrightVersion,
  os: process.platform,
  arch: process.arch,
  node: process.version,
  fixedTime,
  locale: 'ru-RU',
  timezone: 'Europe/Moscow',
  deviceScaleFactor: 1,
  themes,
  viewports,
  fixture: {
    projectId: fixture.projectId,
    categoryId: fixture.categoryId,
    productId: fixture.productId,
    controlProductId: fixture.controlProductId,
  },
  images,
  journeys,
};
const writeManifest = () =>
  writeFile(
    join(output, 'manifest.json'),
    JSON.stringify(manifest, null, 2) + '\n',
  );

function verifyJourney({ writes, failedRequests, pageErrors }, retained) {
  const captured = new Set(retained.map((image) => image.name));
  for (const required of [
    'auth-login',
    'auth-login-error',
    'auth-register',
    'projects',
    'projects-repeat',
    'projects-rename-form',
    ...(fixture.emptyProjectId
      ? ['passport-empty', 'gate-0-empty-project']
      : []),
    ...(fixture.emptyEmail && fixture.emptyPassword ? ['projects-empty'] : []),
    ...(fixture.serviceId ? ['gate-1-analytics-service'] : []),
    'passport',
    'navigation-open',
    'calendar',
    'calendar-route-redirect',
    'not-found',
    ...gates.flatMap((gate, index) => {
      const prefix = `gate-${index}-${gate}`;
      return gate === 'forecasting'
        ? [`${prefix}-company`, `${prefix}-product`, `${prefix}-control`]
        : [
            `${prefix}-full`,
            `${prefix}-company`,
            `${prefix}-product`,
            `${prefix}-control`,
          ];
    }),
  ]) {
    assert(captured.has(required), `Missing required capture: ${required}`);
  }
  assert.deepEqual(pageErrors, [], 'Browser errors');
  assert(
    writes.every(
      ({ method, path }) =>
        (method === 'POST' &&
          ['/api/auth/login', '/api/auth/logout'].includes(path)) ||
        (method === 'PUT' && path === `/api${root}/product-selection`),
    ),
    'Unexpected mutation during visual capture',
  );
  const unexpected = failedRequests.filter(
    ({ path, status }) =>
      !(
        (path === '/api/auth/login' && status === 401) ||
        (path === `/api${root}/traffic-readiness/metrika/goals` &&
          status === 409)
      ),
  );
  assert.deepEqual(unexpected, [], 'Unexpected API errors');
  assert.equal(
    retained.find((image) => image.name === 'projects').sha256,
    retained.find((image) => image.name === 'projects-repeat').sha256,
    'Identical-state capture hashes changed',
  );
}

// Resume completed combinations only; revalidate every retained PNG and the
// browser/fixture settings before reusing prior evidence.
if (process.env.GURU_REFERENCE_RESUME === '1') {
  const previous = JSON.parse(
    await readFile(join(output, 'manifest.json'), 'utf8'),
  );
  const {
    images: previousImages,
    journeys: previousJourneys,
    ...previousSettings
  } = previous;
  const { images: _images, journeys: _journeys, ...currentSettings } = manifest;
  assert.deepEqual(
    previousSettings,
    currentSettings,
    'Reference settings changed since the previous run',
  );
  for (const journey of previousJourneys.filter(
    (item) =>
      item.status === 'passed' ||
      (item.status === 'failed' &&
        item.error?.startsWith('Unexpected API errors')),
  )) {
    const retained = previousImages.filter(
      (image) =>
        image.theme === journey.theme &&
        image.viewport.width === journey.viewport.width,
    );
    assert(retained.length > 0, `No screenshots for ${journey.name}`);
    for (const image of retained) {
      const imagePath = resolve(output, image.file);
      assert(
        imagePath.startsWith(output + '/'),
        'Screenshot path escaped output directory',
      );
      const bytes = await readFile(imagePath);
      assert.equal(
        sha256(bytes),
        image.sha256,
        `Screenshot hash changed: ${image.file}`,
      );
      assert.equal(bytes.length, image.bytes);
    }
    verifyJourney(journey, retained);
    images.push(...retained);
    if (journey.status === 'failed') {
      // A completed capture may previously have rejected an expected unavailable
      // source response. Preserve the original validation failure in evidence.
      journeys.push({ ...journey, status: 'passed', revalidated: true });
    } else journeys.push(journey);
  }
}

async function ready(page) {
  await page.waitForLoadState('networkidle', { timeout: 60000 });
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(
      [...document.images]
        .filter((image) => image.complete)
        .map((image) => image.decode().catch(() => undefined)),
    );
  });
  // Wait for font/layout changes and async disclosures to settle, without injecting CSS.
  let previous;
  let stable = 0;
  for (let attempt = 0; attempt < 40; attempt++) {
    const current = await page.evaluate(() =>
      JSON.stringify([
        document.body.scrollHeight,
        document.body.scrollWidth,
        document.body.innerText,
        [...document.querySelectorAll('details')].map((e) => e.open),
      ]),
    );
    stable = current === previous ? stable + 1 : 0;
    if (stable >= 2) return;
    previous = current;
    await page.waitForTimeout(150);
  }
  throw new Error(`Layout did not settle at ${page.url()}`);
}

async function capture(
  page,
  run,
  name,
  { fullPage = false, target, top = false } = {},
) {
  await ready(page);
  if (target) {
    await target.waitFor({ state: 'visible', timeout: 60000 });
    await target.evaluate((node) =>
      node.scrollIntoView({ block: 'start', behavior: 'instant' }),
    );
  } else if (top) {
    await page.evaluate(() => window.scrollTo(0, 0));
  }
  await ready(page);
  const state = await page.evaluate(() => ({
    path: location.pathname + location.search + location.hash,
    scroll: { x: scrollX, y: scrollY },
    document: {
      width: document.documentElement.scrollWidth,
      height: document.documentElement.scrollHeight,
    },
    font: {
      family: getComputedStyle(document.body).fontFamily,
      size: getComputedStyle(document.body).fontSize,
      faces: [...document.fonts].map((font) => ({
        family: font.family,
        weight: font.weight,
        status: font.status,
      })),
    },
    theme: document.documentElement.dataset.theme,
    selected: [...document.querySelectorAll('main select')]
      .filter((element) => element.getClientRects().length)
      .map((element) => ({
        label:
          element.getAttribute('aria-label') ??
          element.labels?.[0]?.textContent?.trim() ??
          '',
        value: element.value,
      })),
    open: [...document.querySelectorAll('main details[open] > summary')].map(
      (element) => element.innerText.trim(),
    ),
  }));
  assert.equal(state.theme, run.theme, 'Unexpected theme');
  const path = join(output, run.name, `${name}.png`);
  await mkdir(dirname(path), { recursive: true });
  const bytes = await page.screenshot({
    path,
    fullPage,
    animations: 'disabled',
    caret: 'hide',
    scale: 'css',
  });
  const image = {
    name,
    theme: run.theme,
    viewport: run.viewport,
    file: relative(output, path),
    sha256: sha256(bytes),
    bytes: bytes.length,
    dimensions: {
      width: bytes.readUInt32BE(16),
      height: bytes.readUInt32BE(20),
    },
    fullPage,
    ...state,
  };
  images.push(image);
  await writeManifest();
  console.log(`${run.name}/${name}`);
  return image;
}

async function goto(page, path) {
  await page.goto(origin.origin + path, { waitUntil: 'domcontentloaded' });
  await page.locator('main h1').waitFor({ state: 'visible', timeout: 60000 });
  await ready(page);
}

async function scopedSection(page, scope) {
  const label = scope === 'company' ? 'Компания' : 'Продукт/Услуга';
  const heading = page.getByRole('heading', {
    level: 2,
    name: label,
    exact: true,
  });
  await heading.waitFor({ state: 'visible', timeout: 60000 });
  return heading.locator('xpath=ancestor::section[1]');
}

async function expand(scope) {
  const summaries = scope.locator('details > summary');
  const index = await summaries.evaluateAll((elements) =>
    elements.findIndex(
      (element) =>
        !element.parentElement.open && element.getClientRects().length > 0,
    ),
  );
  if (index < 0) return null;
  const summary = summaries.nth(index);
  await summary.click();
  return summary;
}

async function selection(page, id, forecasting = false) {
  const picker = page.getByLabel(
    forecasting
      ? 'Объект анализа'
      : /^(Для какого продукта фиксируем данные\?|Для какого продукта \/ услуги оцениваем трафик\?)$/,
    { exact: true },
  );
  await picker.waitFor({ state: 'visible', timeout: 60000 });
  await picker
    .locator(`option[value="${id}"]`)
    .waitFor({ state: 'attached', timeout: 60000 });
  if ((await picker.inputValue()) !== id) await picker.selectOption(id);
  await ready(page);
  assert.equal(
    await picker.inputValue(),
    id,
    'Fixture product selection failed',
  );
  return picker;
}

async function accountSelection(context) {
  const response = await context.request.get(
    origin.origin + '/api' + root + '/product-selection',
  );
  assert(response.ok(), 'Could not read fixture selection');
  return response.json();
}

async function restoreSelection(context, initial) {
  const current = await accountSelection(context);
  if (
    current.product_id === initial.product_id &&
    current.category_id === initial.category_id &&
    current.uncategorized === initial.uncategorized
  )
    return;
  const response = await context.request.put(
    origin.origin + '/api' + root + '/product-selection',
    {
      data: {
        product_id: initial.product_id,
        category_id: initial.category_id,
        uncategorized: initial.uncategorized,
      },
      headers: { 'If-Match': '0' },
    },
  );
  assert(response.ok(), 'Could not restore fixture selection');
}

async function runTheme(theme, viewport) {
  const run = { name: `${theme}-${viewport.width}`, theme, viewport };
  const browser = await chromium.launch();
  assert.equal(browser.version(), browserVersion);
  const context = await browser.newContext({
    viewport,
    colorScheme: theme,
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
    deviceScaleFactor: 1,
    reducedMotion: 'reduce',
  });
  await context.addInitScript(
    (theme) => localStorage.setItem('guru:theme', theme),
    theme,
  );
  const page = await context.newPage();
  await page.clock.setFixedTime(new Date(fixedTime));
  const pageErrors = [],
    writes = [],
    failedRequests = [];
  page.on('pageerror', (error) => pageErrors.push(error.message));
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (
      url.pathname.startsWith('/api/') &&
      !['GET', 'HEAD', 'OPTIONS'].includes(request.method())
    )
      writes.push({ method: request.method(), path: url.pathname });
  });
  page.on('response', (response) => {
    const url = new URL(response.url());
    if (url.pathname.startsWith('/api/') && response.status() >= 400)
      failedRequests.push({ status: response.status(), path: url.pathname });
  });
  let initial;
  try {
    await goto(page, '/login');
    await capture(page, run, 'auth-login', { fullPage: true, top: true });
    await page
      .getByLabel('Email', { exact: true })
      .fill('invalid-reference@example.invalid');
    await page
      .getByLabel('Пароль', { exact: true })
      .fill('invalid-reference-password');
    await page.getByRole('button', { name: 'Войти', exact: true }).click();
    await page.getByRole('alert').waitFor({ state: 'visible' });
    await capture(page, run, 'auth-login-error', { top: true });
    await goto(page, '/register');
    await capture(page, run, 'auth-register', { fullPage: true, top: true });
    await goto(page, '/login');
    await page.getByLabel('Email', { exact: true }).fill(fixture.email);
    await page.getByLabel('Пароль', { exact: true }).fill(fixture.password);
    await page.getByRole('button', { name: 'Войти', exact: true }).click();
    await page.waitForURL(origin.origin + '/');
    await page
      .locator(`main a[href*="${fixture.projectId}"]`)
      .first()
      .waitFor({ state: 'visible' });
    initial = await accountSelection(context);
    const projects = await capture(page, run, 'projects', {
      fullPage: true,
      top: true,
    });
    const repeat = await capture(page, run, 'projects-repeat', {
      fullPage: true,
      top: true,
    });
    assert.equal(
      repeat.sha256,
      projects.sha256,
      'Identical projects state produced different screenshots',
    );
    const row = page
      .locator(`main a[href*="${fixture.projectId}"]`)
      .first()
      .locator('xpath=ancestor::li[1]');
    await row
      .getByRole('button', { name: 'Переименовать', exact: true })
      .click();
    await capture(page, run, 'projects-rename-form', { top: true });
    await page.getByRole('button', { name: 'Отмена', exact: true }).click();
    if (fixture.emptyProjectId) {
      await goto(page, `/projects/${fixture.emptyProjectId}/passport`);
      await capture(page, run, 'passport-empty', { fullPage: true, top: true });
      await goto(page, `/projects/${fixture.emptyProjectId}`);
      await capture(page, run, 'gate-0-empty-project', {
        fullPage: true,
        top: true,
      });
    }
    await goto(page, root + '/passport');
    await capture(page, run, 'passport', { fullPage: true, top: true });
    const passportSummary = await expand(page.locator('main'));
    if (passportSummary)
      await capture(page, run, 'passport-expanded', {
        target: passportSummary,
      });

    await goto(page, root);
    assert.equal(new URL(page.url()).pathname, root + '/gates/starting-point');
    if (viewport.width === 390)
      await page.getByRole('button', { name: 'Ворота', exact: true }).click();
    const navigator = page.locator('#navigator-title');
    await navigator.waitFor({ state: 'visible' });
    await capture(page, run, 'navigation-open', { target: navigator });
    if (viewport.width === 390)
      await page.getByRole('button', { name: 'Ворота', exact: true }).click();

    for (const [index, gate] of gates.entries()) {
      await goto(page, root + '/gates/' + gate);
      const prefix = `gate-${index}-${gate}`;
      if (gate === 'forecasting') {
        await selection(page, '', true);
        await capture(page, run, `${prefix}-company`, {
          fullPage: true,
          top: true,
        });
        const company = await expand(page.locator('main'));
        if (company)
          await capture(page, run, `${prefix}-company-expanded`, {
            target: company,
          });
        await selection(page, fixture.productId, true);
        await capture(page, run, `${prefix}-product`, {
          fullPage: true,
          top: true,
        });
        const product = await expand(page.locator('main'));
        if (product)
          await capture(page, run, `${prefix}-product-expanded`, {
            target: product,
          });
        await selection(page, fixture.controlProductId, true);
        await capture(page, run, `${prefix}-control`, {
          fullPage: true,
          top: true,
        });
        await selection(page, fixture.productId, true);
        continue;
      }
      await selection(page, fixture.productId);
      await capture(page, run, `${prefix}-full`, { fullPage: true, top: true });
      for (const scope of ['company', 'product']) {
        const section = await scopedSection(page, scope);
        const heading = section.getByRole('heading', { level: 2 }).first();
        await capture(page, run, `${prefix}-${scope}`, { target: heading });
        const summary = await expand(section);
        if (summary)
          await capture(page, run, `${prefix}-${scope}-expanded`, {
            target: summary,
          });
      }
      if (gate === 'implementation') {
        const calendar = page.locator('#marketing-calendar');
        await capture(page, run, 'calendar', { target: calendar });
        const detail = await expand(page.locator('[data-calendar-embedded]'));
        if (detail)
          await capture(page, run, 'calendar-expanded', { target: detail });
      }
      await selection(page, fixture.controlProductId);
      const empty = await scopedSection(page, 'product');
      await capture(page, run, `${prefix}-control`, {
        target: empty.getByRole('heading', { level: 2 }).first(),
      });
      if (gate === 'analytics' && fixture.serviceId) {
        await selection(page, fixture.serviceId);
        const service = await scopedSection(page, 'product');
        await capture(page, run, `${prefix}-service`, {
          target: service.getByRole('heading', { level: 2 }).first(),
        });
        const detail = await expand(service);
        if (detail)
          await capture(page, run, `${prefix}-service-expanded`, {
            target: detail,
          });
      }
      await selection(page, fixture.productId);
    }
    await goto(page, root + '/gates/calendar');
    await capture(page, run, 'calendar-route-redirect', {
      target: page.locator('#marketing-calendar'),
    });
    await page.goto(origin.origin + '/reference-invalid-route');
    await page
      .getByText('Страница не найдена.', { exact: true })
      .waitFor({ state: 'visible' });
    await capture(page, run, 'not-found', { top: true });
    if (fixture.emptyEmail && fixture.emptyPassword) {
      await restoreSelection(context, initial);
      initial = undefined;
      await goto(page, '/');
      await page.getByRole('button', { name: 'Выйти', exact: true }).click();
      await page.waitForURL(/\/login/);
      await page.getByLabel('Email', { exact: true }).fill(fixture.emptyEmail);
      await page
        .getByLabel('Пароль', { exact: true })
        .fill(fixture.emptyPassword);
      await page.getByRole('button', { name: 'Войти', exact: true }).click();
      await page.waitForURL(origin.origin + '/');
      await page
        .getByText('Проектов пока нет. Создайте первый.', { exact: true })
        .waitFor();
      await capture(page, run, 'projects-empty', { fullPage: true, top: true });
    }
    verifyJourney(
      { writes, failedRequests, pageErrors },
      images.filter(
        (image) =>
          image.theme === theme && image.viewport.width === viewport.width,
      ),
    );
    journeys.push({
      ...run,
      writes,
      failedRequests,
      pageErrors,
      status: 'passed',
    });
  } catch (error) {
    journeys.push({
      ...run,
      writes,
      failedRequests,
      pageErrors,
      status: 'failed',
      error: error.message,
    });
    throw error;
  } finally {
    try {
      if (initial) {
        if (browser.isConnected()) await restoreSelection(context, initial);
        else {
          const api = await request.newContext({ baseURL: origin.origin });
          try {
            const login = await api.post('/api/auth/login', {
              data: { email: fixture.email, password: fixture.password },
            });
            assert(
              login.ok(),
              'Could not log in to restore fixture selection after browser disconnect',
            );
            await restoreSelection({ request: api }, initial);
          } finally {
            await api.dispose();
          }
        }
      }
    } finally {
      await browser.close();
      await writeManifest();
    }
  }
}

try {
  for (const theme of themes) {
    for (const viewport of viewports) {
      if (
        journeys.some(
          (journey) =>
            journey.status === 'passed' &&
            journey.theme === theme &&
            journey.viewport.width === viewport.width,
        )
      )
        continue;
      await runTheme(theme, viewport);
    }
  }
} finally {
  await writeManifest();
}
