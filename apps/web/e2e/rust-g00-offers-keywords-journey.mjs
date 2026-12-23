// G00b behavior journey of «Оффер и CTA» and «Фундамент ключевых слов» on the
// React reference and the Rust candidate against one isolated local API. The
// observed requests, statuses, files, dialogs and values must be identical.
// - offers: add, serial blur saves, a segment choice that saves at once, a
//   conflict, and buttons pressed while the save refreshes the project;
// - keywords: generate, add with focus on the new row, edit, confirm, remove,
//   conflict, a draft typed during a refresh;
// - CSV: exported name and bytes, wrong type, empty file, cancel, add,
//   dismissed and accepted replacement;
// - leaving the gate: a phrase queued behind a running save is still sent.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import {
  openGate0,
  origins,
  pressDuringRefresh,
  register,
  withoutFrames,
} from './rust-g00-gate0-page.mjs';

const account = {
  email: `g00b-journey-${randomUUID()}@example.com`,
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
  } = await openGate0(browser, origin, account, 'Ателье «Нить» 24/7');
  const observed = {};
  const slowClick = (locator) => pressDuringRefresh(page, root, quiet, locator);
  const dialogs = [];
  let accept = true;
  page.on('dialog', (dialog) => {
    dialogs.push(`${dialog.type()}: ${dialog.message()}`);
    return accept ? dialog.accept() : dialog.dismiss();
  });
  await api(root + '/segments', 'POST', { name: 'Невесты' });
  await api(
    root + '/positioning',
    'PUT',
    {
      category: null,
      key_difference: null,
      basis: null,
      unified: 'Пошив свадебных платьев с примеркой',
    },
    0,
  );

  await page.goto(origin + root + '/gates/starting-point');
  await block('offer').waitFor({ timeout: 60000 });
  await block('offer').locator(':scope > summary').click();
  await settle();
  const offers = block('offer');
  await offers.getByRole('button', { name: '+ Добавить оффер' }).click();
  await offers.getByLabel('Рациональное', { exact: true }).waitFor();
  await quiet();
  // Two quick edits: the second is sent with the version of the first.
  await offers.getByLabel('Рациональное', { exact: true }).fill('Примерка');
  await offers.getByLabel('Основной CTA').fill('  Записаться  ');
  observed.preview = await offers
    .locator('span[aria-hidden="true"]')
    .allInnerTexts();
  await blur();
  await offers.getByRole('status').getByText('Сохранено').waitFor();
  await quiet();
  await offers.getByRole('combobox').selectOption({ label: 'Невесты' });
  await offers.getByRole('status').getByText('Сохранено').waitFor();
  await quiet();
  const [offer] = await api(root + '/offers');
  observed.offer = {
    rational: offer.rational,
    cta: offer.cta_primary,
    segment: !!offer.segment_id,
    version: offer.version,
  };
  await offers.getByLabel('Социальное', { exact: true }).fill('Отзывы');
  observed.pressAdd = await slowClick(
    offers.getByRole('button', { name: '+ Добавить оффер' }),
  );
  await offers.getByText('Оффер 2', { exact: true }).waitFor();
  await quiet();
  observed.offerCount = await offers.getByText(/из 5 активных/).innerText();
  observed.openOffers = await offers
    .locator('details')
    .evaluateAll((all) => all.map((d) => d.open));
  const [first] = await api(root + '/offers');
  await api(
    `${root}/offers/${first.id}`,
    'PATCH',
    { unified: 'Из другого окна' },
    first.version,
  );
  const unified = offers.getByLabel('Единый оффер компании').first();
  await unified.fill('Моя правка');
  await blur();
  await offers.getByText(/Оффер изменили в другом окне/).waitFor();
  await quiet();
  observed.offerConflict = await unified.inputValue();
  await unified.fill('Повтор');
  await blur();
  await quiet();
  observed.offerAfter = {
    alerts: await offers.getByRole('alert').count(),
    unified: (await api(root + '/offers'))[0].unified,
  };

  await block('keyword-foundation').locator(':scope > summary').click();
  await settle();
  const list = block('keyword-foundation');
  const phrases = list.getByLabel('Ключевая фраза');
  const values = () => phrases.evaluateAll((all) => all.map((e) => e.value));
  await list.getByRole('button', { name: 'Сгенерировать кандидатов' }).click();
  await phrases.first().waitFor();
  await quiet();
  observed.generated = await values();
  observed.lastRun = await list.getByText(/Последний запуск/).innerText();
  await withoutFrames(page, async () => {
    await list.getByRole('button', { name: '+ Добавить вручную' }).click();
    await page.waitForFunction(
      () =>
        document.activeElement?.matches(
          '#gate0-block-keyword-foundation li *',
        ) && document.activeElement.value === '',
      null,
      { polling: 50, timeout: 10000 },
    );
  });
  await quiet();
  observed.focusedRow = await phrases.evaluateAll((all) =>
    all.indexOf(document.activeElement),
  );
  // Typed into the focused row; pressing «Подтвердить» of another saves it.
  await page.keyboard.type('ателье, на дому');
  observed.pressConfirm = await slowClick(
    list.getByRole('button', { name: '✓ Подтвердить' }).first(),
  );
  await quiet();
  observed.counts = await list
    .getByText(/предложено|подтверждено/)
    .allInnerTexts();
  // Text typed while the refresh of the previous save runs stays.
  const refreshed = page.waitForResponse(
    (r) => r.request().method() === 'GET' && r.url().endsWith('/keywords'),
  );
  await phrases.nth(1).fill('пошив платья');
  await phrases.nth(2).focus();
  await page.keyboard.press('End');
  await page.keyboard.type(' а');
  await refreshed;
  await quiet();
  await page.keyboard.type('б');
  await blur();
  await quiet();
  observed.edited = await values();
  const remove = list.getByLabel('Удалить ключевую фразу').first();
  await phrases.nth(1).fill('пошив платья срочно');
  observed.pressRemove = await slowClick(remove);
  await quiet();
  observed.removed = await values();
  const { keywords } = await api(root + '/keywords');
  await api(
    `${root}/keywords/${keywords[0].id}`,
    'PATCH',
    { value: 'из другого окна' },
    keywords[0].version,
  );
  await phrases.first().fill('моя правка');
  await blur();
  await list.getByText(/Фразу изменили в другом окне/).waitFor();
  await quiet();
  observed.keywordConflict = await phrases.first().inputValue();

  const [file] = await Promise.all([
    page.waitForEvent('download'),
    list.getByRole('button', { name: 'Экспорт CSV' }).click(),
  ]);
  observed.exported = {
    name: file.suggestedFilename().replace(/[0-9a-f-]{36}/, ':id'),
    text: await readFile(await file.path(), 'utf8'),
  };
  const choose = (name, text) =>
    list
      .locator('input[type="file"]')
      .setInputFiles({ name, mimeType: 'text/csv', buffer: Buffer.from(text) });
  const table =
    '\uFEFFЗапрос;Показы\r\nПлатье "мини";1\r\nплатье мини;2\r\nЁлка;3\r\nИтого;6\r\nпосле;1';
  await choose('фразы.txt', table);
  await choose('пусто.csv', '\n;;\n');
  await page.waitForTimeout(300);
  const modal = page.getByRole('dialog');
  await choose('фразы.csv', table);
  observed.importDialog = await modal.innerText();
  await page.keyboard.press('Escape');
  await modal.waitFor({ state: 'detached' });
  await choose('фразы.csv', table);
  await modal.getByRole('button', { name: /Добавить к существующим/ }).click();
  await modal.waitFor({ state: 'detached' });
  await quiet();
  observed.added = await values();
  await choose('фразы.csv', table);
  const replace = modal.getByRole('button', { name: /Заменить полностью/ });
  accept = false;
  await replace.click();
  observed.dialogKept = await modal.isVisible();
  accept = true;
  await replace.click();
  await modal.waitFor({ state: 'detached' });
  await quiet();
  observed.replaced = await values();
  observed.dialogs = dialogs;

  // Leaving: the first save is held, the second is queued by the blur of the
  // click on a link that unmounts the gate.
  await block('basic-info').locator(':scope > summary').click();
  const passport = block('basic-info').getByRole('link');
  await passport.waitFor();
  await quiet();
  let release;
  const held = new Promise((resolve) => (release = resolve));
  let holding = true;
  await page.route('**/api' + root + '/keywords/*', async (route) => {
    if (holding) {
      holding = false;
      await held;
    }
    await route.continue();
  });
  await phrases.first().fill('первая');
  await blur();
  await phrases.first().fill('вторая');
  await passport.click();
  await page.waitForURL('**' + root + '/passport');
  await list.waitFor({ state: 'detached' });
  release();
  for (let attempt = 0; attempt < 40; attempt++) {
    const [row] = (await api(root + '/keywords')).keywords;
    observed.left = { value: row.value, version: row.version };
    if (row.value === 'вторая') break;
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
  for (const press of ['pressAdd', 'pressConfirm', 'pressRemove'])
    assert.equal(react[press].same, true, press);
  assert.equal(react.offerConflict, 'Из другого окна');
  assert.equal(react.keywordConflict, 'из другого окна');
  assert.equal(react.left.value, 'вторая');
  assert.equal(react.dialogs.length, 4);
  assert.deepEqual(rust, react);
  console.log('G00b journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
