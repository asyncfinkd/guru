// G00c behavior journey of the marketing system and the spreadsheet import on
// the React reference and the Rust candidate against one isolated local API.
// The observed requests, bodies, statuses, dialogs and values must be identical:
// - pages: add, name, «Из названия» with a taken address, type and category,
//   remove, the cleared address, the hub name;
// - legal answers, tools and channels: status, CRM, add, remove, prompt;
// - intents by keyboard: a choice shown only after the answer, a failed one,
//   reset, and every panel opening and closing together;
// - two quick edits, a conflict, a failed save, focus while a save refreshes;
// - the link from a segment to its Gate 1 portrait;
// - leaving the gate with a queued save;
// - XLSX and XLS import for the company and a product, an unreadable file and a
//   failed request.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';

const account = {
  email: `g00c-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 0',
};
const browser = await chromium.launch();
const fixture = (name) =>
  new URL(`./fixtures/${name}`, import.meta.url).pathname;
const PATH = '/marketing-system';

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
  const dialogs = [];
  let answer = true;
  page.on('dialog', (dialog) => {
    dialogs.push(`${dialog.type()}: ${dialog.message()}`);
    return answer === false
      ? dialog.dismiss()
      : dialog.accept(answer === true ? undefined : answer);
  });
  const ids = new Map();
  /** Ids differ between the sides: name them in the order they appear. */
  const stable = (value) =>
    JSON.parse(
      JSON.stringify(value).replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, (id) => {
        if (!ids.has(id)) ids.set(id, `id-${ids.size}`);
        return ids.get(id);
      }),
    );
  const bodies = [];
  page.on('request', (request) => {
    if (request.method() === 'PUT' && request.url().endsWith(root + PATH)) {
      const { platform, infra, channels } = request.postDataJSON();
      // React leaves out an unset value where Rust sends null.
      const clean = (value) =>
        JSON.parse(JSON.stringify(value), (key, v) =>
          v && typeof v === 'object' && !Array.isArray(v)
            ? Object.fromEntries(
                Object.entries(v)
                  .filter(([, item]) => item !== null)
                  .sort(([a], [b]) => (a < b ? -1 : 1)),
              )
            : v,
        );
      bodies.push(
        stable(
          clean({
            platform,
            infra: infra.filter((row) => row.status || row.comment || !row.key),
            channels: channels.filter((row) => row.status || !row.key),
          }),
        ),
      );
    }
  });
  const category = await api(root + '/categories', 'POST', { name: 'Платья' });
  const product = await api(root + '/products', 'POST', {
    name: 'Свадебное платье',
    primary_category_id: category.id,
  });
  stable([category.id, product.id]);
  await api(root + '/product-selection', 'PUT', {
    category_id: category.id,
    product_id: product.id,
    uncategorized: false,
  });
  const profile = await api(root + '/profile');
  await api(
    root + '/profile',
    'PUT',
    {
      niche: null,
      website: 'https://shop.example.com/start',
      geography: null,
      description: null,
      timezone: profile.timezone,
    },
    profile.version,
  );

  // One of two segments has a Gate 1 portrait.
  const segment = await api(root + '/segments', 'POST', { name: 'Невесты' });
  await api(root + '/segments', 'POST', { name: 'Мамы' });
  await api(root + '/target-audience/segments', 'POST', {
    company_segment_id: segment.id,
  });
  const { sources } = await api(root + '/target-audience');
  const linked = sources.find((source) => source.id === segment.id);
  assert(linked.portrait_id);
  stable([segment.id, linked.portrait_id, root]);
  await page.addInitScript(() => {
    window.g00Stored = [];
    const { setItem } = Storage.prototype;
    Storage.prototype.setItem = function (key, value) {
      if (/audience/.test(key))
        window.g00Stored.push([this === sessionStorage, key, value]);
      return setItem.call(this, key, value);
    };
  });
  await page.goto(origin + root + '/gates/starting-point');
  await block('segmentation').waitFor({ timeout: 60000 });
  await block('segmentation').locator(':scope > summary').click();
  const portrait = page.getByRole('button', {
    name: 'Открыть связанный портрет',
  });
  await portrait.waitFor();
  observed.portraits = await block('segmentation')
    .locator('p', { hasText: 'Портрет ЦА' })
    .allInnerTexts();
  await portrait.click();
  await page.waitForURL('**/gates/analytics');
  observed.portraitRequest = stable(
    await page.evaluate(() => window.g00Stored.slice(0, 2)),
  );
  await quiet();

  await page.goto(origin + root + '/gates/starting-point');
  await block('marketing-system').waitFor({ timeout: 60000 });
  await block('marketing-system').locator(':scope > summary').click();
  await settle();
  const body = block('marketing-system');
  await body.getByText('Платформа · Компания').waitFor();
  await quiet();

  // Pages. The first address is taken by the category.
  const url = (name) =>
    body.getByLabel(`URL страницы «${name}»`, { exact: true });
  const fromName = (name) =>
    body.getByRole('button', {
      name: `Сформировать SEO-адрес страницы «${name}»`,
      exact: true,
    });
  await fromName('Платья').click();
  await quiet();
  observed.categoryUrl = await url('Платья').inputValue();
  await body
    .getByRole('button', { name: '+ Добавить страницу' })
    .first()
    .click();
  await quiet();
  const name = body.getByLabel('Название страницы').nth(1);
  await name.pressSequentially('Платья');
  observed.typing = {
    focused: await name.evaluate((e) => e === document.activeElement),
    offered: await fromName('Платья').count(),
  };
  await fromName('Платья').click();
  await quiet();
  observed.pageUrl = await url('Платья').last().inputValue();
  await name.fill('Щётки & Co');
  await blur();
  await quiet();
  await body
    .getByLabel('Тип', { exact: true })
    .selectOption({ label: 'Товар' });
  await quiet();
  await body
    .getByLabel('Категория товара')
    .selectOption({ label: 'Категория · Платья' });
  await quiet();
  observed.pageRow = await body
    .locator('tr[data-platform-page="Щётки & Co"]')
    .evaluate((row) => ({
      text: row.innerText.replace(/\s+/g, ' '),
      previous: row.previousElementSibling.innerText.split('\n')[0],
    }));
  await url('Платья').first().fill('');
  await blur();
  await quiet();
  observed.cleared = await fromName('Платья').count();
  await body.getByLabel('Название страницы').first().fill('  ');
  await blur();
  await quiet();
  observed.hub = await body
    .getByLabel('Название страницы')
    .first()
    .inputValue();
  await body
    .getByRole('button', { name: '+ Добавить страницу' })
    .last()
    .click();
  await quiet();
  observed.pages = await body.locator('[data-platform-page]').count();
  await body.getByRole('button', { name: 'Удалить страницу' }).last().click();
  await quiet();
  observed.pagesLeft = await body.locator('[data-platform-page]').count();

  // Legal answers bring new questions and move rows.
  const summary = body.getByText(/^Условия проекта заполнены/);
  await summary.click();
  const question = (label) => body.getByLabel(label);
  await question('Сайт обрабатывает персональные данные?').selectOption({
    label: 'Да',
  });
  await quiet();
  await question('Каково основание обработки?').selectOption({
    label: 'Используем согласие',
  });
  await quiet();
  await question('Кто покупает товары или услуги?').selectOption('b2c');
  await quiet();
  observed.questions = await body
    .locator('fieldset label > span')
    .allInnerTexts();
  observed.legal = await body
    .getByText(/^Требуется: /)
    .first()
    .innerText();
  await question('Сайт обрабатывает персональные данные?').selectOption('');
  await quiet();
  observed.fewer = await body.locator('fieldset label > span').allInnerTexts();
  await body
    .getByRole('button', { name: /^Когда нужна страница «Оплата»/ })
    .click();
  observed.help = await body.locator('#legal-help-payment').isVisible();

  // Tools and channels.
  await body
    .getByLabel('Статус: Яндекс Метрика')
    .selectOption({ label: 'Не требуется' });
  await quiet();
  observed.unused = await body
    .getByText(/^Неиспользуемые инструменты/)
    .allInnerTexts();
  await body.getByPlaceholder('Система приёма заявок').fill('Битрикс24');
  await blur();
  await quiet();
  const addTool = body.getByRole('button', { name: '+ Добавить инструмент' });
  answer = false;
  await addTool.click();
  answer = '   ';
  await addTool.click();
  answer = '  Чат-бот  ';
  await addTool.click();
  await quiet();
  answer = true;
  await body.getByLabel('Статус: Чат-бот').selectOption('works');
  await quiet();
  await body
    .getByRole('button', { name: '+ Добавить канал', exact: true })
    .click();
  await quiet();
  // Two quick edits: the second is sent with the version of the first.
  await body.getByLabel('Название канала').fill('Рекомендации');
  await body.getByLabel('Роль / назначение').fill('Партнёры');
  await blur();
  await quiet();
  observed.working = await body.getByText(/ из \d+ работают$/).allInnerTexts();
  await body.getByRole('button', { name: 'Удалить Чат-бот' }).click();
  await quiet();
  observed.removed = await body.getByLabel('Статус: Чат-бот').count();
  // Typing goes on while a save refreshes the project.
  const channel = body.getByLabel('Название канала');
  await channel.fill('Рекомендации салонов');
  await channel.evaluate((node) => {
    window.g00Channel = node;
  });
  await body.getByLabel('Платформа', { exact: true }).fill('Салоны');
  await quiet();
  observed.kept = {
    platform: await body
      .getByLabel('Платформа', { exact: true })
      .evaluate((e) => [e.value, e === document.activeElement]),
    channel: await channel.evaluate((node) => node === window.g00Channel),
  };
  await blur();
  await quiet();

  // Intents. A mouse press inside one panel is outside the others, which
  // closes them all, so the choice works from the keyboard only.
  const press = async (locator) => {
    await locator.focus();
    await locator.press('Enter');
  };
  const badge = (title) =>
    body.getByRole('button', {
      name: new RegExp(`^Интент страницы ${title}`),
    });
  const panels = page.getByRole('dialog');
  await badge('О нас').click();
  observed.panels = await panels.count();
  const box = await panels.last().boundingBox();
  await page.mouse.click(box.x + 20, box.y + 20);
  observed.panelsAfterMouse = await panels.count();
  await press(badge('О нас'));
  const about = page.getByRole('dialog', { name: 'О нас / история бренда' });
  await press(about.getByRole('button', { name: 'Изменить' }));
  const primary = about.getByRole('combobox');
  const boxes = () =>
    about
      .getByRole('checkbox')
      .evaluateAll((all) => all.map((e) => [e.checked, e.disabled]));
  let release;
  const gate = new Promise((resolve) => (release = resolve));
  await page.route('**/api' + root + PATH, async (route) => {
    if (route.request().method() === 'PUT') await gate;
    await route.continue();
  });
  await primary.selectOption('transactional');
  await page.waitForTimeout(200);
  observed.intentPending = [await primary.inputValue(), await boxes()];
  release();
  await quiet();
  await page.unroute('**/api' + root + PATH);
  observed.intent = [
    await primary.inputValue(),
    await boxes(),
    await badge('О нас').innerText(),
  ];
  const secondary = about.getByRole('checkbox');
  await secondary.first().focus();
  await secondary.first().press('Space');
  await quiet();
  observed.secondary = await boxes();
  await page.route('**/api' + root + PATH, (route) =>
    route.request().method() === 'PUT' ? route.abort() : route.continue(),
  );
  await secondary.last().focus();
  await secondary.last().press('Space');
  await quiet();
  await page.unroute('**/api' + root + PATH);
  observed.intentFailed = [
    await boxes(),
    await body.getByRole('alert').innerText(),
  ];
  await page.keyboard.press('Escape');
  observed.panelsClosed = await panels.count();
  await press(badge('О нас'));
  await press(about.getByRole('button', { name: 'Вернуть автоопределение' }));
  await quiet();
  observed.reset = await badge('О нас').innerText();
  await page.keyboard.press('Escape');

  // A conflict loads the other window's version.
  const system = await api(root + PATH);
  const { hub_name: _, ...platform } = system.platform;
  await api(
    root + PATH,
    'PUT',
    {
      platform: { ...platform, hub_name: 'Из другого окна' },
      infra: system.infra.map((row) => ({
        key: row.key,
        name: row.key ? null : row.name,
        status: row.status,
        comment: row.comment,
      })),
      channels: system.channels
        .filter((row) => row.key)
        .map((row) => ({ key: row.key, status: row.status })),
    },
    system.version,
  );
  await body.getByPlaceholder('Система приёма заявок').fill('Моя правка');
  await blur();
  await body.getByText(/Данные изменили в другом окне/).waitFor();
  await quiet();
  observed.conflict = {
    hub: await body.getByLabel('Название страницы').first().inputValue(),
    crm: await body.getByPlaceholder('Система приёма заявок').inputValue(),
    channels: await body.getByLabel('Название канала').count(),
  };
  await body.getByPlaceholder('Система приёма заявок').fill('amoCRM');
  await blur();
  await quiet();
  observed.alerts = await body.getByRole('alert').count();

  // Spreadsheets.
  const list = block('keyword-foundation');
  await list.locator(':scope > summary').click();
  await block('product').locator(':scope > summary').click();
  await settle();
  await quiet();
  const uploads = [];
  page.on('request', (request) => {
    if (request.url().endsWith('/api/spreadsheet/rows'))
      uploads.push(request.headers()['content-type']);
  });
  const importBook = async (scope, name, mode) => {
    await scope.locator('input[type="file"]').setInputFiles(fixture(name));
    const modal = page.getByRole('dialog');
    await modal.waitFor();
    const text = await modal.innerText();
    await modal.getByRole('button', { name: mode }).click();
    await modal.waitFor({ state: 'detached' });
    await quiet();
    return text;
  };
  const phrases = async (path) =>
    (await api(path)).keywords.map((k) => [k.value, k.source, k.status]);
  observed.xlsx = await importBook(list, 'g00-keywords.xlsx', /^Добавить/);
  observed.companyPhrases = await phrases(root + '/keywords');
  observed.xls = await importBook(
    block('product'),
    'g00-keywords.xls',
    /^Заменить/,
  );
  observed.productPhrases = await phrases(
    `${root}/products/${product.id}/keywords`,
  );
  const input = list.locator('input[type="file"]');
  const broken = (name) =>
    input.setInputFiles({
      name,
      mimeType: 'application/octet-stream',
      buffer: Buffer.from('not a workbook'),
    });
  await broken('сломан.xlsx');
  await quiet();
  await page.route('**/api/spreadsheet/rows', (route) => route.abort());
  await broken('нет сети.XLS');
  await quiet();
  observed.dialogCount = await page.getByRole('dialog').count();
  observed.uploads = uploads;
  observed.dialogs = dialogs;

  // Leaving: the first save is held, the second is queued by the blur of the
  // click on the link that unmounts the gate.
  let let_go;
  const held = new Promise((resolve) => (let_go = resolve));
  let holding = true;
  await page.route('**/api' + root + PATH, async (route) => {
    if (holding && route.request().method() === 'PUT') {
      holding = false;
      await held;
    }
    await route.continue();
  });
  const crm = body.getByPlaceholder('Система приёма заявок');
  await crm.fill('первая');
  await blur();
  await crm.fill('вторая');
  await body.getByRole('link', { name: 'Платья ↗' }).click();
  await page.waitForURL('**' + root + '/passport');
  await body.waitFor({ state: 'detached' });
  let_go();
  await quiet();
  observed.left = (await api(root + PATH)).infra.find(
    (row) => row.key === 'crm',
  ).comment;
  observed.bodies = bodies;
  observed.writes = writes;
  assert.deepEqual(errors, []);
  await context.close();
  return observed;
}

try {
  await register(browser, account);
  const sides = process.env.GURU_G00_SELF
    ? [origins.react, origins.react]
    : [origins.react, origins.rust];
  const [react, rust] = await Promise.all(sides.map(journey));
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.categoryUrl, 'https://shop.example.com/platya');
  assert.equal(react.pageUrl, 'https://shop.example.com/platya-2');
  assert.equal(react.conflict.hub, 'Из другого окна');
  assert.equal(react.left, 'вторая');
  assert.equal(react.companyPhrases.length, 4);
  assert.equal(react.productPhrases.length, 3);
  assert(react.panels > 1 && react.panelsAfterMouse === 0);
  assert.deepEqual(react.kept.platform, ['Салоны', true]);
  assert.deepEqual(rust, react);
  console.log('G00c journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
