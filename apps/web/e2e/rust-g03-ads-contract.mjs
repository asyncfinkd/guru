import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';

import { holdFixture, seedTraffic } from './rust-yandex-seed.mjs';
import { startYandexStub } from './rust-yandex-stub.mjs';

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

const stub = await startYandexStub(Number(stubOrigin.port));
try {
  const fixture = await seedTraffic(apiOrigin, 'ads');
  if (process.env.GURU_ADS_SEED_ONLY === '1') {
    await holdFixture(process.env.GURU_ADS_FIXTURE_OUTPUT, fixture);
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
      async ({ origin, email, fixture, moduleUrl }) => {
        const probe = await import(moduleUrl);
        await probe.default();
        await probe.verify_g03_ads(origin, email, JSON.stringify(fixture));
      },
      {
        origin: apiOrigin.origin,
        email: `f02-g03-ads-wasm-${randomUUID()}@example.test`,
        fixture,
        moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
      },
    );
    const company = '/api/projects/{id}/implementation';
    const launch = `${company}/company-launch/search/{id}`;
    const links = `${company}/direct-ad-links/search/{id}`;
    const product = '/api/projects/{id}/products/{id}/implementation';
    // A Search or РСЯ group of a product, and the plan of its placement.
    const groups = (root) => [
      `POST ${root}/groups`,
      `PUT ${root}/groups/{id}`,
      `DELETE ${root}/groups/{id}`,
      `POST ${root}/groups/{id}/duplicate`,
      `PUT ${root}/groups/{id}/fixed`,
      `PUT ${root}/field`,
      `PUT ${root}/checks`,
      `POST ${root}/plan-versions`,
      `GET ${root}/plan-versions/{id}`,
    ];
    const expected = [
      `GET ${product}/paid-tools`,
      ...groups(`${product}/search`),
      `PUT ${product}/search/groups/{id}/phrase`,
      `PUT ${product}/search/exclusions`,
      `PUT ${product}/search/segment`,
      `PUT ${product}/search/plan-period`,
      ...groups(`${product}/rsya`),
      `POST ${product}/rsya/placements`,
      `PUT ${product}/rsya/placements/1`,
      `DELETE ${product}/rsya/placements/1`,
      `PUT ${product}/master/field`,
      `PUT ${product}/master/segment`,
      `GET ${product}/vk`,
      `PUT ${product}/vk/field`,
      `PUT ${product}/vk/launch`,
      `PUT ${product}/vk/plan`,
      `PUT ${product}/vk/stage-status`,
      `PUT ${product}/vk/target/field`,
      `PUT ${product}/vk/target/segment`,
      `POST ${product}/vk/creatives`,
      `PUT ${product}/vk/creatives/{id}`,
      `DELETE ${product}/vk/creatives/{id}`,
      ...['company-search', 'company-rsya'].flatMap((tool) => [
        `GET ${company}/${tool}`,
        `POST ${company}/${tool}/groups`,
        `PUT ${company}/${tool}/groups/{id}`,
      ]),
      `GET ${launch}`,
      `PUT ${launch}`,
      `GET ${launch}/plan`,
      `POST ${launch}/plan`,
      `GET ${launch}/direct-status`,
      `GET ${product}/direct-status/search`,
      `GET ${links}`,
      `PUT ${links}`,
    ];
    assert.equal(expected.length, 52);
    const observed = new Set(requests);
    for (const operation of expected)
      assert(observed.has(operation), `Missing actual operation ${operation}`);
    const counts = {};
    for (const status of statuses) counts[status] = (counts[status] ?? 0) + 1;
    // A signed-out read; every operation for a stranger and six unknown records.
    assert.deepEqual(counts, { 401: 1, 404: 58, 409: 11, 422: 37 });
    assert.deepEqual(failures, []);
    assert.deepEqual(exceptions, []);
    console.log(
      `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 52 typed G03B Search, РСЯ, Master, VK, launch, plan and Direct link operations, expected validation, conflict and not-found responses and no failed transport or page exceptions.`,
    );
  } finally {
    await browser.close();
  }
}
