import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { writeFile } from 'node:fs/promises';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium, request } from 'playwright';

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

// OAuth ends in a browser redirect, which is not a typed operation: the grants
// are fixture setup through the real connect and callback routes. The worker
// then finishes one Direct import and the passport fetches for the typed reads.
async function seed() {
  const context = await request.newContext({ baseURL: apiOrigin.origin });
  const api = async (method, path, data, version) => {
    const response = await context.fetch(`/api${path}`, {
      method,
      data,
      headers: version === undefined ? {} : { 'If-Match': String(version) },
    });
    assert(response.ok(), `${method} ${path}: ${response.status()}`);
    return response.json();
  };
  const until = async (path, ready) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      const value = await api('GET', path);
      if (ready(value)) return value;
      await sleep(500);
    }
    throw new Error(`Timed out waiting for ${path}`);
  };
  const project = async (name, website) => {
    const { id } = await api('POST', '/projects', { name });
    await api('PUT', `/projects/${id}/profile`, { website }, 0);
    return id;
  };
  const authorize = async (id, source) => {
    const { url } = await api(
      'POST',
      `/projects/${id}/yandex/${source}/connect`,
    );
    const state = new URL(url).searchParams.get('state');
    const response = await context.get(
      `/api/integrations/yandex/callback?state=${state}&code=synthetic`,
      { maxRedirects: 0 },
    );
    assert.match(response.headers().location, /result=authorized$/);
  };
  try {
    const email = `f02-passport-${randomUUID()}@example.test`;
    const password = randomUUID();
    await api('POST', '/auth/register', {
      email,
      password,
      name: 'F02 synthetic passport',
    });
    const setup = await project('Synthetic setup', SETUP_SITE);
    for (const source of ['webmaster', 'metrika', 'direct'])
      await authorize(setup, source);

    const reports = await project('Synthetic reports', REPORTS_SITE);
    const root = `/projects/${reports}`;
    for (const source of ['metrika', 'direct']) {
      await authorize(reports, source);
      const { view } = await api('POST', `${root}/yandex/${source}/discover`);
      assert.equal(view.state, 'connected');
    }
    await api('PUT', `${root}/passport-metrics/period`, {
      scope: '',
      key: 'change',
      value: day(-5),
    });
    await until(`${root}/passport-metrics`, ({ fetching }) => !fetching);
    await api('POST', `${root}/yandex/direct/import`);
    const { job } = await until(`${root}/yandex/direct/import`, ({ job }) =>
      ['done', 'failed'].includes(job.status),
    );
    assert.equal(job.status, 'done', JSON.stringify(job));
    return {
      email,
      password,
      setup,
      reports,
      managed_login: MANAGED_LOGIN,
      setup_site: SETUP_SITE,
    };
  } finally {
    await context.dispose();
  }
}

const stub = await startYandexStub(Number(stubOrigin.port));
try {
  const fixture = await seed();
  if (process.env.GURU_PASSPORT_SEED_ONLY === '1') {
    await writeFile(
      process.env.GURU_PASSPORT_FIXTURE_OUTPUT,
      JSON.stringify(fixture),
      { mode: 0o600, flag: 'wx' },
    );
    console.log('Seeded; the Yandex stub keeps running until interrupted');
    await new Promise((resolve) => {
      process.once('SIGINT', resolve);
      process.once('SIGTERM', resolve);
    });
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
