// G03Bg behavior journey of «Платные инструменты компании» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical.
// - nothing is read before the plan is opened; cards without any source;
// - Search: why an intent has no group, a new group, phrases filtered, chosen
//   and moved from another group, a held and a refused save, a group changed
//   elsewhere;
// - РСЯ: a new group over live sources, its offer and audience, a held and a
//   refused save, a source that has disappeared;
// - the links to the sources; what is remembered.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  COMPANY_PHRASES as PHRASES,
  UNPORTED,
  control,
  seedCompanyPhrases,
  seedCompanySources,
} from './rust-g03-fixture.mjs';

const account = {
  email: `g03bg-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка групп компании',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await page.addInitScript((unported) => {
    document.addEventListener('DOMContentLoaded', () => {
      const style = document.createElement('style');
      style.textContent = `${unported} { display: none !important; }`;
      document.head.append(style);
    });
  }, UNPORTED);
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
  /** The API reads no moves and an empty list alike: React omits it, Rust does not. */
  const body = (path, request) => {
    const json = request.postDataJSON();
    return path.includes('/company-search/') ? { moves: [], ...json } : json;
  };
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, body(path, request)]);
    // The launch of a group is read by a part that comes later.
    else if (/company-(search|rsya)|direct-search-group/.test(path))
      reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const plan = page.locator('#g4-company-plan');
  const search = page.locator('#g4-company-direct-search');
  const rsya = page.locator('#g4-company-direct-rsya');
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const press = async (scope, name) => {
    await button(scope, name).click();
    await quiet();
  };
  const controls = (scope) =>
    scope.evaluate(
      (node, unported) =>
        [...node.querySelectorAll('button, input, select, textarea, a')]
          .filter((item) => !item.closest(unported))
          .map((item) => [
            item.matches('select')
              ? [...item.options].map((option) => [
                  option.text,
                  option.disabled,
                ])
              : [item.innerText, item.placeholder, item.maxLength],
            item.type === 'checkbox' ? item.checked : item.value,
            item.matches(':disabled'),
            item.getAttribute('aria-label'),
            item.getAttribute('href'),
          ]),
      UNPORTED,
    );
  const look = async (scope) => [
    await scope.innerText(),
    await controls(scope),
  ];
  const opened = () =>
    plan.evaluate(
      (node, unported) =>
        [
          ...node.querySelectorAll(
            'section > details, section > details details',
          ),
        ]
          .filter((item) => !item.closest(unported))
          .map((item) => [
            item.querySelector('summary').textContent,
            item.open,
          ]),
      UNPORTED,
    );
  const show = async (part) => {
    await part.waitFor();
    if (!(await part.evaluate((node) => node.open)))
      await part.locator(':scope > summary').click();
  };
  const load = async () => {
    await page.goto('about:blank');
    read();
    await page.goto(origin + root + '/gates/implementation');
    await plan
      .locator('[data-plan-direction]')
      .first()
      .waitFor({ state: 'attached', timeout: 60000 });
    await quiet();
  };
  const visit = async (...parts) => {
    await load();
    for (const part of [plan, ...parts]) await show(part);
    await quiet();
  };
  /** Holds the next write of `path` until released, or refuses it. */
  const nextWrite = async (path, refused) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      `**/api${root}/implementation/${path}`,
      async (route) => {
        if (route.request().method() === 'GET') return route.fallback();
        await held;
        if (!refused) return route.continue();
        await route.fulfill({
          status: 422,
          json: { error: { code: 'validation', message: refused } },
        });
      },
      { times: 1 },
    );
    return release;
  };

  // A company without phrases, segments, pages and offers.
  await load();
  observed.closedPlan = read();
  await show(plan);
  await quiet();
  observed.openedPlan = read();
  await show(search);
  await show(rsya);
  observed.empty = [await look(search), await look(rsya), read()];
  await press(rsya, '+ Добавить группу');
  observed.emptyEditor = [await look(rsya), read()];
  await press(rsya, 'Отмена');
  observed.cancelled = await look(rsya);

  // Search: intents that have no group yet.
  await seedCompanyPhrases(api, root);
  await visit(search);
  const intent = (name) =>
    search.locator('details', {
      has: page.locator(':scope > summary', { hasText: name }),
    });
  const buy = intent('Транзакционное');
  observed.intents = await look(search);
  for (const name of ['Транзакционное', 'Коммерческое', 'Информационное'])
    await show(intent(name));
  observed.openIntents = [await look(search), await opened()];

  // A new group.
  await press(buy, '+ Создать группу объявлений');
  observed.newGroup = await look(buy);
  const band = control(buy, 'Частота');
  observed.bands = [];
  for (const value of ['high', 'low', 'unknown', 'all']) {
    await band.selectOption(value);
    observed.bands.push([value, await look(buy)]);
  }
  await press(buy, 'Снять выбор');
  observed.nothingChosen = await look(buy);
  await band.selectOption('unknown');
  await press(buy, 'Выбрать только показанные фразы');
  await band.selectOption('all');
  observed.visibleChosen = await look(buy);
  const phrase = (index) =>
    buy.getByRole('checkbox', { name: PHRASES[index], exact: true });
  await phrase(0).click();
  await phrase(2).click();
  await phrase(3).click();
  observed.chosen = await look(buy);
  read();
  let release = await nextWrite('company-search/groups');
  await button(buy, 'Сохранить группу').click();
  await page.waitForTimeout(300);
  observed.saving = await look(buy);
  release();
  await quiet();
  observed.saved = [await look(search), read()];

  // A second group takes a phrase from the first.
  await press(buy, '+ Создать группу объявлений');
  observed.second = await look(buy);
  await phrase(0).click();
  (await nextWrite('company-search/groups', 'Фраза уже занята.'))();
  await press(buy, 'Сохранить группу');
  observed.refused = [await look(buy), read()];
  await press(buy, 'Сохранить группу');
  observed.moved = [await look(search), read()];

  // The first group again; its phrases are changed elsewhere meanwhile.
  const groups = buy.locator('article');
  await press(groups.nth(0), 'Редактировать');
  observed.editing = [await look(buy), read()];
  await press(groups.nth(0), 'Отмена');
  observed.editCancelled = await look(buy);
  await press(groups.nth(1), 'Редактировать');
  const now = await api(root + '/implementation/company-search');
  const changed = now.intents.flatMap((of) => of.groups)[1];
  await api(
    `${root}/implementation/company-search/groups/${changed.id}`,
    'PUT',
    { version: changed.version, phrase_keys: [PHRASES[0], PHRASES[3]] },
  );
  await press(groups.nth(1), 'Сохранить группу');
  observed.stale = [await look(buy), read()];
  await press(groups.nth(1), 'Отмена');
  observed.fresh = await look(buy);
  await press(groups.nth(1), 'Редактировать');
  if (await phrase(3).isChecked()) await phrase(3).click();
  await press(groups.nth(1), 'Сохранить группу');
  observed.edited = [await look(search), read()];

  // РСЯ.
  await seedCompanySources(api, root);
  await visit(search, rsya);
  observed.remembered = await opened();
  observed.noGroups = [await look(rsya), read()];
  release = await nextWrite('company-rsya/groups');
  await press(rsya, '+ Добавить группу');
  observed.adding = [await look(rsya), read()];
  await control(rsya, 'Название группы').fill('Невесты Москвы');
  const segment = control(rsya, 'Сегмент аудитории компании');
  await segment.selectOption({ label: 'Мамы невест' });
  observed.commonOffer = await look(rsya);
  await segment.selectOption({ label: 'Невесты' });
  observed.ownOffer = await look(rsya);
  const landing = control(rsya, 'Посадочная страница компании');
  await landing.selectOption({ index: 1 });
  await control(rsya, 'Интересы и привычки').fill('свадьба\nплатья');
  await control(rsya, 'Условия включения').fill('помолвка');
  await press(rsya, 'Не использовать фразы');
  await control(rsya, 'Автотаргетинг').selectOption('true');
  observed.draft = await look(rsya);
  await button(rsya, 'Сохранить черновик').click();
  await page.waitForTimeout(300);
  observed.rsyaSaving = await look(rsya);
  release();
  await quiet();
  observed.rsyaSaved = [await look(rsya), read()];
  await press(rsya, '+ Добавить группу');
  (await nextWrite('company-rsya/groups', 'Проверьте черновик.'))();
  await press(rsya, 'Сохранить черновик');
  observed.rsyaRefused = [await look(rsya), read()];
  await press(rsya, 'Сохранить черновик');
  observed.unnamed = [await look(rsya), read()];

  // The segment and the page of the first group are gone.
  const segments = await api(root + '/segments');
  const gone = (segments.segments ?? segments).find(
    (of) => of.name === 'Невесты',
  );
  await api(`${root}/segments/${gone.id}/archive`, 'POST');
  const profile = await api(root + '/profile');
  await api(
    root + '/profile',
    'PUT',
    {
      niche: 'Пошив одежды',
      website: null,
      geography: null,
      description: null,
      timezone: profile.timezone,
    },
    profile.version,
  );
  await visit(rsya);
  observed.gone = await look(rsya);
  const draft = rsya.locator('article').first();
  await press(draft, 'Редактировать');
  observed.goneEditor = [await look(draft), read()];
  await segment.selectOption('');
  observed.goneChosen = await look(draft);
  await press(draft, 'Сохранить черновик');
  observed.goneSaved = [await look(rsya), read()];

  // The links to the sources.
  observed.links = [];
  for (const [part, name, link] of [
    [search, 'Коммерческое', 'Открыть релевантность в Gate 1'],
    [rsya, null, 'Открыть сравнение проектов компании'],
  ]) {
    await visit(part);
    if (name) await show(intent(name));
    else await press(rsya, '+ Добавить группу');
    const found = part.getByRole('link', { name: new RegExp(link) }).first();
    if (!(await found.count())) {
      observed.links.push([link, null]);
      continue;
    }
    await found.click();
    await quiet();
    observed.links.push([link, page.url()]);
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
  assert.deepEqual(react.closedPlan, []);
  assert.equal(react.openedPlan.length, 2);
  assert.match(react.openIntents[0][0], /Оцените релевантность/);
  assert.match(react.refused[0][0], /Фраза уже занята/);
  assert.match(react.second[0], /Перенос из группы 1/);
  assert.match(react.rsyaRefused[0][0], /Проверьте черновик/);
  assert.match(react.gone[0], /Сохранённый сегмент недоступен/);
  assert.ok(react.links.every(([, url]) => url?.includes('/gates/analytics')));
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Bg journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
