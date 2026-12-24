// G02g paired React/Rust verification of Gate 2 «Яндекс · Продукт/Услуга»:
// Метрика with the goal and the Ecommerce items, Вебмастер and Директ of the
// product. Environment and output as in rust-g00-pair-runner.mjs.
import {
  api,
  blur,
  hold,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import {
  brokenYandex,
  confirmedYandex,
  directTracking,
  ecommerceFound,
  ecommerceItems,
  productGoals,
  productPage,
  recrawlTask,
  seedProducts,
  seedProject,
  yandexService,
} from './rust-g02-fixture.mjs';

const [METRIKA, WEBMASTER, DIRECT] = ['metrika', 'webmaster', 'direct'].map(
  (id) => '#g2-product-yandex-' + id,
);

/** The addresses name the product, so all captures share one project: every
 * write of a scenario is answered here and never reaches the API. */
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

const gets = ({ page, seeded }, path, handler) =>
  routeGets(page, seeded, [path], handler);
const json = (value) => (route) => route.fulfill({ json: value });
const refused = (status, code, message, details) => (route) =>
  route.fulfill({ status, json: { error: { code, message, details } } });
/** The product answer changed by `change`, the goals and the items. */
const answers =
  (
    change,
    { goals = json(productGoals()), items = json(ecommerceItems()) } = {},
  ) =>
  async (all) => {
    const product = `/products/${all.seeded.first}`;
    let data;
    await gets(all, product + '/traffic-readiness', async (route) => {
      // Polled while the index is being checked: the page may close meanwhile.
      if (!data) {
        data = await (await route.fetch()).json();
        change(data);
      }
      await route.fulfill({ json: data });
    });
    await gets(all, '/traffic-readiness/metrika/goals', goals);
    await gets(all, product + '/metrika/ecommerce-item', items);
  };
const writes = (page, handler) =>
  page.route('**/api/projects/**', (route) =>
    route.request().method() === 'GET' ? route.fallback() : handler(route),
  );
const tracking = (all, handler) =>
  gets(
    all,
    `/products/${all.seeded.first}/traffic-readiness/yandex/direct-tracking`,
    handler,
  );
const button = (page, scope, name) =>
  page.locator(scope).getByRole('button', { name, exact: true }).first();
const guides = ({ page }) =>
  page.locator(METRIKA).evaluate((node) => {
    for (const details of node.parentElement.querySelectorAll('li details'))
      details.open = true;
  });
const verify = async ({ page }) => {
  await page.locator(METRIKA + ' textarea').fill('dress-4\ndress-5\ndress-6');
  await page
    .locator(METRIKA + ' input[type=date]')
    .nth(0)
    .fill('2026-09-01');
  await page
    .locator(METRIKA + ' input[type=date]')
    .nth(1)
    .fill('2026-11-30');
  await button(page, METRIKA, 'Проверить ID по данным Метрики').click();
};
const compare = async (all) =>
  button(all.page, DIRECT, 'Сверить счётчик и цель кампании').click();
const alert = ({ page }, scope) =>
  page.locator(scope).getByRole('alert').first().waitFor({ timeout: 30000 });
const plain = () => {};

const scenarios = [
  { name: 'empty', action: guides },
  { name: 'confirmed', before: answers(confirmedYandex), action: guides },
  { name: 'broken', before: answers(brokenYandex) },
  {
    name: 'lead-goal-unverified',
    before: answers((data) => {
      confirmedYandex(data);
      data.yandex.lead_metrika.goal_reached = false;
      yandexService(data, 'metrika').steps[2].review.from_lead_test = null;
      data.yandex.goal.id = '3002';
    }),
  },
  {
    name: 'not-needed',
    before: answers((data) => {
      confirmedYandex(data);
      yandexService(data, 'webmaster').status = 'not_needed';
      yandexService(data, 'direct').status = 'not_needed';
    }),
  },
  {
    name: 'webmaster-queued',
    before: answers((data) => {
      confirmedYandex(data);
      Object.assign(data.yandex, {
        webmaster_recrawl: recrawlTask('queued'),
        webmaster_technical: productPage('unknown'),
        webmaster_index: { state: 'not_checked', evidence: null },
      });
    }),
  },
  {
    name: 'webmaster-checking',
    before: answers((data) => {
      confirmedYandex(data);
      data.yandex.webmaster_index.state = 'checking';
      data.yandex.webmaster_index.evidence.exclusion_reason = 'LOW_QUALITY';
    }),
  },
  {
    name: 'goals-loading',
    pending: true,
    before: answers(confirmedYandex, { goals: hold, items: hold }),
  },
  {
    name: 'goals-error',
    before: answers(confirmedYandex, {
      goals: refused(502, 'provider_error', 'Метрика не ответила.'),
      items: refused(502, 'provider_error', 'Метрика не ответила.'),
    }),
    action: async ({ page }) => {
      const step = page.locator(METRIKA);
      await step.getByText(/^Не удалось загрузить цели/).waitFor();
      await step.getByRole('alert').waitFor({ timeout: 30000 });
    },
  },
  {
    name: 'goals-empty',
    before: answers(confirmedYandex, {
      goals: json({ counter: '104200300', goals: [] }),
      items: json(ecommerceItems({ counter_id: null, items: [] })),
    }),
  },
  {
    name: 'items-found',
    before: async (all) => {
      await answers(confirmedYandex)(all);
      await writes(all.page, json(ecommerceFound()));
    },
    action: async (all) => {
      await verify(all);
      await all.page.getByText('dress-6', { exact: true }).waitFor();
      await all.page
        .locator(METRIKA + ' input[type=checkbox]')
        .first()
        .click();
    },
  },
  {
    name: 'items-refused',
    before: async (all) => {
      await answers(confirmedYandex)(all);
      await writes(all.page, refused(409, 'conflict', 'Счётчик изменился.'));
    },
    action: async (all) => {
      await verify(all);
      await alert(all, METRIKA);
    },
  },
  {
    name: 'tracking',
    before: async (all) => {
      await answers(confirmedYandex)(all);
      await tracking(all, json(directTracking()));
    },
    action: async (all) => {
      await compare(all);
      await all.page.getByText('Кампания № 7302').waitFor();
    },
  },
  {
    name: 'tracking-none',
    before: async (all) => {
      await answers(confirmedYandex)(all);
      const none = { state: 'no_campaign', campaigns: [], omissions: [] };
      await tracking(all, json({ ...directTracking(), ...none }));
    },
    action: async (all) => {
      await compare(all);
      await all.page.getByText(/^У продукта пока нет/).waitFor();
    },
  },
  {
    name: 'tracking-lost',
    before: async (all) => {
      await answers(confirmedYandex)(all);
      await tracking(all, (route) => route.abort());
    },
    action: async (all) => {
      await compare(all);
      await alert(all, DIRECT);
    },
  },
  {
    name: 'saving',
    pending: true,
    before: async (all) => {
      await answers((data) => {
        confirmedYandex(data);
        data.yandex.webmaster_index = null;
      })(all);
      await writes(all.page, hold);
    },
    action: async ({ page }) => {
      await button(page, WEBMASTER, 'Отправить на переобход').click();
      await button(page, WEBMASTER, 'Запрос к Вебмастеру…').waitFor();
    },
  },
  {
    name: 'recrawl-blocked',
    before: async (all) => {
      await answers(confirmedYandex)(all);
      const page = productPage('failed', ['http_error', 'robots_blocked']);
      await writes(
        all.page,
        refused(409, 'recrawl_page_blocked', 'Страница закрыта.', { page }),
      );
    },
    action: async (all) => {
      await button(all.page, WEBMASTER, 'Отправить на переобход').click();
      await alert(all, WEBMASTER);
    },
  },
  {
    name: 'refused',
    before: async (all) => {
      await answers(confirmedYandex)(all);
      await writes(all.page, serverError);
    },
    action: async ({ page }) => {
      await button(page, DIRECT, 'Проблема').click();
      await page
        .locator('details')
        .filter({ has: page.locator(DIRECT) })
        .getByRole('alert')
        .waitFor({ timeout: 30000 });
    },
  },
];

await runPairs({
  gate: 'traffic-readiness',
  seed,
  ready: (page) => page.locator('#g2-group-company-site'),
  // The section after the company's; both have sections of their own inside.
  section: (page) =>
    page
      .locator('main section')
      .first()
      .locator('xpath=following-sibling::section'),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    action: async (opened) => {
      await opened.page.locator(METRIKA).waitFor();
      await (scenario.action ?? plain)(opened);
      await blur(opened.page);
    },
  })),
});
