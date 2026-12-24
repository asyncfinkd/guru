// Shared steps of the G00 behavior journeys: one signed-in Gate 0 page with a
// fresh project, its recorded project writes and an in-flight request tracker.
import assert from 'node:assert/strict';
import { localVisualOrigin } from './visual-browser.mjs';

export const origins = {
  react: localVisualOrigin(
    process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5402',
  ).origin,
  rust: localVisualOrigin(
    process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5403',
  ).origin,
};

export async function register(browser, account) {
  const context = await browser.newContext();
  const registered = await context.request.post(
    origins.react + '/api/auth/register',
    { data: account },
  );
  assert(registered.ok(), await registered.text());
  await context.close();
}

export async function openGate0(browser, origin, account, name) {
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  const writes = [];
  // In the order they were sent: saves of two forms may finish in any order.
  page.on('request', async (request) => {
    if (!['PUT', 'PATCH', 'POST', 'DELETE'].includes(request.method())) return;
    const url = new URL(request.url());
    if (!url.pathname.startsWith('/api/projects/')) return;
    const write = {
      method: request.method(),
      path: url.pathname.replace(/[0-9a-f-]{36}/g, ':id'),
      ifMatch: request.headers()['if-match'] ?? null,
      status: null,
    };
    writes.push(write);
    // A failed step closes the page; its own error is the one to report.
    const response = await request.response().catch(() => null);
    write.status = response?.status() ?? null;
  });
  const api = async (path, method = 'GET', data, version) => {
    const response = await context.request.fetch(origin + '/api' + path, {
      method,
      data,
      headers: version === undefined ? {} : { 'If-Match': String(version) },
    });
    assert(response.ok(), `${method} ${path}: ${await response.text()}`);
    return response.status() === 204 ? null : response.json();
  };
  const login = await context.request.post(origin + '/api/auth/login', {
    data: { email: account.email, password: account.password },
  });
  assert(login.ok(), await login.text());
  const project = await api('/projects', 'POST', { name });
  const root = `/projects/${project.id}`;
  const blur = () => page.evaluate(() => document.activeElement?.blur());
  const block = (key) => page.locator(`#gate0-block-${key}`);
  const settle = () =>
    page.waitForFunction(
      () => document.querySelectorAll('main [aria-busy="true"]').length === 0,
    );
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
    // A request caused by the last input may not have been reported yet.
    lastChange = Date.now();
    const busy = () => inFlight > 0 || Date.now() - lastChange < 500;
    while (busy()) {
      await page.waitForTimeout(50);
      // On a loaded machine the page may still be handling the last answer and
      // send its refresh later. This comes after its waiting timers and a frame,
      // which do not run while a test has paused the clock.
      if (!busy())
        await Promise.race([
          page.evaluate(
            () =>
              new Promise((done) =>
                setTimeout(() => requestAnimationFrame(() => setTimeout(done))),
              ),
          ),
          page.waitForTimeout(3000),
        ]);
    }
  };
  return {
    context,
    page,
    errors,
    writes,
    api,
    root,
    blur,
    block,
    settle,
    quiet,
  };
}

/** A slow click that starts with the blur of an edited field: the save and the
 * refresh it causes finish before the button is released. */
export async function pressDuringRefresh(page, root, quiet, locator) {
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
}

/** Run `step` while the page gets no animation frame: a field that React focuses
 * on mount must be focused without one, or the first key or blur is lost. */
export async function withoutFrames(page, step) {
  await page.evaluate(() => {
    const request = window.requestAnimationFrame;
    const held = [];
    window.requestAnimationFrame = (callback) => held.push(callback);
    window.g00ReleaseFrames = () => {
      window.requestAnimationFrame = request;
      for (const callback of held) request.call(window, callback);
    };
  });
  try {
    return await step();
  } finally {
    await page.evaluate(() => window.g00ReleaseFrames());
  }
}

/** The ids of Playwright's clock do not fit into the 32 bits in which the WASM
 * bindings keep a timer id, so Rust could not clear a timer. Give small ids, as
 * browsers do. */
export async function installClock(page) {
  await page.clock.install();
  await page.addInitScript(() => {
    const { setTimeout: start, clearTimeout: stop } = window;
    const ids = new Map();
    let last = 0;
    window.setTimeout = (...args) => {
      last += 1;
      ids.set(last, start.apply(window, args));
      return last;
    };
    window.clearTimeout = (id) => {
      stop.call(window, ids.get(id));
      ids.delete(id);
    };
  });
}

/** Run a step with the page's clock paused: what a timer removes soon, such as
 * «Скопировано», is still there when a slow machine reads the page. */
export async function withClockPaused(page, run) {
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
  await run();
  await page.clock.resume();
}
