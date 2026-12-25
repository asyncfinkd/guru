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
    if (url.origin === apiOrigin.origin)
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
      await probe.verify_g06_reports(origin, email);
    },
    {
      origin: apiOrigin.origin,
      email: `f02-g06-reports-wasm-${randomUUID()}@example.test`,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
    },
  );
  const project = '/api/projects/{id}';
  const expected = [
    'GET /healthz',
    'GET /readyz',
    `GET ${project}/report`,
    `GET ${project}/report/export.csv`,
    `GET ${project}/report/baseline`,
    `POST ${project}/report/baseline/checkpoints`,
    `POST ${project}/report/forecast-changes`,
    `PUT ${project}/journal/tasks/{id}/field`,
    `PUT ${project}/journal/tasks/{id}/status`,
    `PUT ${project}/journal/tasks/{id}/position`,
    `DELETE ${project}/journal/tasks/{id}`,
    `GET ${project}/journal/export.csv`,
    `GET ${project}/site-images/{id}`,
  ];
  const observed = new Set(requests);
  for (const operation of expected)
    assert(observed.has(operation), `Missing actual operation ${operation}`);
  assert.deepEqual(statuses.sort(), [
    // Without a session.
    ...Array(2).fill(401),
    // Unknown tasks, forecast and image, and every operation for a stranger.
    ...Array(21).fill(404),
    ...Array(3).fill(422),
  ]);
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 13 typed G06A report, baseline, journal, CSV, site image and health operations, expected validation and access answers`,
  );
} finally {
  await browser.close();
}
