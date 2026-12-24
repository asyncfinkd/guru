// Paired React/Rust verification of the shared gate page UI (F05.2b4): the gate
// header with its exports. Production React preview vs optimized Trunk build
// against one disposable API. The page is captured from its top to the bottom of
// the gate header (the blocks below belong to the gate workstreams) and compared
// as exact decoded RGBA; no masks, tolerance or retries.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, request } from 'playwright';

import {
  comparePng,
  focusedScreenshot,
  localVisualOrigin,
  openVisualPage,
  settleVisualPage,
} from './visual-browser.mjs';

assert(process.env.GURU_GATE_OUTPUT, 'Set GURU_GATE_OUTPUT');
const output = process.env.GURU_GATE_OUTPUT;
const origins = {
  react: localVisualOrigin(
    process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5354/',
  ).origin,
  rust: localVisualOrigin(
    process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5355/',
  ).origin,
};
const workers = Number(process.env.GURU_GATE_WORKERS ?? 5);
assert(Number.isInteger(workers) && workers > 0, 'Invalid GURU_GATE_WORKERS');
await mkdir(output, { recursive: true });
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');

// ---- Disposable fixture: one project read by both sides. ----
const client = await request.newContext({ baseURL: origins.react });
async function call(path, data) {
  const response = await client.post(path, { data });
  assert(response.ok(), `${path}: ${await response.text()}`);
  return response.json();
}
await call('/api/auth/register', {
  email: `gate-${Date.now()}@example.test`,
  name: 'Gate fixture',
  password: 'gate-fixture-password',
});
const { cookies } = await client.storageState();
const project = await call('/api/projects', { name: 'Ромашка' });
const category = await call(`/api/projects/${project.id}/categories`, {
  name: 'Керамика',
});
await call(`/api/projects/${project.id}/products`, {
  name: 'Ваза',
  primary_category_id: category.id,
});

// Gate 5 has its own header, which is not ported yet.
const GATES = [
  'starting-point',
  'analytics',
  'traffic-readiness',
  'implementation',
  'evaluation',
  'reports',
];
const EXPORT = '**/export/project';
const gateButton = (page) =>
  page.getByRole('button', { name: /^Экспортировать структуру/ });
const projectButton = (page) =>
  page.getByRole('button', { name: 'Экспортировать весь проект' });
const panel = (page) =>
  page.locator('main header:has(h1) section[role="status"]');
const closeButton = (page) =>
  panel(page).getByRole('button', { name: 'Закрыть' });
const failure = {
  status: 500,
  contentType: 'application/json',
  body: JSON.stringify({
    error: { code: 'internal', message: 'Экспорт недоступен' },
  }),
};

async function openGate(page, origin, slug) {
  await page.goto(`${origin}/projects/${project.id}/gates/${slug}`);
  await projectButton(page).waitFor({ timeout: 60000 });
}
/** Hold the export response until `release`, with a fixed 2,08 s duration. */
async function holdExport(page) {
  let release;
  const held = new Promise((resolve) => (release = resolve));
  let requests = 0;
  await page.route(EXPORT, async (route) => {
    requests++;
    await held;
    await route.continue();
  });
  await page.evaluate(() => {
    window.exportNow = 1000;
    performance.now = () => window.exportNow;
  });
  return {
    requests: () => requests,
    async release() {
      await page.evaluate(() => (window.exportNow += 2080));
      release();
    },
  };
}

const scenarios = [
  ...GATES.map((slug) => ({ name: `header-${slug}`, slug })),
  {
    name: 'export-progress',
    slug: 'evaluation',
    pending: true,
    async action(page) {
      const { release } = await holdExport(page);
      await projectButton(page).click();
      await panel(page).getByText('Экспорт проекта…').waitFor();
      return release;
    },
  },
  {
    name: 'export-done',
    slug: 'evaluation',
    async action(page) {
      const { release } = await holdExport(page);
      await projectButton(page).click();
      await panel(page).waitFor();
      await release();
      await closeButton(page).waitFor();
    },
  },
  {
    name: 'export-error',
    slug: 'evaluation',
    async action(page) {
      await page.route(EXPORT, (route) => route.fulfill(failure));
      await projectButton(page).click();
      await panel(page).getByText('Экспорт недоступен').waitFor();
    },
  },
];

async function capture(browser, side, { theme, viewport, scenario }) {
  const { page, context, errors } = await openVisualPage(browser, {
    origin: origins[side],
    theme,
    viewport,
  });
  const wasm = [];
  page.on('response', (response) => {
    const { pathname } = new URL(response.url());
    if (pathname.endsWith('.wasm') && response.ok()) wasm.push(pathname);
  });
  try {
    await context.addCookies(cookies);
    await openGate(page, origins[side], scenario.slug);
    await settleVisualPage(page);
    const release = await scenario.action?.(page);
    await page.mouse.move(0, 0);
    await settleVisualPage(page, { waitForNetworkIdle: !scenario.pending });
    await page.evaluate(() => window.scrollTo(0, 0));
    const header = page.locator('main header:has(h1)');
    const box = await header.boundingBox();
    const bytes = await focusedScreenshot(page, {
      fullPage: true,
      clip: { x: 0, y: 0, width: viewport.width, height: box.y + box.height },
      animations: 'disabled',
      caret: 'hide',
      scale: 'css',
    });
    const state = {
      box,
      tree: await header.ariaSnapshot(),
      theme: await page.evaluate(() => document.documentElement.dataset.theme),
      focused: await page.evaluate(
        () => document.activeElement?.getAttribute('aria-label') ?? null,
      ),
    };
    await release?.();
    assert.equal(state.theme, theme);
    assert.deepEqual(errors, []);
    if (side === 'rust') assert(wasm.length > 0, 'Rust must load its WASM');
    return { bytes, state, wasm };
  } finally {
    await context.close();
  }
}

const results = [];
async function comparePair(browser, job) {
  const name = `${job.theme}-${job.viewport.width}-${job.scenario.name}`;
  const react = await capture(browser, 'react', job);
  const rust = await capture(browser, 'rust', job);
  const page = await browser.newPage();
  const { diff, ...comparison } = await comparePng(
    page,
    react.bytes,
    rust.bytes,
  );
  await page.close();
  await writeFile(join(output, `${name}-react.png`), react.bytes);
  await writeFile(join(output, `${name}-rust.png`), rust.bytes);
  if (diff) await writeFile(join(output, `${name}-diff.png`), diff);
  const stateEqual = JSON.stringify(react.state) === JSON.stringify(rust.state);
  const exact = comparison.differingPixels === 0 && stateEqual;
  results.push({
    name,
    exact,
    comparison,
    stateEqual,
    react: { sha256: digest(react.bytes), state: react.state },
    rust: { sha256: digest(rust.bytes), state: rust.state, wasm: rust.wasm },
  });
  console.log(
    `${exact ? 'EXACT' : 'DIFF '} ${name}${exact ? '' : ` pixels=${comparison.differingPixels} max=${comparison.maxChannelDelta} state=${stateEqual}`}`,
  );
}

// ---- Behavior: files, dialogs, requests and panel states. ----
async function runBehavior(browser, side) {
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
  });
  await context.addCookies(cookies);
  const page = await context.newPage();
  const errors = [];
  const dialogs = [];
  page.on('pageerror', (error) => errors.push(error.message));
  page.on('dialog', async (dialog) => {
    dialogs.push(`${dialog.type()}: ${dialog.message()}`);
    await dialog.accept();
  });
  // The saved bytes must be exactly the bytes the server sent.
  const saved = async (action, pattern) => {
    const [download, response] = await Promise.all([
      page.waitForEvent('download'),
      pattern ? page.waitForResponse(pattern) : undefined,
      action(),
    ]);
    const bytes = await readFile(await download.path());
    return {
      bytes,
      name: download.suggestedFilename(),
      identical: response ? bytes.equals(await response.body()) : null,
    };
  };
  const result = { gates: {} };
  for (const slug of GATES) {
    await openGate(page, origins[side], slug);
    const { name, identical, bytes } = await saved(
      () => gateButton(page).click(),
      `**/export/gates/${slug}`,
    );
    result.gates[slug] = {
      name,
      identical,
      keys: Object.keys(JSON.parse(bytes)),
      titles: await page
        .locator('main header:has(h1) button')
        .evaluateAll((buttons) =>
          buttons.map((b) => [b.title, b.getAttribute('aria-label')]),
        ),
      panel: await panel(page).count(),
    };
  }
  // Gate export failures use a dialog: server message, then transport error.
  const gatePattern = '**/export/gates/*';
  for (const handler of [
    (route) => route.fulfill(failure),
    (route) => route.abort(),
  ]) {
    await page.route(gatePattern, handler);
    await Promise.all([page.waitForEvent('dialog'), gateButton(page).click()]);
    await page.unroute(gatePattern);
  }
  // No Content-Disposition: the fallback names.
  await page.route('**/export/**', async (route) => {
    const response = await route.fetch();
    const headers = { ...response.headers() };
    delete headers['content-disposition'];
    await route.fulfill({ response, headers });
  });
  result.fallbacks = [
    (await saved(() => gateButton(page).click())).name,
    (await saved(() => projectButton(page).click())).name,
  ];
  await page.unroute('**/export/**');
  await closeButton(page).click();
  // Project export: progress, one request, result, repeat and close.
  const hold = await holdExport(page);
  await projectButton(page).click();
  await panel(page).waitFor();
  result.progress = {
    disabled: await projectButton(page).isDisabled(),
    gateEnabled: await gateButton(page).isEnabled(),
    tree: await panel(page).ariaSnapshot(),
    live: await panel(page).getAttribute('aria-live'),
  };
  await projectButton(page).click({ force: true });
  await panel(page).evaluate((node) => (window.exportPanel = node));
  const file = await saved(() => hold.release(), EXPORT);
  await closeButton(page).waitFor();
  const again = await saved(() =>
    panel(page).getByRole('button', { name: 'Скачать ещё раз' }).click(),
  );
  result.done = {
    name: file.name,
    identical: file.identical,
    requests: hold.requests(),
    samePanel: await panel(page).evaluate((n) => n === window.exportPanel),
    tree: await panel(page).ariaSnapshot(),
    again: again.name === file.name && again.bytes.equals(file.bytes),
    enabled: await projectButton(page).isEnabled(),
  };
  await closeButton(page).click();
  result.closed = await panel(page).count();
  await page.unroute(EXPORT);
  // Errors: server message, transport failure and a body that is not JSON.
  result.failed = [];
  for (const handler of [
    (route) => route.fulfill(failure),
    (route) => route.abort(),
    (route) => route.fulfill({ status: 502, body: 'Bad gateway' }),
    (route) => route.fulfill({ status: 200, body: 'not json' }),
  ]) {
    await page.route(EXPORT, handler);
    await projectButton(page).click();
    await panel(page).getByText('Данные проекта не изменены.').waitFor();
    result.failed.push(await panel(page).ariaSnapshot());
    await page.unroute(EXPORT);
    await closeButton(page).click();
  }
  // Leaving the gate during an export still saves the file; the next gate
  // starts without a panel.
  const leaving = await holdExport(page);
  await projectButton(page).click();
  await panel(page).waitFor();
  await page
    .locator(`aside a[href="/projects/${project.id}/gates/analytics"]`)
    .first()
    .click();
  await page.getByRole('heading', { name: 'Аналитика', level: 1 }).waitFor();
  const left = await saved(() => leaving.release(), EXPORT);
  result.left = {
    name: left.name,
    identical: left.identical,
    panel: await panel(page).count(),
  };
  result.dialogs = dialogs;
  result.errors = errors;
  await context.close();
  return result;
}

const launch = () => chromium.launch({ args: ['--disable-partial-raster'] });
const behavior = {};
const queue = ['react', 'rust'].map((side) => async (browser) => {
  behavior[side] = await runBehavior(browser, side);
});
for (const theme of ['light', 'dark'])
  for (const viewport of [
    { width: 1440, height: 900 },
    { width: 390, height: 844 },
  ])
    for (const scenario of scenarios)
      queue.push((browser) =>
        comparePair(browser, { theme, viewport, scenario }),
      );
let version;
try {
  await Promise.all(
    Array.from({ length: workers }, async () => {
      const browser = await launch();
      version = browser.version();
      try {
        for (let job; (job = queue.shift());) await job(browser);
      } finally {
        await browser.close();
      }
    }),
  );
  results.sort((a, b) => a.name.localeCompare(b.name));
} finally {
  await client.dispose();
  await writeFile(
    join(output, 'manifest.json'),
    `${JSON.stringify({ generatedAt: new Date().toISOString(), browser: version, origins, results, behavior }, null, 2)}\n`,
  );
}
assert.deepEqual(behavior.rust, behavior.react);
assert.deepEqual(behavior.react.errors, []);
assert(Object.values(behavior.react.gates).every((gate) => gate.identical));
assert.equal(behavior.react.done.requests, 1);
console.log('BEHAVIOR identical', JSON.stringify(behavior.react));
const exact = results.filter((result) => result.exact).length;
console.log(`${exact}/${results.length} exact`);
assert.equal(exact, results.length);
