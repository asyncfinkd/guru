// G02d behavior journey of Gate 2 «Яндекс Вебмастер · Компания» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. Checks of a published
// site and the Webmaster API need the network: their answers are prepared, the
// marks are real.
// - marks: confirmed, taken back, observations, held and refused;
// - «Открыть 1.1 «…»» scrolls to the step and focuses it;
// - «Проверить Вебмастер» and «Проверить» of a step: each blocks both, their
//   errors, remembered disclosures and links;
// - «Проверить подключение» waits for the page to be read again;
// - the recrawl: selection, batches one after another, a refused batch, answers
//   against saved statuses, another account starts anew.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  checkedWebmaster,
  openService,
  recrawlPages,
  webmasterConnection,
} from './rust-g02-fixture.mjs';

const account = {
  email: `g02d-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 2',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await api(
    root + '/profile',
    'PUT',
    { website: 'https://atelier.example.com' },
    0,
  );
  const observed = {};
  const bodies = [];
  let reads = 0;
  let sidebar = 0;
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (pathname === '/api' + root + '/traffic-readiness') reads += 1;
    if (pathname === '/api' + root + '/sidebar') sidebar += 1;
    if (request.method() !== 'GET')
      bodies.push([
        request.method(),
        pathname.split(root)[1],
        request.postDataJSON(),
      ]);
  });
  const traffic = '**/api' + root + '/traffic-readiness';
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/traffic-readiness');
    await page.locator('#g2-group-company-site').waitFor({ timeout: 60000 });
    await quiet();
  };
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const summary = (scope, text) =>
    scope.locator('summary').filter({ hasText: text }).first();
  const text = (scope) => scope.innerText();
  /** Every button and checkbox with its state. */
  const controls = (scope) =>
    scope.evaluate((node) =>
      [...node.querySelectorAll('button, input')].map((control) => [
        control.innerText || control.closest('label')?.innerText,
        control.getAttribute('aria-pressed') ?? control.checked ?? null,
        control.disabled,
      ]),
    );
  const opened = (scope) =>
    scope.evaluate((node) =>
      [...node.querySelectorAll('details[open] > summary')].map(
        (summary) => summary.innerText,
      ),
    );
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
  /** The next answer, held until the returned function runs. */
  const answerNext = async (url, json) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      url,
      async (route) => {
        await held;
        if (json) await route.fulfill({ json });
        else await route.continue();
      },
      { times: 1 },
    );
    return release;
  };

  await visit();
  const block = await openService(page, 'company-webmaster');
  const step = (id) => page.locator('#g2-company-webmaster-' + id);
  observed.start = [await text(block), await opened(block)];

  // Marks of the manual steps.
  const steps = traffic + '/webmaster/steps/**';
  const confirm = 'Подтвердить успешную проверку в сервисе';
  await summary(step('s11'), 'Зафиксировать').click();
  let release = await answerNext(steps);
  await button(step('s11'), confirm).click();
  await page.waitForFunction(() =>
    [...document.querySelectorAll('#g2-company-webmaster-s12 button')].some(
      (node) => node.disabled,
    ),
  );
  observed.markPending = await controls(block);
  release();
  await quiet();
  observed.confirmed = [await text(block), await controls(step('s11'))];
  await button(step('s11'), 'Снять подтверждение').click();
  await quiet();
  observed.reset = [await text(step('s11')), await controls(step('s11'))];
  await button(step('s11'), 'Данных пока нет').click();
  await quiet();
  observed.review = [await text(step('s11')), await controls(step('s11'))];
  await refuse(steps);
  await button(step('s11'), 'В сервисе обнаружена ошибка').click();
  await block.getByRole('alert').waitFor();
  observed.refused = [
    await block.getByRole('alert').innerText(),
    await controls(step('s11')),
  ];
  await button(step('s11'), 'В сервисе обнаружена ошибка').click();
  await quiet();
  observed.failed = [
    await text(step('s11')),
    await block.getByRole('alert').count(),
  ];

  // The first step that is not ready, also when its section is closed.
  await summary(block, '1. ').click();
  await block.getByRole('button', { name: /^Открыть 1\.1/ }).click();
  observed.revealed = await step('s11').evaluate((node) => [
    node === document.activeElement,
    node.getAttribute('tabindex'),
    Math.round(node.getBoundingClientRect().top),
    node.closest('details').open,
  ]);

  // Both checks block each other.
  const next = await api(root + '/traffic-readiness');
  checkedWebmaster(next.webmaster);
  await summary(block, '2. ').click();
  await refuse(traffic + '/webmaster/pages');
  await button(step('s21'), 'Проверить').click();
  await block.getByRole('alert').waitFor();
  release = await answerNext(traffic + '/webmaster/pages', next);
  await button(step('s22'), 'Проверить').click();
  await button(step('s21'), 'Проверяется…').waitFor();
  observed.checking = [
    await controls(block),
    await block.getByRole('alert').count(),
  ];
  release();
  await quiet();
  observed.checked = await text(block);
  await refuse(traffic + '/webmaster/audit');
  await button(block, 'Проверить Вебмастер').click();
  await block.getByRole('alert').waitFor();
  observed.auditRefused = await block.getByRole('alert').innerText();
  release = await answerNext(traffic + '/webmaster/audit', next);
  await button(block, 'Проверить Вебмастер').click();
  await button(block, 'Проверяю…').waitFor();
  observed.auditing = await controls(block);
  release();
  await quiet();

  // Every disclosure of the steps, remembered after a reload; the details of
  // all steps share one state.
  await summary(step('s21'), 'Детали проверки').click();
  await summary(step('s21'), 'Диагностика Вебмастера').click();
  await summary(step('s21'), 'example.com/cart').click();
  await summary(step('s21'), 'Успешные результаты').click();
  observed.opened = [await opened(block), await text(step('s21'))];
  observed.details = [await text(step('s22')), await text(step('s34'))];
  observed.links = await block.evaluate((node) =>
    [...node.querySelectorAll('a')].map((link) => [
      link.innerText,
      link.getAttribute('href').replace(/[0-9a-f-]{36}/, ':id'),
      link.target,
    ]),
  );
  let shown = next;
  await page.route(traffic, (route) => route.fulfill({ json: shown }));
  await visit();
  observed.remembered = await opened(block);

  // The first read of the page after its load keeps the selection and answers.
  await summary(block, '3. ').click();
  const pageList = step('s34').locator('section');
  await pageList.getByLabel('Каталог', { exact: true }).click();
  await refuse(traffic + '/webmaster/recrawl');
  await button(pageList, 'Отправить на переобход').click();
  await pageList.locator('li').getByRole('status').first().waitFor();
  await quiet();
  await page.waitForTimeout(300);
  observed.keptAfterRead = [await text(pageList), await controls(pageList)];
  await visit();
  await summary(block, '3. ').click();

  // «Проверить подключение»: the button waits for the page to be read again.
  const connection = '**/api' + root + '/yandex/webmaster/check';
  reads = 0;
  sidebar = 0;
  await refuse(connection);
  await button(block, 'Проверить подключение').click();
  await block.getByRole('alert').waitFor();
  await quiet();
  observed.connectionRefused = [
    await block.getByRole('alert').innerText(),
    reads,
    sidebar,
  ];
  await page.route(connection, (route) =>
    route.fulfill({ json: webmasterConnection() }),
  );
  release = await answerNext(traffic, next);
  await button(block, 'Проверить подключение').click();
  await page.waitForTimeout(400);
  observed.connectionPending = [
    await button(block, 'Проверить подключение').isDisabled(),
    await block.getByText('Проверка подключения:').count(),
    await block.getByRole('alert').count(),
  ];
  release();
  await block.getByText('Проверка подключения:').waitFor();
  await quiet();
  observed.connection = [
    await text(block.locator('section').first()),
    await button(block, 'Проверить подключение').isDisabled(),
    reads,
    sidebar,
  ];

  // The recrawl.
  await summary(block, '3. ').click();
  const list = step('s34').locator('section');
  const all = list.getByLabel('Выбрать все страницы', { exact: true });
  observed.list = [await text(list), await controls(list)];
  await list.getByLabel('Каталог', { exact: true }).click();
  await list.getByLabel('Блог', { exact: true }).click();
  observed.some = await controls(list);
  await list.getByLabel('Блог', { exact: true }).click();
  await all.click();
  observed.all = await controls(list);
  await all.click();
  observed.none = await controls(list);
  await all.click();
  const recrawl = traffic + '/webmaster/recrawl';
  const answered = [];
  await page.route(recrawl, async (route) => {
    const { action, urls } = route.request().postDataJSON();
    answered.push(1);
    const at = answered.length;
    observed['batch' + at] = await text(list);
    if (at === 2) {
      await route.fulfill({
        status: 422,
        json: {
          error: {
            code: 'validation_failed',
            message: 'recrawl_page_blocked',
          },
        },
      });
      return;
    }
    await route.fulfill({
      json: {
        results: urls.map((url, i) => ({
          url: at === 1 && i === 2 ? url + '-moved' : url,
          reused: i === 0,
          error: i === 1 ? 'recrawl_quota_exceeded' : null,
          task:
            i === 1
              ? null
              : {
                  status: action === 'send' ? 'queued' : 'done',
                  task_id: '00000000-0000-4000-8000-00000000001' + i,
                },
        })),
      },
    });
  });
  sidebar = 0;
  release = await answerNext(traffic, next);
  await button(list, 'Отправить на переобход').click();
  while (answered.length < 2) await page.waitForTimeout(50);
  await page.waitForTimeout(400);
  // The batches are done, the page is being read.
  observed.recrawling = [
    await text(list),
    await controls(list),
    await list.getAttribute('aria-busy'),
  ];
  release();
  await list.getByRole('button', { name: 'Обновить статусы' }).waitFor();
  await quiet();
  await page.waitForFunction(
    () =>
      document
        .querySelector('#g2-company-webmaster-s34 section')
        .getAttribute('aria-busy') === 'false',
  );
  observed.recrawled = [await text(list), await controls(list), sidebar];
  await button(list, 'Обновить статусы переобхода').click();
  await quiet();
  await page.waitForTimeout(300);
  observed.refreshed = [await text(list), await controls(list)];

  // Another site starts the selection and its answers anew.
  const moved = structuredClone(next);
  moved.webmaster.connection.resource.id = 'https:other.example.com:443';
  moved.webmaster.recrawl.pages = recrawlPages().slice(1);
  shown = moved;
  await button(block, 'Проверить подключение').click();
  await quiet();
  await page.waitForTimeout(300);
  observed.moved = [await text(list), await controls(list)];

  // A block that is not needed is not shown.
  shown = structuredClone(next);
  shown.webmaster.status = 'not_needed';
  await visit();
  observed.notNeeded = await block.count();

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await context.close();
  return observed;
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.refused[0], 'Данные изменены.');
  assert.deepEqual(react.revealed.slice(0, 2), [true, '-1']);
  assert.deepEqual(react.connectionPending, [true, 0, 0]);
  assert.equal(react.recrawling[2], 'true');
  assert.equal(react.notNeeded, 0);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G02d journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
