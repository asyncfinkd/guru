// G01Bf paired React/Rust verification of «Страница услуги · Продукт/Услуга»
// with its photos and the picking of queries from «Семантика и спрос».
// Complete Gate 1 pages are compared, without the blocks not ported yet.
// Environment and output as in rust-g00-pair-runner.mjs.
import { api, blur, runPairs } from './rust-g00-pair-runner.mjs';
import {
  button,
  openService,
  openServiceSection,
  rate,
  seedCompany,
  seedCtas,
  seedPhotos,
  seedPhrases,
  seedService,
  SERVICE,
  servePictures,
  service,
  serviceSemantics,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const FLAGS = {
  h1__flag: 'works',
  service_subhead__flag: 'needs_improvement',
  service_subhead__flagNote: 'Короче',
  service_hero_button__flag: 'broken',
  service_hero_button__flagNote: 'Не нажимается',
  service_social_proof__flag: 'missing',
  service_mini_block__flag: 'not_needed',
  service_final_offer__flag: 'needs_improvement',
  service_final_trust__flag: 'missing',
};
const pictures = async (page) => {
  await page.waitForFunction(() =>
    [...document.querySelectorAll('#service-page-block img')].every(
      (image) => image.complete && image.naturalWidth,
    ),
  );
};
const semantics = async (page) => {
  const of = serviceSemantics(page);
  await of.locator(':scope > summary').click();
  return of;
};

const scenarios = [
  { name: 'service-no-page', page: false, action: async () => {} },
  { name: 'service-closed', action: async () => {} },
  { name: 'service-empty', action: ({ page }) => openService(page) },
  {
    name: 'service-filled',
    fields: SERVICE,
    more: seedPhotos,
    action: async ({ page }) => {
      await openService(page);
      await pictures(page);
    },
  },
  {
    name: 'service-flags',
    fields: { ...SERVICE, ...FLAGS },
    action: ({ page }) => openService(page),
  },
  {
    name: 'service-picker',
    more: seedCtas,
    action: async ({ page }) => {
      const hero = await openServiceSection(page, '1. Герой');
      await button(hero, 'Выбрать CTA из стратегической основы').click();
    },
  },
  {
    name: 'service-photo-errors',
    fields: SERVICE,
    action: async ({ page }) => {
      const hero = await openServiceSection(page, '1. Герой');
      const url = hero.getByLabel(/Прямая ссылка на изображение$/);
      const attach = button(hero, 'Добавить по ссылке');
      await url.first().fill('http://example.com/a.png');
      await attach.first().click();
      await url.last().fill('https://images.example.com/missing.png');
      await attach.last().click();
      await hero.getByRole('alert').nth(1).waitFor();
    },
  },
  {
    name: 'service-extra-cards',
    fields: SERVICE,
    action: async ({ page }) => {
      const faq = await openServiceSection(page, '7. FAQ');
      await button(faq, '+ Добавить вопрос').click();
      const price = await openServiceSection(page, '6. Цена');
      await button(price, '+ Добавить карточку').click();
    },
  },
  {
    name: 'service-not-needed',
    more: (call, { audit, product }) =>
      call(`${audit}/service-pages/${product}/page-needed`, 'PUT', {
        page_needed: 'not_needed',
      }),
    action: async () => {},
  },
  {
    name: 'service-excluded',
    more: (call, { audit }) =>
      call(`${audit}/product-cards/service-page/decision`, 'PUT', {
        decision: 'excluded',
      }),
    action: async () => {},
  },
  {
    name: 'service-queries',
    more: async (call, seeded) => {
      await seedPhrases(call, seeded, 2);
      await rate(call, seeded, 'пошив платья', 'low');
    },
    action: async ({ page }) => {
      const of = await semantics(page);
      await of.getByRole('note').waitFor();
    },
  },
  {
    name: 'service-sources',
    more: seedPhrases,
    action: async ({ page }) => {
      const of = await semantics(page);
      await button(of, 'Выбрать из «Семантики и спроса»').click();
      await of.getByLabel(/^Показать фразы/).click();
    },
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed: async (context, origin, scenario) => {
    const call = (...args) => api(context, origin, ...args);
    const seeded = await seedCompany(call, 'Ателье «Нить»', scenario);
    await seedService(call, seeded, scenario.fields, scenario);
    await scenario.more?.(call, seeded);
    return seeded;
  },
  ready: (page) => service(page),
  section: (page) => page.locator('main section').last(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: ({ page }) => servePictures(page),
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
