// G01Bc paired React/Rust verification of the site audit cards «Каталог (хаб)»,
// «Категории» and «Страница блога». Complete Gate 1 pages without a product are
// compared; the React blocks which are not ported yet are hidden.
// Environment and output as in rust-g00-pair-runner.mjs.
import { api, blur, runPairs } from './rust-g00-pair-runner.mjs';
import {
  block,
  blog,
  button,
  categoriesCard,
  hub,
  openCard,
  openCategoryPage,
  openWithin,
  sectionIn,
  seedBlog,
  seedCategoryPages,
  seedCompany,
  seedCtas,
  seedHub,
  seedPlatform,
  servePictures,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const put = (path, body) => (call, seeded) =>
  call(`${seeded.audit}/${path}`, 'PUT', body);
const field = (card, key, value) => (call, seeded) =>
  call(`${seeded.audit}/cards/${card}/fields`, 'PATCH', { key, value });
const openHub = async (page) => {
  await openCard(page, hub);
  await openWithin(hub(page));
};
const links = (within) => sectionIn(within, '5. Пагинация + перелинковка');
const openLinks = async (within) => {
  await links(within).locator(':scope > summary > span').first().click();
  return links(within);
};
const openBlog = async ({ page }) => {
  await openCard(page, blog);
  await openWithin(blog(page));
};

const scenarios = [
  { name: 'cards-closed', filled: true, action: async () => {} },
  {
    name: 'hub-empty',
    categories: 0,
    website: false,
    action: ({ page }) => openHub(page),
  },
  { name: 'hub-filled', filled: true, action: ({ page }) => openHub(page) },
  {
    name: 'hub-no-reviews',
    more: field('catalog-hub', 'trust_has_reviews', 'no'),
    action: ({ page }) => openHub(page),
  },
  {
    name: 'hub-suggestions-picker',
    platform: true,
    action: async ({ page }) => {
      await openCard(page, hub);
      const section = await openLinks(hub(page));
      await button(section, 'Костюмы').click();
      await section.getByRole('menu').waitFor();
    },
  },
  {
    name: 'hub-not-needed',
    more: put('cards/catalog-hub/page-needed', { page_needed: 'not_needed' }),
    action: ({ page }) => openCard(page, hub),
  },
  {
    name: 'hub-approved-pages',
    filled: true,
    products: 11,
    more: async (call, { audit, categories }) => {
      const path = `${audit}/cards/catalog-hub/links`;
      await call(path, 'PUT', { links: [`categories:${categories[0]}`] });
      await call(`${path}/approve`, 'POST');
    },
    action: async ({ page }) => {
      await openCard(page, hub);
      const section = await openLinks(hub(page));
      await button(section, '2').click();
    },
  },
  {
    name: 'categories-list',
    filled: true,
    action: ({ page }) => openCard(page, categoriesCard),
  },
  {
    name: 'category-empty',
    more: (call, { audit, categories }) =>
      call(`${audit}/category-pages/${categories[0]}/page-needed`, 'PUT', {
        page_needed: 'needed',
      }),
    action: async ({ page }) => openWithin(await openCategoryPage(page, 0)),
  },
  {
    name: 'category-filled',
    filled: true,
    action: async ({ page }) => openWithin(await openCategoryPage(page, 0)),
  },
  {
    name: 'category-product-settings',
    filled: true,
    action: async ({ page }) => {
      const of = await openCategoryPage(page, 0);
      const products = sectionIn(of, '2. Товары · список');
      await products.locator(':scope > summary > span').first().click();
      await button(products, 'Заполнить описание').first().click();
      await products.getByLabel('Кнопка заказа').nth(1).click();
      await page.locator('dialog[open]').waitFor();
    },
    keepFocus: true,
  },
  {
    name: 'category-added-page',
    filled: true,
    action: async ({ page }) => openWithin(await openCategoryPage(page, 3)),
  },
  { name: 'blog-empty', action: openBlog },
  { name: 'blog-filled', filled: true, action: openBlog },
  {
    name: 'blog-feed',
    more: field('blog', 'opt_method', 'fd'),
    action: openBlog,
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed: async (context, origin, scenario) => {
    const call = (...args) => api(context, origin, ...args);
    const seeded = await seedCompany(call, 'Ателье «Нить»', scenario);
    if (scenario.filled || scenario.platform) {
      const products = await seedPlatform(call, seeded, scenario.products);
      if (scenario.filled) {
        await seedCtas(call, seeded);
        await seedHub(call, seeded);
        await seedCategoryPages(call, seeded, products);
        await seedBlog(call, seeded);
      }
    }
    await scenario.more?.(call, seeded);
    return seeded;
  },
  ready: (page) => block(page),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: ({ page }) => servePictures(page),
    action: async (opened) => {
      await block(opened.page).locator(':scope > summary').click();
      await hub(opened.page).waitFor();
      await scenario.action(opened);
      if (!scenario.keepFocus) await blur(opened.page);
    },
  })),
});
