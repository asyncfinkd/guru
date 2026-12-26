// G03Bd behavior journey of the steps «Запуск» and «Утверждённый план» of
// «Яндекс Директ / Поиск · Продукт/Услуга» on the React reference and the Rust
// candidate against one isolated local API. The observed requests, bodies,
// statuses and values must be identical. Direct, the Metrika goal and the
// approved version are answered here; everything else is saved by the API.
// - the checklist of the campaign, a group and its ads; held and refused checks;
// - the UTM template with the final address, the copy buttons;
// - the links to ads of Direct: read, refused, saved, compared;
// - the period, the context and the approval of the plan with its conflict;
// - the campaign of Gate 4, the links to other pages, what is remembered.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  adLinks,
  approvedSearch,
  control,
  launchStatus,
  ownClipboard,
  seedPhrases,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03bd-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка запуска',
};
const browser = await chromium.launch();

/** A campaign of the registry that the approved version can be tied to. */
const comparisons = (linked) =>
  [
    ['0198f000-0000-7000-8000-0000000000e1', 'Платья · Поиск', '701'],
    ['0198f000-0000-7000-8000-0000000000e2', '', '702'],
  ].map(([campaign_id, campaign_name, external_id]) => ({
    campaign_id,
    campaign_name,
    external_id,
    account_id: 'atelier-direct',
    currency: 'RUB',
    landing_url: 'https://atelier.example.com/wedding',
    linked_version_id: linked === campaign_id ? VERSION : null,
    metrics: [],
    page_key: null,
    period_start: '2027-01-04',
    period_end: '2027-02-02',
    product_id: null,
    versions: [],
  }));
const VERSION = '0198f000-0000-7000-8000-0000000000b1';

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await ownClipboard(context);
  await page.addInitScript((unported) => {
    document.addEventListener('DOMContentLoaded', () => {
      const style = document.createElement('style');
      style.textContent = `${unported} { display: none !important; }`;
      document.head.append(style);
    });
  }, UNPORTED);
  const { first, second } = await seedProducts(api, root);
  await seedPhrases(api, root, first);
  const own = `${root}/products/${first}/implementation`;
  const search = own + '/search';
  const seeded = await api(search + '/groups', 'POST', { jtbd: 'primary' });
  await api(search + '/groups', 'POST', { jtbd: 'primary' });
  const id = seeded.search.jtbd[0].groups[0].id;
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  /** The API reads no plan key and `null` alike: React omits it, Rust does not. */
  const body = (path, request) => {
    const json = request.postDataJSON();
    return path.endsWith('/plan-links') ? { plan_key: null, ...json } : json;
  };
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, body(path, request)]);
    else if (
      /paid-tools|direct-|visualization|sidebar|approved-comp|business/.test(
        path,
      )
    )
      reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const block = page.locator('#g4-product-paid-tools');
  const card = page.locator('#g4-product-direct-search');
  const steps = card.locator('section', {
    has: page.locator(':scope > button[aria-expanded]'),
  });
  const launch = steps.nth(1);
  const plan = steps.nth(2);
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const press = async (scope, name) => {
    await button(scope, name).click();
    await quiet();
  };
  const look = async (scope) => [
    await scope.innerText(),
    await scope.evaluate((node) =>
      [...node.querySelectorAll('button, input, select, textarea, a')].map(
        (control) => [
          control.matches('select')
            ? [...control.options].map((option) => [
                option.text,
                option.disabled,
              ])
            : [control.innerText, control.placeholder, control.maxLength],
          control.type === 'checkbox' ? control.checked : control.value,
          control.disabled,
          control.readOnly,
          control.getAttribute('aria-label'),
          control.getAttribute('aria-expanded'),
          control.getAttribute('href'),
        ],
      ),
    ),
  ];
  const show = async () => {
    const plans = page.locator('#g4-product-plan');
    await plans
      .locator('[data-plan-direction]')
      .first()
      .waitFor({ state: 'attached', timeout: 60000 });
    for (const part of [plans, block, card]) {
      await part.waitFor();
      if (!(await part.evaluate((node) => node.open)))
        await part.locator(':scope > summary').click();
    }
    await quiet();
  };
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    await show();
  };
  const save = async (field, value) => {
    await field.fill(value);
    await field.press('Tab');
    await quiet();
  };
  const refuse = (code, message, status = 422) => ({
    status,
    json: { error: { code, message } },
  });
  /** Holds the next write of `path` until released, or answers it. */
  const nextWrite = async (path, answer) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      `**/api${search}/${path}`,
      async (route) => {
        await held;
        if (answer) await route.fulfill(answer);
        else await route.continue();
      },
      { times: 1 },
    );
    return release;
  };

  // Without a page, a goal and a fixed group.
  await visit();
  read();
  observed.closed = await look(card);
  await launch.locator(':scope > button').click();
  await quiet();
  observed.launch = [await look(launch), read()];
  await plan.locator(':scope > button').click();
  await quiet();
  observed.plan = [await look(plan), read()];

  // Checks: a click waits for the answer, a refused one is not ticked.
  const box = (scope, at) => scope.getByRole('checkbox').nth(at);
  const release = await nextWrite('checks');
  await box(launch, 0).click();
  await page.waitForTimeout(300);
  observed.heldCheck = [
    await box(launch, 0).isChecked(),
    await look(plan),
    await card.innerText(),
  ];
  release();
  await quiet();
  observed.checked = [await look(launch), read()];
  (await nextWrite('checks', refuse('validation', 'Проверьте пункт.')))();
  await box(launch, 3).click();
  await quiet();
  observed.refusedCheck = [
    await box(launch, 3).isChecked(),
    await card.innerText(),
  ];
  await box(launch, 3).click();
  await quiet();
  await box(launch, 0).click();
  await quiet();
  observed.unchecked = await look(launch);

  // The UTM template and the copy buttons.
  const copied = async (at) => {
    await launch
      .getByRole('button', { name: 'Копировать', exact: true })
      .nth(at)
      .click();
    await page.waitForTimeout(100);
    return page.evaluate(() => navigator.clipboard.readText());
  };
  observed.copied = [await copied(0), await copied(1)];
  const utm = launch.locator('textarea');
  await save(utm, 'utm_source=yandex&utm_campaign={campaign_id}');
  observed.utm = [await look(launch), await copied(1), read()];
  await save(utm, '   ');
  observed.blankUtm = await look(launch);
  await save(utm, 'utm_source=yandex');

  // A group that is still edited, then a fixed one with its ads.
  const groups = launch.locator('details', {
    has: page.locator(':scope > summary', { hasText: /^Уровень группы/ }),
  });
  await groups.first().locator(':scope > summary').click();
  observed.editing = await look(groups.first());
  for (const edit of [
    { op: 'minus', value: 'прокат\nбу' },
    { op: 'ad_add' },
    { op: 'ad', index: 0, field: 'title', value: 'Платье к вашей дате' },
    { op: 'ad', index: 0, field: 'extra_title', value: 'Две примерки' },
    { op: 'ad', index: 0, field: 'text', value: 'Сошьём за три недели' },
    { op: 'ad', index: 1, field: 'title', value: 'Свадебное ателье' },
    { op: 'ad', index: 1, field: 'text', value: 'Подгоним по фигуре' },
    ...['Ручная работа', 'На заказ', 'Примерка', 'Подгонка'].map(
      (value, index) => ({ op: 'callout', index, value }),
    ),
    { op: 'sitelink', index: 0, field: 'title', value: 'Меню' },
  ])
    await api(`${search}/groups/${id}`, 'PUT', edit);
  const phrases = (await api(own + '/paid-tools')).search.jtbd[0].groups[0]
    .phrases;
  for (const phrase of phrases.slice(2))
    await api(`${search}/exclusions`, 'PUT', {
      key: phrase.key,
      excluded: true,
    });
  await api(`${search}/groups/${id}/fixed`, 'PUT', { fixed: true });
  await visit();
  observed.remembered = await look(card);
  await groups.first().locator(':scope > summary').click();
  observed.fixed = await look(launch);
  for (const at of [0, 4, 8, 9, 20])
    await box(groups.first(), at).click().then(quiet);
  observed.groupChecks = [await look(groups.first()), read()];

  // The plan: its period and context.
  const start = plan.getByLabel('Начало периода');
  const end = plan.getByLabel('Конец периода');
  await start.fill('2027-02-10');
  await end.fill('2027-02-02');
  observed.wrongPeriod = await look(plan);
  await start.fill('2027-01-04');
  observed.dirtyPeriod = await look(plan);
  (await nextWrite('plan-period', refuse('validation', 'Проверьте даты.')))();
  await press(plan, 'Сохранить период');
  observed.refusedPeriod = [await look(plan), await card.innerText()];
  await press(plan, 'Сохранить период');
  observed.period = [await look(plan), read()];
  for (const [label, value] of [
    ['Валюта ISO', 'rub'],
    ['Определение конверсии', 'Заявка'],
    ['Модель атрибуции', 'Последний переход'],
    ['Режим НДС', 'без НДС'],
  ])
    await save(control(plan, label), value);
  await control(plan, 'Часовой пояс IANA').selectOption('Asia/Yekaterinburg');
  await quiet();
  observed.context = [await look(plan), read()];
  await end.fill('');
  observed.halfPeriod = await look(plan);
  await press(plan, 'Сохранить период');
  observed.openPeriod = await look(plan);

  // An approved version, a new forecast and its approval.
  let approved = false;
  await page.route(`**/api${own}/paid-tools`, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    approvedSearch(json.search, first);
    json.search.plan.up_to_date = approved;
    await route.fulfill({ response, json });
  });
  let linked = null;
  await page.route(
    `**/api${root}/evaluation/approved-comparisons?**`,
    (route) => route.fulfill({ json: comparisons(linked) }),
  );
  await visit();
  read();
  const version = plan.locator('details', {
    has: page.locator(':scope > summary', { hasText: /^Утверждено / }),
  });
  await version.locator(':scope > summary').click();
  observed.version = [await look(plan), read()];
  (
    await nextWrite(
      'plan-versions',
      refuse('conflict', 'Прогноз изменился.', 409),
    )
  )();
  await press(plan, 'Утвердить план');
  observed.conflict = [await look(plan), await card.innerText(), read()];
  await start.fill('2027-01-05');
  observed.dirtyApproval = await look(plan);
  await start.fill('2027-01-04');
  const current = await page.evaluate(
    (path) => fetch(path).then((answer) => answer.json()),
    '/api' + own + '/paid-tools',
  );
  approved = current.search.plan.up_to_date = true;
  read();
  (await nextWrite('plan-versions', { json: current }))();
  await press(plan, 'Утвердить план');
  observed.approved = [await look(plan), await card.innerText(), read()];

  // The campaign of Gate 4 that the version is compared with.
  const tie = plan.locator('details', {
    has: page.locator(':scope > select, :scope > div > select'),
  });
  await plan.locator('details > summary').last().click();
  await tie.locator('select').waitFor();
  observed.campaigns = [await look(tie), read()];
  await page.route(`**/api${root}/evaluation/plan-links`, async (route) => {
    const body = route.request().postDataJSON();
    if (body.campaign_id.endsWith('e2'))
      return route.fulfill(refuse('validation', 'Другая страница.'));
    linked = body.remove_approved ? null : body.campaign_id;
    await route.fulfill({ status: 204 });
  });
  const pick = async (label) => {
    await tie.locator('select').selectOption(label);
    await quiet();
    return [await look(tie), read()];
  };
  observed.refusedCampaign = await pick({ index: 2 });
  observed.linkedCampaign = await pick({ index: 1 });
  observed.freeCampaign = await pick({ index: 0 });

  // Direct: the state, the strategy, the gallery, then a failed refresh.
  let status = { json: launchStatus() };
  await page.route(`**/api${own}/direct-status/search`, (route) =>
    route.fulfill(status),
  );
  let links = { json: adLinks() };
  await page.route(
    `**/api${root}/implementation/direct-ad-links/**`,
    async (route) => {
      if (route.request().method() === 'PUT') {
        const { local_ad, selection } = route.request().postDataJSON();
        const next = adLinks();
        next.ads.find((ad) => ad.id === local_ad).linked = selection;
        links = { json: next };
      }
      await route.fulfill(links);
    },
  );
  await visit();
  read();
  observed.direct = await look(launch);
  const group = groups.first();
  await press(group, 'Связь с объявлением Директа');
  observed.links = [await look(group), read()];
  const compared = group.locator('summary', { hasText: /^Сверка с / });
  await compared.click();
  observed.compared = await look(group);
  const forms = group.locator('form');
  await button(forms.nth(1), 'Сохранить связь').click();
  observed.required = await forms
    .nth(1)
    .locator('select')
    .evaluate((select) => select.validity.valueMissing);
  await forms.nth(1).locator('select').selectOption({ index: 3 });
  await press(forms.nth(1), 'Сохранить связь');
  observed.savedLink = [await look(group), read()];
  await forms.first().locator('select').selectOption({ index: 2 });
  links = { json: { ...adLinks(), candidates: [] } };
  await press(group, 'Прочитать объявления из Директа');
  observed.readAgain = [await look(group), read()];
  links = refuse('upstream', 'Директ не ответил.', 502);
  await press(group, 'Прочитать объявления из Директа');
  observed.refusedRead = [await look(group), read()];
  links = {
    json: {
      ads: [],
      candidates: [],
      search_groups: [],
      reason: 'no_confirmation',
    },
  };
  await visit();
  await press(group, 'Связь с объявлением Директа');
  observed.noLinks = await look(group);
  links = { json: { ...adLinks(), reason: 'no_ad_evidence' } };
  status = {
    json: { ...launchStatus(), status: 'no_campaign', campaigns: [] },
  };
  await visit();
  await press(group, 'Связь с объявлением Директа');
  observed.staleComparison = await look(launch);
  await press(group, 'Прочитать объявления из Директа');
  observed.reasonRead = await group.getByRole('status').allInnerTexts();

  // The links to other pages.
  const away = async (scope, name, selector) => {
    await button(scope, name).click();
    await page.locator(selector).waitFor({ timeout: 30000 });
    await page.waitForFunction(
      (selector) =>
        document.querySelector(selector)?.contains(document.activeElement),
      selector,
      { timeout: 30000 },
    );
    const at = new URL(page.url());
    await visit();
    return at.pathname + at.hash;
  };
  observed.gallery = await away(
    launch,
    'Открыть проверку посадочной страницы в Gate 2',
    '#g2-group-product-site',
  );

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
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.heldCheck[0], false);
  assert.match(react.refusedCheck[1], /Проверьте пункт/);
  assert.match(react.conflict[1], /Прогноз изменился/);
  assert.ok(react.conflict[2].some((path) => path.endsWith('/paid-tools')));
  assert.match(react.linkedCampaign[0][0], /Платья/);
  assert.match(react.refusedRead[0][0], /Предыдущий результат устарел/);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Bd journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
