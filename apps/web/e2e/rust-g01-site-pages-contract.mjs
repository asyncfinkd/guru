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
      await probe.verify_g01_site_pages(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g01-site-pages-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  const expected = [
    'POST site-images',
    'PUT site-audit/cards/blog/decision',
    'PUT site-audit/cards/catalog-hub/decision',
    'PUT site-audit/cards/not-found/page-needed',
    'PATCH site-audit/cards/home/fields',
    'PATCH site-audit/cards/about/fields',
    'PATCH site-audit/cards/cookie/fields',
    'POST site-audit/cards/home/cases',
    'PATCH site-audit/cards/home/cases/{id}',
    'POST site-audit/cards/home/cases/{id}/remove',
    'PUT site-audit/cards/catalog-hub/links',
    'POST site-audit/cards/catalog-hub/links/approve',
    'PUT site-audit/categories/{id}/description',
    'POST site-audit/categories/{id}/move',
    'POST site-audit/categories/{id}/products/{id}/move',
    'POST site-audit/category-pages',
    'PUT site-audit/category-pages/{id}/name',
    'PUT site-audit/category-pages/{id}/page-needed',
    'PATCH site-audit/category-pages/{id}/fields',
    'POST site-audit/category-pages/{id}/links',
    'POST site-audit/category-pages/{id}/remove',
    'POST site-audit/landing-pages',
    'PUT site-audit/landing-pages/{id}/name',
    'PUT site-audit/landing-pages/{id}/page-needed',
    'PATCH site-audit/landing-pages/{id}/fields',
    'POST site-audit/landing-pages/{id}/remove',
    'POST site-audit/cookie/approve',
    'PUT site-audit/tilda',
  ];
  const observed = new Set(
    requests.map((request) => request.replace('/api/projects/{id}/', '')),
  );
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(statuses.sort(), [
    401,
    ...Array(19).fill(404),
    ...Array(28).fill(422),
  ]);
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 25 typed G01 site audit card, case, link, category, landing, cookie, Tilda and image upload operations, expected validation/not-found responses and no failed transport or page exceptions.`,
  );
} finally {
  await browser.close();
}
