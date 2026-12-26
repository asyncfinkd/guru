// G03Bh paired React/Rust verification of «Запуск» of the company's ad groups:
// its settings, the page check of Gate 2 and the plan. Environment and output
// as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { PICTURE, servePictures } from './rust-g01b-fixture.mjs';
import { seedProject } from './rust-g02-fixture.mjs';
import {
  COMPANY_PHRASES as PHRASES,
  UNPORTED,
  companyPlan,
  control,
  filledTracking,
  launchStatus,
  pageTraffic,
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
        const { root } = seeded;
        const own = root + '/implementation';
        if (empty) return seeded;
        await seedCompanyPhrases(call, root);
        const [segment_id] = await seedCompanySources(call, root);
        for (const phrase_keys of [[PHRASES[0], PHRASES[3]], [PHRASES[1]]])
          await call(own + '/company-search/groups', 'POST', {
            intent: 'transactional',
            phrase_keys,
          });
        await call(own + '/company-rsya/groups', 'POST', {
          name: 'Невесты Москвы',
          segment_id,
          page_key: 'fixed:home',
          interests: 'свадьба\nплатья',
          audience: {
            keywords: 'пошив\nпримерка',
            segment: '',
            include: 'помолвка',
            exclude: 'прокат',
            domains: 'salon.example.com',
            autotargeting: true,
          },
        });
        return seeded;
      }),
    );
  }
  return projects.get(empty);
}

/** The ad, the period and the parameters of a group that is ready. */
const filled = (launch, rsya) => {
  Object.assign(launch.settings, {
    headline: 'Платье к вашей дате',
    ad_text: 'Сошьём за три недели\nс двумя примерками',
    offer_id: launch.offers[0].id,
    page_key: rsya ? null : 'fixed:home',
    period_start: '2027-01-04',
    period_end: '2027-02-02',
    strategy: 'Максимум конверсий',
    budget: '60000',
  });
  launch.page = {
    key: 'fixed:home',
    name: 'Главная',
    url: 'https://atelier.example.com/',
  };
  launch.final_url =
    'https://atelier.example.com/?utm_source=yandex&utm_medium=cpc';
  launch.issues = [];
  launch.version = 2;
  filledTracking(launch);
};
const pictures = (launch) => {
  const image = (at, change) => ({
    id: `0198f000-0000-7000-8000-00000000000${at}`,
    link: true,
    mime: '',
    name: `платье-${at}.png`,
    size: 204800,
    url: at === 1 ? PICTURE : PICTURE + '?gone',
    width: 1200,
    height: 900,
    ...change,
  });
  const images = [image(1), image(2, { width: 0, height: 0 })];
  launch.settings.ad_images = { images, preview_image: images[0].id };
  launch.settings.ad_videos = {
    vertical: 'https://video.example.com/9.mp4',
    square: null,
    wide: null,
  };
  launch.image_checks = [
    { family: 'standard', issues: [] },
    { family: 'unknown', issues: ['unknown_size'] },
  ];
};

const answers =
  ({
    change = () => {},
    direct = launchStatus(),
    traffic = [pageTraffic()],
    tracking,
    plan,
  } = {}) =>
  async ({ page, seeded }) => {
    const own = `**/api${seeded.root}`;
    const launches = `${own}/implementation/company-launch/*/*`;
    await page.route(launches, async (route) => {
      if (route.request().method() !== 'GET') return route.fallback();
      const response = await route.fetch();
      const json = await response.json();
      change(json);
      await route.fulfill({ response, json });
    });
    await page.route(`${launches}/direct-status**`, (route) =>
      route.fulfill({ json: direct }),
    );
    const pages = `${own}/traffic-readiness/company-direct-pages`;
    await page.route(pages, (route) => route.fulfill({ json: traffic }));
    await page.route(pages + '/tracking?**', (route) =>
      route.fulfill({
        json: tracking ?? {
          state: 'no_campaign',
          skipped: 0,
          omissions: [],
          campaigns: [],
        },
      }),
    );
    if (plan)
      await page.route(`${launches}/plan`, async (route) => {
        const [placement, group] = route.request().url().split('/').slice(-3);
        const tool = placement === 'rsya' ? 'yandex_rsya' : 'yandex_search';
        if (route.request().method() !== 'GET') return serverError(route);
        await route.fulfill({ json: plan(group, tool) });
      });
  };
const search = (page) => page.locator('#g4-company-direct-search');
const rsya = (page) => page.locator('#g4-company-direct-rsya');
const launch = (card) =>
  card.locator('details', {
    has: card.page().locator(':scope > summary', { hasText: /^2 Запуск$/ }),
  });
const press = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first().click();
const loaded = (panel) =>
  panel
    .getByRole('button', { name: 'Сохранить параметры', exact: true })
    .waitFor({ timeout: 60000 });
const choose = async ({ page }) => {
  const panel = launch(search(page));
  await panel.locator('select').first().selectOption({ index: 1 });
  return panel;
};
const open = async (opened) => {
  const panel = await choose(opened);
  await loaded(panel);
  return panel;
};
const none = () => {};
const SEARCH = { card: search };
const RSYA = { card: rsya };
const LAUNCH = '/implementation/company-launch/';

const scenarios = [
  { ...SEARCH, name: 'search-no-groups', empty: true, action: none },
  { ...RSYA, name: 'rsya-no-groups', empty: true, action: none },
  { ...SEARCH, name: 'search-choose', action: none },
  { ...SEARCH, name: 'search-new', action: open },
  {
    ...SEARCH,
    name: 'search-loading',
    pending: true,
    before: async ({ page, seeded }) =>
      page.route(`**/api${seeded.root}${LAUNCH}*/*`, hold),
    action: choose,
  },
  {
    ...SEARCH,
    name: 'search-error',
    before: async ({ page, seeded }) =>
      page.route(`**/api${seeded.root}${LAUNCH}*/*`, serverError),
    action: async (opened) => {
      const panel = await choose(opened);
      await panel.getByRole('alert').first().waitFor({ timeout: 60000 });
    },
  },
  {
    ...SEARCH,
    name: 'search-ready',
    before: answers({
      change: filled,
      tracking: {
        state: 'checked',
        skipped: 0,
        omissions: [{ campaign_id: '702', reason: 'missing_from_passport' }],
        campaigns: [
          {
            campaign_id: '701',
            counter: {
              state: 'match',
              expected: '104200300',
              actual: ['104200300'],
            },
            goal: { state: 'mismatch', expected: '3001', actual: ['3002'] },
          },
        ],
      },
      plan: (group, tool) => companyPlan(group, tool, 1),
    }),
    action: open,
  },
  {
    ...SEARCH,
    name: 'search-edited',
    before: answers({ change: filled }),
    action: async (opened) => {
      const panel = await open(opened);
      await control(panel, 'UTM и дополнительные параметры').fill('a=1');
    },
  },
  {
    ...SEARCH,
    name: 'search-gone',
    before: answers({
      change: (data) => {
        filled(data);
        Object.assign(data, { offers: [], pages: [], page: null });
        data.issues = ['page_unavailable', 'offer_unavailable'];
        data.final_url = null;
      },
      traffic: [],
      plan: (group, tool) => ({
        ...companyPlan(group, tool),
        source: null,
        missing: ['page', 'period', 'goal'],
      }),
    }),
    action: open,
  },
  {
    ...SEARCH,
    name: 'search-refused',
    before: async (opened) => {
      await answers({ change: filled })(opened);
      await opened.page.route(
        `**/api${opened.seeded.root}${LAUNCH}*/*`,
        (route) =>
          route.request().method() === 'PUT'
            ? serverError(route)
            : route.fallback(),
      );
    },
    action: async (opened) => {
      const panel = await open(opened);
      await control(panel, 'Бюджет на период').fill('1');
      await press(panel, 'Сохранить параметры');
      await panel.getByRole('alert').first().waitFor({ timeout: 60000 });
    },
  },
  {
    ...SEARCH,
    name: 'plan-form',
    before: answers({
      change: filled,
      plan: (group, tool) => companyPlan(group, tool, 3),
    }),
    action: async (opened) => {
      const panel = await open(opened);
      await panel.locator('summary', { hasText: /^Предыдущие/ }).click();
      await press(panel, 'Утвердить план');
      await control(panel, 'Общий бюджет кампании').selectOption('approve');
    },
  },
  {
    ...SEARCH,
    name: 'plan-refused',
    before: answers({ change: filled, plan: companyPlan }),
    action: async (opened) => {
      const panel = await open(opened);
      await press(panel, 'Утвердить план');
      await press(panel, 'Сохранить версию плана');
      await panel
        .locator('p.text-status-problem')
        .first()
        .waitFor({ timeout: 60000 });
    },
  },
  {
    ...RSYA,
    name: 'rsya-new',
    action: ({ page }) => loaded(launch(rsya(page))),
  },
  {
    ...RSYA,
    name: 'rsya-ready',
    before: answers({
      change: (data) => {
        filled(data, true);
        pictures(data);
      },
      traffic: [pageTraffic({ url_check: null, counter_id: null, goal: null })],
      plan: (group, tool) => companyPlan(group, tool, 2),
    }),
    action: ({ page }) => loaded(launch(rsya(page))),
  },
  {
    ...RSYA,
    name: 'rsya-issues',
    before: answers({
      change: (data) => {
        data.page = null;
        data.rsya_audience = null;
        data.rsya_segment = null;
        data.issues = [
          ...['page_missing', 'offer_missing', 'headline_missing'],
          ...['ad_text_missing', 'image_missing', 'images_need_review'],
          ...['segment_missing', 'period_incomplete'],
        ];
      },
    }),
    action: ({ page }) => loaded(launch(rsya(page))),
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
      await servePictures(opened.page);
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      const { page } = opened;
      const plan = page.locator('#g4-company-plan');
      const summary = (scope) => scope.locator(':scope > summary').click();
      await summary(plan);
      await plan.locator('[data-plan-direction]').first().waitFor();
      await card(page).waitFor();
      await summary(card(page));
      await summary(launch(card(page)));
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
