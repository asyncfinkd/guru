// G03Ac behavior journey of «Контент-план» on the React reference and the Rust
// candidate against one isolated local API. The observed requests, bodies,
// statuses and values must be identical. Everything is saved for real.
// - the priorities: what is shown, read and kept while another one loads;
// - the period: typed and saved once, a count that is not saved, held, refused,
//   queued, and saved on leaving;
// - the base plan: saved, held and refused;
// - the activities: topics, planned, refused, opened, dated, undated, a new
//   creative bound, deleted, and the deletion taken back;
// - the tools: docked and parked; a service typed, cleared, refused, saved on
//   leaving; the link to the platform page of Gate 0;
// - the product: its own plan, and another product with new forms.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  creative,
  routeMedia,
  seedMessage,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03ac-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка плана',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await routeMedia(page);
  const { first, second } = await seedProducts(api, root);
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  /** React leaves out what the Rust client sends as `null`; both keep the
   * saved value. */
  const known = (value) =>
    value && typeof value === 'object' && !Array.isArray(value)
      ? Object.fromEntries(
          Object.entries(value)
            .filter(([, item]) => item !== null)
            .sort(([a], [b]) => (a < b ? -1 : 1)),
        )
      : value;
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, known(request.postDataJSON())]);
    // The others are read by blocks that the Leptos page does not have yet.
    else if (/implementation\/(plan\?|tools)|sidebar/.test(path))
      reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const at = (path) => `**/api${root}${path}`;
  const PLAN = '/implementation/plan';
  const refuse = (url) =>
    page.route(
      url,
      (route) =>
        route.request().method() === 'GET'
          ? route.fallback()
          : route.fulfill({
              status: 409,
              json: {
                error: { code: 'conflict', message: 'Данные изменены.' },
              },
            }),
      { times: 1 },
    );
  /** The next request to `url`, held until the returned function runs. */
  const holdNext = async (url) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      url,
      async (route) => {
        await held;
        await route.continue();
      },
      { times: 1 },
    );
    return release;
  };
  await page.addInitScript((unported) => {
    document.addEventListener('DOMContentLoaded', () => {
      const style = document.createElement('style');
      style.textContent = `${unported} { display: none !important; }`;
      document.head.append(style);
    });
  }, UNPORTED);
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const text = (scope) => scope.innerText();
  const controls = (scope) =>
    scope.evaluate(
      (node, unported) =>
        [...node.querySelectorAll('button, input, select')]
          .filter((control) => !control.closest(unported))
          .map((control) => [
            control.closest('label')?.innerText ?? control.innerText,
            control.getAttribute('aria-pressed') ??
              control.getAttribute('aria-expanded') ??
              control.value,
            control.disabled,
            !!control.closest('[hidden]'),
          ]),
      UNPORTED,
    );
  const shown = (scope) =>
    scope.evaluate((node) =>
      [
        ...node.querySelectorAll(
          '[data-plan-direction], [data-plan-row], [data-plan-activity]',
        ),
      ].map((item) => [
        item.dataset.planDirection ?? item.dataset.planRow ?? 'activity',
        !!item.closest('[hidden]'),
      ]),
    );
  const focused = () =>
    page.evaluate(() => [
      document.activeElement.localName,
      document.activeElement.innerText,
      document.activeElement.closest('details')?.open,
    ]);
  const company = page.locator('#g4-company-plan');
  const product = page.locator('#g4-product-plan');
  const open = async (scope) => {
    if (!(await scope.evaluate((node) => node.open)))
      await scope.locator(':scope > summary').click();
    await scope.locator('[data-plan-direction]').first().waitFor();
  };
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation' + hash);
    for (const scope of [company, product])
      await scope
        .locator('[data-plan-direction]')
        .first()
        .waitFor({ state: 'attached', timeout: 60000 });
    await quiet();
  };
  const row = (scope, name) => scope.locator(`[data-plan-row="${name}"]`);

  await visit();
  observed.start = [
    await company.evaluate((node) => node.open),
    await product.evaluate((node) => node.open),
    read(),
  ];
  await open(company);
  await open(product);
  observed.opened = [
    await text(company),
    await text(product),
    await controls(company),
    await controls(product),
  ];

  // The priorities.
  let release = await holdNext('**/implementation/plan?priority=improve');
  await button(company, 'Повышение эффективности').click();
  await page.waitForTimeout(300);
  observed.improveHeld = [await controls(company), await shown(company)];
  release();
  await quiet();
  observed.improve = [await text(company), await shown(company), read()];
  await button(company, 'Масштабирование').click();
  await quiet();
  observed.scale = [
    await text(company),
    await company
      .locator('a')
      .evaluateAll((nodes) =>
        nodes
          .filter((node) => node.checkVisibility())
          .map((node) => [
            node.innerText,
            node.ariaLabel,
            node.getAttribute('href'),
          ]),
      ),
  ];
  await button(company, 'Открыть все форматы')
    .or(button(company, 'Все форматы'))
    .last()
    .click();
  await quiet();
  observed.all = [await text(company), await shown(company), read()];
  await button(company, 'Повышение эффективности').click();
  await button(company, 'Все форматы').click();
  await quiet();
  observed.priorityAgain = [await controls(company), read()];

  // The period.
  const count = company.getByLabel('Количество');
  const unit = company.getByLabel('Единица периода');
  await count.fill('3');
  await unit.selectOption({ label: 'Месяцы' });
  await quiet();
  observed.period = [await text(company), await controls(company), read()];
  const sent = bodies.length;
  await count.fill('');
  await page.waitForTimeout(700);
  observed.blank = [await count.inputValue(), bodies.length - sent];
  await count.pressSequentially('1.5');
  await page.waitForTimeout(700);
  observed.fraction = [await count.inputValue(), bodies.length - sent];
  await refuse(at(PLAN + '/period'));
  await count.fill('4');
  await company.getByRole('alert').first().waitFor();
  await quiet();
  observed.periodRefused = [await text(company), await controls(company)];
  release = await holdNext(at(PLAN + '/period'));
  await count.fill('5');
  await page.waitForTimeout(600);
  await count.fill('6');
  await page.waitForTimeout(600);
  observed.periodHeld = [await controls(company), bodies.length - sent];
  release();
  await quiet();
  observed.periodQueued = [await controls(company), bodies.length - sent];
  read();
  await count.fill('2');
  await page
    .locator('aside a[href*="starting-point"]')
    .first()
    .evaluate((node) => node.click());
  await page.waitForURL(/gates\/starting-point/);
  await quiet();
  observed.periodLeft = bodies.at(-1);
  await visit();
  await open(company);
  observed.periodSaved = await count.inputValue();

  // The base plan.
  const base = company.locator('summary', { hasText: 'Состав базового плана' });
  await base.click();
  const format = company.getByLabel('Формат для этапа «Выбор»');
  const ad = company.getByLabel('Основная реклама');
  release = await holdNext(at(PLAN + '/base'));
  read();
  await format.selectOption({ label: 'Карусель / подборка' });
  await page.waitForTimeout(300);
  observed.baseHeld = await controls(company);
  release();
  await quiet();
  observed.base = [await controls(company), await shown(company), read()];
  await refuse(at(PLAN + '/base'));
  await ad.selectOption({ label: 'Без платного запуска' });
  await company.getByRole('alert').first().waitFor();
  observed.baseRefused = [await text(company), await controls(company)];
  await ad.selectOption({ label: 'Охватная реклама' });
  await quiet();
  observed.ad = [await controls(company), await shown(company)];

  // The activities; without a message and a creative there is nothing to plan.
  await button(company, 'Все форматы').click();
  await quiet();
  await button(row(company, 'pr'), 'Инфоповод').click();
  observed.notReady = await controls(row(company, 'pr'));
  await seedMessage(api, root);
  await seedMessage(api, `${root}/products/${first}`);
  await visit();
  await open(company);
  await button(company, 'Все форматы').click();
  await quiet();
  observed.ready = [await text(company), await controls(company)];
  const pr = row(company, 'pr');
  await button(pr, 'Инфоповод').click();
  observed.topic = await controls(pr);
  await button(pr, 'Инфоповод').click();
  observed.untopic = await controls(pr);
  await button(pr, 'Инфоповод').click();
  await refuse(at(PLAN + '/activities'));
  await button(pr, 'Запланировать').click();
  await company.getByRole('alert').first().waitFor();
  observed.addRefused = [await text(company), await controls(pr)];
  release = await holdNext(at(PLAN + '/activities'));
  await button(pr, 'Запланировать').click();
  await page.waitForTimeout(300);
  observed.addHeld = await controls(company);
  read();
  release();
  await quiet();
  observed.added = [
    await text(company),
    await controls(company),
    await focused(),
    read(),
  ];
  const add = async (name, topic) => {
    await button(row(company, name), topic).click();
    await button(row(company, name), 'Запланировать').click();
    await quiet();
  };
  await add('paid_reach', 'Видео / баннер');
  await add('cart', 'Триггерное письмо');
  await add('loyalty', 'Предложение после покупки');
  await page.evaluate(() => document.activeElement.blur());
  const cards = company.locator('[data-plan-activity]');
  await cards.first().locator('summary').first().click();
  await button(pr, 'Открыть активность').click();
  await page.waitForTimeout(200);
  observed.reopened = [await focused(), await controls(company)];

  const card = company.locator('[data-plan-activity]', {
    hasText: 'PR / публикации',
  });
  const date = card.locator('input[type=date]');
  read();
  await date.fill('2026-12-30');
  await quiet();
  observed.dated = [await text(card), await date.inputValue(), read()];
  await refuse(at(PLAN + '/activities/*'));
  await date.fill('2026-12-31');
  await company.getByRole('alert').first().waitFor();
  observed.dateRefused = [await text(card), await date.inputValue()];
  await date.fill('');
  await quiet();
  observed.undated = [await text(card), await date.inputValue()];

  // Another approved creative.
  const { approved, source_revision } = await api(
    root + '/implementation/message/creative',
  );
  await api(root + '/implementation/message/creative', 'PUT', {
    content: creative({ headline: 'Другое платье' }),
    expected_version: approved.id,
    source_revision,
  });
  await visit();
  await open(company);
  await button(company, 'Все форматы').click();
  await quiet();
  const openCard = async () => {
    const details = card.locator('details').first();
    if (!(await details.evaluate((node) => node.open)))
      await details.locator(':scope > summary').click({
        position: { x: 5, y: 5 },
      });
  };
  observed.rememberedCard = await controls(card);
  await openCard();
  observed.stale = [await text(card), await controls(card)];
  const bind = card.locator('details button.self-start').first();
  release = await holdNext(at(PLAN + '/activities/*/creative'));
  await bind.click();
  await page.waitForTimeout(300);
  observed.bindHeld = await controls(company);
  release();
  await quiet();
  observed.bound = [await text(card), await controls(card)];

  // The tools of the activities.
  const dock = button(card, 'Открыть инструмент');
  release = await holdNext(at(PLAN + '/tools'));
  await dock.click();
  await page.waitForTimeout(300);
  observed.dockHeld = await controls(company);
  read();
  release();
  await quiet();
  observed.docked = [await text(card), await controls(card), read()];
  const service = card.getByLabel('Сервис', { exact: true });
  await service.pressSequentially('  Pressfeed ', { delay: 20 });
  observed.typed = await text(card);
  await quiet();
  observed.service = [await text(card), await service.inputValue(), read()];
  await refuse(at('/implementation/tools/service'));
  await service.fill('Другой');
  await card.locator('[aria-invalid="true"]').waitFor();
  observed.serviceRefused = [await text(card), await service.inputValue()];
  await service.fill('   ');
  await quiet();
  observed.serviceCleared = [await text(card), await service.inputValue()];
  // The card goes before the pause ends.
  await service.fill('Pressfeed');
  await dock.click();
  await quiet();
  observed.undocked = [await text(card), bodies.slice(-2)];
  const loyalty = company.locator('[data-plan-activity]', {
    hasText: 'Лояльность / рекомендации',
  });
  await button(loyalty, 'Открыть инструмент').click();
  await quiet();
  observed.loyalty = [await text(loyalty), await controls(loyalty)];
  const guide = company.locator('#g4-company-tools');
  await guide.locator(':scope > summary').click();
  for (const summary of await guide
    .locator('[data-tool-group] > summary')
    .all())
    await summary.click();
  observed.guide = [await text(guide), await controls(guide)];

  // Deleted, unless the question is answered with «Отмена».
  const questions = [];
  let answer = false;
  page.on('dialog', (dialog) => {
    questions.push(dialog.message());
    return answer ? dialog.accept() : dialog.dismiss();
  });
  const remove = button(card, 'Удалить активность');
  await remove.click();
  observed.kept = [await cards.count(), [...questions]];
  answer = true;
  read();
  await remove.click();
  await quiet();
  observed.removed = [await text(company), await controls(company), read()];
  await visit();
  await open(company);
  observed.reloaded = [
    await text(company),
    await company
      .locator('details[open] > summary')
      .evaluateAll(
        (nodes, unported) =>
          nodes
            .filter((node) => !node.closest(unported))
            .map((node) => node.innerText),
        UNPORTED,
      ),
  ];

  // The product.
  await open(product);
  await button(product, 'Все форматы').click();
  await quiet();
  const search = row(product, 'paid_search');
  await button(search, 'Объявление в РСЯ').click();
  await button(search, 'Запланировать').click();
  await quiet();
  await product.getByLabel('Количество').fill('7');
  await quiet();
  observed.product = [
    await text(product),
    await controls(product),
    await shown(product),
    read(),
  ];
  // Another product takes the place while a count still waits.
  await product.getByLabel('Количество').fill('8');
  await page
    .getByLabel('Для какого продукта фиксируем данные?')
    .selectOption({ label: 'Вечернее платье' });
  await quiet();
  observed.otherProduct = [
    await text(product),
    await controls(product),
    bodies.filter(([, path]) => path.endsWith('/period')).slice(-1),
  ];

  // A tool of the sidebar's anchor, and the executor of the articles.
  await visit('#g4-tool-online_chat');
  await page.waitForTimeout(2500);
  observed.anchor = await page
    .locator('#g4-tool-online_chat')
    .evaluate((node) => {
      return [
        node.checkVisibility(),
        node.closest('#g4-company-tools').open,
        Math.round(node.getBoundingClientRect().top),
      ];
    });
  const executor = async () => {
    await open(company);
    await company
      .getByRole('link', { name: 'Открыть исполнитель' })
      .first()
      .click();
    await page.waitForURL(/gates\/starting-point/);
    await quiet();
    await page.waitForTimeout(800);
    return [
      new URL(page.url()).pathname,
      await page
        .locator('#gate0-block-marketing-system')
        .evaluate((node) => node.open),
      await page.evaluate(() => [
        document.activeElement.localName,
        document
          .querySelector('tr.outline-brand')
          ?.getAttribute('data-platform-page'),
      ]),
    ];
  };
  observed.executor = await executor();
  await api(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        pages: [
          {
            id: '6b3f1d2e-0000-4000-8000-000000000001',
            name: 'Портфолио / кейсы',
            group: 'conversion',
            url: '',
          },
        ],
      },
      infra: [],
      channels: [],
    },
    0,
  );
  await visit();
  observed.executorPage = await executor();
  await page.waitForTimeout(4200);
  observed.executorCalm = await page.locator('tr.outline-brand').count();

  observed.bodies = bodies;
  observed.writes = writes;
  await context.close();
  return { errors, observed: plain(observed) };
}

try {
  await register(browser, account);
  const [{ errors, observed: react }, { errors: rustErrors, observed: rust }] =
    await Promise.all([journey(origins.react), journey(origins.rust)]);
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.blank[1], 0);
  assert.equal(react.fraction[1], 0);
  assert.equal(react.periodSaved, '2');
  assert.equal(react.added[2][0], 'summary');
  assert.equal(react.serviceCleared[1], '');
  assert.deepEqual(react.anchor.slice(0, 2), [true, true]);
  assert.equal(react.executor[1], true);
  assert.deepEqual(react.executorPage[2], ['input', 'Портфолио / кейсы']);
  assert.equal(react.executorCalm, 0);
  // React leaves the refused activity as an unhandled rejection.
  assert.deepEqual(errors, ['Данные изменены.']);
  assert.deepEqual(rustErrors, origins.rust === origins.react ? errors : []);
  assert.deepEqual(rust, react);
  console.log('G03Ac journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
