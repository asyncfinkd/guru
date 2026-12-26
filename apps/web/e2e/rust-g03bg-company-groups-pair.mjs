// G03Bg paired React/Rust verification of «Платные инструменты компании»: the
// groups of Search and РСЯ with their editors. Environment and output as in
// rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProject } from './rust-g02-fixture.mjs';
import {
  COMPANY_PHRASES as PHRASES,
  UNPORTED,
  control,
  seedCompanyPhrases,
  seedCompanySources,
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
        if (empty) return seeded;
        const { root } = seeded;
        await seedCompanyPhrases(call, root);
        const segments = await seedCompanySources(call, root);
        const own = root + '/implementation';
        for (const phrase_keys of [[PHRASES[0], PHRASES[3]], [PHRASES[1]]])
          await call(own + '/company-search/groups', 'POST', {
            intent: 'transactional',
            phrase_keys,
          });
        const audience = {
          keywords: 'пошив\nпримерка',
          segment: 'Невесты Москвы',
          include: 'помолвка',
          exclude: 'прокат',
          domains: 'salon.example.com',
          autotargeting: true,
        };
        for (const draft of [
          {
            name: 'Невесты Москвы',
            segment_id: segments[0],
            page_key: 'fixed:home',
            interests: 'свадьба\nплатья',
            audience,
          },
          {
            name: '',
            segment_id: null,
            page_key: null,
            interests: '',
            audience: null,
          },
        ])
          await call(own + '/company-rsya/groups', 'POST', draft);
        return seeded;
      }),
    );
  }
  return projects.get(empty);
}

const patched =
  (path, change) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [`/implementation/${path}`], async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      change(json);
      await route.fulfill({ response, json });
    });
const failing =
  (path, handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [`/implementation/${path}`], handler);
const writing =
  (path) =>
  (handler) =>
  async ({ page }) => {
    await page.route(`**/implementation/${path}/groups*`, handler);
    await page.route(`**/implementation/${path}/groups/*`, handler);
  };
const search = (page) => page.locator('#g4-company-direct-search');
const rsya = (page) => page.locator('#g4-company-direct-rsya');
const summary = (scope) => scope.locator(':scope > summary').click();
const press = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first().click();
const none = () => {};
const intent = (page, name) =>
  search(page).locator('details', {
    has: page.locator(':scope > summary', { hasText: name }),
  });
const buying = async ({ page }) => {
  await summary(intent(page, 'Транзакционное'));
  return intent(page, 'Транзакционное');
};
const SEARCH = { card: search };
const RSYA = { card: rsya };

const scenarios = [
  { ...SEARCH, name: 'search-empty', empty: true, action: none },
  {
    ...SEARCH,
    name: 'search-loading',
    pending: true,
    before: failing('company-search', hold),
    action: none,
  },
  {
    ...SEARCH,
    name: 'search-error',
    before: failing('company-search', serverError),
    action: ({ page }) =>
      search(page).getByRole('alert').first().waitFor({ timeout: 60000 }),
  },
  {
    ...SEARCH,
    name: 'search-groups',
    action: async (opened) => {
      for (const name of ['Коммерческое', 'Информационное'])
        await summary(intent(opened.page, name));
      await buying(opened);
    },
  },
  {
    ...SEARCH,
    name: 'search-assigned',
    before: patched('company-search', (data) => {
      const of = data.intents.find((item) => item.intent === 'transactional');
      Object.assign(of, { candidates: [], unavailable: 'already_assigned' });
      const other = data.intents.find((item) => item.intent === 'commercial');
      other.unavailable = 'no_confirmed_phrases';
      delete data.forecast;
      delete of.groups[0].forecast;
    }),
    action: async (opened) => {
      await summary(intent(opened.page, 'Коммерческое'));
      await buying(opened);
    },
  },
  {
    ...SEARCH,
    name: 'search-new',
    action: async (opened) => {
      await press(await buying(opened), '+ Создать группу объявлений');
    },
  },
  {
    ...SEARCH,
    name: 'search-edit',
    action: async (opened) => {
      const card = await buying(opened);
      await press(card, 'Редактировать');
      await card.locator('form').waitFor();
      await control(card, 'Частота').selectOption('unknown');
    },
  },
  {
    ...SEARCH,
    name: 'search-refused',
    before: writing('company-search')(serverError),
    action: async (opened) => {
      const card = await buying(opened);
      await press(card, '+ Создать группу объявлений');
      await press(card, 'Сохранить группу');
      await card.getByRole('alert').waitFor({ timeout: 60000 });
    },
  },
  { ...RSYA, name: 'rsya-empty', empty: true, action: none },
  {
    ...RSYA,
    name: 'rsya-empty-editor',
    empty: true,
    action: ({ page }) => press(rsya(page), '+ Добавить группу'),
  },
  { ...RSYA, name: 'rsya-groups', action: none },
  {
    ...RSYA,
    name: 'rsya-editor',
    action: ({ page }) => press(rsya(page), 'Редактировать'),
  },
  {
    ...RSYA,
    name: 'rsya-gone',
    before: patched('company-rsya', (data) => {
      Object.assign(data, {
        segments: [],
        pages: [],
        offers: [],
        competitor_domains: ['salon.example.com', 'moda.example.org'],
      });
    }),
    action: ({ page }) => press(rsya(page), 'Редактировать'),
  },
  {
    ...RSYA,
    name: 'rsya-refused',
    before: writing('company-rsya')(serverError),
    action: async ({ page }) => {
      await press(rsya(page), '+ Добавить группу');
      await control(rsya(page), 'Название группы').fill('Новая группа');
      await press(rsya(page), 'Не использовать фразы');
      await press(rsya(page), 'Сохранить черновик');
      await rsya(page).getByRole('alert').waitFor({ timeout: 60000 });
    },
  },
  {
    ...RSYA,
    name: 'rsya-saving',
    pending: true,
    before: writing('company-rsya')(hold),
    action: async ({ page }) => {
      await press(rsya(page), '+ Добавить группу');
      await press(rsya(page), 'Сохранить черновик');
      await page.waitForFunction(
        () =>
          document.querySelector('#g4-company-direct-rsya fieldset').disabled,
      );
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g4-company-plan'),
  section: (page) => page.locator('section', { has: search(page) }).last(),
  scenarios: scenarios.map(({ card, ...scenario }) => ({
    ...scenario,
    before: async (opened) => {
      await steadyClock(opened.page);
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      const { page } = opened;
      const plan = page.locator('#g4-company-plan');
      await summary(plan);
      await plan.locator('[data-plan-direction]').first().waitFor();
      await card(page).waitFor();
      await summary(card(page));
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
