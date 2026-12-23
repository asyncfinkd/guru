import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';

import { holdFixture, yandexSeeder } from './rust-yandex-seed.mjs';
import {
  startYandexStub,
  TRAFFIC_CAMPAIGNS,
  TRAFFIC_SITE,
} from './rust-yandex-stub.mjs';

const apiOrigin = new URL(
  process.env.GURU_CONTRACT_API_ORIGIN ?? 'http://127.0.0.1:58206',
);
const browserOrigin = new URL(
  process.env.GURU_CONTRACT_BROWSER_ORIGIN ?? 'http://127.0.0.1:58207',
);
// The API must have been started with YANDEX_API_BASE at this loopback port.
const stubOrigin = new URL(
  process.env.YANDEX_API_BASE ?? 'http://127.0.0.1:58138',
);
for (const url of [apiOrigin, browserOrigin, stubOrigin])
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));

// The worker finishes one Direct import; each imported campaign is then confirmed for one page of the project.
async function seed() {
  const seeder = await yandexSeeder(apiOrigin, 'traffic');
  const { api, email, password } = seeder;
  try {
    const project = await seeder.project('Synthetic traffic', TRAFFIC_SITE);
    const root = `/projects/${project}`;
    const category = await api('POST', `${root}/categories`, { name: 'Кофе' });
    const { id: product } = await api('POST', `${root}/products`, {
      name: 'Эфиопия',
      primary_category_id: category.id,
      additional_category_ids: [],
    });
    const productUrl = `${TRAFFIC_SITE}ethiopia`;
    await api(
      'PUT',
      `${root}/marketing-system`,
      {
        platform: { products: { [product]: productUrl } },
        infra: [{ key: 'crm', comment: 'Synthetic CRM' }],
        channels: [],
      },
      0,
    );
    for (const source of ['webmaster', 'metrika', 'direct']) {
      await seeder.authorize(project, source);
      await seeder.discover(project, source);
    }
    await seeder.importDirect(project);
    const { registry } = await api('GET', `${root}/evaluation/data`);
    for (const [campaign, wanted] of [
      [TRAFFIC_CAMPAIGNS.product, productUrl],
      [TRAFFIC_CAMPAIGNS.home, TRAFFIC_SITE],
    ]) {
      const { id } = registry.find(
        ({ external_id }) => external_id === String(campaign),
      );
      const path = `${root}/evaluation/registry/${id}/landings?placement=yandex_search`;
      const { pages } = await api('GET', path);
      await api('PUT', path, {
        level: 'campaign',
        entity_id: '',
        page_key: pages.find(({ url }) => url === wanted).key,
        same_destination: true,
        checked_url: wanted,
      });
    }
    return {
      email,
      password,
      project,
      product,
      site: TRAFFIC_SITE,
      product_url: productUrl,
    };
  } finally {
    await seeder.dispose();
  }
}

const stub = await startYandexStub(Number(stubOrigin.port));
try {
  const fixture = await seed();
  if (process.env.GURU_TRAFFIC_SEED_ONLY === '1') {
    await holdFixture(process.env.GURU_TRAFFIC_FIXTURE_OUTPUT, fixture);
  } else {
    await probe(fixture);
  }
  assert.deepEqual(stub.unexpected, []);
} finally {
  await stub.close();
}

async function probe(fixture) {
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
          `${request.method()} ${url.pathname.replaceAll(/[0-9a-f]{8}-[0-9a-f-]{27}/g, '{id}')}${url.search}`,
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
      async ({ origin, email, fixture, moduleUrl }) => {
        const probe = await import(moduleUrl);
        await probe.default();
        await probe.verify_g02_traffic(origin, email, JSON.stringify(fixture));
      },
      {
        origin: apiOrigin.origin,
        email: `f02-g02-traffic-wasm-${randomUUID()}@example.test`,
        fixture,
        moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
      },
    );
    const project = '/api/projects/{id}';
    const traffic = `${project}/traffic-readiness`;
    const item = `${project}/products/{id}/metrika/ecommerce-item`;
    const product = `${project}/products/{id}/traffic-readiness`;
    const expected = [
      'GET /api/traffic-readiness/guides/company-yandex-metrika/s311',
      `GET ${traffic}`,
      `PUT ${traffic}/services/company-gsc/steps/add`,
      `PUT ${traffic}/services/company-telegram-ads/layout`,
      `PUT ${traffic}/services/company-telegram-ads/steps/custom_0123456789abcdef0123456789abcdef/fields/field_0123456789abcdef0123456789abcdef`,
      `PUT ${traffic}/metrika`,
      `PUT ${traffic}/metrika/primary-goal`,
      `GET ${traffic}/metrika/goals`,
      `GET ${traffic}/metrika/control-view`,
      `POST ${traffic}/metrika/control-view`,
      `GET ${traffic}/metrika/page-goals`,
      `POST ${traffic}/metrika/page-goals`,
      `PUT ${traffic}/vk`,
      `PUT ${traffic}/legal/scope`,
      `PUT ${traffic}/legal/steps/legal_rkn`,
      `POST ${traffic}/legal/check`,
      `POST ${traffic}/site-check`,
      `PUT ${traffic}/webmaster/steps/s11`,
      `POST ${traffic}/webmaster/audit`,
      `POST ${traffic}/webmaster/pages`,
      `POST ${traffic}/webmaster/recrawl`,
      `GET ${traffic}/company-direct-pages`,
      `POST ${traffic}/company-direct-pages`,
      `GET ${traffic}/company-direct-pages/tracking?page_key=fixed%3Ahome`,
      `GET ${traffic}/page-content/catalog`,
      `POST ${traffic}/page-content/{id}`,
      `GET ${product}`,
      `PUT ${product}/services/product-landing/steps/url`,
      `PUT ${product}/services/product-landing/route`,
      `PUT ${product}/services/product-lead/outcome`,
      `PUT ${product}/services/product-vk/event`,
      `PUT ${product}/yandex/product-yandex-metrika/steps/counter`,
      `PUT ${product}/yandex/values`,
      `PUT ${product}/yandex/goal`,
      `POST ${product}/yandex/webmaster-check`,
      `POST ${product}/yandex/webmaster-recrawl`,
      `GET ${product}/yandex/direct-tracking`,
      `POST ${product}/yandex/direct-utm-check`,
      `GET ${item}`,
      `POST ${item}`,
      `PUT ${item}`,
    ];
    const observed = new Set(requests);
    for (const operation of expected)
      assert(observed.has(operation), `Missing actual operation ${operation}`);
    const counts = {};
    for (const status of statuses) counts[status] = (counts[status] ?? 0) + 1;
    assert.deepEqual(counts, { 401: 2, 404: 58, 409: 16, 422: 42, 429: 1 });
    assert.deepEqual(failures, []);
    assert.deepEqual(exceptions, []);
    console.log(
      `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 41 typed G02 traffic readiness operations, expected conflict/validation/not-found/cooldown responses and no failed transport or page exceptions.`,
    );
  } finally {
    await browser.close();
  }
}
