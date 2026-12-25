// G03Bc paired React/Rust verification of «Яндекс Директ / Поиск ·
// Продукт/Услуга» with its first step: the audience, the JTBD with their groups,
// the group editor, the facts of Direct, the launch summary and the control
// plan. Environment and output as in rust-g00-pair-runner.mjs.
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
  directGroups,
  filledGroup,
  seedPhrases,
  steadyClock,
} from './rust-g03-fixture.mjs';

/** Every changed answer is made here, so all captures share a project. */
const projects = new Map();
function seed(context, origin, { empty = false }) {
  if (!projects.has(empty)) {
    const call = (path, method, data, version) =>
      api(context, origin, path, method, data, version);
    projects.set(
      empty,
      seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
        const products = await seedProducts(call, seeded.root);
        if (!empty) {
          await seedPhrases(call, seeded.root, products.first);
          const groups = `${seeded.root}/products/${products.first}/implementation/search/groups`;
          await call(groups, 'POST', { jtbd: 'primary' });
          await call(groups, 'POST', { jtbd: 'primary' });
        }
        return { ...seeded, ...products };
      }),
    );
  }
  return projects.get(empty);
}

const TOOLS = '/implementation/paid-tools';
const patched =
  (change) =>
  ({ page, seeded }) =>
    routeGets(
      page,
      seeded,
      [`/products/${seeded.first}${TOOLS}`],
      async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        change(json.search);
        await route.fulfill({ response, json });
      },
    );
const facts =
  (handler) =>
  ({ page }) =>
    page.route('**/implementation/direct-ad-links/**', handler);
const both =
  (...steps) =>
  async (opened) => {
    for (const step of steps) await step(opened);
  };
const card = (page) => page.locator('#g4-product-direct-search');
const summary = (scope) => scope.locator(':scope > summary').click();
const none = () => {};
const step = ({ page }) =>
  card(page).locator('section > button[aria-expanded]').first().click();
const job = async (opened) => {
  await step(opened);
  await summary(
    card(opened.page)
      .locator('details')
      .filter({
        has: opened.page.locator(':scope > summary', { hasText: /^JTBD \d/ }),
      })
      .first(),
  );
};
const group = (page) => card(page).locator('[id^=product-search-group-]');
const editor = async (opened) => {
  await job(opened);
  await group(opened.page)
    .first()
    .getByRole('button', { name: 'Редактировать', exact: true })
    .click();
  await group(opened.page)
    .first()
    .getByText('Фундамент группы', { exact: true })
    .waitFor();
};
const first = (change) => (search) => change(search.jtbd[0].groups[0], search);

const scenarios = [
  { name: 'card-empty', empty: true, action: none },
  { name: 'step-empty', empty: true, action: step },
  {
    name: 'audience',
    before: patched((search) => {
      search.segments = [
        { id: '0198f000-0000-7000-8000-0000000000a1', name: 'Невесты' },
        { id: '0198f000-0000-7000-8000-0000000000a2', name: '' },
      ];
      search.segment_id = search.segments[0].id;
      search.targeting[0].value = 'Москва\nи область';
    }),
    action: ({ page }) => summary(card(page).locator('details').first()),
  },
  {
    name: 'card-ready',
    before: patched((search) => {
      search.status = 'ready_to_launch';
    }),
    action: none,
  },
  { name: 'step', action: step },
  { name: 'groups', action: job },
  {
    name: 'groups-fixed',
    before: patched((search) => {
      const [one, two] = search.jtbd[0].groups;
      Object.assign(one, { fixed: true, status: 'ready', launch_rank: 2 });
      Object.assign(two, { fixed: true, status: 'ready', launch_rank: 1 });
      search.jtbd[0].status = 'ready';
      search.duplicate_count = 2;
    }),
    action: job,
  },
  {
    name: 'summary-filled',
    before: patched((search) => {
      const expected = {
        impressions: 4000.4,
        clicks: 100.25,
        ctr: 2.506,
        cpc: 35.555,
        spend: 3500,
        cvr: 5,
        leads: 5.01,
        cpa: 700.4,
      };
      const risk = { budget: 2500.55, share: 16.64, count: 1 };
      Object.assign(search.control, {
        day7: expected,
        period: expected,
        risk: { ...risk, low_click_count: 1 },
      });
      Object.assign(search.metrics, {
        budget: 15100,
        daily: 503.3,
        weekly: 3523.3,
        goal_reached: false,
      });
      search.metrics.scenarios.forEach((scenario, i) =>
        Object.assign(scenario, {
          weekly: i ? 3.01 * i : null,
          period: i ? 12.9 * i : null,
          interval_days: i ? 2.33 / i : null,
        }),
      );
      Object.assign(search.summary, {
        groups: 3,
        ads_ready: 1,
        callouts_ready: 2,
        duplicate_count: 1,
        has_complete_risk: true,
        risk_budget: 2500.55,
        risk_share: 16.64,
        recommendations: [
          { kind: 'risk' },
          { kind: 'goal' },
          { kind: 'ads', count: 2 },
          { kind: 'callouts', count: 1 },
          { kind: 'duplicates' },
        ],
      });
    }),
    action: step,
  },
  { name: 'editor', action: editor },
  {
    name: 'editor-filled',
    before: patched(first(filledGroup)),
    action: editor,
  },
  {
    name: 'editor-locked',
    before: patched(
      first((of) => {
        filledGroup(of);
        Object.assign(of, { fixed: true, status: 'ready' });
      }),
    ),
    action: editor,
  },
  {
    name: 'editor-complete',
    before: patched(
      first((of, search) => {
        filledGroup(of);
        Object.assign(of, { can_fix: true });
        of.readiness.missing = [];
        of.assessment.errors = [];
        of.assessment.desired_detail = {
          kind: 'insufficient_demand',
          clicks: 430,
          required: 1250,
        };
        search.excluded = [
          { key: 'прокат', text: 'прокат платья' },
          { key: 'бу', text: 'платье бу' },
        ];
      }),
    ),
    action: async (opened) => {
      await editor(opened);
      await summary(group(opened.page).locator('details').last());
    },
  },
  {
    name: 'editor-filtered',
    action: async (opened) => {
      await editor(opened);
      await group(opened.page)
        .locator('select')
        .first()
        .selectOption('unknown');
    },
  },
  {
    name: 'editor-refused',
    before: ({ page }) =>
      page.route('**/implementation/search/groups/*/phrase', serverError),
    action: async (opened) => {
      await editor(opened);
      await group(opened.page)
        .getByRole('button', { name: 'Убрать из группы', exact: true })
        .first()
        .click();
      await card(opened.page).getByRole('alert').first().waitFor();
    },
  },
  {
    name: 'direct-loading',
    pending: true,
    before: facts(hold),
    action: editor,
  },
  {
    name: 'direct-error',
    before: facts(serverError),
    action: async (opened) => {
      await editor(opened);
      await group(opened.page).getByRole('alert').waitFor({ timeout: 30000 });
    },
  },
  {
    name: 'direct',
    before: facts((route) => route.fulfill({ json: directGroups() })),
    action: async (opened) => {
      await editor(opened);
      await group(opened.page)
        .locator('summary', { hasText: /^Объявления · / })
        .click();
    },
  },
  {
    name: 'direct-refused',
    before: both(
      facts((route) => route.fulfill({ json: directGroups() })),
      ({ page }) =>
        page.route('**/direct-ad-links/**from_direct=true**', serverError),
    ),
    action: async (opened) => {
      await editor(opened);
      await group(opened.page)
        .getByRole('button', { name: 'Обновить из Директа', exact: true })
        .click();
      await group(opened.page).getByRole('alert').waitFor();
    },
  },
];

await runPairs({
  gate: 'implementation',
  unported: UNPORTED,
  seed,
  ready: (page) => page.locator('#g4-product-plan'),
  section: card,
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
      await summary(page.locator('#g4-product-paid-tools'));
      await card(page).waitFor();
      await summary(card(page));
      await scenario.action(opened);
      await blur(page);
    },
  })),
});
