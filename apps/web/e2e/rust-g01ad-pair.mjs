// G01Ad paired React/Rust verification of «Целевая аудитория · Компания».
// Complete Gate 1 pages without a product are compared; the React blocks which
// are not ported yet are hidden with `display: none`. Environment and output as
// in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { UNPORTED } from './rust-g01ab-fixture.mjs';
import { seedPortraits, seedSegments } from './rust-g01ad-fixture.mjs';

const AUDIENCE = '/target-audience';

async function seed(context, origin, scenario) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  const project = await call('/projects', 'POST', { name: 'Ателье «Нить»' });
  const root = `/projects/${project.id}`;
  if (scenario.empty) return { root };
  const seeded = await seedSegments(call, root);
  if (scenario.sources) return { root };
  return { root, ...seeded, ids: await seedPortraits(call, root, seeded) };
}

/** Approval times are of this run: show fixed ones. */
const fixedTimes = ({ page, seeded }) =>
  routeGets(page, seeded, [AUDIENCE], async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    for (const { offer } of json.segments)
      offer?.history.forEach((version, index) => {
        version.approved_at = `2026-12-0${(index % 8) + 1}T09:0${index % 8}:07Z`;
      });
    await route.fulfill({ response, json });
  });

const block = (page) => page.locator('#gate1-target-audience');
const button = (page, name) =>
  block(page).getByRole('button', { name, exact: typeof name === 'string' });
const open = async (page) => {
  await block(page).locator(':scope > summary').click();
  await button(page, '+ Добавить сегмент').waitFor();
};
/** The first chosen tab scrolls the block into view a little later. */
const tab = async (page, name) => {
  await open(page);
  await button(page, name).click();
  await page.waitForTimeout(1200);
};

const scenarios = [
  { name: 'empty', empty: true, action: ({ page }) => open(page) },
  { name: 'sources', sources: true, action: ({ page }) => open(page) },
  { name: 'collapsed', action: async () => {} },
  {
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, [AUDIENCE], hold),
    action: async ({ page }) => {
      await block(page).locator(':scope > summary').click();
    },
  },
  {
    name: 'load-error',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [AUDIENCE], serverError),
    action: async ({ page }) => {
      await block(page).locator(':scope > summary').click();
      await block(page).getByRole('alert').waitFor();
    },
  },
  { name: 'linked', action: ({ page }) => open(page) },
  { name: 'own-offer', action: ({ page }) => tab(page, 'Сегмент 2') },
  { name: 'without-offer', action: ({ page }) => tab(page, 'Сегмент 3') },
  {
    name: 'expanded',
    action: async ({ page }) => {
      await open(page);
      for (const text of [/^Платье без суеты/, /^цена/])
        await button(page, text).click();
    },
  },
  {
    name: 'history',
    before: fixedTimes,
    action: async ({ page }) => {
      await open(page);
      await button(page, 'Платье по фигуре точно к вашей дате').click();
      await button(page, 'Записаться на примерку').click();
      for (const summary of await block(page)
        .locator('ol details > summary')
        .all())
        await summary.click();
    },
  },
  {
    name: 'link',
    action: async ({ page }) => {
      await open(page);
      await button(page, 'Связать с сегментом компании').click();
      await block(page).getByLabel('Сегмент компании · Gate 0').waitFor();
    },
  },
  {
    name: 'editors',
    action: async ({ page }) => {
      await open(page);
      await button(page, 'Уточнить оффер').click();
      await button(page, 'Уточнить Основной CTA').click();
      await block(page)
        .getByLabel('Основание изменения')
        .first()
        .fill('Проверили на примерках');
    },
  },
  {
    name: 'approve-refused',
    action: async ({ page, seeded }) => {
      await page.route(`**/api${seeded.root}${AUDIENCE}/**`, serverError);
      await open(page);
      await button(page, 'Уточнить оффер').click();
      await block(page).getByLabel('Новая версия оффера').fill('Другой');
      await button(page, 'Утвердить').click();
      await block(page).getByRole('alert').waitFor();
    },
  },
  {
    name: 'save-refused',
    action: async ({ page, seeded }) => {
      await page.route(`**/api${seeded.root}${AUDIENCE}/**`, serverError);
      await open(page);
      await button(page, 'Дублировать сегмент').click();
      await block(page).getByRole('alert').waitFor();
    },
  },
];

await runPairs({
  gate: 'analytics',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#company-customer-lifecycle summary').first(),
  section: block,
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await scenario.action(opened);
      await blur(opened.page);
    },
  })),
});
