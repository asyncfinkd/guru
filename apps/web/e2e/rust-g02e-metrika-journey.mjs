// G02e behavior journey of Gate 2 «Яндекс Метрика · Компания» and «Проверка
// рекламной страницы · Компания» on the React reference and the Rust candidate
// against one isolated local API. The observed requests, bodies, statuses and
// values must be identical. Metrika and Direct need the network: their answers
// are prepared, the values of the steps are saved for real.
// - values: the counter on blur, unchanged, held and refused, a field removed
//   while focused, the selects; confirmations of an old value;
// - the control view: started, checked, refused, read again for a new counter;
// - the primary goal: the list is read on request, choice, checks, reset;
// - page goals: rows, one preview after another, creation, tests, errors;
// - company pages: the address, the choice, checks, Direct read on request.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  companyPages,
  controlView,
  directTracking,
  failedUrl,
  metrikaGoals,
  openService,
  pageGoal,
  pageGoals,
  primaryGoal,
  testedPageGoals,
} from './rust-g02-fixture.mjs';

const account = {
  email: `g02e-journey-${randomUUID()}@example.com`,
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
  /** The API reads no goal state and `null` alike: React omits it, Rust does not. */
  const body = (path, request) => {
    const json = request.postDataJSON();
    return path.endsWith('/primary-goal') ? { state: null, ...json } : json;
  };
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    const path = pathname.split(root)[1];
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, body(path, request)]);
    else if (/metrika|company-direct|sidebar|readiness$|passport/.test(path))
      reads.push(path.split('/').slice(-2).join('/'));
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const traffic = '**/api' + root + '/traffic-readiness';
  // Prepared answers of the providers; the journey changes them on the way.
  const answers = {
    '/metrika/control-view': controlView('idle'),
    '/metrika/goals': metrikaGoals(),
    '/metrika/page-goals': pageGoals(),
    '/company-direct-pages': companyPages(),
  };
  for (const path of Object.keys(answers))
    await page.route(traffic + path, (route) =>
      route.request().method() === 'GET'
        ? route.fulfill({ json: answers[path] })
        : route.fallback(),
    );
  const conflict = {
    status: 409,
    json: { error: { code: 'conflict', message: 'Данные изменены.' } },
  };
  /** The next write to `url`, held until the returned function runs. */
  const answerNext = async (url, answer) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    const handler = async (route) => {
      if (route.request().method() === 'GET') return route.fallback();
      await page.unroute(url, handler);
      await held;
      return answer ? route.fulfill(answer) : route.continue();
    };
    await page.route(url, handler);
    return release;
  };
  const refuse = async (url) => (await answerNext(url, conflict))();
  const reply = async (url, json) => (await answerNext(url, { json }))();
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const text = (scope) => scope.innerText();
  const controls = (scope) =>
    scope.evaluate((node) =>
      [...node.querySelectorAll('button, input, select')].map((control) => [
        control.innerText || control.closest('label')?.innerText,
        control.getAttribute('aria-pressed') ?? control.value,
        control.disabled,
      ]),
    );
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/traffic-readiness' + hash);
    await page.locator('#g2-group-company-site').waitFor({ timeout: 60000 });
    await quiet();
  };

  await visit();
  const block = await openService(page, 'company-yandex-metrika');
  await quiet();
  const step = (id) => page.locator('#g2-company-yandex-metrika-' + id);
  observed.start = [await text(block), read()];

  // The counter is saved on blur, trimmed values that did not change are not.
  const metrika = traffic + '/metrika';
  const counter = step('s12').getByLabel('ID счётчика');
  await counter.fill('  ');
  await counter.blur();
  await quiet();
  observed.unchanged = [await counter.inputValue(), bodies.length];
  let release = await answerNext(metrika);
  await counter.fill(' 104200300 ');
  await counter.blur();
  await page.waitForTimeout(300);
  observed.held = [await counter.inputValue(), await counter.isDisabled()];
  release();
  await quiet();
  observed.counter = [await counter.inputValue(), read()];
  await refuse(metrika);
  await counter.fill('5');
  await counter.blur();
  await step('s12').locator('.text-status-problem').waitFor();
  observed.refused = [await counter.inputValue(), await text(step('s12'))];
  await counter.fill('счётчик');
  await counter.blur();
  await quiet();
  observed.invalid = [await counter.inputValue(), await text(step('s12'))];

  // Selects, and the confirmation of a value that changes afterwards.
  const webvisor = step('s23').getByLabel('Вебвизор');
  await webvisor.selectOption('yes');
  await quiet();
  await button(step('s23'), 'Подтвердить сверку').click();
  await quiet();
  observed.webvisor = [await text(step('s23')), read()];
  release = await answerNext(metrika);
  await webvisor.selectOption('no');
  await page.waitForTimeout(300);
  observed.selecting = [
    await webvisor.inputValue(),
    await webvisor.isDisabled(),
  ];
  release();
  await quiet();
  observed.changed = [await webvisor.inputValue(), await text(step('s23'))];
  await step('s22').getByLabel('Автоматические цели').selectOption('yes');
  await quiet();
  const filter = step('s24').getByLabel('Фактический режим в Метрике');
  await filter.selectOption('cookie');
  await quiet();
  await filter.selectOption('');
  await quiet();
  observed.selects = [await controls(step('s22')), await controls(step('s24'))];
  await button(step('s14'), 'Подтвердить сверку').click();
  await quiet();
  observed.check = await text(step('s14'));

  // The control view.
  const control = metrika + '/control-view';
  read();
  release = await answerNext(control, { json: controlView('waiting') });
  await button(step('s14'), 'Создать контрольную ссылку').click();
  await page.waitForTimeout(300);
  observed.starting = await controls(step('s14'));
  answers['/metrika/control-view'] = controlView('waiting');
  release();
  await quiet();
  observed.waiting = [await text(step('s14')), read()];
  await refuse(control);
  await button(step('s14'), 'Проверить получение просмотра').click();
  await quiet();
  await page.waitForTimeout(300);
  observed.controlRefused = [await text(step('s14')), read()];
  await reply(control, controlView('confirmed'));
  await button(step('s14'), 'Проверить получение просмотра').click();
  await quiet();
  observed.confirmed = [await text(step('s14')), read()];
  await counter.fill('77');
  await counter.blur();
  await quiet();
  observed.otherCounter = [await text(step('s14')), read()];
  await counter.fill('104200300');
  await counter.blur();
  await quiet();
  read();

  // The primary goal.
  const goal = block
    .locator('div')
    .filter({ has: page.locator(':scope > h5', { hasText: 'Главная цель' }) });
  const saved = async (primary_goal) => {
    const next = await api(root + '/traffic-readiness');
    next.metrika.primary_goal = primary_goal;
    return next;
  };
  const primary = metrika + '/primary-goal';
  observed.goalNone = [await text(goal), await controls(goal)];
  await button(goal, 'Выбрать цель из Метрики').click();
  await quiet();
  const list = goal.getByLabel('Цель счётчика 104200300');
  observed.goalList = [await text(goal), await controls(goal), read()];
  await refuse(primary);
  await list.selectOption('3001');
  await goal.getByRole('alert').waitFor();
  observed.goalRefused = [await text(goal), await list.inputValue(), read()];
  release = await answerNext(primary, { json: await saved(primaryGoal()) });
  await list.selectOption('3001');
  await page.waitForTimeout(300);
  observed.goalSaving = await controls(goal);
  release();
  await quiet();
  observed.goalChosen = [await text(goal), await controls(goal), read()];
  await reply(primary, await saved(primaryGoal('works')));
  await button(goal, 'Работает').click();
  await quiet();
  observed.goalWorks = [await text(goal), await controls(goal)];
  await reply(primary, await saved(primaryGoal('works', { counter: '7' })));
  await button(goal, 'Не работает').click();
  await quiet();
  observed.goalOther = [await text(goal), await controls(goal)];
  await reply(primary, await saved(null));
  await button(goal, 'Сбросить цель').click();
  await quiet();
  observed.goalReset = [await text(goal), await controls(goal), read()];

  // Page goals.
  const goals = step('s332');
  const drafts = goals.locator('form').first();
  const pageAction = metrika + '/page-goals';
  await button(drafts, 'Проверить и предварительно показать').click();
  observed.required = await drafts.evaluate((node) => node.checkValidity());
  await button(drafts, 'Добавить цель').click();
  await button(drafts, 'Добавить цель').click();
  await drafts.getByLabel('Название цели').nth(0).fill('Каталог');
  await drafts.getByLabel('Точный путь страницы').nth(0).fill('/catalog');
  await drafts.getByLabel('Название цели').nth(1).fill('Лишняя');
  await drafts.getByLabel('Название цели').nth(2).fill('Корзина');
  await drafts.getByLabel('Точный путь страницы').nth(2).fill('/cart');
  await button(drafts, 'Удалить строку').waitFor();
  await drafts.getByRole('button', { name: 'Удалить строку' }).nth(1).click();
  observed.rows = await controls(drafts);
  // One row after another; the answer names the row it belongs to.
  let running = 0;
  let most = 0;
  let failing = false;
  const actions = async (route) => {
    if (route.request().method() === 'GET') return route.fallback();
    const body = route.request().postDataJSON();
    most = Math.max(most, ++running);
    await page.waitForTimeout(150);
    running -= 1;
    if (failing) return route.fulfill(conflict);
    const path = body.draft?.path ?? '/catalog';
    return route.fulfill({
      json: pageGoal(path, {
        draft: body.draft ?? { name: 'Каталог', path },
        ...(path === '/cart' && { status: 'error', error: 'goal_conflict' }),
      }),
    });
  };
  await page.route(pageAction, actions);
  await button(drafts, 'Проверить и предварительно показать').click();
  await goals.getByText('Подтвердите операции').waitFor();
  await quiet();
  observed.preview = [await text(goals), most, read()];
  await drafts.getByLabel('Название цели').nth(0).fill('Каталог сайта');
  observed.dropped = await goals.getByText('Подтвердите операции').count();
  await button(drafts, 'Проверить и предварительно показать').click();
  await goals.getByText('Подтвердите операции').waitFor();
  answers['/metrika/page-goals'] = pageGoals(testedPageGoals());
  await button(goals, 'Подтвердить создание / использование').click();
  await goals.getByText('Каталог сайта · 3002').waitFor();
  await quiet();
  observed.created = [await text(goals), await controls(goals), read()];
  await button(goals, 'Положительная проверка').click();
  await page.waitForTimeout(50);
  observed.testing = await controls(goals);
  await quiet();
  await page.waitForTimeout(300);
  await goals.getByLabel('Путь другой страницы').fill('/about');
  await button(goals, 'Отрицательная проверка').click();
  await quiet();
  await page.waitForTimeout(300);
  await button(goals, 'Проверить данные Метрики').click();
  await quiet();
  await page.waitForTimeout(300);
  observed.tested = [await controls(goals), read()];
  failing = true;
  await button(goals, 'Проверить данные Метрики').click();
  await goals.getByText('Данные изменены.').waitFor();
  await quiet();
  observed.testRefused = [await text(goals), read()];
  await button(goals, 'Обновить список').click();
  await quiet();
  observed.refreshed = read();

  // A field that is removed while it has the focus saves nothing.
  const before = bodies.length;
  await counter.fill('12');
  // No pointer: it would take the focus, and the field would save.
  await page
    .getByRole('link', { name: 'Паспорт проекта' })
    .first()
    .dispatchEvent('click');
  await page.waitForURL(/passport/);
  await quiet();
  observed.left = bodies.length - before;

  // Company pages: the address opens the block and names the page.
  const hash = '#g2-company-page-traffic/';
  await visit(hash + encodeURIComponent('каталог/1'));
  const pages = page.locator('#g2-company-page-traffic');
  await pages.scrollIntoViewIfNeeded();
  await quiet();
  observed.address = [
    await pages.evaluate((node) => node.open),
    await page.locator('#g2-group-yandex').evaluate((node) => node.open),
  ];
  if (!observed.address[0]) await pages.locator(':scope > summary').click();
  await pages.getByLabel('Страница компании').waitFor();
  await quiet();
  read();
  observed.named = [await text(pages), await controls(pages)];
  await pages.getByLabel('Страница компании').selectOption('home');
  observed.picked = [await text(pages), await controls(pages), read()];
  await visit(hash + '%E0%A4%A');
  if (!(await pages.evaluate((node) => node.open)))
    await pages.locator(':scope > summary').click();
  await pages.getByLabel('Страница компании').waitFor();
  await quiet();
  observed.malformed = await pages.getByLabel('Страница компании').inputValue();
  read();
  const check = traffic + '/company-direct-pages';
  release = await answerNext(check, {
    json: companyPages({ url_check: failedUrl(), action_evidence: null }),
  });
  await button(pages, 'Повторить проверку URL с UTM').click();
  await page.waitForTimeout(300);
  observed.urlChecking = await controls(pages);
  release();
  await quiet();
  observed.urlChecked = [await text(pages), read()];
  release = await answerNext(check, { json: companyPages() });
  await button(pages, 'Подтвердить ручную сверку').click();
  await page.waitForTimeout(300);
  observed.confirming = await controls(pages);
  release();
  await quiet();
  await refuse(check);
  await button(pages, 'Снять подтверждение').click();
  await pages.getByRole('alert').waitFor();
  await quiet();
  observed.pageRefused = [await text(pages), read()];

  // Direct is read by the button only, and again by each click.
  let tracked = 0;
  const queries = [];
  await page.route(check + '/tracking*', async (route) => {
    tracked += 1;
    queries.push(new URL(route.request().url()).search);
    await page.waitForTimeout(300);
    if (tracked === 2) return route.fulfill(conflict);
    if (tracked === 3) return route.abort();
    return route.fulfill({ json: directTracking() });
  });
  const compare = button(pages, 'Сверить счётчик и цель кампании');
  observed.untracked = tracked;
  await compare.click();
  await button(pages, 'Сверяем настройки…').waitFor();
  observed.tracking = await controls(pages);
  await compare.waitFor();
  observed.tracked = await text(pages);
  await compare.click();
  await button(pages, 'Сверяем настройки…').waitFor();
  observed.trackingAgain = await text(pages);
  await compare.waitFor();
  observed.trackingRefused = await text(pages);
  await compare.click();
  await button(pages, 'Сверяем настройки…').waitFor();
  await compare.waitFor();
  observed.trackingLost = await text(pages);
  await compare.click();
  await button(pages, 'Сверяем настройки…').waitFor();
  await compare.waitFor();
  await pages.getByLabel('Страница компании').selectOption('каталог/1');
  await page.waitForTimeout(300);
  observed.trackingOther = [await text(pages), tracked];
  await pages.getByLabel('Страница компании').selectOption('home');
  await page.waitForTimeout(300);
  observed.trackingBack = [await text(pages), tracked, queries];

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
  assert.equal(react.unchanged[1], 0);
  assert.deepEqual(react.held, ['', true]);
  assert.equal(react.required, false);
  assert.deepEqual([react.preview[1], react.dropped], [1, 0]);
  assert.equal(react.left, 0);
  assert.equal(react.malformed, 'home');
  assert.equal(react.untracked, 0);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G02e journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
