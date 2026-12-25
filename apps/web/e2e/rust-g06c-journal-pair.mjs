// G06c paired React/Rust verification of «Журнал и выводы» with «Все задачи
// проекта». Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  UNPORTED,
  fixTimes,
  seedJournal,
  seedReport,
} from './rust-g06-fixture.mjs';

const section = (page, name) => page.locator(`#journal-section-${name}`);
const toggle = (page, name) =>
  section(page, name)
    .locator('summary')
    .click({ position: { x: 5, y: 5 } });
const openAll = async (page) => {
  for (const name of ['new', 'regular', 'work', 'done'])
    await toggle(page, name);
  await section(page, 'done').getByText('Свернуть').waitFor();
};
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true });
const journal = (page) => page.locator('#report-company-journal');
const alert = (page) => page.getByRole('alert').first().waitFor();
const result = (page, name) =>
  section(page, name)
    .getByRole('button', { name: /Результат/ })
    .first()
    .click();

async function seed(context, origin, scenario) {
  const call = (...args) => api(context, origin, ...args);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  const seeded = await seedReport(call, `/projects/${project.id}`);
  if (!scenario.empty) await seedJournal(call, seeded.root);
  return seeded;
}

const failing =
  (method, path) =>
  ({ page }) =>
    page.route(path, (route) =>
      route.request().method() === method
        ? serverError(route)
        : route.fallback(),
    );

/** The look while a row is over another one. */
const dragging = (after) => async (page) => {
  await toggle(page, 'new');
  await section(page, 'new')
    .locator('li')
    .first()
    .evaluate(async (row, after) => {
      const frame = () => new Promise(requestAnimationFrame);
      const dataTransfer = new DataTransfer();
      const init = { bubbles: true, cancelable: true, dataTransfer };
      row
        .querySelector('[draggable]')
        .dispatchEvent(new DragEvent('dragstart', init));
      await frame();
      const target = row.nextElementSibling;
      const box = target.getBoundingClientRect();
      const clientY = after ? box.bottom - 2 : box.top + 2;
      target.dispatchEvent(new DragEvent('dragover', { ...init, clientY }));
      await frame();
    }, after);
};

const scenarios = [
  { name: 'empty', empty: true },
  { name: 'empty-open', empty: true, act: openAll },
  { name: 'filled' },
  { name: 'open', act: openAll },
  {
    name: 'results',
    act: async (page) => {
      await openAll(page);
      for (const name of ['new', 'work', 'done']) await result(page, name);
    },
  },
  {
    // Opened with its row, a result has the height of its text.
    name: 'result-fitted',
    act: async (page) => {
      await toggle(page, 'work');
      await result(page, 'work');
      await toggle(page, 'work');
      await section(page, 'work').getByText('Открыть').waitFor();
      await toggle(page, 'work');
      await section(page, 'work').locator('textarea').nth(1).waitFor();
    },
  },
  {
    name: 'result-typed',
    act: async (page) => {
      await toggle(page, 'done');
      await result(page, 'done');
      const field = section(page, 'done').locator('textarea').nth(1);
      await field.fill('Готово\n1\n2\n3\n4\n5\n6');
    },
  },
  {
    name: 'added',
    act: async (page) => {
      await button(journal(page), '+ Добавить задачу').click();
      await section(page, 'new').locator('li').nth(3).waitFor();
    },
  },
  {
    name: 'adding',
    pending: true,
    before: ({ page }) => page.route('**/journal/tasks', hold),
    act: async (page) => {
      await toggle(page, 'regular');
      await button(journal(page), '+ Добавить задачу').click();
    },
  },
  {
    name: 'refused',
    before: async (opened) => {
      await failing('POST', '**/journal/tasks')(opened);
      await failing('PUT', '**/journal/tasks/*/status')(opened);
    },
    act: async (page) => {
      await toggle(page, 'new');
      await section(page, 'new')
        .getByRole('combobox')
        .first()
        .selectOption('ready');
      await alert(page);
      await button(journal(page), '+ Добавить задачу').click();
      await page.getByRole('alert').nth(1).waitFor();
    },
  },
  { name: 'drag-before', act: dragging(false) },
  { name: 'drag-after', act: dragging(true) },
  {
    name: 'blocked',
    before: ({ page }) =>
      page.addInitScript(() => {
        window.open = () => null;
      }),
    act: async (page) => {
      await button(journal(page), 'Отчёт PDF').click();
      await button(journal(page), 'PDF').click();
      await page.getByRole('alert').nth(1).waitFor();
    },
  },
  {
    name: 'report-loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, ['/report'], hold),
  },
  {
    name: 'journal-loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, ['/journal'], hold),
  },
  {
    name: 'read-errors',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/journal'], serverError),
  },
  {
    name: 'report-errors',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/report'], serverError),
  },
];

await runPairs({
  gate: 'reports',
  seed,
  unported: UNPORTED,
  ready: (page) => page.getByRole('combobox', { name: /категори/i }).first(),
  section: (page) => page.locator('main'),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await fixTimes(opened.page);
      await scenario.before?.(opened);
    },
    action: async ({ page }) => {
      if (!scenario.pending)
        await page
          .locator('.animate-pulse')
          .first()
          .waitFor({ state: 'detached' });
      await scenario.act?.(page);
      await blur(page);
    },
  })),
});
