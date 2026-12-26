// G04Ac paired React/Rust verification of the report imports of Gate 4: the
// preview with its fields and issues, a structure, the results and the history.
// Environment and output as in rust-g00-pair-runner.mjs.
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
  UNPORTED,
  pickFile,
  reportFile,
  scopeOf,
  structureFile,
  structureSheets,
  unknownFile,
} from './rust-g04-fixture.mjs';

let project;
const seed = (context, origin) => {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  project ??= seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
    await seedProducts(call, seeded.root);
    return seeded;
  });
  return project;
};

const id = (n) => `0198f000-0000-7000-8000-${String(n).padStart(12, '0')}`;
const item = (n, change = {}) => ({
  ads: 1,
  campaigns: ['Платья в сетях'],
  created_at: `2026-12-${10 + n}T09:30:00Z`,
  direct_goals: [],
  error: null,
  file_name: `rsya-${n}.csv`,
  groups: 1,
  id: id(n),
  kind: 'report',
  period_end: '2026-11-14',
  period_start: '2026-11-01',
  phrases: 0,
  report_type: 'performance',
  search_kind: null,
  status: 'imported',
  tool: 'yandex_rsya',
  ...change,
});
/** The imports of the card with every kind of row. */
const history = ({ page, seeded }) =>
  routeGets(page, seeded, ['/evaluation/data'], async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    json.history = [
      item(4, { status: 'updated', campaigns: ['Платья', 'Юбки'] }),
      item(3, { kind: 'structure', report_type: null, phrases: 12 }),
      item(2, {
        kind: 'failed',
        report_type: null,
        status: 'failed',
        campaigns: [],
        period_end: null,
        period_start: null,
      }),
      item(1, {
        direct_goals: [
          {
            attribution: 'Последний переход',
            conversions: '3.5',
            selection: {
              campaign: '7123457',
              counter_id: '900',
              goal_id: '42',
              product_id: null,
              registry_campaign: id(9),
            },
          },
        ],
      }),
    ];
    const tool = json.tools.find((own) => own.tool === 'yandex_rsya') ?? {
      observations: [],
      tool: 'yandex_rsya',
      totals: [],
    };
    Object.assign(tool, {
      imports: [id(4), id(3)],
      last_import_at: '2026-12-14T09:30:00Z',
      loaded: true,
    });
    json.tools = [
      tool,
      ...json.tools.filter((own) => own.tool !== 'yandex_rsya'),
    ];
    await route.fulfill({ response, json });
  });

const IMPORTS = '**/evaluation/imports';
const writes =
  (path, handler) =>
  ({ page }) =>
    page.route(path, (route) =>
      route.request().method() === 'POST' ? handler(route) : route.fallback(),
    );
const answers = (json) => (route) =>
  route.fulfill({
    json: {
      campaigns: 1,
      failure: null,
      import_id: id(5),
      outcome: null,
      structure: null,
      ...json,
    },
  });
const sheets = ({ page }) =>
  page.route('**/api/spreadsheet/rows', (route) =>
    route.fulfill({ json: structureSheets }),
  );
const both =
  (...steps) =>
  async (all) => {
    for (const step of steps) await step(all);
  };

/** Opens the РСЯ card of a scope. */
const open = async ({ page }, name = 'company') => {
  const scope = scopeOf(page, name);
  await scope.platform('yandex').click();
  await scope.direct.click();
  await scope.tool('yandex_rsya').click();
  const card = scope.card('yandex_rsya');
  await card.locator('[data-evaluation-extra-import]').waitFor();
  return card;
};
const preview = (card) => card.locator('[data-evaluation-preview]');
const read = async (all, file = reportFile(), name = 'company') => {
  const card = await open(all, name);
  await pickFile(card, file);
  await preview(card).waitFor();
  return card;
};
/** Imports a report whose result the scenario answers. */
const written = async (all) => {
  const card = await read(all);
  await preview(card).getByRole('checkbox').check();
  await preview(card).getByRole('button').nth(1).click();
  await card
    .locator('[data-evaluation-preview]:not(:has([data-evaluation-issues]))')
    .waitFor();
  await preview(card).getByRole('button').first().click();
  return card;
};
const finished = async (all) => {
  const card = await written(all);
  await preview(card).waitFor({ state: 'detached' });
};

const scenarios = [
  { name: 'empty', action: (all) => open(all) },
  { name: 'history', before: history, action: (all) => open(all) },
  {
    name: 'reading',
    pending: true,
    before: writes(IMPORTS + '/preview', hold),
    action: async (all) => {
      const card = await open(all);
      await pickFile(card, reportFile());
      await card.getByRole('status').waitFor();
    },
  },
  {
    name: 'preview',
    action: async (all) => {
      const card = await read(all);
      await preview(card).locator('summary').click();
    },
  },
  {
    name: 'preview-product',
    action: (all) => read(all, reportFile(), 'product'),
  },
  {
    name: 'preview-ready',
    action: async (all) => {
      const card = await read(all);
      await preview(card).getByRole('checkbox').check();
      await preview(card).getByRole('button').nth(1).click();
      await card.getByRole('status').waitFor({ state: 'detached' });
    },
  },
  {
    name: 'shared',
    action: async (all) => {
      const card = await open(all);
      await pickFile(card, reportFile(), true);
      await preview(card).waitFor();
    },
  },
  {
    name: 'structure',
    before: sheets,
    action: (all) => read(all, structureFile),
  },
  {
    name: 'saving',
    pending: true,
    before: writes(IMPORTS, hold),
    action: async (all) => {
      const card = await written(all);
      await card.getByRole('status').waitFor();
    },
  },
  {
    name: 'imported',
    before: writes(IMPORTS, answers({ outcome: { kind: 'imported' } })),
    action: finished,
  },
  {
    name: 'refused',
    before: writes(
      IMPORTS,
      answers({
        failure: {
          commit: {
            kind: 'issues',
            issues: [
              { kind: 'period_invalid' },
              { kind: 'row_outside_period', row: 9 },
            ],
          },
          parse: null,
          search: null,
        },
      }),
    ),
    action: finished,
  },
  {
    name: 'structure-imported',
    before: both(
      sheets,
      writes(IMPORTS, answers({ structure: { changes: 4, unchanged: false } })),
    ),
    action: async (all) => {
      const card = await read(all, structureFile);
      await preview(card).getByRole('button').first().click();
      await preview(card).waitFor({ state: 'detached' });
    },
  },
  {
    name: 'unknown-file',
    before: writes(
      IMPORTS,
      answers({
        failure: { commit: null, parse: { kind: 'no_headers' }, search: null },
      }),
    ),
    action: async (all) => {
      const card = await open(all);
      await pickFile(card, unknownFile);
      await card.getByRole('alert').waitFor();
    },
  },
  {
    name: 'unreadable',
    before: ({ page }) => page.route('**/api/spreadsheet/rows', serverError),
    action: async (all) => {
      const card = await open(all);
      await pickFile(card, structureFile);
      await card.getByRole('alert').waitFor();
    },
  },
  {
    name: 'preview-error',
    before: writes(IMPORTS + '/preview', serverError),
    action: async (all) => {
      const card = await open(all);
      await pickFile(card, reportFile());
      await card.getByRole('alert').waitFor();
    },
  },
];

await runPairs({
  gate: 'evaluation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('main header').first(),
  section: (page) => page.locator('main header').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await opened.page
        .locator('[data-gate-scope=product] [data-evaluation-platform]')
        .first()
        .waitFor({ timeout: 30000 });
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
