import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';

const apiOrigin = new URL(
  process.env.GURU_CONTRACT_API_ORIGIN ?? 'http://127.0.0.1:58206',
);
const browserOrigin = new URL(
  process.env.GURU_CONTRACT_BROWSER_ORIGIN ?? 'http://127.0.0.1:58207',
);
for (const url of [apiOrigin, browserOrigin])
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));
const browser = await chromium.launch();
try {
  const context = await browser.newContext();
  const page = await context.newPage();
  const requests = [];
  const failures = [];
  const exceptions = [];
  const statuses = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (url.origin === apiOrigin.origin && url.pathname.startsWith('/api/'))
      requests.push(
        `${request.method()} ${url.pathname.replaceAll(/[0-9a-f]{8}-[0-9a-f-]{27}/g, '{id}')}`,
      );
  });
  page.on('response', (response) => {
    if (
      new URL(response.url()).origin === apiOrigin.origin &&
      response.status() >= 400
    )
      statuses.push(response.status());
  });
  page.on('requestfailed', (request) =>
    failures.push(request.failure()?.errorText),
  );
  page.on('pageerror', (error) => exceptions.push(error.message));
  await page.goto(browserOrigin.href, { waitUntil: 'domcontentloaded' });
  await page.evaluate(
    async ({ origin, email, moduleUrl }) => {
      const probe = await import(moduleUrl);
      await probe.default();
      await probe.verify_g00_product(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g00-product-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  const expected = [
    'GET products/{id}/goal',
    'PUT products/{id}/goal',
    'GET products/{id}/jtbd',
    'POST products/{id}/jtbd',
    'PATCH jtbd/{id}',
    'DELETE jtbd/{id}',
    'GET products/{id}/segments',
    'PUT products/{id}/segments',
    'GET products/{id}/positioning',
    'PUT products/{id}/positioning',
    'DELETE products/{id}/positioning',
    'GET products/{id}/description',
    'PUT products/{id}/description',
    'POST products/{id}/description/approve',
    'GET products/{id}/usp',
    'PUT products/{id}/usp',
    'DELETE products/{id}/usp',
    'GET offers',
    'POST offers',
    'PATCH offers/{id}',
    'GET products/{id}/offers',
    'GET product-offers',
    'POST products/{id}/offers',
    'PATCH product-offers/{id}',
    'DELETE product-offers/{id}',
    'GET keywords',
    'POST keywords',
    'POST keywords/generate',
    'POST keywords/import',
    'PATCH keywords/{id}',
    'POST keywords/{id}/confirm',
    'DELETE keywords/{id}',
    'GET products/{id}/keywords',
    'POST products/{id}/keywords',
    'POST products/{id}/keywords/generate',
    'POST products/{id}/keywords/import',
    'POST products/{id}/keywords/{id}/owner',
  ];
  const observed = new Set(
    requests.map((request) => request.replace('/api/projects/{id}/', '')),
  );
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(
    statuses.sort(),
    [401, 404, 409, 409, 409, 409, 409, 409, 409, 422, 422],
  );
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 37 typed G00 product, keyword and offer operations, expected conflict/validation/not-found responses and no failed transport or page exceptions.`,
  );
} finally {
  await browser.close();
}
