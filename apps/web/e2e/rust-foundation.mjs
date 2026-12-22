import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const base = new URL(process.env.GURU_RUST_WEB_URL || 'http://127.0.0.1:5187');
const expectedApi = process.env.GURU_EXPECT_API_ORIGIN || base.origin;
const project = '01a24c15-e190-7734-8a3b-cf79f1daa46a';
const browser = await chromium.launch();
const context = await browser.newContext({ colorScheme: 'light' });
const page = await context.newPage();
const errors = [];
page.on('pageerror', (error) => errors.push(error.message));
try {
  const manifest = await context.request.get(
    new URL('/version.json', base).href,
  );
  assert.equal(manifest.status(), 200);
  const { build } = await manifest.json();
  assert.ok(build && build !== 'development');
  const routes = [
    ['/', 'projects'],
    ['/login?redirect=%2Fprojects%2Fexample', 'login'],
    ['/register', 'register'],
    [`/projects/${project}/passport`, 'passport'],
    ...[
      'starting-point',
      'analytics',
      'traffic-readiness',
      'implementation',
      'evaluation',
      'forecasting',
      'reports',
    ].map((slug) => [`/projects/${project}/gates/${slug}`, 'gate', slug]),
    ['/missing', 'not-found'],
  ];
  for (const [path, route, slug] of routes) {
    await page.goto(new URL(path, base).href);
    const marker = page.locator(`main[data-route="${route}"]`);
    await marker.waitFor();
    assert.equal(await marker.getAttribute('data-build-id'), build);
    assert.equal(await marker.getAttribute('data-api-origin'), expectedApi);
    if (slug) {
      assert.equal(
        await page.locator('[data-gate-slug]').getAttribute('data-gate-slug'),
        slug,
      );
      assert.equal(
        await page.locator('[data-project-id]').getAttribute('data-project-id'),
        project,
      );
    }
  }
  await page.goto(new URL(`/projects/${project}`, base).href);
  await page.waitForURL(`**/projects/${project}/gates/starting-point`);
  await page.locator('main[data-route="gate"]').waitFor();
  await page.goto(new URL(`/projects/${project}/gates/calendar`, base).href);
  await page.waitForURL(
    `**/projects/${project}/gates/implementation#marketing-calendar`,
  );
  await page.locator('[data-gate-slug="implementation"]').waitFor();

  // First paint and computed tokens are the same as the current React theme.
  const canvas = () =>
    page
      .locator('html')
      .evaluate((html) => getComputedStyle(html).backgroundColor);
  assert.equal(await canvas(), 'rgb(246, 245, 242)');
  await page.evaluate(() => localStorage.setItem('guru:theme', 'dark'));
  await page.reload();
  await page.locator('main[data-route="gate"]').waitFor();
  assert.equal(await canvas(), 'rgb(20, 20, 18)');
  await page.evaluate(() => localStorage.setItem('guru:theme', 'light'));
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.reload();
  await page.locator('main[data-route="gate"]').waitFor();
  assert.equal(await canvas(), 'rgb(246, 245, 242)');
  await page.evaluate(() => localStorage.removeItem('guru:theme'));
  await page.reload();
  await page.locator('main[data-route="gate"]').waitFor();
  assert.equal(await canvas(), 'rgb(20, 20, 18)');

  if (process.env.GURU_CHECK_PROXY === '1') {
    const health = await context.request.get(new URL('/healthz', base).href);
    assert.equal(health.status(), 200);
    assert.equal((await health.text()).trim(), 'ok');
    const session = await context.request.get(
      new URL('/api/auth/me', base).href,
    );
    assert.equal(session.status(), 401);
    assert.match(session.headers()['content-type'], /application\/json/);
  }
  assert.deepEqual(errors, []);
  console.log(
    `F01 smoke passed: ${routes.length} routes, 2 redirects, 4 theme states, build ${build}`,
  );
} finally {
  await context.close();
  await browser.close();
}
