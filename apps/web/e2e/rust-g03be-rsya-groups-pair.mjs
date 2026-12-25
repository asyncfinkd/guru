// G03Be paired React/Rust verification of «Яндекс Директ / РСЯ ·
// Продукт/Услуга» with its first step: the groups, the audience, the ads with
// their pictures, callouts and quick links. Environment and output as in
// rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { servePictures } from './rust-g01b-fixture.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  control,
  filledRsya,
  seedPhrases,
  steadyClock,
} from './rust-g03-fixture.mjs';

/** Every changed answer is made here, so all captures share a project. */
const projects = new Map();
function seed(context, origin, { empty = false }) {
  if (!projects.has(empty)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      empty,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        const products = await seedProducts(call, seeded.root);
        const groups = `${seeded.root}/products/${products.first}/implementation/rsya/groups`;
        if (!empty) await seedPhrases(call, seeded.root, products.first);
        // Opening the card adds the first group only where there is none.
        await call(groups, 'POST', { jtbd: empty ? '' : 'primary' });
        if (!empty) await call(groups, 'POST', { jtbd: 'primary' });
        return { ...seeded, ...products };
      }),
    );
  }
  return projects.get(empty);
}

const patched =
  (change) =>
  ({ page, seeded }) =>
    routeGets(
      page,
      seeded,
      [`/products/${seeded.first}/implementation/paid-tools`],
      async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        change(json.rsya, json);
        await route.fulfill({ response, json });
      },
    );
const card = (page) => page.locator('#g4-product-direct-rsya');
const group = (page) =>
  card(page)
    .locator('section', {
      has: page.locator(':scope > div > button[aria-label*="группу 1"]'),
    })
    .last();
const summary = (scope) => scope.locator(':scope > summary').click();
const none = () => {};
const editor = async ({ page }) => {
  await group(page)
    .getByRole('button', { name: 'Развернуть группу 1' })
    .click();
  await group(page).getByText('Фундамент группы', { exact: true }).waitFor();
};
/** The pictures of the ad have answered. */
const pictures = async ({ page }) => {
  await page.waitForFunction(() =>
    [...document.querySelectorAll('#g4-product-direct-rsya img')].every(
      (image) => image.complete,
    ),
  );
};
const extras = async (opened) => {
  await editor(opened);
  await pictures(opened);
  const details = group(opened.page).locator('details', {
    has: opened.page.locator(':scope > summary', {
      hasText: /^Уточнения и быстрые ссылки/,
    }),
  });
  await summary(details.first());
  return details.first();
};
const press = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first().click();

const scenarios = [
  { name: 'card-empty', empty: true, action: none },
  { name: 'editor-empty', empty: true, action: editor },
  { name: 'groups', action: none },
  {
    name: 'group-only',
    before: patched((rsya) => {
      Object.assign(rsya, { status: 'ready', available_jtbd: [], ad_count: 3 });
      rsya.groups.length = 1;
      Object.assign(rsya.groups[0], {
        fixed: true,
        status: 'ready',
        can_delete: false,
        phrase_count: 21,
      });
      rsya.groups[0].readiness.ready = true;
    }),
    action: none,
  },
  {
    name: 'group-chosen',
    action: ({ page }) =>
      card(page).locator('select').selectOption({ index: 1 }),
  },
  { name: 'editor', action: editor },
  {
    name: 'editor-filled',
    before: patched(filledRsya),
    action: async (opened) => {
      await editor(opened);
      await pictures(opened);
    },
  },
  {
    name: 'editor-fixed',
    before: patched((rsya) => {
      filledRsya(rsya);
      Object.assign(rsya.groups[0], {
        fixed: true,
        status: 'ready',
        issues: [],
      });
      rsya.groups[0].readiness.ready = true;
    }),
    action: async (opened) => {
      await extras(opened);
    },
  },
  {
    name: 'audience-draft',
    before: patched(filledRsya),
    action: async (opened) => {
      await editor(opened);
      const { page } = opened;
      await group(page).locator('details > summary').first().click();
      await press(group(page), 'Не использовать фразы');
      await control(group(page), 'Автотаргетинг').selectOption('false');
    },
  },
  {
    name: 'audience-refused',
    before: ({ page }) =>
      page.route('**/implementation/rsya/groups/*', serverError),
    action: async (opened) => {
      await editor(opened);
      const { page } = opened;
      await control(group(page), 'Условия включения').fill('помолвка');
      await press(group(page), 'Сохранить условия аудитории');
      await group(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'extras',
    before: patched(filledRsya),
    action: async (opened) => {
      const details = await extras(opened);
      await press(details, '+ Уточнение');
      await press(details, '+ Быстрая ссылка');
    },
  },
  {
    name: 'extras-empty',
    action: async (opened) => {
      await extras(opened);
    },
  },
  {
    name: 'picture-refused',
    action: async (opened) => {
      await editor(opened);
      const { page } = opened;
      await group(page)
        .locator('input[type=file]')
        .last()
        .setInputFiles({
          name: 'большой.png',
          mimeType: 'image/png',
          buffer: Buffer.alloc(900 * 1024 + 1),
        });
      await group(page)
        .getByText(/^Файл больше 900 КБ/)
        .waitFor();
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g4-product-plan'),
  section: card,
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await steadyClock(opened.page);
      await servePictures(opened.page);
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      const { page } = opened;
      const plan = page.locator('#g4-product-plan');
      await summary(plan);
      await plan.locator('[data-plan-direction]').first().waitFor();
      const tools = page.locator('#g4-product-paid-tools');
      await summary(tools);
      await summary(tools.locator('details', { has: card(page) }).first());
      await card(page).waitFor();
      if (!(await card(page).evaluate((node) => node.open)))
        await summary(card(page));
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
