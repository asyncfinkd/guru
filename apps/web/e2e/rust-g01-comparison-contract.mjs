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
      await probe.verify_g01_comparison(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g01-comparison-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  const expected = [
    'GET company-comparison',
    'POST company-comparison/competitors',
    'PATCH company-comparison/competitors/{id}',
    'POST company-comparison/competitors/{id}/remove',
    'POST company-comparison/finish',
    'PUT company-comparison/found',
    'PUT company-comparison/phrase',
    'GET products/{id}/comparison',
    'POST products/{id}/comparison/competitors',
    'DELETE products/{id}/comparison/competitors/{id}',
    'PATCH products/{id}/comparison/competitors/{id}',
    'PUT products/{id}/comparison/competitors/{id}/found',
    'POST products/{id}/comparison/finish',
    'PUT products/{id}/comparison/own',
    'PUT products/{id}/comparison/selected',
    'GET target-audience',
    'POST target-audience/segments',
    'PATCH target-audience/segments/{id}',
    'POST target-audience/segments/{id}/approve',
    'POST target-audience/segments/{id}/duplicate',
    'PUT target-audience/segments/{id}/link',
    'POST target-audience/segments/{id}/remove',
    'PUT customer-lifecycle',
    'GET market-assessment',
    'PUT market-assessment',
  ];
  const observed = new Set(
    requests.map((request) => request.replace('/api/projects/{id}/', '')),
  );
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(statuses.sort(), [
    401,
    ...Array(10).fill(404),
    409,
    ...Array(19).fill(422),
  ]);
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 25 typed G01 comparison, audience, lifecycle and market operations, expected conflict/validation/not-found responses and no failed transport or page exceptions.`,
  );
} finally {
  await browser.close();
}
