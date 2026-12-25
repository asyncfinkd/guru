// G03Bb paired React/Rust verification of «Платные инструменты продукта»: the
// platform rows, «Мастер кампаний», the VK Ads workspace with its stages,
// formats and creative cards, and the campaign card of VK Ads. The Search and
// РСЯ cards come later. Environment and output as in rust-g00-pair-runner.mjs.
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
  filledCampaign,
  filledVk,
  steadyClock,
} from './rust-g03-fixture.mjs';

/** Every changed answer is made here, so all captures share a project. */
let project;
function seed(context, origin) {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  project ??= seedProject(call, 'Ателье «Нить»').then(async (seeded) => ({
    ...seeded,
    ...(await seedProducts(call, seeded.root)),
  }));
  return project;
}

const TOOLS = '/implementation/paid-tools';
const VK = '/implementation/vk';
const get =
  (path, handler) =>
  ({ page, seeded }) =>
    routeGets(page, seeded, [`/products/${seeded.first}${path}`], handler);
const patched = (path, change) =>
  get(path, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    change(json);
    await route.fulfill({ response, json });
  });
const block = (page) => page.locator('#g4-product-paid-tools');
/** A row by its summary; `hasText` of a string would ignore the case. */
const row = (page, text) =>
  block(page)
    .locator('details')
    .filter({
      has: page.locator(':scope > summary', { hasText: new RegExp(text) }),
    })
    .first();
const summary = (scope) => scope.locator(':scope > summary').click();
const networks = async ({ page }) => {
  await summary(row(page, 'Баннер, видео'));
  await summary(page.locator('#g4-product-direct-master'));
};
/** The VK row, its workspace and the parts whose summary has one of `texts`. */
const vk =
  (...texts) =>
  async ({ page }) => {
    await summary(row(page, 'Лента, клипы'));
    if (!texts.length) return;
    await summary(row(page, 'Аудитория → размещения'));
    for (const text of texts) await summary(row(page, text));
  };
const target = async ({ page }) => {
  await summary(row(page, 'Лента, клипы'));
  const card = page.locator('#g4-product-vk-target');
  await summary(card);
  await summary(card.locator('details').first());
};
const channels = (statuses) =>
  patched(TOOLS, (data) => {
    for (const channel of data.channels)
      channel.status = statuses[channel.key] ?? null;
  });
const refuse =
  (path) =>
  ({ page }) =>
    page.route(`**${path}`, (route) =>
      route.request().method() === 'GET'
        ? route.fallback()
        : serverError(route),
    );
const alert = (page) => block(page).getByRole('alert').first().waitFor();
const none = () => {};

const scenarios = [
  { name: 'rows', action: none },
  { name: 'loading', pending: true, before: get(TOOLS, hold), action: none },
  {
    name: 'load-error',
    before: get(TOOLS, serverError),
    action: ({ page }) =>
      block(page).getByRole('alert').waitFor({ timeout: 30000 }),
  },
  { name: 'master-empty', action: networks },
  {
    name: 'master-filled',
    before: patched(TOOLS, (data) => filledCampaign(data.master)),
    action: networks,
  },
  {
    name: 'master-held',
    before: patched(TOOLS, (data) => {
      filledCampaign(data.master);
      Object.assign(data.master, { label: 'not_launching', summary: null });
      data.master.status = 'not_required';
    }),
    action: networks,
  },
  {
    name: 'master-refused',
    before: refuse('/implementation/master/field'),
    action: async (opened) => {
      await networks(opened);
      const { page } = opened;
      await page
        .locator('#g4-product-direct-master select')
        .first()
        .selectOption('prepare');
      await alert(page);
    },
  },
  {
    name: 'only-rsya',
    before: patched(TOOLS, (data) => {
      for (const channel of data.channels)
        if (channel.key === 'direct-master') channel.status = 'not_needed';
      data.rsya.status = 'in_progress';
    }),
    action: none,
  },
  {
    name: 'only-master',
    before: channels({ 'direct-rsya': 'not_needed' }),
    action: ({ page }) => summary(row(page, 'Баннер, видео')),
  },
  {
    name: 'no-vk',
    before: channels({ 'vk-target': 'not_needed' }),
    action: none,
  },
  {
    name: 'vk-loading',
    pending: true,
    before: get(VK, hold),
    action: vk(),
  },
  {
    name: 'vk-error',
    before: get(VK, serverError),
    action: async (opened) => {
      await vk()(opened);
      await block(opened.page).getByRole('alert').waitFor({ timeout: 30000 });
    },
  },
  { name: 'vk-empty', action: vk('Форматы и план') },
  {
    name: 'vk-stages-empty',
    action: vk('Цель и объект продвижения', 'Проверка и модерация'),
  },
  ...[
    ['vk-first', ['Цель и объект', 'Аудитория и таргетинг', 'Размещения']],
    ['vk-creative', ['Рекламный формат', 'Креатив и оффер']],
    ['vk-last', ['Бюджет и стратегия', 'Проверка и модерация']],
    ['vk-launch', ['Запуск', 'Аналитика и оптимизация']],
    ['vk-cards', ['Форматы и план', 'Платье к вашей дате', 'Новый креатив']],
  ].map(([name, parts]) => ({
    name,
    before: patched(VK, filledVk),
    action: vk(...parts),
  })),
  { name: 'vk-target-empty', action: target },
  {
    name: 'vk-target',
    before: patched(VK, (data) => filledCampaign(data.target)),
    action: target,
  },
  {
    name: 'vk-refused',
    before: refuse('/implementation/vk/creatives'),
    action: async (opened) => {
      await vk('Форматы и план')(opened);
      await block(opened.page)
        .getByRole('button', { name: '+ Креатив', exact: true })
        .click();
      await alert(opened.page);
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g4-product-plan'),
  section: (page) => block(page),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    before: async (opened) => {
      await steadyClock(opened.page);
      await scenario.before?.(opened);
    },
    action: async (opened) => {
      const { page } = opened;
      const plan = page.locator('#g4-product-plan');
      await summary(plan);
      await plan.locator('[data-plan-direction]').first().waitFor();
      await summary(block(page));
      if (!scenario.name.startsWith('load'))
        await block(page).locator('details:visible').first().waitFor();
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
