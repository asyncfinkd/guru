// G02f paired React/Rust verification of Gate 2 «Продукт/Услуга»: «Посадочная
// товара», «Сквозная проверка заявки», «События VK Рекламы» and the published
// content of the product. Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  comparison,
  filledProduct,
  leadMetrika,
  seedProducts,
  seedProject,
  UNPORTED,
} from './rust-g02-fixture.mjs';

const SITE = '#g2-group-product-site';
const LANDING = '#g2-product-landing';
const LEAD = '#g2-product-lead';
const VK = '#g2-product-vk';

/** The texts name the id of the product, so all captures share one project:
 * every write of a scenario is answered here and never reaches the API. */
const projects = new Map();
function seed(context, origin, { products = true }) {
  if (!projects.has(products)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      products,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) =>
        products
          ? { ...seeded, ...(await seedProducts(call, seeded.root)) }
          : seeded,
      ),
    );
  }
  return projects.get(products);
}

const path = (seeded) => `/products/${seeded.first}/traffic-readiness`;
const patched =
  (change) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [path(seeded)], async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      change(json);
      await route.fulfill({ response, json });
    });
const answered =
  (handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [path(seeded)], handler);
const content =
  (handler) =>
  ({ page, seeded }) =>
    routeGets(
      page,
      seeded,
      ['/traffic-readiness/page-content/' + seeded.first],
      handler,
    );
const writes = (page, handler) =>
  page.route('**/api/projects/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();
/** Open the service, and with `guides` everything in it. */
const open =
  (id, { guides = false } = {}) =>
  async ({ page }) => {
    const block = page.locator(id);
    await block.locator(':scope > summary > span').first().click();
    if (guides)
      await block.evaluate((node) => {
        for (const details of node.querySelectorAll('details'))
          details.open = true;
      });
    return block;
  };
const openContent = async ({ page }) => {
  const block = page.locator('#g2-product-content-comparison');
  await block.locator('summary').first().click();
  return block;
};
const filled = patched(filledProduct);
const service = (data, id) => data.services.find((s) => s.id === id);

const scenarios = [
  { name: 'no-products', products: false },
  { name: 'closed' },
  { name: 'closed-filled', before: filled },
  { name: 'loading', pending: true, before: answered(hold) },
  {
    name: 'load-error',
    before: answered(serverError),
    action: ({ page }) =>
      page.getByRole('alert').first().waitFor({ timeout: 30000 }),
  },
  { name: 'landing', action: open(LANDING, { guides: true }) },
  {
    name: 'landing-filled',
    before: filled,
    action: open(LANDING, { guides: true }),
  },
  {
    name: 'landing-messenger',
    before: patched((data) => {
      service(data, 'product-landing').route = 'messenger';
    }),
    action: open(LANDING),
  },
  { name: 'lead', action: open(LEAD, { guides: true }) },
  { name: 'lead-filled', before: filled, action: open(LEAD, { guides: true }) },
  {
    name: 'lead-seen',
    before: patched((data) => {
      filledProduct(data);
      data.yandex.lead_metrika = leadMetrika({ goal_reached: true });
      service(data, 'product-lead').outcome = {
        outcome: 'failed',
        current: true,
        at: null,
      };
    }),
    action: open(LEAD),
  },
  {
    name: 'lead-stale',
    before: patched((data) => {
      filledProduct(data);
      service(data, 'product-lead').outcome.current = false;
    }),
    action: open(LEAD),
  },
  { name: 'vk', action: open(VK, { guides: true }) },
  { name: 'vk-filled', before: filled, action: open(VK, { guides: true }) },
  {
    name: 'vk-lead-form',
    before: patched((data) => {
      Object.assign(service(data, 'product-vk'), {
        route: 'lead_form',
        outcome: { outcome: 'passed', current: false, at: null },
      });
    }),
    action: open(VK, { guides: true }),
  },
  {
    name: 'not-needed',
    before: patched((data) => {
      service(data, 'product-vk').status = 'not_needed';
      service(data, 'product-lead').status = 'not_needed';
    }),
    action: open(LEAD),
  },
  {
    name: 'saving',
    pending: true,
    before: async (all) => {
      await filled(all);
      await writes(all.page, hold);
    },
    action: async (all) => {
      const block = await open(LEAD)(all);
      await button(block, 'Не работает').click();
      await all.page.waitForFunction(
        (id) => document.querySelector(id + ' ol input').disabled,
        LEAD,
      );
    },
  },
  {
    name: 'refused',
    before: ({ page }) => writes(page, serverError),
    action: async (all) => {
      const block = await open(LANDING)(all);
      await block.locator('ol input').first().click();
      await block.getByRole('alert').waitFor();
    },
  },
  {
    name: 'content',
    before: content((route) => route.fulfill({ json: comparison(true) })),
    action: async (all) => {
      const block = await openContent(all);
      await block.getByText('GURU: Каталог', { exact: true }).waitFor();
    },
  },
  { name: 'content-empty', action: openContent },
];

await runPairs({
  gate: 'traffic-readiness',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g2-group-company-site'),
  // The section after the company's; both have sections of their own inside.
  section: (page) =>
    page
      .locator('main section')
      .first()
      .locator('xpath=following-sibling::section'),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      if (scenario.action && scenario.name !== 'load-error')
        await opened.page.locator(SITE).waitFor();
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
