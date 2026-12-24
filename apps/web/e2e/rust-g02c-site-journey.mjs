// G02c behavior journey of the Gate 2 domain and legal blocks on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. Checks of a published
// site need the network: their answers are prepared, everything else is real.
// - the scope: unsaved chips, «Подтвердить», later changes saved at once, the
//   last chip, a refused change that stays shown;
// - marks of every kind, held and refused, the test lead behind other steps;
// - the page check with its error, a manual confirmation, the shared state of
//   the guides and details;
// - the site check: held, refused, its history remembered after a reload;
// - «Сверка страницы»: read when opened, checked, its links to Gate 1, opened
//   by the address hash.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  checkedDomain,
  checkedPages,
  comparison,
  openService,
} from './rust-g02-fixture.mjs';

const account = {
  email: `g02c-journey-${randomUUID()}@example.com`,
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
  const reads = [];
  let sidebar = 0;
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    const [, path] = pathname.split('/traffic-readiness/');
    if (pathname === '/api' + root + '/sidebar') sidebar += 1;
    if (!path) return;
    if (request.method() === 'GET') reads.push(path);
    else bodies.push([request.method(), path, request.postDataJSON()]);
  });
  const traffic = '**/api' + root + '/traffic-readiness';
  const gate = root + '/gates/traffic-readiness';
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + gate + hash);
    await page.locator('#g2-group-company-site').waitFor({ timeout: 60000 });
    await quiet();
  };
  const button = (scope, name, at = 0) =>
    scope.getByRole('button', { name, exact: true }).nth(at);
  const summary = (scope, text, at = 0) =>
    scope.locator('summary').filter({ hasText: text }).nth(at);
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
  const openCount = (scope) =>
    scope.evaluate((node) => node.querySelectorAll('details[open]').length);
  const refuse = (url) =>
    page.route(
      url,
      (route) =>
        route.fulfill({
          status: 409,
          json: { error: { code: 'conflict', message: 'Данные изменены.' } },
        }),
      { times: 1 },
    );
  /** The prepared answer of a check, held until the returned function runs. */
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
  const legal = await openService(page, 'company-safety');
  observed.start = [await text(legal), await controls(legal)];

  // The scope. Until «Подтвердить» a chip saves nothing.
  const chip = (name) => legal.getByLabel(name, { exact: true });
  await chip('Европейский союз').click();
  await chip('Россия').click();
  await quiet();
  observed.unsaved = await controls(legal.locator('fieldset'));
  await chip('Европейский союз').click();
  observed.noChips = await controls(legal.locator('fieldset'));
  await chip('Грузия').click();
  await chip('Россия').click();
  let release = await answerNext(traffic + '/legal/scope');
  await button(legal, 'Подтвердить').click();
  await page.waitForFunction(
    () => document.querySelector('#g2-company-safety fieldset input').disabled,
  );
  observed.scopePending = await controls(legal);
  release();
  await quiet();
  observed.scope = [await text(legal), await controls(legal)];
  await chip('Другая юрисдикция').click();
  await quiet();
  observed.scopeAdded = await text(legal);
  await refuse(traffic + '/legal/scope');
  await chip('Грузия').click();
  await legal.getByRole('alert').waitFor();
  observed.scopeRefused = [
    await legal.getByRole('alert').innerText(),
    await controls(legal.locator('fieldset')),
  ];
  // Two more changes leave no chip: the last one is not saved.
  await chip('Другая юрисдикция').click();
  await quiet();
  await chip('Россия').click();
  await quiet();
  observed.scopeLast = [
    await text(legal.locator('section').first()),
    await controls(legal.locator('fieldset')),
  ];
  await chip('Россия').click();
  await quiet();

  // Marks: the button changes with the answer.
  const step = (id) => page.locator('#g2-company-safety-' + id);
  release = await answerNext(traffic + '/legal/steps/**');
  await button(step('legal_rkn'), 'Готово').click();
  await page.waitForFunction(
    () => document.querySelector('#g2-company-safety fieldset input').disabled,
  );
  observed.markPending = await controls(step('legal_rkn'));
  release();
  await quiet();
  observed.marked = [
    await text(step('legal_rkn')),
    await controls(step('legal_rkn')),
  ];
  // A saved change reads the sidebar progress again, a refused one does not.
  sidebar = 0;
  await button(step('legal_rkn'), 'Готово').click();
  await quiet();
  observed.unmarked = await text(step('legal_rkn'));
  observed.sidebar = [sidebar];
  await refuse(traffic + '/legal/steps/**');
  await button(step('consent'), 'Готово').click();
  await legal.getByRole('alert').waitFor();
  await quiet();
  observed.sidebar.push(sidebar);
  observed.markRefused = await controls(step('consent'));
  await button(step('consent'), 'Готово').click();
  await quiet();
  await button(step('policy'), 'Готово').click();
  await quiet();
  observed.policy = [await text(step('policy')), await text(step('consent'))];

  // The test lead waits for the first step that is not ready.
  await button(step('test'), 'Не работает').click();
  await quiet();
  observed.test = [await text(step('test')), await controls(step('test'))];
  await step('test')
    .getByRole('button', { name: /^Открыть шаг/ })
    .click();
  await page.waitForFunction(() => {
    const hint = document.querySelector('#g2-company-safety-legal_scope');
    const box = hint.getBoundingClientRect();
    return Math.abs(box.top + box.height / 2 - innerHeight / 2) < 2;
  });

  // One remembered state for the guides of all steps and one for the details.
  observed.opened = [await openCount(legal)];
  await summary(step('policy'), 'Как сделать').click();
  await page.waitForTimeout(100);
  observed.opened.push(await openCount(legal));
  await summary(step('legal_rkn'), 'Подробности').click();
  await page.waitForTimeout(100);
  observed.opened.push(await openCount(legal));
  observed.links = await legal.evaluate((node) =>
    [...node.querySelectorAll('a')].map((link) => [
      link.innerText,
      link.getAttribute('href').replace(/[0-9a-f-]{36}/, ':id'),
      link.target,
    ]),
  );

  // The page check: prepared pages, then an error, then all of them again.
  const readiness = await api(root + '/traffic-readiness');
  checkedPages(readiness.legal);
  await page.route(traffic, (route) => route.fulfill({ json: readiness }));
  await visit();
  observed.pages = [await text(legal), await controls(legal)];
  await refuse(traffic + '/legal/check');
  await button(legal, 'Повторить проверку').click();
  await legal.getByRole('alert').first().waitFor();
  observed.checkRefused = await text(step('legal_offer'));
  release = await answerNext(traffic + '/legal/check', {
    ...readiness,
    legal: { ...readiness.legal, done: 9 },
  });
  await button(legal, 'Повторить проверку').click();
  await button(legal, 'Проверяется…').first().waitFor();
  observed.checking = await controls(legal);
  release();
  await quiet();
  observed.checked = await text(legal.locator(':scope > summary'));
  // Manual confirmations: to confirm and to take back.
  for (const name of [
    'Сведения есть, подтвердить вручную',
    'Снять ручное подтверждение',
  ]) {
    const confirm = button(legal, name);
    if (await confirm.count()) {
      await refuse(traffic + '/legal/steps/**');
      await confirm.click();
      await quiet();
    }
  }

  // The site check.
  const domain = await openService(page, 'company-domain');
  await summary(domain, 'Детали проверки').click();
  observed.domain = await text(domain);
  await refuse(traffic + '/site-check');
  await button(domain, 'Проверить сайт').click();
  await domain.getByRole('alert').waitFor();
  observed.domainRefused = await text(domain);
  const next = { ...readiness, domain: checkedDomain(true) };
  release = await answerNext(traffic + '/site-check', next);
  await button(domain, 'Проверить сайт').click();
  await button(domain, 'Проверяем…').waitFor();
  observed.domainPending = await controls(domain);
  release();
  await quiet();
  await summary(domain, '20.12.2026').click();
  observed.domainChecked = await text(domain);
  observed.json = await domain.locator('pre').allTextContents();
  await page.unroute(traffic);
  await page.route(traffic, (route) => route.fulfill({ json: next }));
  await visit();
  observed.domainAgain = [await text(domain), await openCount(domain)];

  // «Сверка страницы» is read when it is opened.
  const CONTENT = traffic + '/page-content/catalog';
  observed.readsBefore = reads.filter((path) => path.startsWith('page-'));
  let shown = comparison(false);
  await page.route(CONTENT, (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({ json: shown })
      : route.fallback(),
  );
  const content = page.locator('#g2-company-content-comparison');
  await summary(content, 'Сверка страницы').click();
  await content.getByText('GURU: Каталог', { exact: true }).waitFor();
  observed.content = [await text(content), await controls(content)];
  await refuse(CONTENT);
  await button(content, 'Проверить сайт').click();
  await content.getByRole('alert').waitFor();
  observed.contentRefused = await text(content);
  shown = comparison(true);
  release = await answerNext(CONTENT, shown);
  await button(content, 'Проверить сайт').click();
  await button(content, 'Проверяем…').waitFor();
  observed.contentPending = await controls(content);
  release();
  await quiet();
  observed.contentChecked = await text(content);
  observed.reads = reads.filter((path) => path.startsWith('page-'));

  // Its links lead to Gate 1.
  observed.targets = [];
  const follow = async (link) => {
    await link.click();
    await page.waitForURL('**/gates/analytics*');
    observed.targets.push(new URL(page.url()).hash);
    await quiet();
  };
  await follow(content.locator('li button').first());
  shown = {
    ...comparison(false),
    fields: comparison(false).fields.map((field) => ({
      ...field,
      expected: null,
    })),
  };

  // The address hash opens the block and scrolls to it.
  await page.evaluate(() => localStorage.clear());
  await visit('#g2-company-content-comparison');
  await content.getByText('GURU: —', { exact: true }).first().waitFor();
  observed.hash = [
    await text(content),
    await controls(content),
    await domain.evaluate((node) => node.open),
  ];
  await follow(button(content, 'Открыть источник в Gate 1 →'));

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
  assert.equal(react.scopeRefused[0], 'Данные изменены.');
  assert(react.opened[1] > react.opened[0] + 1);
  assert.deepEqual(react.sidebar, [1, 1]);
  assert.deepEqual(react.readsBefore, []);
  assert.equal(react.json.length, 3);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G02c journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
