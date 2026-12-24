// G02b behavior journey of the Gate 2 step editor and the VK values on the React
// reference and the Rust candidate against one isolated local API. The observed
// requests, bodies, statuses and values must be identical:
// - «Изменить» of a closed service, one open form on the page, Escape, a form
//   that is shown again after «Готово», fields focused without a frame;
// - an empty step name, a changed step with its own fields, a new step, whose
//   form keeps its text when «+ Добавить шаг» is pressed again;
// - deleting with and without data, «Отменить», the end of its 6 seconds;
// - a failed save, a save that ends after the editor is closed;
// - a step's own fields and the VK values: saved on blur only when changed, the
//   VK fields show the saved value until the answer; failures.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  openGate0,
  origins,
  register,
  withoutFrames,
} from './rust-g00-gate0-page.mjs';
import { openService } from './rust-g02-fixture.mjs';

const account = {
  email: `g02b-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 2',
};
const browser = await chromium.launch();
const SERVICES = '**/traffic-readiness/services/**';

async function journey(origin) {
  const { context, page, errors, writes, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const observed = {};
  const bodies = [];
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (request.method() === 'PUT' && pathname.includes('/traffic-readiness/'))
      bodies.push([
        pathname.split('/traffic-readiness/')[1],
        request.postDataJSON(),
      ]);
  });
  const button = (scope, name, at = 0) =>
    scope.getByRole('button', { name, exact: true }).nth(at);
  const toggle = (service) => service.locator(':scope > summary button');
  const row = (service, at) => service.locator('ol > li').nth(at);
  const what = (service) => service.locator('form textarea').first();
  const submit = (service) => service.locator('form button[type=submit]');
  const text = (service) => service.innerText();
  /** Tag, label and value of the focused element. */
  const focused = () =>
    page.evaluate(() => {
      const node = document.activeElement;
      return [
        node.tagName,
        node.closest('label')?.querySelector('span').innerText ??
          node.innerText.slice(0, 30),
        node.value ?? null,
      ];
    });
  const forms = () =>
    page.evaluate(() =>
      [...document.querySelectorAll('main form h5')].map((title) => [
        title.closest('details[id]').id,
        title.innerText,
        [...title.closest('form').querySelectorAll('textarea, input, select')]
          // The product picker has no form of its own here.
          .map((field) => field.value),
      ]),
    );
  /** Answer the next matching write with an error, or hold it until `release`. */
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
  const holdNext = async (url) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      url,
      async (route) => {
        await held;
        await route.continue();
      },
      { times: 1 },
    );
    return release;
  };

  await page.goto(origin + root + '/gates/traffic-readiness');
  await page.locator('#g2-group-company-site').waitFor({ timeout: 60000 });
  await quiet();

  // «Изменить» opens a closed service; its button does not close it again.
  const telegram = page.locator('#g2-company-telegram-ads');
  observed.toggled = [await telegram.evaluate((node) => node.open)];
  for (let i = 0; i < 3; i++) {
    await toggle(telegram).click();
    observed.toggled.push([
      await telegram.evaluate((node) => node.open),
      await toggle(telegram).innerText(),
      await text(telegram),
    ]);
  }

  // One form on the page; the first field has the focus at once.
  observed.focus = await withoutFrames(page, async () => {
    await button(row(telegram, 0), 'Изменить').click();
    return focused();
  });
  await what(telegram).fill('Не сохранено');
  const meta = page.locator('#g2-company-meta-ads');
  await toggle(meta).click();
  await button(meta, '+ Добавить шаг').click();
  observed.oneForm = await forms();
  await page.keyboard.press('Escape');
  observed.escaped = [await forms(), await focused()];

  // «Готово» of the service keeps the open form for the next «Изменить».
  await button(row(telegram, 1), 'Изменить').click();
  await what(telegram).fill('Не сохранено');
  await toggle(telegram).click();
  observed.closedWithForm = await forms();
  await toggle(telegram).click();
  observed.formAgain = await forms();

  // A blank name is refused by the browser, spaces by the form.
  await what(telegram).fill('');
  await submit(telegram).click();
  observed.blank = [await text(telegram.locator('form')), await focused()];
  await what(telegram).fill('   ');
  await submit(telegram).click();
  observed.spaces = [await text(telegram.locator('form')), await focused()];

  // A changed step with its own fields, while the save is on its way.
  await what(telegram).fill('  Проверьте кабинет ');
  await telegram.getByLabel('Справка (ссылка)').fill('https://example.com/a');
  for (let i = 0; i < 3; i++) await button(telegram, '+ Поле').click();
  await telegram.getByLabel('Название').nth(0).fill('Номер');
  await telegram.getByLabel('Тип').nth(0).selectOption('digits');
  await telegram.getByLabel('Название').nth(1).fill('Лишнее');
  await telegram.getByLabel('Тип').nth(2).selectOption('url');
  await button(telegram, 'Удалить поле', 1).click();
  observed.form = await forms();
  let release = await holdNext(SERVICES);
  await submit(telegram).click();
  await page.waitForFunction(
    () => document.querySelector('main form button[type=submit]').disabled,
  );
  observed.saving = await forms();
  release();
  await quiet();
  observed.saved = [await forms(), await text(telegram)];

  // A new step: another press keeps the typed text.
  await button(telegram, '+ Добавить шаг').click();
  await what(telegram).fill('Новый шаг проекта');
  await button(telegram, '+ Добавить шаг').click();
  observed.sameForm = await forms();
  // A refused save keeps the form and shows the error until the next one.
  await refuse(SERVICES);
  await submit(telegram).click();
  await telegram.getByRole('alert').waitFor();
  observed.refused = [
    await telegram.getByRole('alert').innerText(),
    await forms(),
  ];
  await submit(telegram).click();
  await quiet();
  observed.added = await text(telegram);

  // The step's own fields: saved on blur, only when changed.
  await toggle(telegram).click();
  const number = telegram.getByLabel('Номер');
  await number.focus();
  await number.blur();
  await number.fill('42');
  await number.blur();
  await quiet();
  await refuse(SERVICES);
  await telegram.getByLabel('Поле', { exact: true }).fill('https://x.ru');
  await telegram.getByLabel('Поле', { exact: true }).blur();
  await quiet();
  observed.fields = await telegram.evaluate((node) =>
    [...node.querySelectorAll('li input')].map((field) => [
      field.type,
      field.inputMode,
      field.pattern,
      field.value,
      field.checked,
    ]),
  );
  observed.fieldText = await text(telegram);

  // Deleting a step with a value asks first; the question is one at a time.
  await toggle(telegram).click();
  observed.confirm = await withoutFrames(page, async () => {
    await button(row(telegram, 1), 'Удалить').click();
    return [await focused(), await text(telegram)];
  });
  await page.keyboard.press('Escape');
  observed.confirmEscaped = await text(telegram);
  await button(row(telegram, 1), 'Удалить').click();
  await button(row(telegram, 1), 'Удалить', 1).click();
  await telegram.getByRole('status').waitFor();
  observed.deleted = await text(telegram);
  await button(telegram, 'Отменить').click();
  await quiet();
  observed.restored = await text(telegram);
  // Without data: at once. The toast ends after 6 seconds.
  await button(row(telegram, 0), 'Удалить').click();
  await telegram.getByRole('status').waitFor();
  const shown = Date.now();
  await telegram
    .getByRole('status')
    .waitFor({ state: 'detached', timeout: 9000 });
  const lasted = Date.now() - shown;
  assert(lasted > 5000 && lasted < 7500, `the toast lasted ${lasted} ms`);
  observed.expired = await text(telegram);

  // The save ends after the editor is closed: the step is saved, its form is
  // still the open one.
  await button(row(telegram, 0), 'Изменить').click();
  await what(telegram).fill('Сохранено после закрытия');
  release = await holdNext(SERVICES);
  await submit(telegram).click();
  await toggle(telegram).click();
  release();
  await quiet();
  observed.savedClosed = await text(telegram);
  await toggle(telegram).click();
  observed.stillOpen = await forms();
  await button(telegram, 'Отмена').click();
  await toggle(telegram).click();

  // A group without steps.
  const leads = page.locator('#g2-company-leads');
  await toggle(leads).click();
  observed.groups = await text(leads);

  // VK: the field shows the saved value until the answer.
  const ads = await openService(page, 'company-vk-ads');
  const vk = await openService(page, 'company-vk');
  const cabinet = ads.getByLabel('Название или ID кабинета');
  const state = (field) =>
    field.evaluate((node) => [node.value, node.disabled]);
  await cabinet.focus();
  await cabinet.blur();
  release = await holdNext('**/traffic-readiness/vk');
  await cabinet.fill(' 12345678 ');
  await cabinet.blur();
  await page.waitForFunction(
    () =>
      document.querySelector('#g2-company-vk-ads input[type=text]').disabled,
  );
  observed.vkPending = await state(cabinet);
  release();
  await quiet();
  observed.vkSaved = [await state(cabinet), await text(ads)];
  await refuse('**/traffic-readiness/vk');
  await cabinet.fill('другой');
  await cabinet.blur();
  await quiet();
  observed.vkRefused = [await state(cabinet), await text(ads)];
  await cabinet.fill('');
  await cabinet.blur();
  await quiet();
  observed.vkCleared = [await state(cabinet), await text(ads)];

  const use = vk.locator('select');
  release = await holdNext('**/traffic-readiness/vk');
  await use.selectOption('no');
  await page.waitForFunction(
    () => document.querySelector('#g2-company-vk select').disabled,
  );
  observed.usePending = await state(use);
  release();
  await quiet();
  observed.useSaved = [await state(use), await text(vk)];
  await refuse('**/traffic-readiness/vk');
  await use.selectOption('yes');
  await quiet();
  observed.useRefused = [await state(use), await text(vk)];
  await vk.getByLabel('Причина «Не требуется»').fill('Только услуги');
  await vk.getByLabel('Причина «Не требуется»').blur();
  await quiet();
  observed.reason = await text(vk);
  await use.selectOption('');
  await quiet();
  observed.undecided = [await state(use), await text(vk)];

  // A field that is removed with its page loses the focus too: the text which
  // was being typed is dropped. The link is followed without moving the focus.
  const leave = async () => {
    const path = root + '/gates/starting-point';
    await page.evaluate(
      (href) => document.querySelector(`a[href="${href}"]`).click(),
      path,
    );
    await page.waitForURL('**' + path);
    await quiet();
    await page.goBack();
    await page.locator('#g2-group-company-site').waitFor();
    await quiet();
  };
  await cabinet.fill('Не дописано');
  await leave();
  await openService(page, 'company-vk-ads');
  observed.left = [await state(cabinet), await text(ads)];
  const own = (await openService(page, 'company-telegram-ads')).getByLabel(
    'Номер',
  );
  await own.fill('77');
  await leave();
  await openService(page, 'company-telegram-ads');
  observed.left.push(await state(own));

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await context.close();
  // Ids made in the browser are numbered in the order they appear.
  const ids = [];
  return JSON.parse(
    JSON.stringify(observed).replace(
      /\b(custom|field)_[0-9a-f]{32}\b/g,
      (id, kind) => {
        if (!ids.includes(id)) ids.push(id);
        return `${kind}_${ids.indexOf(id)}`;
      },
    ),
  );
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.focus[1], 'Что сделать');
  assert.equal(react.oneForm.length, 1);
  assert.equal(react.formAgain.length, 1);
  assert.equal(react.sameForm[0][2][0], 'Новый шаг проекта');
  assert.equal(react.confirm[0][1], 'Отмена');
  assert.equal(react.stillOpen.length, 1);
  assert.deepEqual(react.vkPending, ['', true]);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G02b journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
