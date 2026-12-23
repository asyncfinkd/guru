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
      await probe.verify_g01_site_audit(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g01-site-audit-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  const expected = [
    'GET site-audit',
    'POST site-audit/product-pages/{id}',
    'PATCH site-audit/product-pages/{id}/fields',
    'POST site-audit/product-pages/{id}/photos',
    'PUT site-audit/product-pages/{id}/photos/main',
    'POST site-audit/product-pages/{id}/photos/remove',
    'POST site-audit/product-pages/{id}/conditions',
    'PATCH site-audit/product-pages/{id}/conditions/{id}',
    'POST site-audit/product-pages/{id}/conditions/{id}/remove',
    'POST site-audit/product-pages/{id}/copy',
    'PUT site-audit/product-pages/{id}/sections/reviews/decision',
    'PUT site-audit/product-pages/{id}/sections/delivery/decision',
    'PUT site-audit/product-cards/product-card/decision',
    'PUT site-audit/product-cards/service-page/decision',
    'POST site-audit/service-pages/{id}',
    'PUT site-audit/service-pages/{id}/page-needed',
    'PATCH site-audit/service-pages/{id}/fields',
    'PUT site-audit/semantics',
    'POST site-audit/semantics/import/preview',
    'POST site-audit/semantics/import',
    'POST site-audit/semantics/analyze',
    'GET site-audit/semantics/sources',
    'POST site-audit/semantics/pick',
  ];
  const observed = new Set(
    requests.map((request) => request.replace('/api/projects/{id}/', '')),
  );
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(statuses.sort(), [
    401,
    ...Array(17).fill(404),
    ...Array(14).fill(422),
  ]);
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 21 typed G01 site audit product/service page and page semantics operations, expected validation/not-found responses and no failed transport or page exceptions.`,
  );
} finally {
  await browser.close();
}
