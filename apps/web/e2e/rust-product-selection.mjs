import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const origin = new URL(
  process.env.GURU_SELECTION_PROBE_ORIGIN || 'http://127.0.0.1:58208',
);
const api = new URL(
  process.env.GURU_SELECTION_API_ORIGIN || 'http://127.0.0.1:58206',
);
for (const url of [origin, api])
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));
const browser = await chromium.launch();
const page = await browser.newPage();
const requests = [];
const release = [];
const arrivals = [];
const problems = [];
page.on('pageerror', (error) => problems.push(error.message));
const untilText = (selector, text) =>
  page.waitForFunction(
    ({ selector, text }) =>
      document.querySelector(selector)?.textContent === text,
    { selector, text },
  );
const arrive = () =>
  Promise.race([
    new Promise((resolve) => arrivals.push(resolve)),
    new Promise((_, reject) =>
      setTimeout(
        () => reject(new Error('No selection request')),
        15_000,
      ).unref(),
    ),
  ]);
try {
  await page.goto(origin.origin);
  await page.evaluate(
    async ({ apiOrigin, email }) => {
      const probe = await import(new URL('probe.js', location.href).href);
      await probe.default();
      probe.mount_probe(apiOrigin, email);
    },
    { apiOrigin: api.origin, email: `selection-${Date.now()}@example.test` },
  );
  await untilText('#visible', 'A');
  const project = await page
    .locator('[data-project]')
    .getAttribute('data-project');
  const endpoint = `${api.origin}/api/projects/${project}/product-selection`;
  let rejectNext = false;
  await page.route(endpoint, async (route) => {
    if (route.request().method() !== 'PUT') return route.continue();
    const selection = route.request().postDataJSON();
    requests.push(selection.product_id);
    if (rejectNext) {
      rejectNext = false;
      return route.abort();
    }
    const response = await route.fetch();
    assert.equal(response.status(), 200);
    const pending = new Promise((resolve) => release.push(resolve));
    arrivals.shift()?.();
    await pending;
    await route.fulfill({ response });
  });
  let arrived = arrive();
  await page.locator('[data-product=B]').click();
  await arrived;
  await untilText('#visible', 'B');
  await untilText('#saved', 'A');
  await page.locator('#remount').click();
  await page.locator('#remount').click();
  await untilText('#visible', 'B');
  await page.locator('[data-product=C]').click();
  await untilText('#visible', 'C');
  assert.equal(requests.length, 1);
  arrived = arrive();
  release.shift()();
  await arrived;
  await untilText('#saved', 'B');
  await untilText('#visible', 'C');
  assert.equal(requests.length, 2);
  release.shift()();
  await untilText('#saved', 'C');
  await untilText('#visible', 'C');
  assert.notEqual(requests[0], requests[1]);

  rejectNext = true;
  await page.locator('[data-product=D]').click();
  await page.waitForFunction(
    () => document.querySelector('#visible')?.textContent === 'C',
  );
  await untilText('#saved', 'C');
  assert.equal(requests.length, 3);

  arrived = arrive();
  await page.locator('[data-product=B]').click();
  await arrived;
  await page.locator('[data-product=D]').click();
  await untilText('#visible', 'D');
  await page.locator('#end-session').click();
  await untilText('#visible', '');
  release.shift()();
  await page.waitForTimeout(300);
  assert.equal(
    requests.length,
    4,
    'queued old-session selection must not start',
  );
  assert.deepEqual(problems, []);
  await untilText('#error', '');
  console.log(
    'Selection queue: real server order, optimistic choice through picker remount, error fallback and old-session cancellation verified',
  );
} finally {
  for (const finish of release) finish();
  await browser.close();
}
