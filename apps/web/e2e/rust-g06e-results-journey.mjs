// G06e behavior journey of «Динамика результатов» and «План, прогноз и факт» on
// the React reference and the Rust candidate against one isolated local API.
// The results and the answers to a linked change are put into the server's
// answers: they need imported reports, an approved plan and a stored forecast.
// The observed requests, bodies, texts, links and places must be identical.
// - both sections empty and filled, for the company and a product;
// - every link, and what the forecast and a linked change open;
// - linking a change: held, refused and saved, with the report read again.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { CHANGE, routeResults, seedReport } from './rust-g06-fixture.mjs';

const account = {
  email: `g06e-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка результатов',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const { first, second } = await seedReport(api, root);
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(origin, '')
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, ''),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (/forecast-changes/.test(path)) bodies.push(request.postDataJSON());
    else if (request.method() === 'GET' && /report(\?|$)/.test(path))
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const section = (name, scope = 'company') =>
    page.locator(`#report-${scope}-${name}`);
  const texts = async (scope) => [
    await section('dynamics', scope).innerText(),
    await section('comparison', scope).innerText(),
  ];
  const details = (scope) =>
    page
      .locator(`#report-${scope}-dynamics, #report-${scope}-comparison`)
      .evaluateAll((sections) =>
        sections.map((section) => [
          [...section.querySelectorAll('a')].map((link) => [
            link.innerText,
            link.getAttribute('href'),
            link.title,
          ]),
          [...section.querySelectorAll('[title]')].map((node) => node.title),
          [...section.querySelectorAll('option')].map((option) => [
            option.value,
            option.text,
          ]),
        ]),
      );
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/reports');
    await section('journal', 'product').waitFor({ timeout: 60000 });
    await quiet();
    for (const scope of ['company', 'product'])
      for (const name of ['dynamics', 'comparison']) {
        const block = section(name, scope);
        if (!(await block.evaluate((node) => node.open)))
          await block
            .locator('summary')
            .first()
            .click({ position: { x: 5, y: 5 } });
      }
  };

  await visit();
  observed.empty = [await texts('company'), await details('company'), read()];

  const results = { linked: false };
  await routeResults(page, results);
  await visit();
  for (const scope of ['company', 'product'])
    observed[scope] = [await texts(scope), await details(scope)];
  read();

  // Linking a change.
  const comparison = section('comparison', 'product');
  const select = comparison.getByRole('combobox');
  const save = comparison.getByRole('button', { name: 'Сохранить' });
  const linking = async () => [
    await select.inputValue(),
    await save.isDisabled(),
    await comparison.locator('.text-status-problem').allInnerTexts(),
  ];
  observed.unpicked = await linking();
  const answers = [];
  await page.route('**/report/forecast-changes', async (route) => {
    const answer = await new Promise((done) => answers.push(done));
    return route.fulfill(answer);
  });
  const answer = async (reply) => {
    while (!answers.length) await page.waitForTimeout(20);
    answers.shift()(reply);
    await quiet();
  };
  await select.selectOption(CHANGE);
  await save.click();
  await page.waitForTimeout(200);
  observed.held = await linking();
  await answer({
    status: 409,
    json: { error: { code: 'conflict', message: 'Прогноз уже изменён.' } },
  });
  observed.refused = [await linking(), read()];
  await save.click();
  results.linked = true;
  await answer({ status: 204 });
  observed.linked = [await linking(), await texts('product'), read()];

  // What the buttons open.
  observed.opened = [];
  for (const [scope, name] of [
    ['company', 'Прогноз зафиксирован'],
    ['company', 'Поднять ставку'],
    ['product', 'Прогноз зафиксирован'],
    ['product', 'Поднять ставку'],
  ]) {
    await visit();
    await section('comparison', scope)
      .getByRole('button', { name })
      .first()
      .click();
    await page.waitForURL(/gates\/(forecasting|evaluation)/);
    await quiet();
    observed.opened.push([scope, name, page.url()]);
  }

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await context.close();
  return plain(observed);
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.held[1], true);
  assert.deepEqual(react.refused[0][2], ['Прогноз уже изменён.']);
  assert.equal(react.linked[0][0], '');
  assert.equal(react.linked[2].length, 2);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log(
    `G06e journey: ${Object.keys(react).length} observations and ${react.writes.length} writes are identical.`,
  );
} finally {
  await browser.close();
}
