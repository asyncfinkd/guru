// X02.2 representative, unmasked Gate 5 pairs. The shared runner captures each
// entire page at both widths and with both themes.
import { api, blur, routeGets, runPairs } from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import {
  captured,
  fixLearning,
  fullChoice,
  funnelFacts,
  locks,
  measuredPlan,
  planContext,
  plannedProduct,
  reviewed,
  withPlan,
  withPriority,
} from './rust-g05-fixture.mjs';
import { seedConfirmedBusiness } from './rust-g06-fixture.mjs';

const projects = new Map();
function seed(context, origin, { name, product, business }) {
  if (!projects.has(name)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      name,
      (async () => {
        const { root } = await seedProject(call, 'Ателье «Нить»');
        const products = await seedProducts(call, root);
        if (business) await seedConfirmedBusiness(call, root, products.first);
        if (product) {
          await plannedProduct(call, root, products.first);
          await fixLearning(call, root, products.first);
        }
        return { root, ...products };
      })(),
    );
  }
  return projects.get(name);
}

async function setup({ page, seeded }, product) {
  const scope = product
    ? `/forecast/products/${seeded.first}`
    : '/forecast/company';
  const plan = measuredPlan();
  const patch = (path, change) =>
    routeGets(page, seeded, [path], async (route) => {
      const response = await route.fetch();
      if (!response.ok()) return route.fulfill({ response });
      const data = await response.json();
      change(data);
      return route.fulfill({ response, json: data });
    });
  await patch(scope, (data) => {
    planContext(data);
    withPlan(plan)(data);
  });
  await patch(
    `${scope}/aladdin`,
    withPriority(plan, 'review_page_price', fullChoice()),
  );
  await patch(`${scope}/funnel`, funnelFacts);
  await routeGets(page, seeded, ['/forecast/campaign-locks'], (route) =>
    route.fulfill({ json: captured({ locks: locks() }) }),
  );
  if (product)
    await patch(
      `${scope}/learning`,
      reviewed({ kind: 'fix_link', link: 'ctr', stop_chance: null }),
    );
}

async function openDisclosure(page, selector) {
  const disclosure = page.locator(selector);
  await disclosure.waitFor();
  if (!(await disclosure.evaluate((node) => node.open)))
    await disclosure.locator(':scope > summary').click();
}

async function expand({ page }, { product, business }) {
  if (product) {
    const label = 'Свадебное платье';
    await page.getByLabel('Объект анализа').selectOption({ label });
    await page.locator('#summary').getByText(label).waitFor();
  }
  for (const id of ['inputs', 'funnel', 'decisions'])
    await openDisclosure(page, `#forecast-details-${id}`);
  for (const selector of [
    '#command-recommendations',
    '#stage-act',
    '#learning-loop',
  ])
    await page.locator(selector).waitFor();
  if (product) {
    const closed = page.locator('#learning-loop details:not([open]) > summary');
    while (await closed.count()) await closed.first().click();
  }
  if (business) {
    await openDisclosure(page, '#command-inputs > details');
    await openDisclosure(page, '#stage-act > details');
  }
  await blur(page);
}

const scenarios = [
  { name: 'company-overview', collapsed: true },
  { name: 'company-expanded' },
  { name: 'product-reviewed', product: true },
  { name: 'company-confirmed-business', business: true },
  { name: 'product-confirmed-business', product: true, business: true },
];

await runPairs({
  gate: 'forecasting',
  seed,
  ready: (page) => page.locator('main header'),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: (opened) =>
      scenario.collapsed ? undefined : setup(opened, scenario.product),
    action: async (opened) => {
      await opened.page.locator('#summary').waitFor();
      if (!scenario.collapsed) await expand(opened, scenario);
    },
  })),
});
