// G02g behavior journey of Gate 2 «Яндекс · Продукт/Услуга» on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical. The own fields and
// reviews are saved for real; the answers of Metrika, Webmaster and Direct are
// prepared.
// - the fields: unchanged, held, saved, refused and removed while focused;
// - reviews: refused, saved, outdated by a changed source; the links to what is
//   missing;
// - goals: not connected, refused, empty, reloaded, chosen, refused, gone;
// - the Webmaster check, the recrawl and its errors, the index read again every
//   2.5 s while it is being checked;
// - the URL check and the comparison with Direct, dropped with its values;
// - Ecommerce items: found, chosen, confirmed, removed, refused;
// - the link from РСЯ to the goal step.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  confirmedYandex,
  directTracking,
  ecommerceFound,
  ecommerceItem,
  ecommerceItems,
  productGoals,
  productPage,
  productUtm,
  recrawlTask,
  seedProducts,
  setProductPages,
} from './rust-g02-fixture.mjs';

const account = {
  email: `g02g-journey-${randomUUID()}@example.com`,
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
  const { first, second } = await seedProducts(api, root);
  await setProductPages(api, root, {
    [first]: 'https://atelier.example.com/wedding',
  });
  /** Each side has its own ids and saves at its own second. */
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id')
        .replaceAll(/\d{2}\.\d{2}\.\d{4}, \d{2}:\d{2}:\d{2}/g, ':at'),
    );
  /** The API reads an omitted field and `null` alike: Rust sends `null`. */
  const body = (request) => {
    const data = request.postDataJSON();
    if (!data || !request.url().endsWith('/ecommerce-item')) return data;
    return Object.fromEntries(
      Object.entries(data).filter(([, value]) => value !== null),
    );
  };
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const path = new URL(request.url()).pathname.replace('/api' + root, '');
    if (request.method() !== 'GET')
      bodies.push([request.method(), path, body(request)]);
    else if (/readiness|sidebar|ecommerce/.test(path)) reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const product = `**/api${root}/products/${first}`;
  const traffic = product + '/traffic-readiness';
  const yandex = traffic + '/yandex';
  const goalsUrl = `**/api${root}/traffic-readiness/metrika/goals`;
  const itemsUrl = product + '/metrika/ecommerce-item';
  const failure = (status, code, message, details) => ({
    status,
    json: { error: { code, message, details } },
  });
  const conflict = failure(409, 'conflict', 'Данные изменены.');
  const once = (url, answer) =>
    page.route(url, (route) => route.fulfill(answer), { times: 1 });
  /** The next request to `url`, held until the returned function runs. */
  const holdNext = async (url, answer) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      url,
      async (route) => {
        await held;
        await (answer ? route.fulfill(answer) : route.continue());
      },
      { times: 1 },
    );
    return release;
  };
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const text = (scope) => scope.innerText();
  const controls = (scope) =>
    scope.evaluate((node) =>
      [...node.querySelectorAll('button, input, select, textarea')].map(
        (control) => [
          control.ariaLabel ||
            control.innerText ||
            control.closest('label')?.innerText,
          control.type === 'checkbox'
            ? control.checked
            : (control.getAttribute('aria-pressed') ?? control.value),
          control.disabled,
        ],
      ),
    );
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/traffic-readiness' + hash);
    await page.locator('#g2-product-yandex-metrika').waitFor();
    await quiet();
  };
  const service = (id) => page.locator('#g2-product-yandex-' + id);
  const [metrika, webmaster, direct] = ['metrika', 'webmaster', 'direct'].map(
    service,
  );
  const goalStep = page.locator('#g2-product-yandex-metrika-goal');
  const conversion = page.locator('#g2-product-yandex-metrika-conversion');
  const group = page.locator('details').filter({ has: metrika }).first();
  const groupAlert = group.locator(':scope > div > [role=alert]');

  read();
  await visit();
  observed.start = [await text(group), await controls(group), read()];
  await metrika.locator('li details summary').first().click();
  observed.guide = await text(metrika);

  // The fields.
  const action = page.locator('#g2-product-yandex-main-action');
  let before = bodies.length;
  await action.fill('  ');
  await action.blur();
  await quiet();
  observed.unchanged = [await action.inputValue(), bodies.length - before];
  let release = await holdNext(yandex + '/values');
  await action.fill(' Заявка ');
  await action.blur();
  await page.waitForTimeout(300);
  observed.held = await controls(group);
  release();
  await quiet();
  observed.action = [await action.inputValue(), await text(goalStep), read()];
  await once(yandex + '/values', conflict);
  await action.fill('Покупка');
  await action.blur();
  await groupAlert.waitFor();
  observed.actionRefused = [await action.inputValue(), await text(groupAlert)];
  const note = webmaster.locator('input');
  await note.fill('20 декабря');
  await note.blur();
  await quiet();
  const index = webmaster.locator('select');
  await index.selectOption('no');
  await quiet();
  observed.values = [await controls(webmaster), await groupAlert.count()];
  release = await holdNext(yandex + '/values');
  await index.selectOption('');
  await page.waitForTimeout(200);
  observed.indexHeld = await controls(webmaster);
  release();
  await quiet();
  await index.selectOption('yes');
  await quiet();
  observed.index = await controls(webmaster);

  // Reviews and what is missing for them.
  const review = yandex + '/*/steps/*';
  await once(review, conflict);
  await button(webmaster, 'Проблема').click();
  await groupAlert.waitFor();
  observed.reviewRefused = [await text(groupAlert), await controls(webmaster)];
  release = await holdNext(review);
  await button(webmaster, 'Проблема').click();
  await page.waitForTimeout(300);
  observed.reviewHeld = [await controls(group), await groupAlert.count()];
  release();
  await quiet();
  observed.reviewed = [await text(webmaster), await controls(webmaster)];
  await index.selectOption('no');
  await quiet();
  observed.outdated = [await text(webmaster), await controls(webmaster)];
  const place = async (locator) => {
    const at = () =>
      locator.evaluate((node) => Math.round(node.getBoundingClientRect().top));
    // A smooth scroll: wait until it rests.
    for (let last; last !== (last = await at());)
      await page.waitForTimeout(300);
    return [new URL(page.url()).hash, await at()];
  };
  await goalStep.getByRole('link', { name: 'Выбрать цель →' }).click();
  await page.waitForTimeout(1200);
  observed.toGoal = await place(page.locator('#g2-product-yandex-goal'));
  await conversion
    .getByRole('link', { name: 'Открыть сквозную проверку →' })
    .click();
  await page.waitForTimeout(1200);
  observed.toLead = await place(page.locator('#g2-product-lead'));

  // The goals of the counter.
  observed.notConnected = await text(goalStep);
  let goals = failure(502, 'provider_error', 'Метрика не ответила.');
  await page.route(goalsUrl, (route) => route.fulfill(goals));
  let items = ecommerceItems();
  await page.route(itemsUrl, (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({ json: items })
      : route.fallback(),
  );
  await visit();
  observed.goalsFailed = [await text(goalStep), await controls(goalStep)];
  release = await holdNext(goalsUrl, { json: { counter: '104', goals: [] } });
  await button(goalStep, 'Повторить').click();
  await page.waitForTimeout(300);
  observed.goalsRetried = await text(goalStep);
  release();
  await button(goalStep, 'Обновить список').waitFor();
  observed.goalsEmpty = await text(goalStep);
  goals = { json: productGoals() };
  await button(goalStep, 'Обновить список').click();
  await quiet();
  observed.goals = await text(goalStep);
  // From here on the provider's part of the answer is prepared.
  let data = await api(`${root}/products/${first}/traffic-readiness`);
  const start = structuredClone(data);
  await page.route(traffic, (route) => route.fulfill({ json: data }));
  const picker = goalStep.locator('select');
  await once(yandex + '/goal', conflict);
  await picker.selectOption('3001');
  await goalStep.getByRole('alert').waitFor();
  observed.goalRefused = [await picker.inputValue(), await controls(direct)];
  data = structuredClone(data);
  data.yandex.goal = { counter: '104200300', id: '3001', name: 'Заявка' };
  release = await holdNext(yandex + '/goal', { json: data });
  await picker.selectOption('3001');
  await page.waitForTimeout(300);
  observed.goalHeld = [await controls(goalStep), await controls(direct)];
  release();
  await quiet();
  observed.goalChosen = [await text(group), await controls(goalStep)];
  data = structuredClone(data);
  data.yandex.goal = { counter: '104200300', id: '3999', name: '' };
  await once(yandex + '/goal', { json: data });
  await picker.selectOption('');
  await quiet();
  observed.goalGone = [await text(goalStep), await picker.inputValue()];

  // Вебмастер.
  data = structuredClone(start);
  confirmedYandex(data);
  Object.assign(data.yandex, {
    webmaster_technical: null,
    webmaster_index: null,
    webmaster_recrawl: null,
    direct_utm_check: null,
  });
  await visit();
  await once(yandex + '/webmaster-check', conflict);
  await button(webmaster, 'Проверить URL продукта').click();
  await groupAlert.waitFor();
  observed.checkRefused = await text(webmaster);
  data = structuredClone(data);
  data.yandex.webmaster_technical = productPage('failed', ['http_error']);
  release = await holdNext(yandex + '/webmaster-check', { json: data });
  await button(webmaster, 'Проверить URL продукта').click();
  await page.waitForTimeout(300);
  observed.checking = [await controls(webmaster), await controls(goalStep)];
  release();
  await quiet();
  observed.checkedPage = [await text(webmaster), await controls(webmaster)];
  observed.recrawlErrors = [];
  for (const answer of [
    failure(409, 'recrawl_quota_exceeded', 'Квота.'),
    failure(422, 'validation_failed', 'product_url_changed'),
    failure(422, 'validation_failed', 'Неверный адрес.'),
    failure(409, 'busy', 'Запрос уже идёт.'),
    failure(500, 'internal', 'Сбой.'),
    failure(409, 'recrawl_page_blocked', 'Закрыто.', {
      page: productPage('failed', ['robots_blocked', 'other']),
    }),
    { status: 502, body: 'bad gateway' },
  ]) {
    await once(yandex + '/webmaster-recrawl', answer);
    await button(webmaster, 'Отправить на переобход').click();
    await quiet();
    await webmaster.getByRole('alert').waitFor();
    observed.recrawlErrors.push(await text(webmaster.getByRole('alert')));
  }
  observed.noGroupError = await groupAlert.count();
  data = structuredClone(data);
  data.yandex.webmaster_recrawl = recrawlTask('queued');
  release = await holdNext(yandex + '/webmaster-recrawl', { json: data });
  await button(webmaster, 'Отправить на переобход').click();
  await page.waitForTimeout(300);
  observed.recrawling = [
    await controls(webmaster),
    await controls(goalStep),
    await webmaster.getByRole('alert').count(),
  ];
  release();
  await quiet();
  observed.queued = await text(webmaster);
  data = structuredClone(data);
  data.yandex.webmaster_recrawl = recrawlTask('expired');
  data.yandex.webmaster_index = { state: 'checking', evidence: null };
  await once(yandex + '/webmaster-recrawl', { json: data });
  read();
  await button(webmaster, 'Обновить статус переобхода').click();
  await quiet();
  observed.expired = [await text(webmaster), read()];
  // While the index is being checked the product is read 2.5 s after the last
  // answer. The first read is left out: React counts it from the end of the
  // sidebar read, Rust from the saved answer (see the migration notes).
  const polls = [];
  while (polls.length < 4) {
    await page.waitForRequest(
      (request) =>
        request.method() === 'GET' &&
        /\/products\/[^/]+\/traffic-readiness$/.test(request.url()),
      { timeout: 10000 },
    );
    polls.push(Date.now());
  }
  const gaps = polls.slice(1).map((at, index) => at - polls[index]);
  console.log(`${origin}: ms between the polls: ${gaps.join(', ')}`);
  observed.polled = gaps.every((gap) => gap > 2300 && gap < 3500);
  await quiet();
  read();
  data = structuredClone(data);
  data.yandex.webmaster_index = {
    state: 'confirmed',
    evidence: {
      indexed: 'no',
      source: 'manual',
      checked_at: '2026-12-20T10:00:00Z',
      exclusion_reason: 'DUPLICATE',
    },
  };
  await webmaster.getByText('Ручная проверка', { exact: false }).waitFor();
  observed.indexRead = await text(webmaster);
  read();
  await page.waitForTimeout(4000);
  observed.pollEnded = read();

  // Директ.
  release = await holdNext(yandex + '/direct-utm-check', {
    json: Object.assign(structuredClone(data), {
      yandex: { ...data.yandex, direct_utm_check: productUtm() },
    }),
  });
  await button(direct, 'Проверить URL с тестовыми UTM').click();
  await page.waitForTimeout(300);
  observed.utmHeld = [await controls(direct), await controls(goalStep)];
  release();
  await quiet();
  observed.utm = await text(direct);
  let tracked = 0;
  await page.route(yandex + '/direct-tracking', (route) => {
    tracked += 1;
    if (tracked === 2) return route.fulfill(conflict);
    return route.fulfill({ json: directTracking() });
  });
  const compare = button(direct, 'Сверить счётчик и цель кампании');
  observed.trackedAtStart = tracked;
  await compare.click();
  await direct.getByText('Кампания № 7302').waitFor();
  observed.tracking = await text(direct);
  await compare.click();
  await direct.getByRole('alert').waitFor();
  observed.trackingRefused = await text(direct);
  await compare.click();
  await direct.getByText('Кампания № 7302').waitFor();
  // Another goal has no comparison yet, nor has the first one chosen again.
  const chosen = (id, name) => {
    const next = structuredClone(data);
    next.yandex.goal = { counter: '104200300', id, name };
    return { json: next };
  };
  await once(yandex + '/goal', chosen('3003', 'Оплата'));
  await picker.selectOption('3003');
  await quiet();
  observed.trackingLeft = [await text(direct), tracked];
  await once(yandex + '/goal', chosen('3001', 'Заявка'));
  await picker.selectOption('3001');
  await quiet();
  observed.trackingBack = [await text(direct), tracked];

  // Ecommerce.
  const area = conversion.locator('textarea');
  const verify = button(conversion, 'Проверить ID по данным Метрики');
  const dates = conversion.locator('input[type=date]');
  observed.items = [await text(conversion), await controls(conversion)];
  await area.fill(Array.from({ length: 101 }, (_, i) => 'a' + i).join('\n'));
  observed.tooMany = await verify.isDisabled();
  await area.fill(' dress-4 \n\n dress-5\n dress-6');
  await dates.nth(0).fill('');
  before = bodies.length;
  await verify.click();
  observed.noDate = [bodies.length - before, await verify.isDisabled()];
  await dates.nth(0).fill('2026-09-01');
  await dates.nth(1).fill('2026-11-30');
  observed.limits = [
    await dates.nth(0).getAttribute('max'),
    await dates.nth(1).getAttribute('min'),
  ];
  await once(itemsUrl, conflict);
  await verify.click();
  await conversion.getByRole('alert').waitFor();
  observed.verifyRefused = await text(conversion);
  await area.fill('dress-4\ndress-5\ndress-6 ');
  observed.verifyReset = await conversion.getByRole('alert').count();
  release = await holdNext(itemsUrl, { json: ecommerceFound() });
  await verify.click();
  await page.waitForTimeout(300);
  observed.verifying = await controls(conversion);
  release();
  await conversion.getByText('dress-6', { exact: true }).waitFor();
  await quiet();
  observed.found = [await text(conversion), await controls(conversion)];
  const box = (n) => conversion.locator('input[type=checkbox]').nth(n);
  await box(1).click();
  await box(0).click();
  await once(itemsUrl, conflict);
  await button(conversion, 'Подтвердить выбранные привязки').click();
  await conversion.getByRole('alert').waitFor();
  observed.confirmRefused = await controls(conversion);
  await box(1).click();
  observed.unchecked = await controls(conversion);
  await button(conversion, 'Выбрать все найденные ID').click();
  observed.allChosen = await controls(conversion);
  items = ecommerceItems({ items: [ecommerceItem('dress-4')] });
  await once(itemsUrl, { json: items });
  await button(conversion, 'Подтвердить выбранные привязки').click();
  await quiet();
  observed.confirmed = [await text(conversion), await controls(conversion)];
  items = ecommerceItems({ items: [] });
  await once(itemsUrl, { json: items });
  await button(conversion, 'Убрать привязку').click();
  await quiet();
  observed.removed = await text(conversion);
  // Typed IDs lose what was found for the older ones.
  await once(itemsUrl, { json: ecommerceFound({ candidates: [] }) });
  await verify.click();
  await quiet();
  observed.nothingFound = await controls(conversion);
  await area.fill('dress-7');
  observed.newIds = await text(conversion);

  // A half-typed field removed with its page is not saved.
  before = bodies.length;
  await action.fill('half');
  await page
    .getByRole('link', { name: 'Паспорт проекта' })
    .first()
    .dispatchEvent('click');
  await page.waitForURL(/passport/);
  await quiet();
  observed.left = bodies.length - before;

  // The link from РСЯ waits for the goals and holds the step at the top.
  release = await holdNext(goalsUrl, goals);
  await page.goto('about:blank');
  await page.goto(
    origin + root + '/gates/traffic-readiness#g2-rsya-product-goal',
  );
  await goalStep.waitFor();
  await page.waitForTimeout(1000);
  observed.rsyaWaits = await page.evaluate(() => window.scrollY);
  release();
  await quiet();
  await page.waitForTimeout(500);
  observed.rsya = await place(goalStep);
  await page.evaluate(() => {
    document.querySelector('#g2-group-product-site').style.marginTop = '-900px';
  });
  await page.waitForTimeout(500);
  observed.rsyaShifted = await place(goalStep);
  await page.keyboard.press('Shift');
  await page.evaluate(() => {
    document.querySelector('#g2-group-product-site').style.marginTop = '900px';
  });
  await page.waitForTimeout(500);
  observed.rsyaReleased = await place(goalStep);

  // Another product: nothing of the first one stays.
  await page.unroute(goalsUrl);
  const selection = await api(root + '/product-selection');
  await api(root + '/product-selection', 'PUT', {
    category_id: selection.category_id,
    product_id: second,
    uncategorized: false,
  });
  read();
  await visit();
  observed.second = [await text(group), await controls(group), read()];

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
  assert.deepEqual(react.unchanged, ['', 0]);
  assert.equal(react.noGroupError, 0);
  assert.equal(react.polled, true);
  assert.deepEqual(react.pollEnded, []);
  assert.equal(react.trackedAtStart, 0);
  assert.equal(react.trackingBack[1], 3);
  assert.equal(react.tooMany, true);
  assert.equal(react.noDate[0], 0);
  assert.equal(react.left, 0);
  assert.equal(react.rsya[1], 0);
  assert.notEqual(react.rsyaReleased[1], 0);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G02g journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
