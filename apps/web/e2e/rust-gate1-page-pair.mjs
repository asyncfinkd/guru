// G01C.2c paired React/Rust verification of the complete Gate 1 page: every
// block of the company and of the selected product with data at once, nothing
// hidden. Environment and output as in rust-g00-pair-runner.mjs.
import assert from 'node:assert/strict';

import {
  api,
  blur,
  loaded,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedPortraits, seedSegments } from './rust-g01ad-fixture.mjs';
import { seedDemand } from './rust-g01ae-fixture.mjs';
import {
  seedCompetitors,
  seedOwn,
  seedPhrases,
  seedProduct,
} from './rust-g01af-fixture.mjs';
import {
  CARD,
  SERVICE,
  home,
  openCard,
  openWithin,
  seedCardPhotos,
  seedCtas,
  seedHome,
  seedPhotos,
  servePictures,
  setCard,
} from './rust-g01b-fixture.mjs';

/** Without a type the product has «Страница услуги» besides its card. */
async function seedService(call, seeded) {
  const { root, audit, product } = seeded;
  const { products } = await call(root + '/catalog');
  const current = products.find(({ id }) => id === product);
  await call(
    `${root}/products/${product}`,
    'PATCH',
    { ...current, continuum: null },
    current.version,
  );
  const page = `${audit}/service-pages/${product}`;
  await call(page, 'POST');
  for (const [key, value] of Object.entries(SERVICE))
    await call(`${page}/fields`, 'PATCH', { key, value });
  await seedPhotos(call, seeded);
}

async function seed(context, origin, scenario) {
  // The fixtures of the blocks add some segments and phrases alike: they share
  // them.
  const added = new Map();
  const call = async (path, method, data, version) => {
    const text =
      method === 'POST' &&
      /\/(segments|phrases)$/.test(path) &&
      (data?.name ?? data?.value);
    const key = text && `${path} ${text}`;
    if (key && added.has(key)) return added.get(key);
    const answer = await api(context, origin, path, method, data, version);
    if (key) added.set(key, answer);
    return answer;
  };
  const upload = async (path, data) => {
    const response = await context.request.post(origin + '/api' + path, {
      data,
      headers: { 'Content-Type': 'application/octet-stream' },
    });
    assert(response.ok(), await response.text());
    return response.json();
  };
  const seeded = await seedProduct(call, 'Ателье «Нить»');
  const { root } = seeded;
  if (scenario.unselected)
    await call(root + '/product-selection', 'PUT', {
      category_id: null,
      product_id: null,
      uncategorized: false,
    });
  if (scenario.empty) return seeded;
  seeded.demand = seeded.productRoot + '/demand';
  seeded.audit = root + '/site-audit';
  const { categories } = await call(root + '/catalog');
  seeded.categories = categories.map(({ id }) => id);
  await call(
    root + '/profile',
    'PUT',
    { website: 'https://nit.example.com' },
    0,
  );
  await seedPhrases(call, seeded);
  await seedOwn(call, upload, seeded);
  await seedCompetitors(call, seeded);
  await seedDemand(call, seeded);
  await seedPortraits(call, root, await seedSegments(call, root));
  await seedCtas(call, seeded);
  await seedHome(call, seeded);
  seeded.card = `${seeded.audit}/product-pages/${seeded.product}`;
  await setCard(call, seeded, CARD);
  await seedCardPhotos(call, seeded);
  if (scenario.untyped) await seedService(call, seeded);
  return seeded;
}

const main = (page) => page.locator('main');
/** Open every closed block below `scope`, also those that appear in others. */
const openAll = async (page, scope) => {
  for (let round = 0; round < 6; round += 1) {
    const closed = await page.evaluate((scope) => {
      const all = [...document.querySelectorAll(`${scope} details`)].filter(
        (node) => !node.open && node.checkVisibility(),
      );
      for (const node of all) node.querySelector('summary').click();
      return all.length;
    }, scope);
    if (!closed) return;
    await page.waitForTimeout(300);
    await loaded(page);
  }
};
/** The groups of the page by their place: of both sections, or of the product. */
const GROUPS = 'main section > div.flex > section[aria-labelledby]';
const PRODUCT = 'main .mt-2 > section[aria-labelledby]';

const scenarios = [
  { name: 'empty-no-product', empty: true, unselected: true },
  { name: 'empty', empty: true },
  { name: 'filled', action: async () => {} },
  {
    // Both demand groups: that of the product has the same place in its section.
    name: 'company-open',
    action: ({ page }) => openAll(page, `${GROUPS}:first-child`),
  },
  {
    name: 'audit-open',
    action: async ({ page }) => {
      await openCard(page, home);
      await openWithin(home(page));
    },
  },
  {
    name: 'product-open',
    action: ({ page }) => openAll(page, `${PRODUCT}:first-child`),
  },
  {
    name: 'card-open',
    action: ({ page }) => openAll(page, '#product-card-block'),
  },
  {
    name: 'service-open',
    untyped: true,
    action: ({ page }) => openAll(page, '#service-page-block'),
  },
  {
    name: 'economics-open',
    action: ({ page }) => openAll(page, '#unit-economics-block'),
  },
  {
    // Each block shows its own error and the page keeps the others.
    name: 'read-errors',
    before: ({ page, seeded: { root } }) =>
      page.route(`**/api${root}/**`, (route) =>
        route.request().method() === 'GET' &&
        /(demand|comparison|target-audience|site-audit)$/.test(
          new URL(route.request().url()).pathname,
        )
          ? serverError(route)
          : route.fallback(),
      ),
  },
];

await runPairs({
  gate: 'analytics',
  seed,
  ready: (page) => page.getByRole('combobox', { name: /категори/i }).first(),
  section: main,
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await servePictures(opened.page);
      // The standalone CI build uses a synthetic API origin. Uploaded images
      // bypass its test fetch shim, so read them from the signed-in fixture.
      await opened.page.route(
        (url) =>
          url.origin === 'https://guru-api.example.test' &&
          /^\/api\/projects\/[0-9a-f-]{36}\/site-images\/[0-9a-f-]{36}$/i.test(
            url.pathname,
          ),
        async (route) => {
          const request = route.request();
          if (request.method() !== 'GET' || request.resourceType() !== 'image')
            return route.fallback();
          const { pathname } = new URL(request.url());
          const response = await opened.context.request.get(
            new URL(pathname, opened.origin).href,
            { maxRedirects: 0 },
          );
          assert.equal(response.status(), 200, 'Uploaded fixture image');
          await route.fulfill({ response });
        },
      );
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
