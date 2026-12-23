// Shared runner of the paired G00 React/Rust verifications against one isolated
// local API. Every capture seeds its own project with identical data, so
// server-side writes (saves, conflicts) never leak between sides. Targets are
// compared with exact decoded RGBA, without masks or tolerance.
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
  email: `g00-pair-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 0',
};
const results = { account: account.email, pairs: [] };

export async function api(
  context,
  origin,
  path,
  method = 'GET',
  data,
  version,
) {
  const response = await context.request.fetch(origin + '/api' + path, {
    method,
    data,
    headers: version === undefined ? {} : { 'If-Match': String(version) },
  });
  assert(response.ok(), `${method} ${path}: ${await response.text()}`);
  return response.status() === 204 ? null : response.json();
}

export const block = (page, key) => page.locator(`#gate0-block-${key}`);

export async function loaded(page) {
  await page.waitForFunction(
    () => document.querySelectorAll('main [aria-busy="true"]').length === 0,
  );
}

export async function open(page, keys) {
  for (const key of keys) {
    const details = block(page, key);
    if (!(await details.evaluate((d) => d.open)))
      await details.locator(':scope > summary').click();
    // The toggle event mounts the body; until then nothing is busy yet.
    await details.locator(':scope > div > *').first().waitFor();
  }
  await loaded(page);
}

export async function blur(page) {
  await page.evaluate(() => document.activeElement?.blur());
}

export const isPut = (path) => (request) =>
  request.method() === 'PUT' && request.url().endsWith(path);

const isGet = (path) => (url, request) =>
  request.method() === 'GET' && url.pathname.endsWith(path);

/** Route matching GETs of this project to `handler`. */
export async function routeGets(page, seeded, paths, handler) {
  await page.route('**/api' + seeded.root + '/**', async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (paths.some((path) => isGet(seeded.root + path)(url, request)))
      return handler(route);
    return route.fallback();
  });
}
export const hold = () => new Promise(() => {});
export const serverError = (route) =>
  route.fulfill({
    status: 500,
    json: { error: { code: 'internal', message: 'Внутренняя ошибка.' } },
  });

/** The visible part of the main column, for panels portalled to the body. */
const mainInViewport = (page) =>
  page.evaluate(() => {
    const box = document.querySelector('main').getBoundingClientRect();
    const top = Math.max(0, box.top);
    return {
      x: box.left,
      y: top,
      width: document.documentElement.clientWidth - box.left,
      height: Math.min(innerHeight, box.bottom) - top,
    };
  });

async function capture(
  suite,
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
    const seeded = await suite.seed(opened.context, origin, scenario);
    await scenario.before?.({ ...opened, origin, seeded });
    const settle = () =>
      settleVisualPage(opened.page, {
        waitForNetworkIdle: !scenario.pending,
      });
    await opened.page.goto(origin + seeded.root + '/gates/starting-point');
    await (scenario.ready ?? suite.ready)(opened.page).waitFor({
      timeout: 60000,
    });
    await settle();
    await scenario.action({ ...opened, origin, seeded });
    if (!scenario.pending) await loaded(opened.page);
    await settle();
    const element = (scenario.section ?? suite.section)(opened.page);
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
    // A floating panel follows its anchor: bring that to the middle first.
    await scenario.floating?.(opened.page).evaluate((node) => {
      node.scrollIntoView({ block: 'center' });
    });
    await settle();
    const documentOffset = await offset();
    const target = scenario.target?.(opened.page) ?? element;
    const box = await target.boundingBox();
    const options = { animations: 'disabled', caret: 'hide', scale: 'css' };
    const bytes = scenario.floating
      ? await opened.page.screenshot({
          ...options,
          clip: await mainInViewport(opened.page),
        })
      : await target.screenshot(options);
    const state = await target.evaluate((node) => ({
      theme: document.documentElement.dataset.theme,
      font: getComputedStyle(document.body).fontFamily,
      open: [...node.querySelectorAll('details[open] > summary')].map((e) =>
        e.innerText.trim(),
      ),
      // A segment option's value is an id of this side's own project.
      inputs: [...node.querySelectorAll('input, select, textarea')].map((e) =>
        e.matches('select')
          ? e.selectedOptions[0]?.text
          : e.matches('[type="checkbox"], [type="radio"]')
            ? e.checked
            : e.value,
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

async function comparePair(
  suite,
  browser,
  comparer,
  { theme, viewport, scenario },
) {
  const name = `${theme}-${viewport.width}-${scenario.name}`;
  // The reference must be reproducible: capture it twice at once, then again
  // until two consecutive captures are byte-identical.
  const reference = () =>
    capture(suite, browser, reactOrigin, theme, viewport, scenario, false);
  const attempts = await Promise.all([reference(), reference()]);
  const hashes = () => attempts.map((attempt) => digest(attempt.bytes));
  const repeated = () => hashes().at(-1) === hashes().at(-2);
  while (!repeated() && attempts.length < 4) attempts.push(await reference());
  const reproducible = repeated();
  const referenceAttempts = hashes();
  const react = attempts.at(-1);
  const rust = await capture(
    suite,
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
    JSON.stringify(react.box) === JSON.stringify(rust.box);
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

/**
 * Capture and compare every scenario of a suite: `seed(context, origin,
 * scenario)` returns the project's `{ root }`, `ready` and `section` are
 * locators of the loaded page and of the compared element.
 */
export async function runPairs(suite) {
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
        suite.scenarios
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
            await comparePair(suite, browser, comparer, job).catch((error) => {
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

  const failed = results.pairs.filter(
    (p) =>
      p.comparison.differingPixels !== 0 || !p.stateEqual || !p.reproducible,
  );
  assert.equal(failed.length, 0, `${failed.length} differing pairs`);
  console.log(`${results.pairs.length} exact pairs.`);
}
