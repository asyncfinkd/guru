// G01Be paired React/Rust verification of the site audit cards «Cookie-баннер с
// согласием» and «Футер». Complete Gate 1 pages without a product are compared.
// Environment and output as in rust-g00-pair-runner.mjs.
import { api, blur, runPairs } from './rust-g00-pair-runner.mjs';
import {
  banner,
  block,
  cardOf,
  CONTACTS,
  LEGAL,
  openAll,
  seedCompany,
  seedFields,
  seedPlatform,
  seedTerms,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const whole =
  (name) =>
  ({ page }) =>
    openAll(page, name);
const fields = (card, values) => (call, seeded) =>
  seedFields(call, seeded, card, values);
const terms = (legal) => (call, seeded) =>
  seedTerms(call, seeded, { ...LEGAL, ...legal });
const all =
  (...seeds) =>
  async (call, seeded) => {
    for (const seed of seeds) await seed(call, seeded);
  };
const NOTES = {
  hero__result: 'Коротко и без жаргона',
  actions__proof: 'Бриф, стр. 4',
  actions__mode: 'not_needed',
};
const TEXTS = {
  heading: 'Cookie на сайте ателье',
  intro: 'Мы считаем посещения, чтобы улучшать сайт.',
  accept: 'Принять',
  reject: 'Отклонить',
  settings: 'Настроить',
  policy: 'Политика ателье',
  ...NOTES,
};

const scenarios = [
  { name: 'cookie-unknown', action: whole('cookie') },
  {
    name: 'cookie-not-required',
    more: terms({ processes_personal_data: false, tracking_consent: false }),
    action: whole('cookie'),
  },
  { name: 'cookie-widget', more: terms(), action: whole('cookie') },
  {
    name: 'cookie-widget-filled',
    more: all(
      terms(),
      fields('cookie', {
        ...banner(TEXTS),
        cookie_zone: 'ru_eu',
        cookie_category_analytics: 'yes',
        cookie_category_advertising: 'no',
        cookie_widget_always: 'no',
      }),
    ),
    action: whole('cookie'),
  },
  {
    name: 'cookie-preview-settings',
    more: all(terms(), fields('cookie', { cookie_category_analytics: 'yes' })),
    action: async ({ page }) => {
      const card = await openAll(page, 'cookie');
      const preview = card.locator('section section');
      await preview.getByRole('button').nth(2).click();
      await preview.getByRole('checkbox').nth(1).click();
    },
  },
  {
    name: 'cookie-preview-closed',
    more: terms(),
    action: async ({ page }) => {
      const card = await openAll(page, 'cookie');
      await card.locator('section section button').first().click();
      await card.locator('p[role=status]').waitFor();
    },
  },
  {
    name: 'cookie-notice',
    website: 'https://atelier.tilda.ws',
    more: all(
      terms({ tracking_consent: false }),
      fields('cookie', { ...banner(TEXTS), cookie_mode: 'notice_only' }),
    ),
    action: whole('cookie'),
  },
  {
    name: 'cookie-none',
    more: fields('cookie', { ...banner(TEXTS), cookie_mode: 'none' }),
    action: whole('cookie'),
  },
  {
    name: 'footer-empty',
    categories: 0,
    website: false,
    action: whole('footer'),
  },
  { name: 'footer-unknown', action: whole('footer') },
  {
    name: 'footer-products',
    more: seedPlatform,
    action: async ({ page }) => {
      const card = await openAll(page, 'footer');
      await card
        .getByText(/^Остальные причины/)
        .first()
        .click();
    },
  },
  {
    name: 'footer-filled',
    more: all(
      terms(),
      fields('contacts', CONTACTS),
      fields('footer', {
        'check:about': 'yes',
        'check:contacts': 'yes',
        contact_social: 'Телефон, Telegram',
        offer_status: 'ready',
      }),
    ),
    action: whole('footer'),
  },
  {
    name: 'footer-excluded',
    more: (call, { audit }) =>
      call(`${audit}/cards/footer/decision`, 'PUT', { decision: 'excluded' }),
    action: whole('footer'),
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
      await cardOf('footer')(opened.page).waitFor();
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
