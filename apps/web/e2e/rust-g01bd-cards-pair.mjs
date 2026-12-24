// G01Bd paired React/Rust verification of the site audit cards on the shared
// page model («О нас», «Контакты», the legal cards, «Thank you page», «404»),
// «Доставка / гарантии», «Хедер» and «Лендинг». Complete Gate 1 pages without a
// product are compared; the React blocks which are not ported yet are hidden.
// Environment and output as in rust-g00-pair-runner.mjs.
import { api, blur, runPairs } from './rust-g00-pair-runner.mjs';
import {
  ABOUT,
  block,
  button,
  cardOf,
  CONTACTS,
  DELIVERY,
  LEGAL,
  openAll,
  openCard,
  openWithin,
  seedCompany,
  seedCtas,
  seedFields,
  seedTerms,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const whole =
  (name) =>
  ({ page }) =>
    openAll(page, name);
const fields = (card, values) => (call, seeded) =>
  seedFields(call, seeded, card, values);
const terms =
  (legal = {}, landings = []) =>
  (call, seeded) =>
    seedTerms(call, seeded, { ...LEGAL, ...legal }, landings);
const all =
  (...seeds) =>
  async (call, seeded) => {
    for (const seed of seeds) await seed(call, seeded);
  };

const scenarios = [
  { name: 'pages-closed', more: terms(), action: async () => {} },
  { name: 'about-empty', action: whole('about') },
  {
    name: 'about-filled',
    more: all(terms(), fields('about', ABOUT)),
    action: whole('about'),
  },
  {
    name: 'about-picker',
    more: all(seedCtas, fields('about', ABOUT)),
    action: async ({ page }) => {
      const card = await openAll(page, 'about');
      await button(
        card.getByRole('group', { name: 'Финальный CTA', exact: true }),
        'Выбрать CTA из стратегической основы',
      ).click();
      await page.locator('dialog[open]').waitFor();
    },
  },
  { name: 'contacts-empty', action: whole('contacts') },
  {
    name: 'contacts-filled',
    more: all(terms(), fields('contacts', CONTACTS)),
    action: whole('contacts'),
  },
  {
    name: 'contacts-off',
    more: fields('contacts', {
      contacts_map__mode: 'not_needed',
      cta_mode: 'not_needed',
    }),
    action: whole('contacts'),
  },
  { name: 'offer-rules', more: terms(), action: whole('legal-offer') },
  { name: 'offer-unknown', action: whole('legal-offer') },
  {
    name: 'agreement-in-offer',
    more: terms({ site_rules_placement: 'offer' }),
    action: async ({ page }) => {
      const card = cardOf('legal-user-agreement')(page);
      await card.locator(':scope > summary > span').first().click();
      await button(card, 'Открыть правила в публичной оферте').waitFor();
    },
  },
  {
    name: 'agreement-separate',
    more: terms(),
    action: whole('legal-user-agreement'),
  },
  { name: 'returns', more: terms(), action: whole('legal-returns') },
  { name: 'privacy', more: terms(), action: whole('privacy') },
  {
    name: 'consent-forms',
    more: fields('data-consent', {
      forms_zone: 'ru_eu',
      forms_home_pdn: 'yes',
      forms_other_status: 'needs_improvement',
      forms_contacts_evidence: 'скрин 1',
    }),
    action: whole('data-consent'),
  },
  { name: 'delivery-empty', action: whole('delivery') },
  {
    name: 'delivery-filled',
    more: all(
      terms(),
      fields('contacts', CONTACTS),
      fields('delivery', DELIVERY),
    ),
    action: whole('delivery'),
  },
  { name: 'header-empty', categories: 0, action: whole('header') },
  {
    name: 'header-filled',
    more: all(
      terms(),
      fields('header', {
        'check:logo': 'yes',
        'check:phone': 'yes',
        'check:special': 'yes',
        special_name: 'Новинки',
      }),
    ),
    action: whole('header'),
  },
  {
    name: 'service-pages',
    action: async ({ page }) => {
      await openAll(page, 'thank-you');
      await openAll(page, 'not-found');
    },
  },
  {
    name: 'landing-default',
    action: ({ page }) => openCard(page, cardOf('landing')),
  },
  {
    name: 'landing-pages',
    more: all(terms({}, ['Свадебный сезон']), async (call, { audit }) => {
      const { landing } = await call(`${audit}/landing-pages`, 'POST');
      const path = `${audit}/landing-pages/${landing.pages.at(-1).id}`;
      await call(`${path}/name`, 'PUT', { name: 'Весна' });
      await call(`${path}/page-needed`, 'PUT', { page_needed: 'needed' });
      for (const [key, value] of Object.entries({
        h1: 'Платье к весне',
        landing_subhead: 'За семь дней',
        landing_visual__flag: 'missing',
        landing_main_button: 'Записаться',
        landing_price__flag: 'needs_improvement',
      }))
        await call(`${path}/fields`, 'PATCH', { key, value });
    }),
    action: async ({ page }) => {
      await openCard(page, cardOf('landing'));
      await openWithin(cardOf('landing')(page));
    },
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed: async (context, origin, scenario) => {
    const call = (...args) => api(context, origin, ...args);
    const seeded = await seedCompany(call, 'Ателье «Нить»', scenario);
    await scenario.more?.(call, seeded);
    return seeded;
  },
  ready: (page) => block(page),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await block(opened.page).locator(':scope > summary').click();
      await cardOf('landing')(opened.page).waitFor();
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
