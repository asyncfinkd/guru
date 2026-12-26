// G03Bd paired React/Rust verification of the steps «Запуск» and «Утверждённый
// план» of «Яндекс Директ / Поиск · Продукт/Услуга»: the checklist, the state,
// the strategy and the gallery of Direct, the links to its ads, the plan and its
// approved version. Environment and output as in rust-g00-pair-runner.mjs.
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
  adLinks,
  approvedSearch,
  filledGroup,
  launchStatus,
  orderEconomics,
  planGoal,
  seedPhrases,
  steadyClock,
} from './rust-g03-fixture.mjs';

/** Every changed answer is made here, so all captures share a project. */
let project;
const seed = (context, origin) => {
  const call = (path, method, data, version) =>
    api(context, origin, path, method, data, version);
  project ??= seedProject(call, 'Ателье «Нить»').then(async (seeded) => {
    const products = await seedProducts(call, seeded.root);
    await seedPhrases(call, seeded.root, products.first);
    const groups = `${seeded.root}/products/${products.first}/implementation/search/groups`;
    await call(groups, 'POST', { jtbd: 'primary' });
    await call(groups, 'POST', { jtbd: 'primary' });
    return { ...seeded, ...products };
  });
  return project;
};

const patched =
  (change) =>
  ({ page, seeded }) =>
    routeGets(
      page,
      seeded,
      [`/products/${seeded.first}/implementation/paid-tools`],
      async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        change(json.search, seeded.first);
        await route.fulfill({ response, json });
      },
    );
const answer = (json) => (route) => route.fulfill({ json });
const status =
  (handler) =>
  ({ page }) =>
    page.route('**/implementation/direct-status/search', handler);
const links =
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
const step =
  (at) =>
  ({ page }) =>
    card(page).locator('section > button[aria-expanded]').nth(at).click();
const launch = async (opened) => {
  await step(1)(opened);
  await card(opened.page)
    .getByRole('heading', { name: 'Уровень кампании', exact: true })
    .waitFor();
};
const plan = step(2);
const group = (page) =>
  card(page)
    .locator('details')
    .filter({
      has: page.locator(':scope > summary', { hasText: /^Уровень группы/ }),
    })
    .first();
const openGroup = async (opened) => {
  await launch(opened);
  await summary(group(opened.page));
};
const openLinks = async (opened) => {
  await openGroup(opened);
  await group(opened.page)
    .getByRole('button', { name: 'Связь с объявлением Директа', exact: true })
    .click();
};
/** The first group is fixed, with everything it needs. */
function ready(search) {
  const [own] = search.jtbd[0].groups;
  filledGroup(own);
  Object.assign(own, { fixed: true, status: 'ready' });
  const { launch } = search;
  Object.assign(launch, {
    landing_url: 'https://atelier.example.com/wedding',
    utm_template: 'utm_source=yandex&utm_campaign={campaign_id}',
    final_url:
      'https://atelier.example.com/wedding?utm_source=yandex&utm_campaign={campaign_id}',
    groups_fixed: 1,
    groups_editing: 1,
    fixed_duplicates: 2,
    weekly_budget: 3523.35,
    checks: ['campaign:1', 'campaign:4', `group:${own.id}:5`],
  });
  Object.assign(launch.target_cpa, { target_cpa: 702.352 });
  launch.count.weekly_ready = true;
  Object.assign(launch.groups[0], {
    fixed: true,
    filled_callouts: 4,
    callout_length: 71,
    callouts_ready: false,
    phrase_state: { overpay: 1, under: 2, zero: 3, missing: 4, ready: false },
  });
  Object.assign(search.metrics, { budget: 15100 });
  for (const of of search.metrics.scenarios) of.weekly = 11.34;
}
const linked = (change) => links(answer({ ...adLinks(), ...change }));
const compare = async (opened) => {
  await openLinks(opened);
  await group(opened.page)
    .locator('summary', { hasText: /^Сверка с / })
    .click();
};
const comparison = (state) => {
  const next = adLinks();
  Object.assign(next.ads[0].comparison, { state, fields: [] });
  return links(answer(next));
};
const version = async (opened) => {
  await plan(opened);
  await summary(
    card(opened.page)
      .locator('details')
      .filter({
        has: opened.page.locator(':scope > summary', {
          hasText: /^Утверждено /,
        }),
      }),
  );
};

const scenarios = [
  { name: 'launch-empty', action: launch },
  { name: 'launch-ready', before: patched(ready), action: launch },
  {
    name: 'direct',
    before: both(patched(ready), status(answer(launchStatus()))),
    action: launch,
  },
  {
    name: 'direct-catalog',
    before: status(
      answer({
        ...launchStatus(),
        status: 'account_unavailable',
        gallery_target: 'catalog',
        campaigns: [],
        approved: {
          ...launchStatus().approved,
          vat_mode: null,
          strategy: null,
          currency: '',
          amount: null,
        },
      }),
    ),
    action: launch,
  },
  {
    name: 'direct-loading',
    pending: true,
    before: status(hold),
    action: launch,
  },
  {
    name: 'direct-error',
    before: status(serverError),
    action: async (opened) => {
      await launch(opened);
      await card(opened.page)
        .locator('.text-status-problem')
        .nth(1)
        .waitFor({ timeout: 30000 });
    },
  },
  { name: 'group-editing', action: openGroup },
  { name: 'group-fixed', before: patched(ready), action: openGroup },
  {
    name: 'links',
    before: linked({}),
    action: openLinks,
  },
  {
    name: 'links-none',
    before: linked({ ads: [], candidates: [], reason: 'no_confirmation' }),
    action: openLinks,
  },
  {
    name: 'links-error',
    before: links(serverError),
    action: async (opened) => {
      await openLinks(opened);
      await group(opened.page)
        .locator('.text-status-problem')
        .first()
        .waitFor({ timeout: 30000 });
    },
  },
  { name: 'comparison', before: linked({}), action: compare },
  {
    name: 'comparison-missing',
    before: comparison('ad_missing'),
    action: compare,
  },
  {
    name: 'comparison-stale',
    before: both(linked({}), ({ page }) =>
      page.route('**/direct-ad-links/**from_direct=true**', serverError),
    ),
    action: async (opened) => {
      await compare(opened);
      await group(opened.page)
        .getByRole('button', {
          name: 'Прочитать объявления из Директа',
          exact: true,
        })
        .click();
      await group(opened.page)
        .getByText('Предыдущий результат устарел', { exact: false })
        .waitFor();
    },
  },
  { name: 'plan-empty', action: plan },
  { name: 'plan-approved', before: patched(approvedSearch), action: version },
  {
    name: 'plan-current',
    before: patched((search, product) => {
      approvedSearch(search, product);
      search.plan.up_to_date = true;
      search.plan.goal = planGoal({ current_counter: false });
      search.plan.order_economics = orderEconomics(product, {
        goal_cpa_difference: '120.4',
      });
    }),
    action: plan,
  },
  {
    name: 'plan-leads',
    before: patched((search, product) => {
      approvedSearch(search, product);
      search.plan.order_economics = orderEconomics(product, {
        goal_metric: 'leads',
        limits: { ...orderEconomics(product).limits, allowed_cpa: null },
      });
    }),
    action: plan,
  },
  {
    name: 'plan-period',
    before: patched(approvedSearch),
    action: async (opened) => {
      await plan(opened);
      await card(opened.page).getByLabel('Конец периода').fill('2027-01-01');
    },
  },
  {
    name: 'campaigns',
    before: both(patched(approvedSearch), ({ page }) =>
      page.route('**/evaluation/approved-comparisons?**', (route) =>
        route.fulfill({ json: [] }),
      ),
    ),
    action: async (opened) => {
      await plan(opened);
      await card(opened.page).locator('details > summary').last().click();
      await card(opened.page).locator('details').last().locator('p').waitFor();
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
