import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const base = new URL(process.env.GURU_RUST_WEB_URL || 'http://127.0.0.1:5187');
const expectedApi = process.env.GURU_EXPECT_API_ORIGIN || base.origin;
let project = '01a24c15-e190-7734-8a3b-cf79f1daa46a';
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
  const proxy = process.env.GURU_CHECK_PROXY === '1';
  const publicRoutes = [
    ['/login?redirect=%2Fprojects%2Fexample', 'login'],
    ['/register', 'register'],
    ['/missing', 'not-found'],
  ];
  if (proxy) {
    const health = await context.request.get(new URL('/healthz', base).href);
    assert.equal(health.status(), 200);
    assert.equal((await health.text()).trim(), 'ok');
    const session = await context.request.get(
      new URL('/api/auth/me', base).href,
    );
    assert.equal(session.status(), 401);
    assert.match(session.headers()['content-type'], /application\/json/);
    const target = `/projects/${project}/passport?source=direct#passport-source-direct`;
    await page.goto(new URL(target, base).href);
    await page.waitForURL((url) => url.pathname === '/login');
    assert.equal(new URL(page.url()).searchParams.get('redirect'), target);
    await page.goto(new URL('/register', base).href);
    await page.getByLabel('Имя', { exact: true }).fill('Smoke test');
    await page
      .getByLabel('Email', { exact: true })
      .fill(`rust-foundation-${Date.now()}@example.test`);
    await page
      .getByLabel('Пароль', { exact: true })
      .fill('rust-foundation-test-password');
    await page
      .getByRole('button', { name: 'Создать аккаунт', exact: true })
      .click();
    await page.waitForURL((url) => url.pathname === '/');
    await page.locator('[data-route="projects"]').waitFor();
    assert.equal(
      (await context.request.get(new URL('/api/auth/me', base).href)).status(),
      200,
    );
    const created = await context.request.post(
      new URL('/api/projects', base).href,
      {
        data: { name: 'Rust foundation smoke project' },
      },
    );
    assert.equal(created.status(), 201);
    project = (await created.json()).id;
    // A selected product lets the migrated Unit Economics view render its block.
    const post = async (path, data) => {
      const response = await context.request.post(
        new URL(`/api/projects/${project}${path}`, base).href,
        { data },
      );
      assert.equal(response.status(), 201, await response.text());
      return response.json();
    };
    const category = await post('/categories', { name: 'Smoke category' });
    const product = await post('/products', {
      name: 'Smoke product',
      primary_category_id: category.id,
      continuum: 'pure_product',
    });
    const selected = await context.request.put(
      new URL(`/api/projects/${project}/product-selection`, base).href,
      {
        data: {
          category_id: category.id,
          product_id: product.id,
          uncategorized: false,
        },
        headers: { 'If-Match': '0' },
      },
    );
    assert(selected.ok(), await selected.text());
  }
  const protectedRoutes = [
    ['/', 'projects'],
    [`/projects/${project}/passport`, 'passport'],
    ...[
      'starting-point',
      'analytics',
      'traffic-readiness',
      'implementation',
      'evaluation',
      'forecasting',
      'reports',
    ].map((slug) => [
      `/projects/${project}/gates/${slug}`,
      // G01C: Analytics renders the migrated Unit Economics view; G00a:
      // Starting Point renders the migrated company section; G02a: Traffic
      // readiness renders the migrated company services; G03Ab: Implementation
      // renders the migrated message blocks; G05Ab: Forecasting renders the
      // migrated overview; G04Ab: Evaluation renders the migrated tool groups;
      // G06b: Reports renders the migrated baseline.
      {
        analytics: 'gate-unit-economics',
        'starting-point': 'gate-starting-point-company',
        'traffic-readiness': 'gate-traffic-readiness',
        implementation: 'gate-implementation',
        forecasting: 'gate-forecasting',
        evaluation: 'gate-evaluation',
        reports: 'gate-reports',
      }[slug] ?? 'gate',
      slug,
    ]),
  ];
  // The standalone configured-origin artifact has a deliberately unreachable API.
  // Real authenticated routes are covered by the proxy run above.
  const routes = proxy ? [...publicRoutes, ...protectedRoutes] : publicRoutes;
  for (const [path, route, slug] of routes) {
    await page.goto(new URL(path, base).href);
    const marker = page.locator(`[data-route="${route}"]`);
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
    if (route === 'gate-unit-economics') {
      const block = page.locator('#unit-economics-block');
      await block.getByText('Юнит-экономика · Продукт/Услуга').waitFor();
      await block
        .getByText('5. Проверка, источники и сохранение', { exact: true })
        .waitFor();
      assert.equal(await page.locator('[data-route="gate"]').count(), 0);
    }
    if (route === 'gate-traffic-readiness') {
      await page
        .getByText('Сайт и приём заявок · Компания', { exact: true })
        .waitFor();
      await page
        .locator('#g2-company-leads')
        .getByText('Приём заявок · Компания', { exact: true })
        .waitFor();
      assert.equal(await page.locator('[data-route="gate"]').count(), 0);
    }
    if (route === 'gate-implementation') {
      await page
        .locator('#g4-product-message')
        .getByText('Что мы доносим до клиента · Продукт/Услуга', {
          exact: true,
        })
        .waitFor();
      assert.equal(await page.locator('[data-route="gate"]').count(), 0);
    }
    if (route === 'gate-forecasting') {
      await page
        .locator('#summary')
        .getByRole('link', { name: 'Открыть цель', exact: true })
        .waitFor();
      assert.equal(await page.locator('[data-route="gate"]').count(), 0);
    }
    if (route === 'gate-evaluation') {
      await page
        .locator('[data-gate-scope=company]')
        .getByText('Яндекс Метрика', { exact: true })
        .waitFor();
      assert.equal(await page.locator('[data-route="gate"]').count(), 0);
    }
    if (route === 'gate-reports') {
      const baseline = page.locator('#report-baseline');
      await baseline.getByText('Точка отсчёта', { exact: true }).waitFor();
      await baseline
        .getByRole('button', {
          name: 'Зафиксировать точку отсчёта',
          exact: true,
        })
        .waitFor();
      assert.equal(await page.locator('[data-route="gate"]').count(), 0);
    }
    if (route === 'gate-starting-point-company') {
      await page
        .getByRole('heading', { name: 'Компания', exact: true })
        .waitFor();
      await page
        .locator('#gate0-block-segmentation')
        .getByText('Сегментация · Компания', { exact: true })
        .waitFor();
      await page.getByText('Стратегическая основа · Компания').waitFor();
      assert.equal(await page.locator('[data-route="gate"]').count(), 0);
    }
  }
  if (proxy) {
    await page.goto(new URL(`/projects/${project}`, base).href);
    await page.waitForURL(`**/projects/${project}/gates/starting-point`);
    await page.locator('[data-route="gate-starting-point-company"]').waitFor();
    await page.goto(new URL(`/projects/${project}/gates/calendar`, base).href);
    await page.waitForURL(
      `**/projects/${project}/gates/implementation#marketing-calendar`,
    );
    await page.locator('[data-gate-slug="implementation"]').waitFor();
  } else {
    await page.goto(new URL('/login', base).href);
    await page.locator('[data-route="login"]').waitFor();
  }
  const themeRoute = proxy ? 'gate-implementation' : 'login';

  // First paint and computed tokens are the same as the current React theme.
  const canvas = () =>
    page
      .locator('html')
      .evaluate((html) => getComputedStyle(html).backgroundColor);
  assert.equal(await canvas(), 'rgb(246, 245, 242)');
  await page.evaluate(() => localStorage.setItem('guru:theme', 'dark'));
  await page.reload();
  await page.locator(`[data-route="${themeRoute}"]`).waitFor();
  assert.equal(await canvas(), 'rgb(20, 20, 18)');
  await page.evaluate(() => localStorage.setItem('guru:theme', 'light'));
  await page.emulateMedia({ colorScheme: 'dark' });
  await page.reload();
  await page.locator(`[data-route="${themeRoute}"]`).waitFor();
  assert.equal(await canvas(), 'rgb(246, 245, 242)');
  await page.evaluate(() => localStorage.removeItem('guru:theme'));
  await page.reload();
  await page.locator(`[data-route="${themeRoute}"]`).waitFor();
  assert.equal(await canvas(), 'rgb(20, 20, 18)');

  assert.deepEqual(errors, []);
  console.log(
    `F01 smoke passed: ${routes.length} routes, ${proxy ? 3 : 0} redirects, 4 theme states, build ${build}`,
  );
} finally {
  await context.close();
  await browser.close();
}
