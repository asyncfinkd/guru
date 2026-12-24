// G02c paired React/Rust verification of Gate 2: «Домен и HTTPS» with «Сверка
// страницы» and «Юридическая защита». Checks of a published site need the
// network, so both sides get the same prepared results. Environment and output
// as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  checkedDomain,
  checkedPages,
  comparison,
  openService,
  seedProject,
  UNPORTED,
} from './rust-g02-fixture.mjs';

const PATH = '/traffic-readiness';
const CONTENT = PATH + '/page-content/catalog';
const DOMAIN = 'company-domain';
const LEGAL = 'company-safety';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const seeded = await seedProject(call, 'Ателье «Нить»');
  if (scenario.website)
    await call(
      seeded.root + '/profile',
      'PUT',
      { website: 'https://atelier.example.com' },
      0,
    );
  for (const [step, result] of Object.entries(scenario.marks ?? {}))
    await call(seeded.root + PATH + '/legal/steps/' + step, 'PUT', { result });
  if (scenario.scope)
    await call(seeded.root + PATH + '/legal/scope', 'PUT', {
      jurisdictions: scenario.scope,
    });
  return seeded;
}

const patched =
  (change) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [PATH], async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      change(json);
      await route.fulfill({ response, json });
    });
const content =
  (handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [CONTENT], handler);
const posts = (page, seeded, handler) =>
  page.route('**/api' + seeded.root + PATH + '/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true }).first();
const summary = (scope, text) =>
  scope.locator('summary').filter({ hasText: text }).first();
/** Open the block and the disclosures inside it that `names` lists. */
const open =
  (id, ...names) =>
  async ({ page }) => {
    const block = await openService(page, id);
    for (const name of names) await summary(block, name).click();
    return block;
  };
const CONTENT_TITLE = 'Сверка страницы';

const scenarios = [
  { name: 'domain-empty', action: open(DOMAIN, 'Детали проверки') },
  { name: 'domain-unchecked', website: true, action: open(DOMAIN) },
  {
    name: 'domain-ready',
    website: true,
    before: patched((json) => {
      json.domain = checkedDomain(false);
    }),
    action: open(
      DOMAIN,
      'Детали проверки',
      '22.12.2026',
      'Связанные настройки',
    ),
  },
  {
    name: 'domain-failed',
    website: true,
    before: patched((json) => {
      json.domain = checkedDomain(true);
    }),
    action: open(DOMAIN, 'Детали проверки'),
  },
  {
    name: 'domain-stale',
    website: true,
    before: patched((json) => {
      json.domain = checkedDomain(false, false);
    }),
    action: open(DOMAIN),
  },
  {
    name: 'domain-checking',
    website: true,
    pending: true,
    before: ({ page, seeded }) => posts(page, seeded, hold),
    action: async (all) => {
      const block = await open(DOMAIN)(all);
      await button(block, 'Проверить сайт').click();
      await button(block, 'Проверяем…').waitFor();
    },
  },
  {
    name: 'domain-error',
    website: true,
    before: ({ page, seeded }) => posts(page, seeded, serverError),
    action: async (all) => {
      const block = await open(DOMAIN)(all);
      await button(block, 'Проверить сайт').click();
      await block.getByRole('alert').waitFor();
    },
  },
  { name: 'content-empty', action: open(DOMAIN, CONTENT_TITLE) },
  {
    name: 'content-loading',
    pending: true,
    before: content(hold),
    action: open(DOMAIN, CONTENT_TITLE),
  },
  {
    name: 'content-error',
    before: content(serverError),
    action: async (all) => {
      const block = await open(DOMAIN, CONTENT_TITLE)(all);
      await block.getByRole('alert').waitFor({ timeout: 30000 });
    },
  },
  {
    name: 'content-unchecked',
    before: content((route) => route.fulfill({ json: comparison(false) })),
    action: async (all) => {
      const block = await open(DOMAIN, CONTENT_TITLE)(all);
      await block.getByText('GURU: Каталог', { exact: true }).waitFor();
    },
  },
  {
    name: 'content-checked',
    before: content((route) => route.fulfill({ json: comparison(true) })),
    action: async (all) => {
      const block = await open(DOMAIN, CONTENT_TITLE)(all);
      await block.getByText('GURU: Каталог', { exact: true }).waitFor();
    },
  },
  { name: 'legal', action: open(LEGAL, 'Что проверяет ИИ') },
  {
    // One preference for the guides of all steps, one for all their details.
    name: 'legal-details',
    website: true,
    action: open(LEGAL, 'Как сделать', 'Подробности', 'Связанные настройки'),
  },
  {
    name: 'legal-scope',
    website: true,
    scope: ['ru', 'eu', 'ge', 'other'],
    marks: { legal_rkn: 'done', consent: 'done', test: 'failed' },
    action: open(LEGAL, 'Подробности'),
  },
  {
    name: 'legal-pages',
    website: true,
    before: patched((json) => {
      checkedPages(json.legal);
      json.domain = checkedDomain(false);
    }),
    action: open(LEGAL, 'Подробности', 'Что проверяет ИИ'),
  },
  {
    name: 'legal-check-error',
    website: true,
    before: async (all) => {
      await patched((json) => checkedPages(json.legal))(all);
      await posts(all.page, all.seeded, serverError);
    },
    action: async (all) => {
      const block = await open(LEGAL)(all);
      await button(block, 'Повторить проверку').click();
      await block.getByRole('alert').first().waitFor();
    },
  },
  {
    name: 'legal-checking',
    website: true,
    pending: true,
    before: async (all) => {
      await patched((json) => checkedPages(json.legal))(all);
      await posts(all.page, all.seeded, hold);
    },
    action: async (all) => {
      const block = await open(LEGAL, 'Подробности')(all);
      await button(block, 'Повторить проверку').click();
      await button(block, 'Проверяется…').waitFor();
    },
  },
  {
    name: 'legal-mark-failed',
    before: ({ page, seeded }) => posts(page, seeded, serverError),
    action: async (all) => {
      const block = await open(LEGAL)(all);
      // The unsaved choice stays next to the error.
      await block.getByLabel('Грузия').click();
      await button(block, 'Подтвердить').click();
      await block.getByRole('alert').waitFor();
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
