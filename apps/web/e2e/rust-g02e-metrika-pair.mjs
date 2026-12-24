// G02e paired React/Rust verification of Gate 2 «Яндекс Метрика · Компания» and
// «Проверка рекламной страницы · Компания». Metrika and Direct need the network,
// so both sides get the same prepared answers. Environment and output as in
// rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  companyPages,
  controlView,
  crawl,
  directTracking,
  failedUrl,
  metrikaFields,
  metrikaGoals,
  openService,
  pageGoal,
  pageGoals,
  primaryGoal,
  seedProject,
  testedPageGoals,
} from './rust-g02-fixture.mjs';

const PATH = '/traffic-readiness';
const ID = 'company-yandex-metrika';
const PAGES = '#g2-company-page-traffic';

const seed = (context, origin) =>
  seedProject(
    (path, method, data, version) =>
      api(context, origin, path, method, data, version),
    'Ателье «Нить»',
  );

/** The checklist with these Metrika values, and answers of its other GETs. */
const prepared =
  (metrika, answers = {}, ids) =>
  async ({ page, seeded }) => {
    const all = {
      '/metrika/control-view': controlView('idle'),
      '/metrika/goals': metrikaGoals(),
      '/metrika/page-goals': pageGoals(),
      '/company-direct-pages': companyPages(),
      ...answers,
    };
    for (const [path, json] of Object.entries(all))
      await routeGets(page, seeded, [PATH + path], (route) =>
        typeof json === 'function' ? json(route) : route.fulfill({ json }),
      );
    await routeGets(page, seeded, [PATH], async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      Object.assign(json.metrika, metrika);
      if (ids !== undefined)
        Object.assign(json.webmaster, {
          pages: { ...crawl(), metrika_ids: ids },
          pages_current: true,
        });
      await route.fulfill({ response, json });
    });
  };
const refused = (status) => (route) =>
  route.fulfill({
    status,
    json: { error: { code: 'conflict', message: 'Источник не подключён.' } },
  });
const writes = (page, handler) =>
  page.route('**/api/projects/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();
const step = (page, id) => page.locator(`#g2-${ID}-${id}`);
/** Open the block; its sections are always shown. */
const open =
  (then) =>
  async ({ page }) => {
    const block = await openService(page, ID);
    await then?.(page, block);
  };
const loadedControl = (page, text) =>
  step(page, 's14').getByText(text).waitFor();
const goalList = (page) =>
  step(page, 's332').getByText('Активные цели').waitFor();
const control = (status, text, change) => ({
  name: 'control-' + status.replace('_', '-'),
  before: prepared(metrikaFields(), {
    '/metrika/control-view': controlView(status, change),
  }),
  action: open((page) => loadedControl(page, text)),
});
const goals = (name, answers, then, extra = {}) => ({
  name,
  before: prepared(metrikaFields(), answers),
  action: open(async (page) => {
    await goalList(page);
    await then?.(page, step(page, 's332'));
  }),
  ...extra,
});
const openPages = async (page) => {
  await openService(page, 'company-yandex-direct');
  await page.locator(PAGES + ' > summary').click();
  return page.locator(PAGES);
};
const pages = (name, answer, then, extra = {}) => ({
  name,
  before: prepared(metrikaFields(), { '/company-direct-pages': answer }),
  action: async ({ page }) => {
    const block = await openPages(page);
    await then?.(block, page);
  },
  ...extra,
});
const fill = async (block) => {
  await block.getByLabel('Название цели').fill('Каталог');
  await block.getByLabel('Точный путь страницы').fill('/catalog');
};

const scenarios = [
  {
    name: 'values-empty',
    before: prepared({}, {}, ['5']),
    action: open((page) => loadedControl(page, 'Создайте ссылку для одного')),
  },
  {
    name: 'values',
    before: prepared(metrikaFields(), {}, ['104200300']),
    action: open((page) => loadedControl(page, 'Создайте ссылку для одного')),
  },
  {
    name: 'values-other',
    before: prepared(
      metrikaFields({ counter_check: 'not_found', filter_mode: 'ip' }),
      {},
      ['6', '7'],
    ),
    action: open((page) => loadedControl(page, 'Создайте ссылку для одного')),
  },
  {
    name: 'values-refused',
    before: async (all) => {
      await prepared(metrikaFields(), {}, [])(all);
      await writes(all.page, serverError);
    },
    action: open(async (page) => {
      const input = step(page, 's12').getByLabel('ID счётчика');
      await input.fill('99');
      await input.blur();
      await step(page, 's12').locator('.text-status-problem').waitFor();
      await step(page, 's23').getByLabel('Вебвизор').selectOption('yes');
      await step(page, 's23').locator('.text-status-problem').waitFor();
    }),
  },
  control('counter_missing', 'Укажите ID счётчика'),
  control('waiting', 'Откройте контрольную страницу один раз'),
  control('confirmed', 'Метрика подтвердила'),
  control('expired', 'Срок контрольной ссылки истёк'),
  {
    name: 'control-error',
    before: prepared(metrikaFields(), {
      '/metrika/control-view': refused(422),
    }),
    action: open((page) => loadedControl(page, 'не подключён')),
  },
  {
    name: 'goal-picker',
    before: prepared(metrikaFields()),
    action: open(async (page, block) => {
      await goalList(page);
      await button(block, 'Выбрать цель из Метрики').click();
      await block.getByLabel('Цель счётчика 104200300').waitFor();
    }),
  },
  ...[null, 'works', 'not_works'].map((state) => ({
    name: 'goal-' + (state ?? 'unchecked').replace('_', '-'),
    before: prepared(metrikaFields({ primary_goal: primaryGoal(state) })),
    action: open(async (page, block) => {
      await goalList(page);
      await button(block, 'Выбрать другую цель').click();
      await block.getByLabel('Цель счётчика 104200300').waitFor();
    }),
  })),
  {
    name: 'goal-other-counter',
    before: prepared(
      metrikaFields({ primary_goal: primaryGoal('works', { counter: '7' }) }),
      { '/metrika/goals': { ...metrikaGoals(), goals: [] } },
    ),
    action: open(async (page, block) => {
      await goalList(page);
      await button(block, 'Выбрать другую цель').click();
      await block.getByText('нет активных целей').waitFor();
    }),
  },
  {
    name: 'goal-not-connected',
    before: prepared(metrikaFields({ primary_goal: primaryGoal() }), {
      '/metrika/goals': refused(409),
    }),
    action: open(async (page, block) => {
      await goalList(page);
      await block.getByText('Подключите Яндекс Метрику').waitFor();
    }),
  },
  goals('page-goals', {}, async (page, block) => {
    await block.locator('summary').filter({ hasText: 'Активные цели' }).click();
    await button(block, 'Добавить цель').click();
  }),
  goals('page-goals-rights', {
    '/metrika/page-goals': pageGoals([], {
      write_scope: false,
      write_permission: false,
    }),
  }),
  goals('page-goals-tested', {
    '/metrika/page-goals': pageGoals(testedPageGoals()),
  }),
  goals('page-goals-no-timeout', {
    '/metrika/page-goals': pageGoals(testedPageGoals(), {
      visit_timeout_seconds: null,
    }),
  }),
  {
    name: 'page-goals-error',
    before: prepared(metrikaFields(), {
      '/metrika/page-goals': refused(422),
    }),
    action: open((page) =>
      step(page, 's332').getByText('не подключён').waitFor(),
    ),
  },
  goals('page-goals-preview', {}, async (page, block) => {
    await writes(page, (route) =>
      route.fulfill({ json: pageGoal('/catalog') }),
    );
    await fill(block);
    await button(block, 'Проверить и предварительно показать').click();
    await block.getByText('Подтвердите операции').waitFor();
  }),
  goals(
    'page-goals-busy',
    { '/metrika/page-goals': pageGoals(testedPageGoals()) },
    async (page, block) => {
      await writes(page, hold);
      await button(block, 'Положительная проверка').click();
    },
    { pending: true },
  ),
  pages('pages', companyPages(), (block) =>
    block.getByText('Страница открывается').waitFor(),
  ),
  pages('pages-unknown', companyPages(), async (block) => {
    await block.getByLabel('Страница компании').selectOption('каталог/1');
    await block.getByText('Укажите счётчик компании').waitFor();
  }),
  pages(
    'pages-failed',
    companyPages({
      url_check: failedUrl(),
      counter_evidence: null,
      action_evidence: null,
    }),
    (block) => block.getByText('не прошёл проверку').waitFor(),
  ),
  pages('pages-empty', [], (block) =>
    block.getByText('Укажите страницу компании').waitFor(),
  ),
  pages('pages-error', refused(422), (block) =>
    block.getByRole('alert').waitFor(),
  ),
  pages(
    'pages-checking',
    companyPages(),
    async (block, page) => {
      await writes(page, hold);
      await button(block, 'Повторить проверку URL с UTM').click();
      await button(block, 'Проверяем URL с тестовыми UTM…').waitFor();
    },
    { pending: true },
  ),
  pages('pages-refused', companyPages(), async (block, page) => {
    await writes(page, serverError);
    await button(block, 'Снять подтверждение').click();
    await block.getByRole('alert').waitFor();
  }),
  ...[
    ['tracking', directTracking()],
    [
      'tracking-none',
      { state: 'no_campaign', skipped: 0, campaigns: [], omissions: [] },
    ],
    ['tracking-refused', null],
  ].map(([name, json]) =>
    pages(name, companyPages(), async (block, page) => {
      await page.route('**/company-direct-pages/tracking*', (route) =>
        json ? route.fulfill({ json }) : refused(422)(route),
      );
      await button(block, 'Сверить счётчик и цель кампании').click();
      await block
        .getByText(
          json?.campaigns.length
            ? 'Кампания № 7301'
            : /пока нет подтв|не подключён/,
        )
        .first()
        .waitFor();
    }),
  ),
];

await runPairs({
  gate: 'traffic-readiness',
  seed,
  ready: (page) => page.locator('#g2-group-company-site'),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
