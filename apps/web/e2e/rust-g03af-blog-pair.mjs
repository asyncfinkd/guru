// G03Af paired React/Rust verification of «Блог · Компания» inside the content
// plan. Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import { UNPORTED, routeMedia, seedBlog } from './rust-g03-fixture.mjs';

const BLOG = '/implementation/blog';

/** Every write of a scenario is answered here, so all captures share a project. */
const projects = new Map();
function seed(context, origin, { empty = false }) {
  if (!projects.has(empty)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      empty,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        if (empty) return seeded;
        const products = await seedProducts(call, seeded.root);
        await seedBlog(call, seeded.root, products);
        return seeded;
      }),
    );
  }
  return projects.get(empty);
}

const block = (page) => page.locator('#g4-company-blog');
const get =
  (handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [BLOG], handler);
const filled = (page) => block(page).locator('[data-blog-article]').first();
const press = (name) => async (opened) => {
  await filled(opened.page)
    .getByRole('button', { name, exact: true })
    .first()
    .click();
};
const openAll = async ({ page }) => {
  await block(page).evaluate((node) => {
    for (const details of node.querySelectorAll('details')) details.open = true;
  });
};
const patches = (handler) => async (opened) => {
  await opened.page.route('**/implementation/blog/articles**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
};
const type = async ({ page }) => {
  await filled(page)
    .getByRole('textbox', { name: 'Главный заголовок статьи', exact: true })
    .fill('Другой заголовок');
};

const scenarios = [
  { name: 'empty', empty: true, action: () => {} },
  { name: 'loading', pending: true, before: get(hold), action: () => {} },
  {
    name: 'load-error',
    before: get(serverError),
    action: ({ page }) =>
      block(page).getByRole('alert').first().waitFor({ timeout: 30000 }),
  },
  { name: 'articles', action: () => {} },
  { name: 'open', action: openAll },
  { name: 'preview', action: press('Предпросмотр') },
  { name: 'mobile', action: press('Мобильный') },
  {
    name: 'mobile-preview',
    action: async (opened) => {
      await press('Мобильный')(opened);
      await press('Предпросмотр')(opened);
      await openAll(opened);
    },
  },
  {
    name: 'refused',
    before: patches(serverError),
    action: async (opened) => {
      await type(opened);
      await blur(opened.page);
      await block(opened.page).getByRole('alert').first().waitFor();
    },
  },
  {
    name: 'adding',
    pending: true,
    before: patches(hold),
    action: async ({ page }) => {
      await block(page)
        .getByRole('button', { name: '+ Добавить статью' })
        .click();
    },
  },
  {
    name: 'invalid-image',
    action: async ({ page }) => {
      await filled(page)
        .locator('input[type=file]')
        .first()
        .setInputFiles({
          name: 'cover.png',
          mimeType: 'image/png',
          buffer: Buffer.from('not an image'),
        });
      await filled(page).locator('small[role=alert]').waitFor();
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g4-company-plan'),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await routeMedia(opened.page);
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      const { page } = opened;
      await page.locator('#g4-company-plan > summary').click();
      await block(page).waitFor({ state: 'attached' });
      // The group of the articles is open from the start.
      if (!scenario.empty && !scenario.name.startsWith('load'))
        await filled(page).waitFor();
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
