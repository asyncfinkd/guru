// G02a behavior journey of Gate 2 on the React reference and the Rust candidate
// against one isolated local API. The observed requests, bodies, statuses and
// values must be identical:
// - a plain step's checkbox and a numbered step's buttons: set, change, clear;
//   the mark changes only with the answer, and nothing can be marked meanwhile;
// - a failed mark, and the next one that removes its error;
// - guides: read once and only when opened, links to a step of another service,
//   to Gate 0 and to the passport, opened blocks remembered after a reload;
// - the next open step after a mark, links with a fragment, also to a block in a
//   group that is remembered as open, whose body mounts once;
// - a mark in flight while the gate is left.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { openService, UNPORTED } from './rust-g02-fixture.mjs';

const account = {
  email: `g02a-journey-${randomUUID()}@example.com`,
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
  const observed = {};
  const bodies = [];
  const guides = [];
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (pathname.includes('/traffic-readiness/guides/')) guides.push(pathname);
    if (request.method() === 'PUT' && pathname.includes('/traffic-readiness/'))
      bodies.push([pathname.split('/services/')[1], request.postDataJSON()]);
  });
  const gate = root + '/gates/traffic-readiness';
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + gate + hash);
    await page.locator('#g2-group-company-site').waitFor({ timeout: 60000 });
    await quiet();
  };
  const summary = (id) =>
    page.locator(`#g2-${id} > summary > span`).first().innerText();
  const pressed = (service) =>
    service.evaluate((node) =>
      [...node.querySelectorAll('li')].map((step) =>
        [...step.querySelectorAll('button[aria-pressed]')].map((button) => [
          button.innerText,
          button.getAttribute('aria-pressed'),
          button.disabled,
        ]),
      ),
    );
  const boxes = (service) =>
    service.evaluate((node) =>
      [...node.querySelectorAll('input')].map((box) => [
        box.checked,
        box.disabled,
      ]),
    );
  const opened = () =>
    page.evaluate(
      (unported) =>
        [...document.querySelectorAll('main details[open]')]
          .filter((node) => !node.closest(unported))
          .map((node) => node.id || node.closest('li')?.id || node.innerText),
      UNPORTED,
    );
  /** Hold the next mark until `release`. */
  const holdMark = async () => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      '**/traffic-readiness/services/**',
      async (route) => {
        await held;
        await route.continue();
      },
      { times: 1 },
    );
    return release;
  };

  await visit();
  observed.closed = await opened();

  // A plain list: the checkbox waits for the answer.
  const telegram = await openService(page, 'company-telegram-ads');
  let release = await holdMark();
  await telegram.getByRole('checkbox').first().click();
  await page.waitForFunction(
    () => document.querySelector('#g2-company-telegram-ads input').disabled,
  );
  observed.pendingBoxes = await boxes(telegram);
  release();
  await quiet();
  observed.markedBoxes = await boxes(telegram);
  observed.telegram = await summary('company-telegram-ads');
  observed.nextGuide = await opened();
  await telegram.getByRole('checkbox').first().click();
  await quiet();
  observed.clearedBoxes = await boxes(telegram);

  // Numbered steps: «Готово», the outcome and its refusal.
  const leads = await openService(page, 'company-leads');
  const button = (service, name, at = 0) =>
    service.getByRole('button', { name, exact: true }).nth(at);
  release = await holdMark();
  await button(leads, 'Готово').click();
  await page.waitForFunction(
    () =>
      document.querySelector('#g2-company-leads button[aria-pressed]').disabled,
  );
  observed.pendingButtons = await pressed(leads);
  release();
  await quiet();
  observed.marked = await pressed(leads);
  await button(leads, 'Не получена').click();
  await quiet();
  observed.outcome = await pressed(leads);
  await button(leads, 'Не получена').click();
  await quiet();
  observed.outcomeCleared = await pressed(leads);
  observed.leads = await summary('company-leads');

  // Direct: one step goes through every result.
  const direct = await openService(page, 'company-yandex-direct');
  observed.direct = [];
  for (const name of ['Требует проверки', 'Проблема', 'Готово', 'Готово']) {
    await button(direct, name).click();
    await quiet();
    observed.direct.push([
      await pressed(direct),
      await summary('company-yandex-direct'),
      await page.locator('#g2-group-yandex > summary').innerText(),
    ]);
  }

  // A failed mark; the next one removes the error.
  await page.route(
    '**/traffic-readiness/services/**',
    (route) =>
      route.fulfill({
        status: 409,
        json: { error: { code: 'conflict', message: 'Шаг изменён.' } },
      }),
    { times: 1 },
  );
  await button(direct, 'Готово').click();
  await direct.getByRole('alert').waitFor();
  observed.failed = [
    await direct.getByRole('alert').innerText(),
    await pressed(direct),
  ];
  await button(direct, 'Готово').click();
  await quiet();
  observed.retried = [
    await direct.getByRole('alert').count(),
    await pressed(direct),
  ];

  // Guides are read when opened, once.
  observed.guides = [...guides];
  const how = direct.getByText('Как сделать');
  for (let i = 0; i < 4; i++) {
    await how.first().click();
    await quiet();
  }
  observed.guidesAgain = [...guides];

  // Links of a written guide.
  const ga4 = await openService(page, 'company-ga4', { guides: true });
  observed.guideLinks = await ga4.evaluate((node) =>
    [...node.querySelectorAll('li details button, li details a')].map((e) => [
      e.innerText,
      e.getAttribute('href')?.replace(/[0-9a-f-]{36}/, ':id') ?? null,
    ]),
  );
  await ga4.evaluate((node) => {
    for (const details of node.querySelectorAll('li details'))
      details.open = false;
  });
  const [step] = await ga4
    .locator('li')
    .evaluateAll((all) => all.map((node) => node.id));
  await ga4.evaluate((node) => {
    node.querySelectorAll('li details')[1].open = true;
  });
  await button(ga4, 'Открыть шаг выбора аккаунта').click();
  await page.locator(`#${step} details[open]`).waitFor();
  // The link scrolls its step to the middle of the window.
  await page.waitForFunction((id) => {
    const box = document.getElementById(id).getBoundingClientRect();
    return Math.abs(box.top + box.height / 2 - innerHeight / 2) < 2;
  }, step);
  observed.stepLink = await opened();
  await visit();
  observed.remembered = await opened();

  // A fragment opens its block, in the Yandex group also one that is not mounted
  // yet. A block of another closed group stays closed.
  observed.fragments = [];
  for (const [hash, target] of [
    ['#g2-company-leads-receive', '#g2-company-leads-receive details[open]'],
    ['#g2-company-yandex-business', '#g2-company-yandex-business[open]'],
    ['#g2-company-google-ads', null],
  ]) {
    await page.evaluate(() => localStorage.clear());
    await visit(hash);
    if (target) await page.locator(target).waitFor();
    observed.fragments.push(await opened());
  }

  // The group is remembered as open: its body mounts once, and a fragment still
  // opens a block in it and scrolls there.
  await page.evaluate(() => localStorage.clear());
  await visit();
  await page.locator('#g2-group-yandex > summary').click();
  await page.locator('#g2-company-yandex-business').waitFor();
  await page.addInitScript(() => {
    window.blockMounts = 0;
    const id = '#g2-company-yandex-business';
    new MutationObserver((records) => {
      for (const node of records.flatMap((record) => [...record.addedNodes]))
        if (node.nodeType === 1 && (node.matches(id) || node.querySelector(id)))
          window.blockMounts += 1;
    }).observe(document, { childList: true, subtree: true });
  });
  observed.rememberedGroup = [];
  for (const hash of ['', '#g2-company-yandex-business']) {
    await visit(hash);
    await page.locator('#g2-company-yandex-business').waitFor();
    // Longer than the smooth scroll to the block.
    await page.waitForTimeout(2000);
    observed.rememberedGroup.push(
      await page.evaluate(() => {
        const block = document.getElementById('g2-company-yandex-business');
        const { top } = block.getBoundingClientRect();
        return {
          mounts: window.blockMounts,
          open: block.open,
          scrolled: scrollY > 0,
          visible: top >= 0 && top < innerHeight,
        };
      }),
    );
  }

  // To Gate 0 with a mark in flight: it is saved and nothing breaks.
  const again = await openService(page, 'company-leads', { guides: true });
  release = await holdMark();
  await button(again, 'Готово', 1).click();
  await again.getByText('Открыть поле CRM в Gate 0').first().click();
  await page.waitForURL('**/gates/starting-point');
  release();
  await quiet();
  const { services } = await api(root + '/traffic-readiness');
  observed.leftMark = services
    .find((service) => service.id === 'company-leads')
    .sections.flatMap((section) => section.steps.map((step) => step.result));
  await page.goBack();
  await page.locator('#g2-group-company-site').waitFor();
  await quiet();
  observed.back = await summary('company-leads');

  // The navigator's links to a company service and to one of its steps: they
  // open the group and the block and focus it, from another page too.
  observed.navigator = [];
  const id = root.split('/').pop();
  for (const [service, parent] of [
    ['company-ga4', 'google'],
    ['company-yandex-business', 'yandex'],
    ['company-leads', 'company-site'],
  ]) {
    await page.evaluate(
      ([id, step]) => {
        localStorage.clear();
        localStorage.setItem(
          `guru.navigator.v1:${id}`,
          JSON.stringify({
            view: 'company',
            form: { direction: null, goal: null, level: null, productId: null },
            active: null,
            viewed: {},
            quick: { company: step },
            quickProductId: null,
          }),
        );
      },
      [id, `traffic-readiness:${service}`],
    );
    await page.goto(origin + root + '/gates/unknown');
    const aside = page.locator('aside');
    const inside = (selector) =>
      page.waitForFunction(
        (selector) => document.activeElement?.closest(selector) != null,
        selector,
      );
    await aside.locator('button.text-sm.font-semibold').click();
    await page.waitForURL('**' + gate);
    await inside(`#g2-${service}`);
    await page
      .locator(`#g2-group-${parent}[open] #g2-${service}[open]`)
      .waitFor();
    await quiet();
    const whole = await opened();
    const missing = aside.locator('details', { hasText: 'Не хватает:' });
    if (!(await missing.evaluate((node) => node.open)))
      await missing.locator(':scope > summary').click();
    await missing.locator('li button').last().click();
    await inside(`#g2-${service} li, #g2-${service}`);
    await page.waitForTimeout(400);
    observed.navigator.push([
      whole,
      await opened(),
      await page.evaluate(
        () =>
          document.activeElement.id ||
          document.activeElement.closest('[id]')?.id,
      ),
    ]);
  }

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await quiet();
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
  assert.deepEqual(react.pendingBoxes[0], [false, true]);
  assert.equal(react.markedBoxes[0][0], true);
  assert.equal(react.failed[0], 'Шаг изменён.');
  assert.equal(react.retried[0], 0);
  assert.deepEqual(
    react.rememberedGroup.map(({ mounts, open }) => [mounts, open]),
    [
      [1, false],
      [1, true],
    ],
  );
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G02a journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
