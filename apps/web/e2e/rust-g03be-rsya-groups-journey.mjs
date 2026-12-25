// G03Be behavior journey of «Яндекс Директ / РСЯ · Продукт/Услуга» with its
// first step on the React reference and the Rust candidate against one isolated
// local API. The observed requests, bodies, statuses and values must be
// identical. The step «Запуск» comes later and stays closed.
// - the only card of its row opens with it; opening the card by hand starts the
//   first group;
// - groups: added, opened, copied, fixed, freed and removed; held and refused;
// - the audience: a draft until it is saved, phrases switched off and suggested,
//   a refusal;
// - ads: headings, texts, the button, callouts and quick links with the empty
//   rows of the page;
// - pictures: uploaded, replaced, by a link, renamed, refused by their format,
//   size and by the API, the preview;
// - the link to the comparison of Gate 1; what is remembered.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { PICTURE, png, servePictures } from './rust-g01b-fixture.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import { control, seedPhrases, setChannels } from './rust-g03-fixture.mjs';

const account = {
  email: `g03be-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка РСЯ',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await servePictures(page);
  const { first, second } = await seedProducts(api, root);
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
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
      bodies.push([
        request.method(),
        path,
        path.startsWith('/site-images')
          ? request.postDataBuffer()?.length
          : request.postDataJSON(),
      ]);
    else if (/paid-tools|visualization|sidebar/.test(path)) reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const block = page.locator('#g4-product-paid-tools');
  const card = page.locator('#g4-product-direct-rsya');
  const row = block.locator('details', { has: card }).first();
  const groups = card.locator('section', {
    has: page.locator(
      ':scope > div > button[aria-label^="Развернуть группу"], :scope > div > button[aria-label^="Свернуть группу"]',
    ),
  });
  const group = groups.first();
  const ads = (scope) =>
    scope.locator('fieldset > section.rounded-lg', {
      has: page.getByText('Основная ссылка', { exact: true }),
    });
  const ad = ads(group).first();
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true }).first();
  const press = async (scope, name) => {
    await button(scope, name).click();
    await quiet();
  };
  const controls = (scope) =>
    scope.evaluate((node) =>
      [...node.querySelectorAll('button, input, select, textarea, a, img')].map(
        (control) => [
          control.matches('select')
            ? [...control.options].map((option) => option.text)
            : [control.innerText, control.placeholder, control.maxLength],
          control.type === 'file' ? control.accept : control.value,
          control.matches(':disabled'),
          [
            'aria-label',
            'aria-expanded',
            'aria-pressed',
            'title',
            'href',
            'alt',
          ]
            .map((name) => control.getAttribute(name))
            .join('|'),
        ],
      ),
    );
  const look = async (scope) => [
    await scope.innerText(),
    await controls(scope),
  ];
  const opened = () =>
    block.evaluate((node) =>
      [...node.querySelectorAll('details')]
        .filter(
          (item) => !item.closest('#g4-product-direct-search, #g4-product-vk'),
        )
        .map((item) => [item.id, item.open]),
    );
  const visit = async (parts = [row, card]) => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    const plan = page.locator('#g4-product-plan');
    await plan
      .locator('[data-plan-direction]')
      .first()
      .waitFor({ state: 'attached', timeout: 60000 });
    for (const part of [plan, block, ...parts]) {
      await part.waitFor();
      if (!(await part.evaluate((node) => node.open)))
        await part.locator(':scope > summary').click();
    }
    await quiet();
  };
  const save = async (field, value) => {
    await field.fill(value);
    await field.press('Tab');
    await quiet();
  };
  /** Holds the next write of `path` until released, or refuses it. */
  const nextWrite = async (path, refused) => {
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    await page.route(
      `**/api${root}/${path}`,
      async (route) => {
        if (route.request().method() === 'GET') return route.fallback();
        await held;
        if (!refused) return route.continue();
        await route.fulfill({
          status: 422,
          json: {
            error: { code: 'validation', message: refused, field: 'value' },
          },
        });
      },
      { times: 1 },
    );
    return release;
  };
  const rsya = `products/${first}/implementation/rsya/`;

  // The only card of the row, without a JTBD.
  await setChannels(api, root, { 'direct-master': 'not_needed' });
  await visit([]);
  read();
  await row.locator(':scope > summary').click();
  await quiet();
  observed.single = [await opened(), await look(card), read()];
  await visit([]);
  observed.singleRemembered = await opened();
  await setChannels(api, root, {});
  await seedPhrases(api, root, first);
  await visit([row]);
  observed.closed = [await opened(), await look(row)];
  read();
  await card.locator(':scope > summary').click();
  await quiet();
  observed.seeded = [await look(card), read()];
  await card.locator(':scope > summary').click();
  await card.locator(':scope > summary').click();
  await quiet();
  observed.seededOnce = await look(card);

  // Groups.
  const choice = card.getByLabel('— выберите JTBD для новой группы —', {
    exact: true,
  });
  await choice.selectOption({ index: 1 });
  let release = await nextWrite(rsya + 'groups');
  await button(card, '+ Добавить группу').click();
  await page.waitForTimeout(300);
  observed.adding = await look(card);
  release();
  await quiet();
  observed.added = [await look(card), read()];
  await press(group, 'Развернуть группу 1');
  observed.opened = await look(group);
  await save(control(group, 'Название группы'), 'Невесты');
  observed.named = [await look(group), read()];
  await save(control(group, 'Интересы и привычки'), 'свадьба\nплатья');
  await save(control(group, 'Название группы'), '');
  observed.unnamed = await look(group);
  (await nextWrite(rsya + 'groups/*', 'Проверьте название.'))();
  await save(control(group, 'Название группы'), 'Другое название');
  observed.nameRefused = await look(card);

  // The audience.
  const phrases = control(group, 'Ключевые фразы');
  await group.locator('details > summary').first().click();
  await press(group, 'Выбрать предложенные фразы');
  observed.suggested = await look(group);
  await phrases.fill('');
  observed.cleared = await controls(group);
  await phrases.fill('платье на заказ');
  await group.locator('textarea').nth(1).fill('Невесты 25–35');
  await group.locator('textarea').nth(3).fill('фата');
  const auto = group.locator('fieldset > div select').first();
  await auto.selectOption('true');
  observed.draft = await look(group);
  const keep = group.getByRole('button', { name: /^Сохранить/ }).first();
  (await nextWrite(rsya + 'groups/*', 'Проверьте аудиторию.'))();
  await keep.click();
  await quiet();
  observed.audienceRefused = await look(card);
  release = await nextWrite(rsya + 'groups/*');
  await keep.click();
  await page.waitForTimeout(300);
  observed.audienceHeld = await look(card);
  release();
  await quiet();
  observed.audience = [await look(card), read()];
  const off = phrases.locator('xpath=../..').getByRole('button').first();
  await off.click();
  observed.phrasesOff = await controls(group);
  await off.click();
  await auto.selectOption('');
  observed.phrasesUnknown = await look(group);
  await keep.click();
  await quiet();
  observed.audienceSaved = await look(group);

  // The texts of an ad.
  const heading = (at) => ad.getByLabel(`Заголовок ${at}`, { exact: true });
  const text = (at) => ad.getByLabel(`Текст ${at}`, { exact: true });
  if (!(await ads(group).count())) await press(group, '+ Добавить объявление');
  await save(heading(1), 'Платье к вашей дате');
  await press(ad, '+ Заголовок');
  await save(heading(2), 'Платье к вашей дате');
  await press(ad, '+ Заголовок');
  observed.headings = await look(ad);
  await save(heading(3), 'Я'.repeat(70));
  await save(text(1), 'Сошьём за три недели');
  await press(ad, '+ Текст');
  await save(text(2), 'Оченьдлинноесловобезпробеловдляпроверки');
  observed.texts = [await look(ad), read()];
  await ad
    .getByRole('button', { name: 'Удалить', exact: true })
    .first()
    .click();
  await quiet();
  observed.headingRemoved = await look(ad);

  // The button, callouts and quick links.
  const extras = ad.locator('details').last();
  await extras.locator(':scope > summary').click();
  observed.extras = await look(extras);
  await control(extras, 'Кнопка действия').selectOption('order');
  await quiet();
  const slot = (at) => extras.getByPlaceholder(`Уточнение ${at}`);
  await press(extras, '+ Уточнение');
  await press(extras, '+ Уточнение');
  observed.slots = await look(extras);
  await save(slot(1), 'Ручная работа');
  observed.firstCallout = await look(extras);
  await save(slot(2), 'Две примерки');
  await press(extras, '+ Уточнение');
  await save(slot(3), 'Подгонка по фигуре включена в стоимость любого платья');
  observed.callouts = await look(ad);
  await slot(1).locator('xpath=..').getByRole('button').click();
  await quiet();
  observed.calloutRemoved = await look(extras);
  const links = (hint) =>
    extras.locator('.grid').getByPlaceholder(hint, { exact: true });
  await press(extras, '+ Быстрая ссылка');
  await press(extras, '+ Быстрая ссылка');
  await save(links('Заголовок').first(), 'Примерка!');
  observed.firstLink = await look(extras);
  await save(links('URL').first(), 'https://atelier.example.com/try');
  await save(links('Описание').first(), 'Запись на удобный день');
  await press(extras, '+ Быстрая ссылка');
  await save(links('URL').nth(1), 'https://atelier.example.com/try');
  observed.links = [await look(ad), read()];
  await press(extras, 'Удалить');
  observed.linkRemoved = await look(extras);

  // Pictures.
  const files = () => ad.locator('input[type=file]');
  const file = (name, width, height, change = {}) => ({
    name,
    mimeType: 'image/png',
    buffer: png(width, height, [200, 120, 80]),
    ...change,
  });
  await files()
    .last()
    .setInputFiles(file('текст.txt', 1, 1, { mimeType: 'text/plain' }));
  await quiet();
  observed.notPicture = await look(ad);
  await files()
    .last()
    .setInputFiles(file('битый.png', 1, 1, { buffer: Buffer.from('нет') }));
  await quiet();
  observed.broken = await look(ad);
  await files()
    .last()
    .setInputFiles(
      file('большой.png', 1, 1, { buffer: Buffer.alloc(900 * 1024 + 1) }),
    );
  await quiet();
  observed.tooBig = await look(ad);
  (await nextWrite('site-images?*', 'Не сохранено.'))();
  await files()
    .last()
    .setInputFiles(file('платье.png', 1200, 900));
  await quiet();
  observed.uploadRefused = await look(ad);
  release = await nextWrite('site-images?*');
  await files()
    .last()
    .setInputFiles([
      file('платье.png', 1200, 900),
      file('баннер.png', 1920, 1080),
    ]);
  await page.waitForTimeout(300);
  observed.uploading = await look(ad);
  release();
  await quiet();
  observed.uploaded = [await look(ad), read()];
  (await nextWrite(rsya + 'groups/*', 'Не добавлено.'))();
  await files()
    .last()
    .setInputFiles(file('ещё.png', 300, 900));
  await quiet();
  observed.addRefused = await look(card);
  await files()
    .first()
    .setInputFiles(file('узкий.png', 300, 900));
  await quiet();
  observed.replaced = await look(ad);
  await press(ad, 'Показать в предпросмотре');
  observed.preview = await look(ad);
  const address = ad.getByPlaceholder('https://…/image.jpg');
  for (const url of [
    PICTURE + '?size=1#top',
    'https://images.example.com/%D0%BD%D0%B5%D1%82.png',
    'https://images.example.com/%E0%A4%A.png',
  ]) {
    await address.fill(` ${url} `);
    await button(ad, 'Добавить ссылку').click();
    await quiet();
  }
  observed.linked = [await look(ad), read()];
  await address.fill('  ');
  observed.blankLink = await controls(ad);
  const own = ad
    .locator('label', { hasText: /^Прямая ссылка/ })
    .locator('input');
  await save(own.last(), ` ${PICTURE} `);
  await save(own.first(), `${PICTURE}?size=1#top `);
  observed.relinked = await look(ad);
  await save(control(ad, 'Название файла'), 'платье невесты.png');
  observed.renamed = await look(ad);
  await files()
    .last()
    .setInputFiles([file('пять.png', 900, 900), file('шесть.png', 900, 900)]);
  await quiet();
  observed.full = await look(ad);
  await ad
    .locator('label', { hasText: /^Название файла/ })
    .first()
    .locator('xpath=..')
    .getByRole('button', { name: 'Удалить', exact: true })
    .click();
  await quiet();
  observed.pictureRemoved = await look(ad);

  // Ads and fixed groups.
  await press(ad, 'Дублировать');
  await press(group, '+ Добавить объявление');
  observed.ads = [await look(card), read()];
  await press(ads(group).last(), 'Удалить объявление');
  observed.adRemoved = await look(group);
  await press(group, 'Зафиксировать группу');
  observed.fixed = [await look(card), read()];
  await press(group, 'Вернуть в редактирование');
  (await nextWrite(rsya + 'groups/*/duplicate', 'Нет свободной задачи.'))();
  const copy = group
    .getByRole('button', { name: 'Дублировать', exact: true })
    .first();
  await press(groups.nth(1), 'Удалить группу');
  observed.removed = [await look(card), read()];
  await copy.click();
  await quiet();
  observed.copyRefused = await look(card);
  await copy.click();
  await quiet();
  observed.copied = [await look(card), read()];

  // What is remembered, and the comparison of Gate 1.
  await visit([]);
  observed.remembered = [await opened(), await look(card)];
  read();
  const comparison = group.getByRole('link');
  observed.comparisonHref = await comparison.getAttribute('href');
  await comparison.click();
  await page.waitForURL(/\/gates\/analytics/);
  await quiet();
  observed.comparison = [
    page.url().replace(/.*\/gates/, ''),
    await page
      .locator('#product-comparison-block > details')
      .evaluate((node) => node.open),
  ];

  observed.bodies = bodies;
  observed.writes = writes;
  // React leaves the refusal of the broken address to the console.
  observed.errors = errors.filter((error) => error !== 'URI malformed');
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
  assert.ok(react.single[0].some(([id, open]) => /rsya/.test(id) && open));
  assert.match(react.audienceRefused[0], /Проверьте аудиторию/);
  assert.match(react.tooBig[0], /Файл больше 900 КБ/);
  assert.match(react.uploading[0], /Загрузка…/);
  assert.match(react.linked[0][0], /Прямая ссылка на файл/);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Be journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
