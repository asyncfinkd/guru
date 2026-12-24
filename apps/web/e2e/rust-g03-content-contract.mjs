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
      await probe.verify_g03_content(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g03-content-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  // The company's operations; a product has the same ones under its own path.
  const scoped = [
    'GET implementation/message',
    'GET implementation/message/logic',
    'PUT implementation/message/variant',
    'PUT implementation/message/choice',
    'GET implementation/message/creative',
    'PUT implementation/message/creative',
    'GET implementation/plan',
    'GET implementation/plan/visualization',
    'PUT implementation/plan/period',
    'PUT implementation/plan/base',
    'POST implementation/plan/activities',
    'PATCH implementation/plan/activities/{id}',
    'DELETE implementation/plan/activities/{id}',
    'PUT implementation/plan/activities/{id}/creative',
    'GET implementation/plan/materials',
    'PUT implementation/plan/materials',
  ];
  const expected = [
    ...scoped,
    ...scoped.map((operation) => operation.replace(' ', ' products/{id}/')),
    'PUT implementation/plan/tools',
    'GET implementation/tools',
    'PUT implementation/tools/service',
    'PUT implementation/plan/articles/{id}',
    'GET implementation/blog',
    'POST implementation/blog/articles',
    'PATCH implementation/blog/articles/{id}',
    'GET calendar',
    'POST calendar/events',
    'PUT calendar/events/{id}',
    'POST calendar/events/{id}/actions',
    'PUT calendar/plans',
    'PUT calendar/note',
  ];
  const observed = new Set(
    requests.map((request) => request.replace('/api/projects/{id}/', '')),
  );
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(statuses.sort(), [
    401,
    // Every operation for a stranger, two removed activities, an unknown article.
    ...Array(48).fill(404),
    ...Array(6).fill(409),
    ...Array(24).fill(422),
  ]);
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 45 typed G03A message, creative, plan, tool, material, blog and calendar operations, expected validation, conflict and not-found responses and no failed transport or page exceptions.`,
  );
} finally {
  await browser.close();
}
