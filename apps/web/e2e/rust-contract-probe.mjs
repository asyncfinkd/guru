import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';

// Serve wasm-bindgen's browser_probe.js and browser_probe_bg.wasm from a
// disposable localhost server; the API must allow this credentialed origin.
const browserOrigin = new URL(
  process.env.GURU_CONTRACT_BROWSER_ORIGIN ?? 'http://127.0.0.1:58203',
);
const apiOrigin = new URL(
  process.env.GURU_CONTRACT_API_ORIGIN ?? 'http://127.0.0.1:58202',
);
for (const url of [browserOrigin, apiOrigin]) {
  assert(
    ['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname),
    'Use a disposable local GURU API and WASM server.',
  );
}
const browser = await chromium.launch();
try {
  const context = await browser.newContext();
  const page = await context.newPage();
  const requests = [];
  const authResponses = [];
  const failures = [];
  const exceptions = [];
  page.on('request', (request) => {
    if (
      new URL(request.url()).origin === apiOrigin.origin &&
      new URL(request.url()).pathname.startsWith('/api/')
    )
      requests.push(request);
  });
  page.on('response', (response) => {
    const url = new URL(response.url());
    if (
      url.origin === apiOrigin.origin &&
      ['/api/auth/register', '/api/auth/login'].includes(url.pathname) &&
      response.ok()
    )
      authResponses.push(response);
  });
  page.on('requestfailed', (request) =>
    failures.push({
      path: new URL(request.url()).pathname,
      failure: request.failure()?.errorText,
    }),
  );
  page.on('pageerror', (error) => exceptions.push(error.message));
  await page.goto(browserOrigin.href, { waitUntil: 'domcontentloaded' });
  await page.evaluate(
    async ({ origin, email, moduleUrl }) => {
      const api = await import(moduleUrl);
      await api.default();
      await api.verify(origin, email);
    },
    {
      origin: apiOrigin.origin,
      moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
      email: `f02-wasm-${randomUUID()}@example.test`,
    },
  );
  assert(
    requests.length >= 30,
    `Expected full API journey, got ${requests.length} requests.`,
  );
  const paths = requests.map((request) => new URL(request.url()).pathname);
  assert(
    paths.includes('/api/auth/register') &&
      paths.includes('/api/auth/login') &&
      paths.includes('/api/auth/logout'),
  );
  const authenticated = await Promise.all(
    requests
      .filter((request) => new URL(request.url()).pathname === '/api/auth/me')
      .map((request) => request.headerValue('cookie')),
  );
  assert(
    authenticated.some(Boolean),
    'Authenticated browser requests never included the session cookie.',
  );
  const setCookies = await Promise.all(
    authResponses.map((response) => response.headerValue('set-cookie')),
  );
  assert(
    setCookies.some((cookie) => /\bHttpOnly\b/i.test(cookie ?? '')),
    'No HttpOnly session cookie from the real API.',
  );
  assert.equal(
    await page.evaluate(() => document.cookie),
    '',
    'Session cookie must remain HttpOnly.',
  );
  assert.deepEqual(failures, []);
  assert.deepEqual(exceptions, []);
  console.log(
    `PASS Chromium ${browser.version()}: ${requests.length} real API requests; typed WASM auth, CRUD, selection, economics and version conflicts; ${browserOrigin.origin === apiOrigin.origin ? 'same-origin' : 'cross-origin'} credentialed cookies, no page exceptions or failed transport.`,
  );
} finally {
  await browser.close();
}
