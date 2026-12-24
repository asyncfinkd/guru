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
      await probe.verify_g04_evaluation(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g04-evaluation-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  const expected = [
    'GET evaluation/tools',
    'GET evaluation/data',
    'POST evaluation/imports/preview',
    'POST evaluation/imports',
    'DELETE evaluation/imports/{id}',
    'GET evaluation/search/{id}',
    'GET evaluation/direct-report/{id}',
    'GET evaluation/registry/{id}/landings',
    'PUT evaluation/registry/{id}/landings',
    'GET evaluation/approved-comparisons',
    'PUT evaluation/plan-links',
    'POST evaluation/iterations',
    'PUT evaluation/iterations/{id}',
    'DELETE evaluation/iterations/{id}',
    'PUT evaluation/business',
    'PUT evaluation/business/close',
    'GET products/{id}/metrika/ecommerce-visits',
  ];
  const observed = new Set(
    requests.map((request) => request.replace('/api/projects/{id}/', '')),
  );
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(statuses.sort(), [
    401,
    // Unknown imports, group, period and change, and every operation for a stranger.
    ...Array(22).fill(404),
    // An old version of a lead, an old profit basis, no connected counter.
    ...Array(3).fill(409),
    ...Array(6).fill(422),
  ]);
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 17 typed G04A import, report, landing, plan, journal and business operations, expected validation, conflict and not-found responses and no failed transport or page exceptions.`,
  );
} finally {
  await browser.close();
}
