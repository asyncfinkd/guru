// G02a paired React/Rust verification of Gate 2: the page, its groups, the
// company services with their steps and guides, the related settings and the
// archive. Complete pages are compared; the React blocks which are not ported
// yet are hidden with `display: none`. Environment and output as in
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
  openService,
  seedMarks,
  seedProject,
  UNPORTED,
} from './rust-g02-fixture.mjs';

const PATH = '/traffic-readiness';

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
  return seeded;
}

/** The Direct proof needs a provider: both sides get the same prepared one. */
const proof = (evidence) => (all) =>
  routeGets(all.page, all.seeded, [PATH], async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    Object.assign(json.direct_passport, evidence);
    await route.fulfill({ response, json });
  });
const PROOF = {
  cabinet_id: '12345678',
  checked_at: '2026-12-22T09:30:00Z',
};
const writes = (page, seeded, handler) =>
  page.route('**/api' + seeded.root + PATH + '/**', (route) =>
    route.request().method() === 'PUT' ? handler(route) : route.fallback(),
  );
const direct = async ({ page }) => {
  await openService(page, 'company-yandex-direct', { guides: true });
};

const scenarios = [
  {
    name: 'loading',
    pending: true,
    ready: (page) => page.locator('main h2').first(),
    before: ({ page, seeded }) => routeGets(page, seeded, [PATH], hold),
    action: async () => {},
  },
  {
    name: 'load-error',
    ready: (page) => page.locator('main h2').first(),
    before: ({ page, seeded }) => routeGets(page, seeded, [PATH], serverError),
    action: ({ page }) =>
      page.locator('main [role=alert]').first().waitFor({ timeout: 30000 }),
  },
  { name: 'closed', action: async () => {} },
  { name: 'closed-marked', marked: true, action: async () => {} },
  {
    name: 'leads',
    action: async ({ page }) => {
      await openService(page, 'company-leads', { guides: true });
    },
  },
  {
    name: 'leads-marked',
    marked: true,
    website: true,
    action: async ({ page }) => {
      const service = await openService(page, 'company-leads');
      await service.getByText('Связанные настройки').click();
    },
  },
  {
    name: 'google',
    website: true,
    action: async ({ page }) => {
      for (const id of ['company-ga4', 'company-gsc', 'company-google-ads'])
        await openService(page, id, { guides: true });
    },
  },
  {
    name: 'plain-services',
    marked: true,
    action: async ({ page }) => {
      await openService(page, 'company-telegram-ads', { guides: true });
      await openService(page, 'company-meta-ads');
    },
  },
  {
    name: 'yandex',
    marked: true,
    action: async ({ page }) => {
      const service = await openService(page, 'company-yandex-business', {
        guides: true,
      });
      await service.getByText('Связанные настройки').click();
    },
  },
  { name: 'direct', action: direct },
  { name: 'direct-marked', marked: true, action: direct },
  {
    name: 'direct-confirmed',
    before: proof({
      ...PROOF,
      cabinet: 'confirmed',
      personal: 'confirmed',
      personal_role: 'READ_ONLY',
    }),
    action: direct,
  },
  {
    name: 'direct-other-user',
    before: proof({
      ...PROOF,
      cabinet: 'confirmed',
      personal: 'other_user',
    }),
    action: direct,
  },
  {
    name: 'direct-denied',
    before: proof({ ...PROOF, cabinet: 'denied', personal: 'denied' }),
    action: direct,
  },
  {
    name: 'vk-group',
    marked: true,
    action: async ({ page }) => {
      await page.locator('#g2-group-vk > summary > span').first().click();
      await page.locator('#g2-company-vk-ads').waitFor();
    },
  },
  {
    name: 'archive',
    action: async ({ page }) => {
      await page.getByText('Ранее сохранённые разделы').click();
      await page.getByText('Ранее сохранённые карточки').waitFor();
    },
  },
  {
    name: 'mark-failed',
    before: ({ page, seeded }) => writes(page, seeded, serverError),
    action: async ({ page }) => {
      const service = await openService(page, 'company-ga4');
      await service
        .getByRole('button', { name: 'Готово', exact: true })
        .first()
        .click();
      await service.getByRole('alert').waitFor();
    },
  },
  {
    name: 'marking',
    pending: true,
    before: ({ page, seeded }) => writes(page, seeded, hold),
    action: async ({ page }) => {
      const service = await openService(page, 'company-telegram-ads');
      await service.getByRole('checkbox').first().click();
      await page.waitForFunction(
        () => document.querySelector('#g2-company-telegram-ads input').disabled,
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
