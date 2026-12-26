// G03Bh behavior journey of «Запуск» of the company's ad groups on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. The settings are
// saved by the API; Direct, Metrika and the plan are answered here.
// - how far the groups are prepared, the choice of a group, what is remembered;
// - Search: the ad, offer, page, UTM, period; a held, a refused and an outdated
//   save, a change made while a save runs; the final address and its copy;
// - РСЯ: pictures and videos, the audience, the group opened from the launch;
// - the check of the page from Gate 2; Direct;
// - the plan: missing data, the approval with its shared budget, a refusal;
// - the links to the sources.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { PICTURE, servePictures } from './rust-g01b-fixture.mjs';
import {
  COMPANY_PHRASES as PHRASES,
  companyPlan,
  control,
  filledTracking,
  launchStatus,
  ownClipboard,
  pageTraffic,
  seedCompanyPhrases,
  seedCompanySources,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03bh-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка запуска компании',
};
const browser = await chromium.launch();

/** The API reads `null` and a missing key alike: React omits some of them. */
const known = (value) => {
  if (Array.isArray(value)) return value.map(known);
  if (value === null || typeof value !== 'object') return value;
  const entries = Object.entries(value).filter(([, of]) => of !== null);
  return Object.fromEntries(entries.map(([key, of]) => [key, known(of)]));
};

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await ownClipboard(context);
  await servePictures(page);
  await seedCompanyPhrases(api, root);
  const segments = await seedCompanySources(api, root);
  const own = root + '/implementation';
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(root, '')
        .replaceAll(origin, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, known(request.postDataJSON())]);
    else if (/company-|direct-|sidebar/.test(path)) reads.push(path);
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const plan = page.locator('#g4-company-plan');
  const cards = {
    search: page.locator('#g4-company-direct-search'),
    rsya: page.locator('#g4-company-direct-rsya'),
  };
  const { search, rsya } = cards;
  const launch = (card) =>
    card.locator('details', {
      has: page.locator(':scope > summary', { hasText: /^2 Запуск$/ }),
    });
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
        (item) => [
          item.matches('select')
            ? [...item.options].map((of) => [of.text, of.disabled])
            : [item.innerText, item.placeholder, item.maxLength],
          item.type,
          item.value,
          item.matches(':disabled'),
          item.readOnly,
          item.getAttribute('aria-label'),
          item.getAttribute('href'),
        ],
      ),
    ),
  ];
  const badge = (card) => card.locator(':scope > summary').innerText();
  const show = async (part) => {
    await part.waitFor();
    if (!(await part.evaluate((node) => node.open)))
      await part.locator(':scope > summary').click();
  };
  const visit = async (...parts) => {
    await page.goto('about:blank');
    read();
    await page.goto(
      origin + own.replace('/implementation', '/gates/implementation'),
    );
    await plan
      .locator('[data-plan-direction]')
      .first()
      .waitFor({ state: 'attached', timeout: 60000 });
    for (const part of [plan, ...parts]) await show(part);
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
    let done = false;
    await page.route(`**/api${own}/company-launch/${path}`, async (route) => {
      if (done || route.request().method() === 'GET') return route.fallback();
      done = true;
      await held;
      if (answer) await route.fulfill(answer);
      else await route.fallback();
    });
    return release;
  };

  // Without groups.
  await visit();
  observed.noGroups = [await badge(search), await badge(rsya), read()];
  await visit(search, launch(search));
  observed.createFirst = await look(launch(search));

  const groups = [];
  for (const phrase_keys of [[PHRASES[0], PHRASES[3]], [PHRASES[1]]]) {
    const { intents } = await api(own + '/company-search/groups', 'POST', {
      intent: 'transactional',
      phrase_keys,
    });
    for (const { id } of intents.flatMap((of) => of.groups))
      if (!groups.includes(id)) groups.push(id);
  }
  const { groups: drafts } = await api(own + '/company-rsya/groups', 'POST', {
    name: 'Невесты Москвы',
    segment_id: segments[0],
    page_key: 'fixed:home',
    interests: 'свадьба\nплатья',
    audience: {
      keywords: '',
      segment: '',
      include: 'помолвка',
      exclude: '',
      domains: 'salon.example.com',
      autotargeting: true,
    },
  });
  const draft = drafts[0].id;

  // Search: nothing of the launch is read before a group is chosen.
  await visit();
  observed.badges = [await badge(search), await badge(rsya), read()];
  await visit(search);
  observed.remembered = await look(launch(search));
  read();
  const panel = launch(search);
  const pick = async (index) => {
    await panel.locator('select').first().selectOption({ index });
    await quiet();
  };
  await pick(2);
  observed.other = [await look(panel), read()];
  await pick(1);
  observed.chosen = [await look(panel), read()];

  const field = (name) => control(panel, name);
  const save = () => press(panel, 'Сохранить параметры');
  await field('Заголовок объявления').fill('Платье к вашей дате');
  observed.dirty = await look(panel);
  await field('Заголовок объявления').fill('');
  observed.same = await look(panel);
  await field('Заголовок объявления').fill('Платье к вашей дате');
  await field('Текст объявления').fill('Сошьём за три недели');
  await field('Оффер компании').selectOption({ index: 1 });
  await field('Посадочная страница компании').selectOption({ index: 1 });
  observed.otherPage = [await look(panel), read()];
  await field('Начало периода кампании').fill('2027-01-04');
  await field('Стратегия кампании').fill('Максимум конверсий');
  await field('Бюджет на период').fill('60000');
  (
    await nextWrite(
      'search/' + groups[0],
      refuse('validation', 'Проверьте параметры.'),
    )
  )();
  await save();
  observed.refused = [await look(panel), read()];
  let release = await nextWrite('search/' + groups[0]);
  await button(panel, 'Сохранить параметры').click();
  await page.waitForTimeout(300);
  observed.saving = await look(panel);
  release();
  await quiet();
  observed.saved = [await look(panel), await badge(search), read()];
  await field('Конец периода кампании').fill('2027-02-02');
  await save();
  observed.period = [await look(panel), await badge(search), read()];

  // The address and its copy.
  const copied = async () => {
    await press(panel, 'Копировать ссылку');
    return [
      await panel.getByRole('status').allInnerTexts(),
      await page.evaluate(() => navigator.clipboard.readText()),
    ];
  };
  observed.copied = await copied();
  const utm = field('UTM и дополнительные параметры');
  await utm.fill('utm_source=yandex&utm_campaign={campaign_id}');
  observed.dirtyUtm = await look(panel);
  await save();
  observed.utm = [await look(panel), await copied()];
  await utm.fill('');
  await save();
  observed.blankUtm = [await look(panel), await copied()];
  await page.evaluate(() => {
    navigator.clipboard.writeText = () => Promise.reject(new Error('no'));
  });
  await press(panel, 'Копировать ссылку');
  observed.notCopied = await panel.getByRole('status').allInnerTexts();

  // Changed in another window.
  const address = `${own}/company-launch/search/${groups[0]}`;
  const elsewhere = async (change) => {
    const now = await api(address);
    await api(address, 'PUT', {
      version: now.version,
      settings: { ...now.settings, ...change },
    });
  };
  await field('Заголовок объявления').fill('Мой заголовок');
  await elsewhere({ ad_text: 'Другой текст' });
  await save();
  observed.outdated = [await look(panel), read()];
  await pick(2);
  await pick(1);
  observed.reopened = [await look(panel), read()];
  await field('Оффер компании').selectOption('');
  await field('Посадочная страница компании').selectOption('');
  await save();
  observed.cleared = [await look(panel), await badge(search)];
  await field('Оффер компании').selectOption({ index: 2 });
  await field('Посадочная страница компании').selectOption({ index: 1 });
  await save();

  // Direct, the counter, the goal, the page in Gate 2 and the plan.
  let gone = false;
  await page.route(`**/api${own}/company-launch/*/*`, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    if (response.ok()) {
      filledTracking(json);
      if (gone) Object.assign(json, { offers: [], pages: [] });
    }
    await route.fulfill({ response, json });
  });
  await page.route(`**/api${own}/direct-status/**`, (route) =>
    route.fulfill({ json: launchStatus() }),
  );
  await page.route(`**/api${own}/company-launch/*/*/direct-status**`, (route) =>
    route.fulfill({ json: launchStatus() }),
  );
  let traffic = [pageTraffic()];
  await page.route(
    `**/api${root}/traffic-readiness/company-direct-pages`,
    (route) => route.fulfill({ json: traffic }),
  );
  const match = (state, expected, actual) => ({ state, expected, actual });
  let tracking = {
    json: {
      state: 'checked',
      skipped: 0,
      omissions: [{ campaign_id: '702', reason: 'missing_from_passport' }],
      campaigns: [
        {
          campaign_id: '701',
          counter: match('match', '104200300', ['104200300']),
          goal: match('mismatch', '3001', ['3002']),
        },
      ],
    },
  };
  await page.route(
    `**/api${root}/traffic-readiness/company-direct-pages/tracking?**`,
    (route) => route.fulfill(tracking),
  );
  let approved = {
    ...companyPlan(groups[0], 'yandex_search'),
    source: null,
    missing: ['page', 'period', 'goal'],
  };
  await page.route(`**/api${own}/company-launch/*/*/plan`, (route) =>
    route.fulfill({ json: approved }),
  );
  await visit(search);
  await pick(1);
  observed.tracked = [await look(panel), read()];
  traffic = [pageTraffic({ url_check: null, counter_id: null, goal: null })];
  tracking = refuse('upstream', 'Директ не ответил.', 502);
  approved = companyPlan(groups[0], 'yandex_search', 1);
  gone = true;
  await visit(search);
  await pick(1);
  observed.untracked = [await look(panel), read()];
  gone = false;
  traffic = [];

  // The approval of the plan.
  approved = companyPlan(groups[0], 'yandex_search', 2);
  await visit(search);
  await pick(1);
  observed.plans = await look(panel);
  const history = panel.locator('details', {
    has: page.locator(':scope > summary', { hasText: /^Предыдущие версии/ }),
  });
  await history.locator(':scope > summary').click();
  observed.history = await look(history);
  await press(panel, 'Утвердить план');
  observed.approval = await look(panel);
  const form = panel.locator('form').last();
  const plans = (name) => control(form, name);
  await plans('Бюджет на это размещение').fill(' 60000 ');
  await plans('Режим НДС').selectOption('without_vat');
  await plans('Плановые клики').fill('1200');
  await plans('Плановые конверсии').fill('24.5');
  await plans('Общий бюджет кампании').selectOption('approve');
  observed.newBudget = await look(form);
  await button(form, 'Сохранить версию плана').click();
  observed.required = await plans('Название общей кампании').evaluate(
    (input) => input.validity.valueMissing,
  );
  await plans('Название общей кампании').fill(' Платья · весна ');
  await plans('Бюджет всей кампании').fill('250000.50');
  const place = `search/${groups[0]}/plan`;
  read();
  (await nextWrite(place, refuse('conflict', 'План изменился.', 409)))();
  await press(form, 'Сохранить версию плана');
  observed.refusedPlan = [await look(panel), read()];
  approved = companyPlan(groups[0], 'yandex_search', 3);
  release = await nextWrite(place, { json: approved });
  await button(form, 'Сохранить версию плана').click();
  await page.waitForTimeout(300);
  observed.approving = await look(panel);
  release();
  await quiet();
  observed.approved = [await look(panel), read()];
  await press(panel, 'Утвердить план');
  await plans('Общий бюджет кампании').selectOption({ index: 1 });
  (await nextWrite(place, { json: approved }))();
  await press(form, 'Сохранить версию плана');
  await press(panel, 'Утвердить план');
  await press(panel, 'Закрыть форму');
  observed.planClosed = await look(panel);

  // РСЯ: one group is chosen by itself.
  const ads = launch(rsya);
  await visit(rsya, ads);
  observed.rsya = [await look(ads), read()];
  const link = ads.getByPlaceholder('https://…/image.jpg');
  for (const url of [PICTURE, PICTURE + '?gone']) {
    await link.fill(url);
    await press(ads, 'Добавить ссылку');
  }
  observed.pictures = await look(ads);
  await press(ads, 'Сохранить параметры');
  observed.savedPictures = [await look(ads), read()];
  await control(ads, 'Название файла').fill('Платье.png');
  await control(ads, 'Название файла').blur();
  await quiet();
  observed.renamed = await look(ads);
  await control(ads, 'Название файла').fill('dress.png');
  await control(ads, 'Название файла').blur();
  await press(ads, 'Показать в предпросмотре');
  await press(ads, 'Удалить');
  observed.removed = await look(ads);
  await control(ads, 'Ссылка на видео 9:16').fill(
    'https://video.example.com/9.mp4',
  );
  await control(ads, 'Ссылка на видео 1:1').fill('https://v.example.com/1');
  await control(ads, 'Ссылка на видео 1:1').fill('');
  release = await nextWrite('rsya/' + draft);
  await button(ads, 'Сохранить параметры').click();
  await page.waitForTimeout(300);
  observed.rsyaSaving = await look(ads);
  release();
  await quiet();
  observed.rsyaSaved = [await look(ads), await badge(rsya), read()];

  // The group itself, opened from its launch.
  const { groups: now } = await api(own + '/company-rsya');
  const { id, version, ...rest } = now[0];
  await api(`${own}/company-rsya/groups/${id}`, 'PUT', {
    version,
    ...rest,
    segment_id: null,
    page_key: null,
  });
  await visit(rsya, ads);
  observed.incomplete = [await look(ads), read()];
  await press(ads, 'Открыть черновик РСЯ');
  observed.editor = [
    await look(rsya),
    await rsya.locator('article form').count(),
    read(),
  ];

  // The links to the sources.
  observed.links = [];
  for (const [card, name] of [
    [rsya, 'Платформа · Gate 0'],
    [rsya, 'Оффер и CTA · Gate 0'],
    [rsya, 'Кабинет и личный доступ · Gate 2'],
    [rsya, 'Счётчик компании · Gate 2'],
    [rsya, 'Основная цель · Gate 2'],
    [search, 'Открыть проверку посадочной страницы в Gate 2'],
  ]) {
    await visit(card, launch(card));
    if (card === search) await pick(1);
    const found = launch(card).getByRole('link', { name, exact: true }).first();
    if (!(await found.count())) {
      observed.links.push([name, null]);
      continue;
    }
    await found.click();
    await quiet();
    observed.links.push([name, page.url()]);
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
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.match(react.createFirst[0], /Сначала создайте группу/);
  assert.match(react.refused[0][0], /Проверьте параметры/);
  assert.deepEqual(react.copied[0], ['Скопировано']);
  assert.deepEqual(react.notCopied, ['Не удалось скопировать ссылку']);
  assert.match(react.untracked[0][0], /Директ не ответил/);
  assert.match(react.refusedPlan[0][0], /План изменился/);
  assert.equal(react.required, true);
  assert.equal(react.editor[1], 1);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Bh journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
