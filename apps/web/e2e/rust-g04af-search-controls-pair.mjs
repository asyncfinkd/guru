// Search import controls in both Gate 4 scopes. The separate Search reports
// suite checks the report readouts; this suite captures ordinary import states.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { seedProducts, seedProject } from './rust-g02-fixture.mjs';
import {
  scopeOf,
  searchCampaignIds,
  searchCampaignSources,
  searchXlsx,
  unknownFile,
} from './rust-g04-fixture.mjs';

let project;
const seed = (context, origin) => {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  project ??= seedProject(call, 'Кофейня').then(async (seeded) => {
    await seedProducts(call, seeded.root);
    return seeded;
  });
  return project;
};

const panel = (page, scope = 'company', kind = 'search') =>
  scopeOf(page, scope)
    .card('yandex_search')
    .locator(`[data-search-panel=${kind}]`);
const open = async ({ page }, scope = 'company', kind) => {
  const current = scopeOf(page, scope);
  await current.platform('yandex').click();
  await current.direct.click();
  if (!(await current.card('yandex_search').evaluate((card) => card.open)))
    await current.tool('yandex_search').click();
  const report = panel(page, scope, kind);
  await report.waitFor();
  return report;
};
const imports = '**/evaluation/imports';
const writes =
  (path, handler) =>
  ({ page }) =>
    page.route(path, (route) =>
      route.request().method() === 'POST' ? handler(route) : route.fallback(),
    );
const upload = (button, file = searchXlsx('3000')) =>
  button.locator('input[type=file]').setInputFiles(file);
const review = (report) => report.locator('[data-search-preview]');
const preview = async (report) => {
  await upload(report);
  await review(report).waitFor();
};
const confirm = async (report) => {
  await preview(report);
  await review(report).getByRole('checkbox').check();
};
const save = (report) =>
  review(report).getByRole('button', { name: 'Импортировать отчёт' }).click();

const chooserLabel = (page) =>
  scopeOf(page, 'company')
    .card('yandex_search')
    .locator('[data-evaluation-search-workspace] > label');

const chooser = (page) =>
  scopeOf(page, 'company')
    .card('yandex_search')
    .getByLabel('Кампания из API Директа');

async function searchCampaigns({ page, seeded }) {
  const [first, second, superseded] = searchCampaignSources();
  await routeGets(page, seeded, ['/evaluation/data'], async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    for (const own of json.search) {
      own.imports =
        own.kind === 'queries' ? [first, second, superseded] : [first];
    }
    await route.fulfill({ response, json });
  });
  await page.route(`**/api${seeded.root}/evaluation/search/*`, (route) => {
    const query = new URL(route.request().url()).searchParams;
    const source =
      query.get('campaign_id') === second.registry_campaign_id ? second : first;
    return route.fulfill({
      json: {
        columns: [],
        import: source,
        levels: [],
        proof: null,
        rows: [],
        rows_without_query: 0,
        total: null,
      },
    });
  });
}
const scenarios = [
  { name: 'empty' },
  {
    name: 'campaign-default',
    before: searchCampaigns,
    target: chooserLabel,
    action: async (_report, { page }) => {
      await page.waitForFunction(
        (choice) =>
          document.querySelector(
            '[data-evaluation-search-workspace] > label > select',
          )?.value === choice,
        searchCampaignIds[0],
      );
    },
  },
  {
    name: 'campaign-latest',
    before: searchCampaigns,
    target: chooserLabel,
    action: async (_report, { page }) => chooser(page).selectOption('latest'),
  },
  {
    name: 'checking',
    before: writes(imports + '/preview', hold),
    pending: true,
    action: async (report) => {
      await upload(report);
      await report.getByText('Проверяем XLSX…').waitFor();
    },
  },
  {
    name: 'wrong-panel',
    kind: 'queries',
    action: async (report) => {
      await upload(report);
      await report.getByRole('alert').waitFor();
    },
  },
  {
    name: 'wrong-extension',
    action: async (report) => {
      await upload(report, unknownFile);
      await report.getByRole('alert').waitFor();
    },
  },
  { name: 'preview', action: preview },
  { name: 'preview-product', scope: 'product', action: preview },
  { name: 'confirmed', action: confirm },
  {
    name: 'revision',
    before: writes(imports + '/preview', async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      json.report.duplicates = 1;
      await route.fulfill({ response, json });
    }),
    action: async (report) => {
      await preview(report);
      for (const checkbox of await review(report).getByRole('checkbox').all())
        await checkbox.check();
    },
  },
  {
    name: 'saving',
    before: writes(imports, hold),
    pending: true,
    action: async (report) => {
      await confirm(report);
      await save(report);
      await report.getByText('Сохраняем отчёт…').waitFor();
    },
  },
  {
    name: 'retry',
    before: writes(imports, serverError),
    action: async (report) => {
      await confirm(report);
      await save(report);
      await report.getByRole('alert').waitFor();
    },
  },
  {
    name: 'duplicate',
    before: writes(imports, (route) =>
      route.fulfill({
        json: {
          campaigns: 0,
          failure: null,
          import_id: null,
          outcome: { kind: 'unchanged' },
          structure: null,
        },
      }),
    ),
    action: async (report) => {
      await confirm(report);
      await save(report);
      await report.locator('[data-evaluation-notice]').waitFor();
    },
  },
];

await runPairs({
  gate: 'evaluation',
  seed,
  ready: (page) => page.locator('main header').first(),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios.map(({ scope, kind, action, target, ...scenario }) => ({
    ...scenario,
    target: target ?? ((page) => panel(page, scope, kind)),
    action: async (opened) => {
      const report = await open(opened, scope, kind);
      await action?.(report, opened);
      await blur(opened.page);
    },
  })),
});
