// G03Ab paired React/Rust verification of the Gate 3 page with «Что мы доносим
// до клиента» of the company and the product: the logic with its sources, the
// creative editor and the variants of each stage. Environment and output as in
// rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  approved,
  creative,
  filledLogic,
  filledMessage,
  routeMedia,
} from './rust-g03-fixture.mjs';

const COMPANY = '#g4-company-message';
const PRODUCT = '#g4-product-message';

/** Every write of a scenario is answered here, so all captures share a project. */
const projects = new Map();
function seed(context, origin, { products = false }) {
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

const at = (seeded, scope, tail = '') =>
  (scope === PRODUCT ? `/products/${seeded.first}` : '') +
  '/implementation/message' +
  tail;
const patched =
  (scope, tail, change) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [at(seeded, scope, tail)], async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      change(json);
      await route.fulfill({ response, json });
    });
const answered =
  (scope, tail, handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [at(seeded, scope, tail)], handler);
const version = (scope, change, stale) => async (all) => {
  await routeMedia(all.page);
  await answered(scope, '/creative', (route) =>
    route.fulfill({ json: approved(change, stale) }),
  )(all);
};
const both =
  (...steps) =>
  async (all) => {
    for (const step of steps) await step(all);
  };
const writes =
  (handler) =>
  ({ page }) =>
    page.route('**/api/projects/**', (route) =>
      route.request().method() === 'GET' ? route.fallback() : handler(route),
    );
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();

/** Open the logic and everything in it. */
const openLogic =
  (scope) =>
  async ({ page }) => {
    const panel = page.locator(scope + ' > div > details').first();
    await panel.locator(':scope > summary').click();
    await panel.locator('details').first().waitFor();
    await panel.evaluate((node) => {
      for (const details of node.querySelectorAll('details'))
        details.open = true;
    });
  };
const openStages =
  (scope) =>
  async ({ page }) => {
    const stages = page
      .locator(scope)
      .locator('details', { hasText: 'Сохранённые варианты по этапам' })
      .last();
    await stages.locator(':scope > summary').click();
    return stages;
  };
const fill = async ({ page }) => {
  const values = creative();
  const form = page.locator(COMPANY + ' form').first();
  for (const [name, key] of [
    ['Заголовок', 'headline'],
    ['Описание', 'description'],
    ['Призыв к действию', 'call_to_action'],
    ['Ссылка на готовое медиа', 'media_url'],
    ['Ссылка на посадочную страницу', 'landing_url'],
  ])
    await form.getByLabel(name, { exact: true }).fill(values[key]);
  return button(form, 'Утвердить этот креатив');
};
const edit = async (all) => {
  const stages = await openStages(COMPANY)(all);
  await button(stages, 'Редактировать').click();
  const field = stages.locator('textarea');
  await field.fill('Платья, которые сидят');
  return button(stages, 'Применить вариант');
};
const filled = patched(COMPANY, '', filledMessage);

const scenarios = [
  { name: 'start' },
  { name: 'loading', pending: true, before: answered(COMPANY, '', hold) },
  {
    name: 'load-error',
    before: answered(COMPANY, '', serverError),
    action: ({ page }) =>
      page.locator(COMPANY).getByRole('alert').waitFor({ timeout: 30000 }),
  },
  {
    name: 'creative-error',
    before: answered(COMPANY, '/creative', serverError),
    action: ({ page }) =>
      page.locator(COMPANY).getByRole('alert').waitFor({ timeout: 30000 }),
  },
  { name: 'logic', action: openLogic(COMPANY) },
  {
    name: 'logic-filled',
    before: patched(COMPANY, '/logic', filledLogic),
    action: openLogic(COMPANY),
  },
  { name: 'creative-filled', action: fill },
  {
    name: 'creative-approved',
    before: both(filled, version(COMPANY)),
    action: ({ page }) =>
      page.waitForFunction(() => {
        const image = document.querySelector('#g4-company-message img');
        image?.scrollIntoView();
        return image?.complete && image.naturalWidth > 0;
      }),
  },
  {
    name: 'creative-stale',
    before: both(
      filled,
      version(COMPANY, { media_url: 'https://a.example/' }, true),
    ),
    action: ({ page }) =>
      page.getByText('Использовать ранее выбранную формулировку').click(),
  },
  {
    name: 'creative-video',
    before: version(COMPANY, {
      media_kind: 'video',
      media_url: 'https://media.example.com/dress.mp4',
    }),
  },
  {
    name: 'creative-saving',
    pending: true,
    before: writes(hold),
    action: async (all) => {
      const approve = await fill(all);
      await approve.click();
      await all.page.waitForFunction(
        () =>
          document.querySelector('#g4-company-message form [type=submit]')
            .disabled,
      );
    },
  },
  {
    name: 'creative-refused',
    before: writes(serverError),
    action: async (all) => {
      await (await fill(all)).click();
      await all.page
        .locator(COMPANY + ' form')
        .getByRole('alert')
        .waitFor();
    },
  },
  { name: 'stages', action: openStages(COMPANY) },
  { name: 'stages-filled', before: filled, action: openStages(COMPANY) },
  {
    name: 'stages-price',
    before: patched(COMPANY, '', (data) => {
      filledMessage(data);
      data.stages[0].price_review_required = true;
    }),
    action: openStages(COMPANY),
  },
  { name: 'variant', action: edit },
  {
    name: 'variant-refused',
    before: writes(serverError),
    action: async (all) => {
      await (await edit(all)).click();
      await all.page
        .locator(COMPANY + ' form')
        .getByRole('alert')
        .waitFor();
    },
  },
  {
    name: 'choice-refused',
    before: both(filled, writes(serverError)),
    action: async (all) => {
      const stages = await openStages(COMPANY)(all);
      await button(stages, 'Снять выбор').click();
      await stages.getByRole('alert').waitFor();
    },
  },
  { name: 'product', products: true, ready: PRODUCT },
  {
    name: 'product-filled',
    products: true,
    ready: PRODUCT,
    before: both(
      patched(PRODUCT, '', filledMessage),
      patched(PRODUCT, '/logic', filledLogic),
      version(PRODUCT, {}, true),
    ),
    action: async (all) => {
      await openLogic(PRODUCT)(all);
      await openStages(PRODUCT)(all);
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator(COMPANY),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    ready: scenario.ready && ((page) => page.locator(scenario.ready)),
    action: async (opened) => {
      // Loaded, unless the scenario itself is about that.
      if (!/^load|-error$/.test(scenario.name))
        await opened.page
          .locator((scenario.ready ?? COMPANY) + ' form')
          .first()
          .waitFor();
      await scenario.action?.(opened);
      await blur(opened.page);
    },
  })),
});
