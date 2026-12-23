// G00b2 behavior journey of the Gate 0 product path on the React reference and
// the Rust candidate against one isolated local API. The observed requests,
// statuses, dialogs and values must be identical.
// - JTBD, segments, own positioning, offers with «Из существующих»,
//   description, keyword overlaps: serial saves, conflicts, choices, buttons
//   pressed while a save refreshes the project;
// - goal: partial numbers, typing pause, texts typed before the metric, both
//   ways out of a conflict, no project refresh;
// - a pending goal edit is sent when another product is chosen, and a queued
//   save when the gate is left.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  openGate0,
  origins,
  pressDuringRefresh,
  register,
  withoutFrames,
} from './rust-g00-gate0-page.mjs';

const account = {
  email: `g00-product-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 0',
};
const browser = await chromium.launch();

async function journey(origin) {
  const {
    context,
    page,
    errors,
    writes,
    api,
    root,
    blur,
    block,
    settle,
    quiet,
  } = await openGate0(browser, origin, account, 'Ателье «Нить»');
  const observed = {};
  const slowClick = (locator) => pressDuringRefresh(page, root, quiet, locator);
  const dialogs = [];
  let accept = true;
  page.on('dialog', (dialog) => {
    dialogs.push(`${dialog.type()}: ${dialog.message()}`);
    return accept ? dialog.accept() : dialog.dismiss();
  });
  const category = await api(root + '/categories', 'POST', { name: 'Платья' });
  const create = (name) =>
    api(root + '/products', 'POST', { name, primary_category_id: category.id });
  const first = await create('Свадебное платье');
  const second = await create('Вечернее платье');
  await api(root + '/product-selection', 'PUT', {
    category_id: category.id,
    product_id: first.id,
    uncategorized: false,
  });
  for (const name of ['Невесты', 'Мамы', 'Подруги'])
    await api(root + '/segments', 'POST', { name, unified: `${name} 25+` });
  await api(
    root + '/positioning',
    'PUT',
    { category: 'Ателье', unified: 'Пошив свадебных платьев' },
    0,
  );
  const companyOffer = await api(root + '/offers', 'POST');
  await api(
    `${root}/offers/${companyOffer.id}`,
    'PATCH',
    { cta_primary: 'Записаться на примерку' },
    companyOffer.version,
  );
  const path = `${root}/products/${first.id}`;
  const other = `${root}/products/${second.id}`;
  await api(other + '/keywords/import', 'POST', {
    mode: 'add',
    entries: [{ value: 'свадебное платье', source: null, status: null }],
  });

  await page.goto(origin + root + '/gates/starting-point');
  const body = block('product');
  await body.waitFor({ timeout: 60000 });
  await body.locator(':scope > summary').click();
  await body.getByText('JTBD · 0 из 4').waitFor();
  await settle();

  // JTBD: two quick edits, a button pressed during the refresh, a conflict.
  const add = body.getByRole('button', { name: '+ Добавить JTBD' });
  const situation = body.getByLabel('В какой ситуации', { exact: true });
  await add.click();
  await situation.waitFor();
  await quiet();
  await situation.fill('назначена свадьба');
  await body.getByLabel('Какой клиент хочет', { exact: true }).fill('платье');
  await blur();
  await quiet();
  const sentence = body.locator('article strong').first();
  observed.sentence = await sentence.innerText();
  await body
    .getByLabel('Получить результат', { exact: true })
    .fill('быть уверенной');
  observed.pressJtbd = await slowClick(add);
  await quiet();
  observed.jtbdCount = await body.getByText(/^JTBD · /).innerText();
  const [job] = await api(path + '/jtbd');
  await api(
    `${root}/jtbd/${job.id}`,
    'PATCH',
    { situation: 'из другого окна' },
    job.version,
  );
  await situation.first().fill('моя правка');
  await blur();
  await body.getByText(/^JTBD изменили в другом окне/).waitFor();
  await quiet();
  observed.jtbdConflict = {
    value: await situation.first().inputValue(),
    sentence: await sentence.innerText(),
  };
  await body.getByLabel('Удалить значение').last().click();
  await body.getByText('JTBD · 1 из 4').waitFor();
  await quiet();

  // Segments: boxes follow the saved choice, the last one cannot be removed.
  const change = body.getByRole('button', { name: 'Изменить выбор' });
  await change.click();
  const boxes = page.getByRole('checkbox');
  const checked = () => boxes.evaluateAll((all) => all.map((e) => e.checked));
  await boxes.first().waitFor();
  observed.segments = [await checked()];
  for (const index of [0, 1, 2]) {
    await boxes.nth(index).click();
    await quiet();
    observed.segments.push(await checked());
  }
  await page.getByRole('button', { name: 'Все сегменты' }).click();
  await quiet();
  observed.segments.push(await checked());
  await page.keyboard.press('Escape');
  await boxes.first().waitFor({ state: 'detached' });
  await body.getByRole('button', { name: 'Мамы', exact: true }).click();
  observed.shownSegments = await body
    .locator('article:visible > div > strong')
    .allInnerTexts();

  // Positioning: a blank draft saves nothing; override and back.
  const categoryField = body.getByLabel('Категория', { exact: true });
  const before = writes.length;
  await categoryField.fill(' ');
  await blur();
  await quiet();
  observed.blankWrites = writes.length - before;
  await categoryField.fill('');
  await body.getByRole('button', { name: /^Переопределить/ }).click();
  await body.getByRole('status').getByText('Сохранено').first().waitFor();
  await quiet();
  observed.ownPositioning = await categoryField.inputValue();
  await body
    .locator('section > div > button', { hasText: '×' })
    .first()
    .click();
  await body.getByRole('button', { name: /^Переопределить/ }).waitFor();
  await quiet();
  observed.inheritedAgain = await categoryField.inputValue();

  // Offers: a CTA copied from the company's.
  await body.getByRole('button', { name: '+ Добавить оффер' }).click();
  const reuse = body.getByRole('button', { name: /^Основной CTA: из/ });
  const picker = page.getByRole('dialog');
  const search = picker.getByRole('searchbox');
  await withoutFrames(page, async () => {
    await reuse.click();
    await page.waitForFunction(
      () => document.activeElement?.type === 'search',
      null,
      { polling: 50, timeout: 10000 },
    );
  });
  await quiet();
  observed.picker = await picker.innerText();
  await page.keyboard.type('нет такого');
  observed.pickerSearch = await picker.innerText();
  await search.fill('примерк');
  await picker.getByRole('button', { name: /Записаться/ }).click();
  await picker.waitFor({ state: 'detached' });
  await quiet();
  await reuse.click();
  observed.pickedDisabled = await picker
    .getByRole('button', { name: /Записаться/ })
    .isDisabled();
  await search.press('Escape');
  await picker.waitFor({ state: 'detached' });
  observed.offer = (await api(path + '/offers')).map((o) => [
    o.cta_primary,
    o.version,
  ]);

  // Description: a draft being typed survives a refresh of its sources.
  const text = body.getByLabel('Итоговая формулировка');
  observed.proposal = await text.inputValue();
  await text.fill('Мой текст');
  await blur();
  await quiet();
  const generate = body.getByRole('button', { name: 'Обновить из анализа' });
  accept = false;
  await generate.click();
  observed.keptText = await text.inputValue();
  accept = true;
  await generate.click();
  await quiet();
  observed.generated = (await text.inputValue()) === observed.proposal;
  await text.fill('Почти готово');
  const usp = body.getByLabel('Единая формулировка УТП');
  await usp.fill('Садится с первой примерки');
  await text.focus();
  await page.keyboard.press('End');
  await page.keyboard.type('!');
  await quiet();
  observed.typedText = await text.inputValue();
  observed.pressApprove = await slowClick(
    body.getByRole('button', { name: 'Утвердить описание' }),
  );
  await body.getByRole('button', { name: 'Утверждено' }).waitFor();
  await quiet();
  const description = await api(path + '/description');
  observed.description = [description.approved, description.version];

  // Keywords: pin an overlapping phrase to the other product and back.
  await body.getByRole('button', { name: '+ Добавить вручную' }).click();
  await page.waitForFunction(() => document.activeElement?.closest('li'));
  await quiet();
  await page.keyboard.type('свадебное платье');
  await blur();
  await quiet();
  const overlap = body.getByRole('button', { name: /^Пересечения семантики/ });
  observed.overlap = await overlap.innerText();
  await overlap.click();
  const radios = page.getByRole('radio');
  await radios.first().waitFor();
  const pin = page.getByRole('button', { name: /закрепи/i }).last();
  observed.pinDisabled = await pin.isDisabled();
  await radios.nth(1).check();
  await page.keyboard.press('Escape');
  await overlap.click();
  observed.choiceReset = await radios.evaluateAll((all) =>
    all.map((e) => e.checked),
  );
  await radios.nth(1).check();
  await pin.click();
  await body.getByText('За другим продуктом').waitFor();
  await quiet();
  observed.owned = await body
    .getByText('За другим продуктом')
    .getAttribute('title');

  // Goal: a text typed before the metric, partial numbers, one save a pause.
  const goal = block('product-goal');
  const gets = [];
  const record = (request) => {
    if (request.method() === 'GET' && request.url().includes('/api/'))
      gets.push(new URL(request.url()).pathname);
  };
  page.on('request', record);
  const goalWrites = () =>
    writes.filter((w) => w.path.endsWith('/goal')).length;
  await goal.getByLabel('Условия цели').pressSequentially('Оплата', {
    delay: 30,
  });
  await quiet();
  await page.waitForTimeout(300);
  await quiet();
  observed.goalTyping = goalWrites();
  await goal.getByLabel('Показатель').selectOption('sales');
  await quiet();
  observed.movedText = await goal.getByLabel('Условия цели').inputValue();
  const budget = goal.getByLabel('Бюджет на весь период, ₽');
  await budget.focus();
  await page.keyboard.type('1');
  await page.keyboard.type('.');
  await page.waitForTimeout(100);
  await page.keyboard.type('5');
  observed.partial = await budget.inputValue();
  await blur();
  await quiet();
  await goal.getByLabel('Начало периода').fill('2027-01-11');
  await goal.getByLabel(/^Минимум продаж/).fill('21');
  await goal.getByLabel('Конец периода').fill('2027-02-07');
  await quiet();
  await page.waitForTimeout(300);
  await quiet();
  page.off('request', record);
  observed.goalGets = gets;
  observed.plan = await goal.innerText();
  const saveElsewhere = async (target) => {
    const current = await api(path + '/goal');
    await api(
      path + '/goal',
      'PUT',
      { metric: 'sales', mode: 'range', target },
      current.version,
    );
  };
  const target = goal.getByLabel(/^Минимум продаж/);
  const exact = (name) => goal.getByRole('button', { name, exact: true });
  await saveElsewhere('33');
  await target.fill('44');
  await blur();
  await goal.getByRole('alert').waitFor();
  observed.conflict = [await target.inputValue(), await target.isDisabled()];
  await exact('Показать сохранённую версию').click();
  observed.conflict.push(await target.inputValue());
  await exact('Заменить сохранённую версию моим черновиком').click();
  await goal.getByRole('alert').waitFor({ state: 'detached' });
  await quiet();
  observed.conflict.push((await api(path + '/goal')).target);
  await saveElsewhere('55');
  await target.fill('66');
  await blur();
  await exact('Отбросить черновик').click();
  await quiet();
  observed.conflict.push(await target.inputValue());

  // Another product: the pending goal edit is sent, its own data appears.
  await quiet();
  const switched = writes.length;
  await goal.getByLabel('Условия цели').fill('Не потерять');
  await page
    .getByLabel('Для какого продукта фиксируем данные?')
    .selectOption(second.id);
  await goal.getByText('Пока без плана').waitFor();
  await quiet();
  // The choice and the goal are saved side by side, in any order.
  writes.push(
    ...writes
      .splice(switched)
      .sort((x, y) => (x.path < y.path ? -1 : Number(x.path > y.path))),
  );
  observed.leftGoal = (await api(path + '/goal')).description;
  observed.otherGoal = await goal.getByLabel('Условия цели').inputValue();
  observed.otherOpen = await body.evaluate((details) => details.open);
  if (!observed.otherOpen) await body.locator(':scope > summary').click();
  await usp.waitFor();
  observed.otherOffers = await api(other + '/offers');
  observed.dialogs = dialogs;

  // A year the API refuses keeps the form alive with an error.
  const company = block('project-goal');
  await company.locator(':scope > summary').click();
  const deadline = company.locator('input[type="date"]').first();
  await deadline.fill('12027-01-01');
  await blur();
  observed.badYear = [
    await company.getByRole('alert').innerText(),
    await deadline.inputValue(),
  ];
  await quiet();
  await deadline.fill('2027-01-01');
  await blur();
  await quiet();
  observed.goodYear = (await api(root + '/goals')).active[0].deadline;

  // Going back while a field has the focus removes it without a blur save.
  await page.goto(origin + root + '/passport');
  await page.goto(origin + '/projects');
  await page.goBack();
  await page.waitForURL('**' + root + '/passport');
  await page
    .getByRole('link', { name: /Точка отсчёта/ })
    .first()
    .click();
  await body.waitFor();
  if (!(await body.evaluate((details) => details.open)))
    await body.locator(':scope > summary').click();
  await usp.waitFor();
  await quiet();
  await usp.fill('не сохранено');
  await page.goBack();
  await page.waitForURL('**' + root + '/passport');
  await body.waitFor({ state: 'detached' });
  await quiet();
  observed.unblurred = (await api(other + '/usp')).unified;
  await page.goForward();
  await body.waitFor();
  await usp.waitFor();
  await quiet();

  // Leaving: the first save is held, the second is queued by the blur of the
  // click on a link that unmounts the gate.
  await block('basic-info').locator(':scope > summary').click();
  const passport = block('basic-info').getByRole('link');
  await passport.waitFor();
  await quiet();
  let release;
  const held = new Promise((resolve) => (release = resolve));
  let holding = true;
  await page.route('**/api' + other + '/usp', async (route) => {
    if (holding && route.request().method() === 'PUT') {
      holding = false;
      await held;
    }
    await route.continue();
  });
  await usp.fill('первая');
  await blur();
  await usp.fill('вторая');
  await passport.click();
  await page.waitForURL('**' + root + '/passport');
  await body.waitFor({ state: 'detached' });
  release();
  for (let attempt = 0; attempt < 40; attempt++) {
    const { unified, version } = await api(other + '/usp');
    observed.left = { unified, version };
    if (unified === 'вторая') break;
    await page.waitForTimeout(100);
  }
  await quiet();
  observed.writes = writes;
  assert.deepEqual(errors, []);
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
  for (const press of ['pressJtbd', 'pressApprove'])
    assert.equal(react[press].same, true, press);
  assert.equal(react.jtbdConflict.value, 'из другого окна');
  assert.equal(react.typedText, 'Почти готово!');
  assert.equal(react.movedText, 'Оплата');
  assert.equal(react.partial, '1.5');
  assert.deepEqual(react.goalGets, []);
  assert.deepEqual(react.conflict, ['44', true, '33', '44', '55']);
  assert.equal(react.leftGoal, 'Не потерять');
  assert.equal(react.left.unified, 'вторая');
  // The one known difference: the typed client cannot express a five-digit
  // year, so Rust shows the same error without sending the refused request.
  const refused = react.writes.findIndex((write) => write.status === 422);
  assert.equal(react.writes[refused].path, '/api/projects/:id/goals');
  react.writes.splice(refused, 1);
  assert.deepEqual(rust, react);
  console.log('G00b2 journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
