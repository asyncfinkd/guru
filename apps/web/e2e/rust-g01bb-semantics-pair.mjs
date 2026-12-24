// G01Bb paired React/Rust verification of «Семантика страницы» in the card
// «Главная» of the site audit. Complete Gate 1 pages without a product are
// compared; the React blocks which are not ported yet are hidden.
// Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  block,
  button,
  openHome,
  openSemantics,
  seedCompany,
  seedSemantics,
  semantics,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const DIALOG = 'dialog[aria-labelledby="page-semantics-import"]';
const importFile = async (page, text) => {
  await semantics(page)
    .locator('input[type=file]')
    .setInputFiles({
      name: 'запросы.csv',
      mimeType: 'text/csv',
      buffer: Buffer.from(text),
    });
};
const writes = (page, seeded, handler) =>
  page.route('**/api' + seeded.audit + '/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const type = async (page, text) => {
  await button(semantics(page), 'Добавить запрос').click();
  // A late focus of the new row must not follow the blur below.
  await page.waitForFunction(
    () => document.activeElement?.placeholder === 'Поисковый запрос',
  );
  await semantics(page).getByPlaceholder('Поисковый запрос').last().fill(text);
  await blur(page);
};

const scenarios = [
  { name: 'semantics-closed', filled: true, closed: true },
  { name: 'semantics-empty' },
  { name: 'semantics-filled', filled: true },
  {
    name: 'semantics-new-row',
    filled: true,
    // The new row takes the focus in the next frame and keeps it.
    focused: true,
    action: async ({ page }) => {
      await button(semantics(page), 'Добавить запрос').click();
      await page.waitForFunction(
        () => document.activeElement?.ariaLabel === 'Поисковый запрос 4',
      );
    },
  },
  {
    name: 'semantics-failed',
    filled: true,
    before: ({ page, seeded }) => writes(page, seeded, serverError),
    action: async ({ page }) => {
      await type(page, 'платье на выпускной');
      await semantics(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'semantics-saving',
    filled: true,
    pending: true,
    before: ({ page, seeded }) => writes(page, seeded, hold),
    action: ({ page }) => type(page, 'платье на выпускной'),
  },
  {
    name: 'semantics-empty-file',
    action: async ({ page }) => {
      await importFile(page, '\n\n');
      await semantics(page).getByText('В файле не найдено').waitFor();
    },
  },
  {
    name: 'semantics-import',
    dialog: true,
    action: ({ page }) => importFile(page, 'пошив платья\nпошив костюма\n'),
  },
  {
    name: 'semantics-import-guru',
    dialog: true,
    action: ({ page }) =>
      importFile(page, 'phrase,source,status\nпошив платья,manual,draft\n'),
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed: async (context, origin, scenario) => {
    const call = (...args) => api(context, origin, ...args);
    const seeded = await seedCompany(call, 'Ателье «Нить»');
    if (scenario.filled) await seedSemantics(call, seeded);
    return seeded;
  },
  ready: (page) => block(page),
  section: (page) => page.locator('main section').first(),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    ...(scenario.dialog && {
      target: (page) => page.locator(DIALOG),
      floating: (page) => page.locator(DIALOG),
    }),
    action: async (opened) => {
      await openHome(opened.page);
      if (!scenario.closed) await openSemantics(opened.page);
      await scenario.action?.(opened);
      if (scenario.dialog) await opened.page.locator(DIALOG).waitFor();
      if (!scenario.focused) await blur(opened.page);
    },
  })),
});
