// G01Bg paired React/Rust verification of «Карточка товара · Продукт/Услуга».
// Complete Gate 1 pages are compared, without the block not ported yet.
// Environment and output as in rust-g00-pair-runner.mjs.
import { api, blur, runPairs } from './rust-g00-pair-runner.mjs';
import {
  button,
  CARD,
  card,
  cardSemantics,
  openCardPage,
  openCardSection,
  seedCard,
  seedCardPhotos,
  seedCompany,
  seedGallery,
  seedPhrases,
  seedProductCtas,
  seedService,
  seedSource,
  seedTerms,
  setCard,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const pictures = (page) =>
  page.waitForFunction(() =>
    [...document.querySelectorAll('#product-card-block img')].every(
      (image) => image.complete && image.naturalWidth,
    ),
  );
const gallery = (count) => ({
  more: (call, seeded) => seedGallery(call, seeded, count),
  action: async ({ page }) => {
    await openCardSection(page, '1. Герой');
    await openCardSection(page, '2. Галерея');
    await pictures(page);
  },
});

const scenarios = [
  { name: 'card-no-page', page: false, action: async () => {} },
  { name: 'card-closed', action: async () => {} },
  { name: 'card-empty', action: ({ page }) => openCardPage(page) },
  {
    name: 'card-filled',
    fields: CARD,
    more: async (call, seeded) => {
      await seedGallery(call, seeded, 3);
      await seedCardPhotos(call, seeded);
      await seedSource(call, seeded);
      await call(`${seeded.card}/conditions`, 'POST');
    },
    action: async ({ page }) => {
      await openCardPage(page);
      await pictures(page);
    },
  },
  { name: 'card-one-photo', ...gallery(1) },
  { name: 'card-full-gallery', ...gallery(4) },
  {
    name: 'card-final-texts',
    fields: CARD,
    more: (call, seeded) =>
      seedTerms(call, seeded).then(() =>
        setCard(call, seeded, { reviews_has_cases: 'no' }),
      ),
    action: async ({ page }) => {
      await openCardSection(page, '6. Отзывы');
      const final = await openCardSection(page, '7. Финальный CTA');
      await final.getByText('Редактировать тексты и CTA').click();
      await final.locator('input[type=tel]').fill('89991234567');
      await final.getByRole('checkbox').first().check();
    },
  },
  {
    name: 'card-picker',
    more: seedProductCtas,
    action: async ({ page }) => {
      const hero = await openCardSection(page, '1. Герой');
      await button(hero, 'Выбрать CTA из стратегической основы')
        .first()
        .click();
    },
  },
  {
    name: 'card-decisions',
    more: async (call, { card: path }) => {
      for (const [section, decision] of [
        ['hero', 'excluded'],
        ['page_semantics', 'excluded'],
        ['seo', 'excluded'],
      ])
        await call(`${path}/sections/${section}/decision`, 'PUT', { decision });
    },
    action: async () => {},
  },
  {
    name: 'card-excluded',
    more: (call, { audit }) =>
      call(`${audit}/product-cards/product-card/decision`, 'PUT', {
        decision: 'excluded',
      }),
    action: async () => {},
  },
  {
    name: 'card-queries',
    more: (call, seeded) => seedPhrases(call, seeded, 2, 'product'),
    action: async ({ page }) => {
      const of = cardSemantics(page);
      await of.locator(':scope > summary').click();
      await button(of, 'Выбрать из «Семантики и спроса»').click();
    },
  },
  {
    // A product without a type has both cards.
    name: 'card-and-service',
    seed: seedService,
    action: async () => {},
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed: async (context, origin, scenario) => {
    const call = (...args) => api(context, origin, ...args);
    const seeded = await seedCompany(call, 'Ателье «Нить»', scenario);
    const own = scenario.seed ?? seedCard;
    await own(call, seeded, scenario.fields, scenario);
    await scenario.more?.(call, seeded);
    return seeded;
  },
  ready: (page) => card(page),
  section: (page) => page.locator('main section').last(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
