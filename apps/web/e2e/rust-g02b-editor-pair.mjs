// G02b paired React/Rust verification of Gate 2: the step editor with its form,
// the steps' own fields and the VK values. Environment and output as in
// rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  openService,
  seedLayouts,
  seedMarks,
  seedProject,
  UNPORTED,
} from './rust-g02-fixture.mjs';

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
  if (scenario.marked) await seedMarks(call, seeded);
  if (scenario.layouts) await seedLayouts(call, seeded);
  if (scenario.vk)
    await call(seeded.root + '/traffic-readiness/vk', 'PUT', scenario.vk);
  return seeded;
}

const writes = (handler) => (all) =>
  all.page.route('**/api' + all.seeded.root + '/traffic-readiness/**', (r) =>
    r.request().method() === 'PUT' ? handler(r) : r.fallback(),
  );
const button = (scope, name, at = 0) =>
  scope.getByRole('button', { name, exact: true }).nth(at);
/** Open the service and press its «Изменить». */
async function edit(page, id) {
  const service = await openService(page, id);
  await service.locator(':scope > summary button').click();
  await button(service, '+ Добавить шаг').waitFor();
  return service;
}
const row = (service, at) => service.locator('ol > li').nth(at);
const area = (scope, name) => scope.getByLabel(name, { exact: true });
/** «Шаг удалён · Отменить» stays for the capture instead of 6 s. */
const keepToast = ({ page }) =>
  page.addInitScript(() => {
    const original = window.setTimeout;
    window.setTimeout = (handler, delay, ...rest) =>
      delay === 6000 ? 0 : original(handler, delay, ...rest);
  });
const VK = {
  vk_account: '12345678',
  pixel_id: 'VK-RTRG-1',
  catalog_evidence: '22.12.2026, tilda.cc\nКонтрольный артикул A-1',
  catalog_use: 'yes',
  catalog_reason: null,
};

const scenarios = [
  {
    name: 'editor-leads',
    marked: true,
    website: true,
    action: ({ page }) => edit(page, 'company-leads'),
  },
  {
    name: 'editor-plain',
    marked: true,
    action: ({ page }) => edit(page, 'company-telegram-ads'),
  },
  {
    name: 'editor-saved-layouts',
    layouts: true,
    action: async ({ page }) => {
      await edit(page, 'company-ga4');
      await edit(page, 'company-leads');
    },
  },
  {
    name: 'saved-layouts',
    layouts: true,
    action: async ({ page }) => {
      await openService(page, 'company-ga4', { guides: true });
      await openService(page, 'company-leads');
    },
  },
  {
    name: 'form-system-fields',
    action: async ({ page }) => {
      const service = await edit(page, 'company-leads');
      await button(row(service, 0), 'Изменить').click();
      await service.locator('form').waitFor();
    },
  },
  {
    name: 'form-fields',
    layouts: true,
    action: async ({ page }) => {
      const service = await edit(page, 'company-ga4');
      await button(row(service, 0), 'Изменить').click();
      await button(service, '+ Поле').click();
      await button(service, 'Удалить поле', 1).click();
      await service.getByLabel('Тип').last().selectOption('digits');
    },
  },
  {
    name: 'form-new-required',
    action: async ({ page }) => {
      const service = await edit(page, 'company-meta-ads');
      await button(service, '+ Добавить шаг').click();
      await area(service, 'Что сделать').fill('  ');
      await area(service, 'Где нажать').fill('Кабинет → Настройки');
      await service.locator('form button[type=submit]').click();
      await service.getByText('Укажите, что нужно сделать.').waitFor();
    },
  },
  {
    name: 'form-new-empty-group',
    layouts: true,
    action: async ({ page }) => {
      const service = await edit(page, 'company-leads');
      await button(service, '+ Добавить шаг', 1).click();
      await service.locator('form').waitFor();
    },
  },
  {
    name: 'confirm-delete',
    marked: true,
    action: async ({ page }) => {
      const service = await edit(page, 'company-telegram-ads');
      await button(row(service, 0), 'Удалить').click();
      await service.getByText('Данные шага будут удалены').waitFor();
    },
  },
  {
    name: 'deleted',
    before: keepToast,
    action: async ({ page }) => {
      const service = await edit(page, 'company-yandex-business');
      await button(row(service, 1), 'Удалить').click();
      await service.getByRole('status').waitFor();
    },
  },
  {
    name: 'save-failed',
    before: writes(serverError),
    action: async ({ page }) => {
      const service = await edit(page, 'company-google-ads');
      await button(row(service, 0), 'Изменить').click();
      await service.locator('form button[type=submit]').click();
      await service.getByRole('alert').waitFor();
    },
  },
  {
    name: 'saving',
    pending: true,
    before: writes(hold),
    action: async ({ page }) => {
      const service = await edit(page, 'company-gsc');
      await button(row(service, 0), 'Изменить').click();
      await service.locator('form button[type=submit]').click();
      await page.waitForFunction(
        () =>
          document.querySelector('#g2-company-gsc form button[type=submit]')
            .disabled,
      );
    },
  },
  {
    name: 'vk',
    marked: true,
    action: async ({ page }) => {
      await openService(page, 'company-vk', { guides: true });
      await openService(page, 'company-vk-ads');
    },
  },
  {
    name: 'vk-values',
    website: true,
    vk: VK,
    action: async ({ page }) => {
      await openService(page, 'company-vk');
      await openService(page, 'company-vk-ads', { guides: true });
    },
  },
  {
    name: 'vk-not-needed',
    vk: {
      ...VK,
      catalog_evidence: null,
      catalog_use: 'no',
      catalog_reason: 'Только услуги',
    },
    action: async ({ page }) => {
      await openService(page, 'company-vk');
    },
  },
  {
    name: 'vk-failed',
    before: writes(serverError),
    action: async ({ page }) => {
      const community = await openService(page, 'company-vk');
      const service = await openService(page, 'company-vk-ads');
      await service.getByLabel('Название или ID кабинета').fill('77');
      await blur(page);
      await community.locator('select').selectOption('no');
      await page.waitForFunction(
        () =>
          document.querySelectorAll(
            '#g2-group-vk label + span.text-status-problem, #g2-group-vk small + span.text-status-problem',
          ).length >= 2,
      );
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
