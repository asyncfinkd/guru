import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';

const browserOrigin = new URL(
  process.env.GURU_QUERY_BROWSER_ORIGIN ?? 'http://127.0.0.1:58207',
);
const apiOrigin = new URL(
  process.env.GURU_QUERY_API_ORIGIN ?? 'http://127.0.0.1:58206',
);
for (const url of [browserOrigin, apiOrigin])
  assert(
    ['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname),
    'Use a disposable local API and WASM server.',
  );
const browser = await chromium.launch();
try {
  const context = await browser.newContext();
  const page = await context.newPage();
  const requests = [];
  const responses = [];
  const errors = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (url.origin === apiOrigin.origin && url.pathname.startsWith('/api/'))
      requests.push({
        method: request.method(),
        path: url.pathname,
        query: url.search,
      });
  });
  page.on('response', (response) => {
    const url = new URL(response.url());
    if (url.origin === apiOrigin.origin && url.pathname.startsWith('/api/'))
      responses.push({ path: url.pathname, status: response.status() });
  });
  page.on('console', (message) => {
    if (message.type() === 'error') console.error(message.text());
  });
  page.on('pageerror', (error) => {
    errors.push(error.message);
    console.error(error.stack ?? error.message);
  });
  page.on('requestfailed', (request) =>
    errors.push(
      `${new URL(request.url()).pathname}: ${request.failure()?.errorText}`,
    ),
  );
  await page.goto(browserOrigin.href, { waitUntil: 'domcontentloaded' });
  await page.evaluate(
    async ({ apiOrigin, moduleUrl, email }) => {
      const probe = await import(moduleUrl);
      await probe.default();
      probe.mount_probe(apiOrigin, email);
    },
    {
      apiOrigin: apiOrigin.origin,
      moduleUrl: new URL('/query_probe.js', browserOrigin).href,
      email: `query-${randomUUID()}@example.test`,
    },
  );
  await page.waitForFunction(
    () => {
      const result = document.querySelector('#query-probe-result');
      return (
        result &&
        (result.textContent === 'passed' ||
          result.textContent.startsWith('failed:'))
      );
    },
    null,
    { timeout: 60000 },
  );
  assert.equal(await page.locator('#query-probe-result').innerText(), 'passed');
  const count = (pattern) =>
    requests.filter((r) => r.method === 'GET' && pattern.test(r.path));
  const detail = count(/^\/api\/projects\/[0-9a-f-]{36}$/);
  assert.equal(
    new Set(detail.map((r) => r.path)).size,
    3,
    'Expected three distinct scoped projects across two accounts.',
  );
  assert.equal(
    detail.length,
    3,
    'Two observers or rapid scope changes duplicated live project fetches.',
  );
  assert.equal(
    count(/^\/api\/auth\/me$/).length,
    1,
    'Anonymous Me should not retry; authenticated Me is seeded.',
  );
  assert.equal(
    count(/^\/api\/gates$/).length,
    1,
    'Gate definitions should deduplicate cached reads.',
  );
  const sidebar = count(/^\/api\/projects\/[0-9a-f-]{36}\/sidebar$/);
  const summary = count(/^\/api\/projects\/[0-9a-f-]{36}\/unit-economics$/);
  const firstProject = detail[0].path;
  assert.equal(
    sidebar.filter((r) => r.path === `${firstProject}/sidebar`).length,
    2,
    'Mutation should invalidate sidebar exactly once.',
  );
  assert.equal(
    summary.filter((r) => r.path === `${firstProject}/unit-economics`).length,
    2,
    'Unit Economics save should invalidate company summary exactly once.',
  );
  const navigator = count(/^\/api\/projects\/[0-9a-f-]{36}\/navigator$/);
  assert(
    navigator.some((request) => request.query === ''),
    'Company navigator request missing.',
  );
  assert(
    navigator.some((request) =>
      new URLSearchParams(request.query).has('product_id'),
    ),
    'Product navigator request missing.',
  );
  const business = requests.filter(
    (request) =>
      request.method === 'GET' &&
      request.path === `${firstProject}/evaluation/business`,
  );
  assert.equal(
    business.length,
    4,
    'Unit Economics mutation must refresh both canonical and variant business scopes exactly once.',
  );
  assert.equal(
    business.filter(
      ({ query }) => new URLSearchParams(query).get('variants') === 'true',
    ).length,
    2,
  );
  assert.equal(
    business.filter(({ query }) => !new URLSearchParams(query).has('variants'))
      .length,
    2,
  );
  assert.equal(
    count(
      /^\/api\/projects\/[0-9a-f-]{36}\/products\/[0-9a-f-]{36}\/foundation$/,
    ).length,
    2,
  );
  assert.equal(
    count(/^\/api\/projects\/[0-9a-f-]{36}\/customer-lifecycle$/).length,
    2,
  );
  assert.equal(
    count(/^\/api\/projects\/[0-9a-f-]{36}\/journal$/).length,
    3,
    'Journal save should update cache without duplicate journal reads.',
  );
  assert.equal(
    requests.filter(
      ({ method, path }) =>
        method === 'PUT' && path.endsWith('/product-selection'),
    ).length,
    1,
  );
  assert.deepEqual(
    responses.filter(({ status }) => status >= 400),
    [{ path: '/api/auth/me', status: 401 }],
    'Only the initial anonymous session should return an HTTP error.',
  );
  assert.deepEqual(errors, []);
  console.log(
    `PASS Chromium ${browser.version()}: real scoped queries, ${requests.length} API requests, duplicate observers deduplicated, exact invalidation, focus, retry/error retention, GC, stale version and account isolation.`,
  );
} finally {
  await browser.close();
}
