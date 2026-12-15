import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { mkdtemp, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { chromium } from 'playwright';

const url = new URL(process.env.GURU_JOURNEY_ORIGIN ?? 'http://127.0.0.1:5187');
assert(
  ['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname),
  'Use a local Guru development server.',
);
const origin = url.origin;
const output = await mkdtemp(join(tmpdir(), 'guru-gate-journeys-'));
const gates = [
  'starting-point',
  'analytics',
  'traffic-readiness',
  'implementation',
  'evaluation',
  'forecasting',
  'reports',
];
const website = 'https://journey.example';
const paths = {
  company: '/kollekcii',
  goat: '/simvol-2027-koza',
  hat: '/shapka-koza',
};
const phrases = {
  company: 'Каталог подарков',
  goat: 'Купить символ 2027 года',
  hat: 'Купить шапку Коза',
};

const browser = await chromium.launch();
const context = await browser.newContext({
  viewport: { width: 1440, height: 900 },
});

async function api(path, method = 'GET', data) {
  const response = await context.request.fetch(origin + '/api' + path, {
    method,
    data,
    headers: method === 'PUT' ? { 'If-Match': '0' } : {},
    maxRedirects: 0,
  });
  assert(
    response.ok(),
    `${method} ${path}: ${response.status()} ${await response.text()}`,
  );
  return response.json();
}

async function fixture() {
  await api('/auth/register', 'POST', {
    email: `journey-${randomUUID()}@example.com`,
    name: 'Проверка двух маршрутов',
    password: randomUUID(),
  });
  const { id } = await api('/projects', 'POST', {
    name: 'Проверка двух маршрутов',
  });
  const root = `/projects/${id}`;
  await api(`${root}/profile`, 'PUT', {
    website: website + '/',
    niche: 'подарки',
    geography: 'Москва',
  });
  const category = await api(`${root}/categories`, 'POST', { name: 'Подарки' });
  const product = (name) =>
    api(`${root}/products`, 'POST', {
      name,
      primary_category_id: category.id,
      continuum: 'pure_product',
    });
  const goat = await product('Коза');
  const hat = await product('Шапка Коза');
  await api(`${root}/marketing-system`, 'PUT', {
    platform: {
      fixed: { catalog: paths.company },
      hub_name: 'Коллекции',
      products: { [goat.id]: paths.goat, [hat.id]: paths.hat },
    },
    infra: [],
    channels: [],
  });
  for (const [scope, { id: productId }] of [
    ['goat', goat],
    ['hat', hat],
  ]) {
    await api(`${root}/site-audit/product-pages/${productId}`, 'POST');
    await api(`${root}/site-audit/semantics`, 'PUT', {
      page: `product:${productId}`,
      keywords: [phrases[scope]],
    });
  }
  await api(`${root}/site-audit/semantics`, 'PUT', {
    page: 'catalog-hub',
    keywords: [phrases.company],
  });
  await api(`${root}/product-selection`, 'PUT', {
    category_id: category.id,
    product_id: goat.id,
    uncategorized: false,
  });
  return { root, goat, hat };
}

async function evidence(root, gate, scope, product, selected) {
  const query = product ? `?product_id=${product.id}` : '';
  const [selection, marketing, sources, data, sidebar] = await Promise.all([
    api(`${root}/product-selection`),
    api(`${root}/marketing-system`),
    api(`${root}/yandex`),
    api(`${root}/evaluation/data${query}`),
    api(`${root}/sidebar`),
  ]);
  assert.equal(
    selection.product_id,
    selected.id,
    `${scope}/${gate}: catalog selection`,
  );
  const rawPage = product
    ? marketing.platform.products[product.id]
    : marketing.platform.fixed.catalog;
  const page = new URL(rawPage, website).href;
  assert.equal(page, website + paths[scope], `${scope}/${gate}: exact page`);
  const readings = sources.sources.map(({ source, state }) => ({
    source,
    state,
  }));
  assert(readings.length > 0, 'No source statuses in the response');
  assert(
    readings.every(
      ({ state }) => state === 'not_configured' || state === 'not_connected',
    ),
    'Expected an isolated fixture without external accounts',
  );
  const status = sidebar.find(({ slug }) => slug === gate);
  assert(status, `${scope}/${gate}: missing sidebar status`);
  const counts = {
    importHistory: data.history.length,
    campaignRegistry: data.registry.length,
    metrikaPages: data.metrika_landings?.length ?? 0,
    webmasterPages: data.webmaster_landings?.length ?? 0,
  };
  assert.deepEqual(counts, {
    importHistory: 0,
    campaignRegistry: 0,
    metrikaPages: 0,
    webmasterPages: 0,
  });
  return {
    object: product
      ? { id: product.id, name: product.name }
      : { name: 'Коллекции' },
    selectedProduct: selected.id,
    page,
    sources: readings,
    status: {
      blocks: status.blocks,
      progress: status.progress,
      steps: status.steps.map(({ key, status: state }) => ({ key, state })),
    },
    counts,
  };
}

async function waitScope(page, gate, product, selected) {
  await page.locator('main h1').waitFor();
  if (gate === 'forecasting') {
    const picker = page.getByLabel('Объект анализа', { exact: true });
    const wanted = product?.id ?? '';
    await page.waitForFunction(
      (id) =>
        [...document.querySelectorAll('main select')].some(
          (el) => el.value === id,
        ),
      wanted,
    );
    assert.equal(await picker.inputValue(), wanted);
  } else {
    await page.waitForFunction(
      (id) =>
        [...document.querySelectorAll('main select')].some(
          (el) => el.value === id,
        ),
      selected.id,
    );
  }
  if (gate === 'traffic-readiness') {
    const company = page.locator('#g2-group-company-site > summary');
    const productSite = page.locator('#g2-group-product-site > summary');
    await company.waitFor();
    await productSite.waitFor();
    return Promise.all([company.textContent(), productSite.textContent()]);
  }
  // The product picker can finish before the evaluation catalogue or reports.
  if (gate === 'evaluation') {
    for (const scope of ['company', 'product']) {
      await page
        .locator(
          `main [data-gate-scope="${scope}"] section[aria-labelledby] > h3`,
        )
        .waitFor();
    }
  }
  if (gate === 'reports') {
    for (const scope of ['company', 'product']) {
      await page
        .locator(`#report-${scope}-history`)
        .waitFor({ state: 'attached' });
    }
  }
  const headings = await page
    .locator('main section[aria-labelledby] > h3')
    .allTextContents();
  assert(headings.length, `${gate}: missing workflow groups`);
  return headings;
}

async function verifyPhrase(page, scope, product) {
  const phrase = phrases[scope];
  const row = page.locator(
    `[id="semantics:product:${product.id}:${phrase.toLowerCase()}"]`,
  );
  await row.waitFor({ state: 'attached' });
  for (const summary of await row
    .locator('xpath=ancestor::details[not(@open)]/summary')
    .all()) {
    await summary.click();
  }
  assert.equal(await row.getByRole('textbox').inputValue(), phrase);
}

try {
  const { root, goat, hat } = await fixture();
  const page = await context.newPage();
  const writes = [];
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (
      url.pathname.startsWith('/api/') &&
      !['GET', 'HEAD', 'OPTIONS'].includes(request.method())
    ) {
      writes.push({ method: request.method(), path: url.pathname });
    }
  });

  const results = [];
  const firstGoatVisit = new Map();
  const navigation = [];
  let selectorActions = 0;
  const started = performance.now();
  for (const [scope, product, selected, visitGates] of [
    ['company', null, goat, gates],
    ['goat', goat, goat, gates],
    ['hat', hat, hat, gates],
    ['goat', goat, goat, ['analytics', 'evaluation', 'forecasting', 'reports']],
  ]) {
    if (scope === 'hat' || (scope === 'goat' && visitGates !== gates)) {
      const picker = page
        .locator('main select')
        .filter({ has: page.locator(`option[value="${selected.id}"]`) })
        .first();
      await Promise.all([
        page.waitForResponse(
          (response) =>
            response.url() === `${origin}/api${root}/product-selection` &&
            response.request().method() === 'PUT' &&
            response.ok(),
        ),
        picker.selectOption(selected.id),
      ]);
      selectorActions += 1;
    }
    for (const gate of visitGates) {
      const route = `${origin}${root}/gates/${gate}`;
      await page.goto(route, { waitUntil: 'domcontentloaded' });
      await page.locator('main h1').waitFor();
      if (gate === 'forecasting') {
        await page
          .getByLabel('Объект анализа', { exact: true })
          .selectOption(product?.id ?? '');
        selectorActions += 1;
      }
      const headings = await waitScope(page, gate, product, selected);
      const before = await evidence(root, gate, scope, product, selected);
      await page.reload({ waitUntil: 'domcontentloaded' });
      const reloadedHeadings = await waitScope(page, gate, product, selected);
      const after = await evidence(root, gate, scope, product, selected);
      assert.deepEqual(
        after,
        before,
        `${scope}/${gate}: scope changed after reload`,
      );
      assert.deepEqual(
        reloadedHeadings,
        headings,
        `${scope}/${gate}: workflow groups changed after reload`,
      );
      assert(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth + 1,
        ),
      );
      if (gate === 'analytics' && product)
        await verifyPhrase(page, scope, product);
      if (scope === 'goat') {
        if (visitGates === gates) {
          firstGoatVisit.set(gate, before);
        } else {
          assert.deepEqual(
            before,
            firstGoatVisit.get(gate),
            `goat/${gate}: returning from the hat changed the first visit`,
          );
        }
      }
      results.push({ gate, scope, before, after, headings });
      console.log(`${scope}/${gate}: verified ${after.page}`);
    }
    if (scope === 'company' || (scope === 'goat' && visitGates !== gates)) {
      for (const [direction, gate, expected] of [
        ['back', 'forecasting', results.at(-2).after],
        ['forward', 'reports', results.at(-1).after],
      ]) {
        if (direction === 'back') await page.goBack();
        else await page.goForward();
        await page.waitForURL(`${origin}${root}/gates/${gate}`);
        await waitScope(page, gate, product, selected);
        const observed = await evidence(root, gate, scope, product, selected);
        assert.deepEqual(
          observed,
          expected,
          `${scope}/${gate}: history ${direction}`,
        );
        navigation.push({ scope, gate, direction, observed });
      }
    }
  }

  assert(
    writes.every(
      ({ method, path }) =>
        method === 'PUT' && path === `/api${root}/product-selection`,
    ),
    JSON.stringify(writes),
  );
  assert.deepEqual(errors, []);
  const report = {
    gateChecks: results.length,
    historyChecks: navigation.length,
    scriptedSelectorActions: selectorActions,
    manualActions: 0,
    productSelectionWrites: writes.length,
    businessWrites: 0,
    elapsedMs: Math.round(performance.now() - started),
    results,
    navigation,
  };
  await writeFile(
    join(output, 'results.json'),
    JSON.stringify(report, null, 2),
  );
  console.log(
    `Verified ${report.gateChecks} gate checks and ${report.historyChecks} history checks. Results: ${output}/results.json`,
  );
} finally {
  await browser.close();
}
