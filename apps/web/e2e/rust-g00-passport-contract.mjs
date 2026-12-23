import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';

import { holdFixture, yandexSeeder } from './rust-yandex-seed.mjs';
import {
  MANAGED_LOGIN,
  REPORTS_SITE,
  SETUP_SITE,
  startYandexStub,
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

/** The Moscow date `offset` days from today. */
const day = (offset) =>
  new Date(Date.now() + (offset * 24 + 3) * 3_600_000)
    .toISOString()
    .slice(0, 10);

// The worker finishes one Direct import and the passport fetches for the typed reads.
async function seed() {
  const seeder = await yandexSeeder(apiOrigin, 'passport');
  const { api, until, email, password } = seeder;
  try {
    const setup = await seeder.project('Synthetic setup', SETUP_SITE);
    for (const source of ['webmaster', 'metrika', 'direct'])
      await seeder.authorize(setup, source);

    const reports = await seeder.project('Synthetic reports', REPORTS_SITE);
    const root = `/projects/${reports}`;
    for (const source of ['metrika', 'direct']) {
      await seeder.authorize(reports, source);
      await seeder.discover(reports, source);
    }
    await api('PUT', `${root}/passport-metrics/period`, {
      scope: '',
      key: 'change',
      value: day(-5),
    });
    await until(`${root}/passport-metrics`, ({ fetching }) => !fetching);
    await seeder.importDirect(reports);
    return {
      email,
      password,
      setup,
      reports,
      managed_login: MANAGED_LOGIN,
      setup_site: SETUP_SITE,
    };
  } finally {
    await seeder.dispose();
  }
}

const stub = await startYandexStub(Number(stubOrigin.port));
try {
  const fixture = await seed();
  if (process.env.GURU_PASSPORT_SEED_ONLY === '1') {
    await holdFixture(process.env.GURU_PASSPORT_FIXTURE_OUTPUT, fixture);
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
        await probe.verify_g00_passport(origin, email, JSON.stringify(fixture));
      },
      {
        origin: apiOrigin.origin,
        email: `f02-g00-passport-wasm-${randomUUID()}@example.test`,
        fixture,
        moduleUrl: new URL('/browser_probe.js', browserOrigin).href,
      },
    );
    const project = '/api/projects/{id}';
    const expected = [
      'POST /api/spreadsheet/rows',
      `GET ${project}/marketing-system`,
      `PUT ${project}/marketing-system`,
      `GET ${project}/passport-metrics`,
      `PUT ${project}/passport-metrics/period`,
      `POST ${project}/passport-metrics/fetch`,
      `GET ${project}/yandex`,
      `POST ${project}/yandex/webmaster/connect`,
      `POST ${project}/yandex/metrika/connect?metrika_write=true`,
      `POST ${project}/yandex/webmaster/discover`,
      `POST ${project}/yandex/metrika/discover`,
      `POST ${project}/yandex/direct/discover`,
      `PUT ${project}/yandex/metrika/resource`,
      `POST ${project}/yandex/metrika/check`,
      `PUT ${project}/yandex/direct/advertiser`,
      `GET ${project}/yandex/direct/import`,
      `POST ${project}/yandex/direct/import`,
      `GET ${project}/yandex/webmaster/summary`,
      `DELETE ${project}/yandex/webmaster`,
    ];
    const observed = new Set(requests);
    for (const operation of expected)
      assert(observed.has(operation), `Missing actual operation ${operation}`);
    const counts = {};
    for (const status of statuses) counts[status] = (counts[status] ?? 0) + 1;
    assert.deepEqual(counts, { 401: 1, 404: 21, 409: 12, 422: 11 });
    assert.deepEqual(failures, []);
    assert.deepEqual(exceptions, []);
    console.log(
      `PASS Chromium ${browser.version()}: ${requests.length} real API requests, all 16 typed G00 marketing, passport metrics, Yandex source and spreadsheet operations, expected conflict/validation/not-found responses and no failed transport or page exceptions.`,
    );
  } finally {
    await browser.close();
  }
}
