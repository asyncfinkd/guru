// G02d paired React/Rust verification of Gate 2 «Яндекс Вебмастер · Компания».
// Checks of a published site and the Webmaster API need the network, so both
// sides get the same prepared results. Environment and output as in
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
  checkedWebmaster,
  crawl,
  openService,
  recrawlPages,
  seedProject,
  setSteps,
  UNPORTED,
  webmasterApi,
  webmasterConnection,
} from './rust-g02-fixture.mjs';

const PATH = '/traffic-readiness';
const ID = 'company-webmaster';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const seeded = await seedProject(call, 'Ателье «Нить»');
  if (scenario.website !== false)
    await call(
      seeded.root + '/profile',
      'PUT',
      { website: 'https://atelier.example.com' },
      0,
    );
  for (const [step, result] of Object.entries(scenario.marks ?? {}))
    await call(`${seeded.root}${PATH}/webmaster/steps/${step}`, 'PUT', {
      result,
    });
  return seeded;
}

const patched =
  (change) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [PATH], async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      change(json.webmaster);
      await route.fulfill({ response, json });
    });
const posts = (page, handler) =>
  page.route('**/api/projects/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();
/** Open the block, its sections and in `step` the disclosures `names` lists. */
const open =
  (step, ...names) =>
  async ({ page }) => {
    const block = await openService(page, ID);
    for (const number of ['2', '3'])
      await block
        .locator('summary')
        .filter({ hasText: new RegExp(`^${number}\\. `) })
        .click();
    const row = step && page.locator(`#g2-${ID}-${step}`);
    for (const name of names)
      await row.locator('summary').filter({ hasText: name }).first().click();
    return block;
  };
const HOW = 'Как сделать';
const DETAILS = 'Детали проверки';
const checked = patched(checkedWebmaster);
/** A connection with this state, otherwise the first visit. */
const connection = (name, change, extra = {}) => ({
  name,
  before: patched((webmaster) => {
    webmaster.connection = webmasterConnection(change);
    Object.assign(webmaster, extra);
  }),
  action: async ({ page }) => openService(page, ID),
});

const scenarios = [
  { name: 'no-site', website: false, action: open() },
  { name: 'first', action: open('s11', HOW, 'Зафиксировать ошибку') },
  { name: 'auto-guide', action: open('s34', HOW, DETAILS, 'Страницы без') },
  {
    name: 'marks',
    marks: { s11: 'done', s12: 'failed' },
    action: open('s11', HOW, DETAILS),
  },
  { name: 'checked', before: checked, action: open('s21', HOW) },
  {
    name: 'checked-pages',
    before: checked,
    action: async (all) => {
      const block = await open(
        's21',
        DETAILS,
        'Диагностика Вебмастера',
        'Успешные результаты',
      )(all);
      for (const path of ['catalog', 'cart', 'about'])
        await block
          .locator('summary')
          .filter({ hasText: `example.com/${path} — HTTP` })
          .click();
    },
  },
  {
    name: 'checked-sitemap',
    before: checked,
    action: open('s22', DETAILS, 'Sitemap из API'),
  },
  {
    name: 'historic',
    before: patched((webmaster) => {
      checkedWebmaster(webmaster);
      Object.assign(webmaster, {
        pages: crawl(true),
        pages_current: false,
        api_sitemap: 'undiscovered',
        recrawl: { pages: [], unchecked: 0, batch_size: 3 },
      });
      const { diagnostics, sitemaps } = webmaster.api.reports;
      Object.assign(diagnostics, { issues: [], incomplete: false });
      sitemaps.status = 'unavailable';
    }),
    action: open('s21', DETAILS, 'Диагностика Вебмастера'),
  },
  {
    name: 'passed',
    before: patched((webmaster) => {
      checkedWebmaster(webmaster);
      const pages = crawl().pages.filter((page) => page.result === 'passed');
      const coverage = {
        total: 1,
        checked: 1,
        available: 1,
        problems: 0,
        unknown: 0,
        complete: true,
      };
      const sitemap = { result: 'passed', files: [], issues: [] };
      Object.assign(webmaster, {
        status: 'ready',
        done: 5,
        api_sitemap: null,
        pages: { ...crawl(), pages, coverage, pending: null },
        recrawl: { pages: recrawlPages(), unchecked: 0, batch_size: 3 },
      });
      Object.assign(webmaster.pages.sitemap, sitemap);
      const ready = { state: 'ready', result: null };
      setSteps(webmaster, {
        s12: { ...ready, api: 'ready' },
        s21: { ...ready, crawl: 'passed' },
        s22: { ...ready, crawl: 'passed' },
        s34: { ...ready, crawl: 'passed' },
      });
    }),
    action: open('s21', DETAILS, 'Успешные результаты'),
  },
  {
    name: 'unknown',
    before: patched((webmaster) => {
      checkedWebmaster(webmaster);
      webmaster.api = webmasterApi('host_not_found');
      const unknown = { state: 'needs_check', crawl: 'unknown' };
      setSteps(webmaster, {
        s11: { state: 'problem', api: 'problem' },
        s21: unknown,
        s22: unknown,
        s34: { state: 'not_needed' },
      });
    }),
    action: open(),
  },
  connection('connection-lost', { state: 'reauthorize', resource: null }),
  connection(
    'connection-forbidden',
    { access: 'forbidden' },
    { api: webmasterApi('new_error') },
  ),
  connection('connection-missing', {
    state: 'authorized',
    resource: null,
    error: 'host_not_verified',
  }),
  {
    name: 'connection-checked',
    before: async (all) => {
      await connection('', {}).before(all);
      await posts(all.page, (route) =>
        route.fulfill({ json: webmasterConnection() }),
      );
    },
    action: async ({ page }) => {
      const block = await openService(page, ID);
      await button(block, 'Проверить подключение').click();
      await block.getByText('Проверка подключения:').waitFor();
    },
  },
  {
    name: 'connection-refused',
    before: async (all) => {
      await connection('', {}).before(all);
      await posts(all.page, serverError);
    },
    action: async ({ page }) => {
      const block = await openService(page, ID);
      await button(block, 'Проверить подключение').click();
      await block.getByRole('alert').waitFor();
    },
  },
  {
    name: 'auditing',
    pending: true,
    before: ({ page }) => posts(page, hold),
    action: async (all) => {
      const block = await open()(all);
      await button(block, 'Проверить Вебмастер').click();
      await button(block, 'Проверяю…').waitFor();
    },
  },
  {
    name: 'refused',
    before: ({ page }) => posts(page, serverError),
    action: async (all) => {
      const block = await open()(all);
      const alerts = block.getByRole('alert');
      await button(block, 'Проверить Вебмастер').click();
      await alerts.first().waitFor();
      await button(block, 'Проверить').click();
      await alerts.nth(1).waitFor();
      await button(block, 'Подтвердить успешную проверку в сервисе').click();
      await alerts.nth(2).waitFor();
    },
  },
  {
    name: 'recrawl',
    before: async (all) => {
      await checked(all);
      await posts(all.page, (route) => {
        const { urls } = route.request().postDataJSON();
        const task_id = '00000000-0000-4000-8000-000000000010';
        const error = [null, 'recrawl_quota_exceeded', 'new_error'];
        return route.fulfill({
          json: {
            results: urls.map((url, i) => ({
              url: i === 2 ? url + '-old' : url,
              reused: !i,
              error: error[i],
              task: i ? null : { status: 'queued', task_id },
            })),
          },
        });
      });
    },
    action: async (all) => {
      const block = await open()(all);
      await block.getByLabel('Выбрать все страницы').click();
      await button(block, 'Отправить на переобход').click();
      await block.getByText('Задача уже была в очереди.').first().waitFor();
      await block.getByText('Запросы к Вебмастеру…').waitFor({
        state: 'detached',
      });
    },
  },
  {
    name: 'recrawl-pending',
    pending: true,
    before: async (all) => {
      await checked(all);
      await posts(all.page, hold);
    },
    action: async (all) => {
      const block = await open()(all);
      await block.getByLabel('Каталог').click();
      await button(block, 'Отправить на переобход').click();
      await block.getByText('Запросы к Вебмастеру…').waitFor();
    },
  },
];

await runPairs({
  gate: 'traffic-readiness',
  unported: UNPORTED,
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
