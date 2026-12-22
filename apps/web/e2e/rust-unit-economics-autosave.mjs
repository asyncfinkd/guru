import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const origin = new URL(
  process.env.GURU_AUTOSAVE_PROBE_ORIGIN || 'http://127.0.0.1:58208',
);
const api = new URL(
  process.env.GURU_AUTOSAVE_API_ORIGIN || 'http://127.0.0.1:58206',
);
for (const url of [origin, api]) {
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));
}
const browser = await chromium.launch();
const context = await browser.newContext();
const first = await context.newPage();
const second = await context.newPage();
const requests = [];
let fixture;
const observe = (page) =>
  page.on('request', (request) => {
    if (
      request.method() === 'PUT' &&
      request.url().endsWith('/unit-economics')
    ) {
      requests.push({
        version: request.headers()['if-match'],
        model: request.postDataJSON(),
      });
    }
  });
observe(first);
observe(second);
async function open(page) {
  await page.goto(origin.origin);
  await page.evaluate(async () => {
    const probe = await import(new URL('probe.js', location.href).href);
    await probe.default();
    probe.init_executor();
    window.autosaveProbe = probe;
  });
}
async function mount(page) {
  await page.evaluate(
    ({ apiOrigin, fixture }) =>
      window.autosaveProbe.mount(
        apiOrigin,
        fixture.user,
        fixture.project,
        fixture.product,
      ),
    { apiOrigin: api.origin, fixture },
  );
}
const state = (page) =>
  page.evaluate(() => JSON.parse(window.autosaveProbe.state()));
const change = (page, field, value, immediate = false) =>
  page.evaluate(
    ({ field, value, immediate }) =>
      window.autosaveProbe.change(field, value, immediate),
    { field, value, immediate },
  );
const wait = (page, predicate, arg) => page.waitForFunction(predicate, arg);
const saved = (page, version) =>
  wait(
    page,
    (version) => {
      const s = JSON.parse(window.autosaveProbe.state());
      return s.version > version && !s.saving && s.error === null;
    },
    version,
  );
try {
  await open(first);
  fixture = JSON.parse(
    await first.evaluate(
      ({ apiOrigin, email }) => window.autosaveProbe.fixture(apiOrigin, email),
      { apiOrigin: api.origin, email: `autosave-${Date.now()}@example.test` },
    ),
  );
  const key = `guru:unit-economics-draft:${fixture.user}:${fixture.project}:${fixture.product}`;
  const endpoint = `${api.origin}/api/projects/${fixture.project}/products/${fixture.product}/unit-economics`;
  await mount(first);
  const initial = await state(first);
  await change(first, 'price', '1700');
  const persisted = await first.evaluate(
    (key) => JSON.parse(sessionStorage.getItem(key)),
    key,
  );
  assert.equal(persisted.model.pricing.actual, '1700');
  assert.equal(persisted.delay, 500);
  assert.equal(requests.length, 0, 'debounced edit has not sent a request');
  await open(first);
  await mount(first);
  assert.equal((await state(first)).price, '1700');
  await saved(first, initial.version);
  const recovered = await state(first);
  assert.equal(recovered.price, '1700');
  assert.equal(
    await first.evaluate((key) => sessionStorage.getItem(key), key),
    null,
  );

  // Keep the first real API response pending while a new edit is entered.
  let release;
  const hold = new Promise((resolve) => {
    release = resolve;
  });
  let captured;
  const responseHeld = new Promise((resolve) => {
    captured = resolve;
  });
  let holdNext = true;
  await first.route(endpoint, async (route) => {
    if (route.request().method() !== 'PUT' || !holdNext)
      return route.continue();
    holdNext = false;
    const response = await route.fetch();
    assert.equal(response.status(), 200);
    captured();
    await hold;
    await route.fulfill({ response });
  });
  try {
    await change(first, 'price', '1900', true);
    await Promise.race([
      responseHeld,
      new Promise((_, reject) =>
        setTimeout(
          () => reject(new Error('No pending save response')),
          15_000,
        ).unref(),
      ),
    ]);
    const before = requests.length;
    await change(first, 'fee', '14', true);
    assert.equal(
      requests.length,
      before,
      'second save waits for the pending response',
    );
    release();
    await wait(first, () => {
      const s = JSON.parse(window.autosaveProbe.state());
      return (
        s.price === '1900' && s.fee === '14' && !s.saving && s.error === null
      );
    });
    assert.deepEqual(
      requests.slice(-2).map((request) => request.version),
      [String(recovered.version), String(recovered.version + 1)],
    );
  } finally {
    release();
    await first.unroute(endpoint);
  }
  await open(second);
  await mount(second);
  const common = await state(second);
  await change(first, 'price', '2100', true);
  await saved(first, common.version);
  await change(second, 'fee', '16', true);
  await wait(
    second,
    () => JSON.parse(window.autosaveProbe.state()).error === 409,
  );
  assert.equal((await state(second)).fee, '16');
  assert.equal((await state(second)).conflict, common.version + 1);
  await second.evaluate(() => window.autosaveProbe.use_saved());
  assert.equal((await state(second)).price, '2100');
  assert.equal((await state(second)).fee, '14');
  assert.equal(
    await second.evaluate((key) => sessionStorage.getItem(key), key),
    null,
  );

  // A transport failure retains the draft and can be retried.
  let failNext = true;
  await second.route(endpoint, (route) => {
    if (route.request().method() === 'PUT' && failNext) {
      failNext = false;
      return route.abort();
    }
    return route.continue();
  });
  await change(second, 'fee', '18', true);
  await wait(
    second,
    () => JSON.parse(window.autosaveProbe.state()).error === 0,
  );
  assert.equal(
    await second.evaluate(
      (key) => JSON.parse(sessionStorage.getItem(key)).model.pricing.fees,
      key,
    ),
    '18',
  );
  const retryVersion = (await state(second)).version;
  await second.evaluate(() => window.autosaveProbe.retry());
  await saved(second, retryVersion);
  await second.unroute(endpoint);
  assert.equal((await state(second)).fee, '18');

  // Closing a form or ending its session must not start a debounced write.
  const count = requests.length;
  await change(second, 'price', '2200');
  await second.evaluate(() => window.autosaveProbe.close());
  await second.waitForTimeout(650);
  assert.equal(requests.length, count);
  await open(second);
  await mount(second);
  await second.evaluate(() => window.autosaveProbe.end_session());
  await second.waitForTimeout(650);
  assert.equal(requests.length, count);
  console.log(
    'Real WASM autosave: immediate reload, serialized edits, If-Match, concurrent-tab conflict, retry, mount and session cleanup verified',
  );
} finally {
  await browser.close();
}
