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
      await probe.verify_g05_forecast(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g05-forecast-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  // The company's operations; a product has the same ones under its own path.
  const scoped = [
    'GET company',
    'PUT company/period',
    'GET company/funnel',
    'GET company/aladdin',
    'POST company/aladdin/confirm',
    'POST company/aladdin/reset',
  ];
  const expected = [
    ...scoped,
    ...scoped.map((operation) => operation.replace('company', 'products/{id}')),
    'GET campaign-locks',
    'POST campaign-locks',
    'GET products/{id}/learning',
    'POST products/{id}/learning/lock',
    'POST products/{id}/learning/{id}/journal',
    'POST products/{id}/learning/{id}/close',
  ];
  const observed = new Set(
    requests.map((request) =>
      request.replace('/api/projects/{id}/forecast/', ''),
    ),
  );
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(statuses.sort(), [
    401,
    // An unknown lock and every operation for a stranger.
    ...Array(21).fill(404),
    ...Array(20).fill(422),
  ]);
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 18 typed G05A forecast, funnel, recommendation, campaign lock and learning operations, expected validation, conflict and not-found responses and no failed transport or page exceptions.`,
  );
} finally {
  await browser.close();
}
