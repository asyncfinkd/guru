// G01Af behavior journey of «Сравнение проектов · Продукт/Услуга» on the React
// reference and the Rust candidate against one isolated local API. After every
// step the whole block (texts, values, pressed, checked, disabled and opened
// controls), the focus and the requests with their bodies must be identical.
// - the guide: phrases, finish, relevance, showing, copying, the next phrase;
// - the form: a cleaned price, buttons, a photo, native validation, refusals,
//   text typed during the request, a known and a new competitor;
// - marks with «Отменить», texts saved one after another, buttons, types, a
//   photo which is accepted, refused by the browser, refused by the API;
// - the queries, the columns, their pages and width, the criteria;
// - values changed in another window, a failed read, leaving during a save.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  installClock,
  openGate0,
  origins,
  register,
  withClockPaused,
} from './rust-g00-gate0-page.mjs';
import {
  PHRASES,
  png,
  seedCompetitors,
  seedOwn,
  seedPhrases,
} from './rust-g01af-fixture.mjs';

const account = {
  email: `g01af-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 1',
};
const browser = await chromium.launch();
const UUID = /[0-9a-f]{8}-[0-9a-f-]{27}/g;

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const category = await api(root + '/categories', 'POST', { name: 'Платья' });
  const product = (
    await api(root + '/products', 'POST', {
      name: 'Свадебное платье',
      primary_category_id: category.id,
    })
  ).id;
  await api(root + '/product-selection', 'PUT', {
    category_id: category.id,
    product_id: product,
    uncategorized: false,
  });
  const productRoot = `${root}/products/${product}`;
  const comparison = productRoot + '/comparison';
  const seeded = { root, product, productRoot, comparison };
  const upload = async (path, data) => {
    const headers = { 'Content-Type': 'application/octet-stream' };
    const response = await context.request.post(origin + '/api' + path, {
      data,
      headers,
    });
    assert(response.ok(), await response.text());
    return response.json();
  };
  await seedPhrases(api, seeded);
  await seedOwn(api, upload, seeded);
  const ids = await seedCompetitors(api, seeded);
  const named = (text) =>
    text
      .replaceAll(root.split('/')[2], 'project')
      .replaceAll(product, 'product')
      .replace(UUID, (id) => {
        const index = ids.indexOf(id);
        return index < 0 ? 'other' : `competitor${index}`;
      });

  const bodies = [];
  page.on('request', (request) => {
    if (['GET', 'HEAD'].includes(request.method())) return;
    const url = new URL(request.url());
    if (!url.pathname.startsWith('/api' + root)) return;
    // React writes a space of a file name as %20, Rust as +: the same name.
    const query = [...url.searchParams].flat().join('=');
    const entry = [request.method(), named(url.pathname), query];
    // A picture goes as a Blob, which the browser does not show here.
    if (!url.pathname.endsWith('/site-images')) {
      // React leaves out what it does not change, Rust sends null or false.
      const body = JSON.parse(named(request.postData() ?? '{}'));
      const said = Object.entries(body).filter(
        ([key, value]) => value !== null && key !== 'not_relevant',
      );
      entry.push(Object.fromEntries(said));
    }
    bodies.push(entry);
  });
  // Both scale and encode a picture in the browser: the stored files are equal.
  const pictures = [];
  page.on('response', async (response) => {
    const { pathname } = new URL(response.url());
    if (response.ok() && pathname.endsWith('/site-images'))
      pictures.push((await response.json()).value);
  });

  const url = origin + root + '/gates/analytics';
  const block = page.locator('#product-comparison-block');
  const button = (name, within = block) =>
    within.getByRole('button', { name, exact: typeof name === 'string' });
  const match = (index) => page.locator(`#product-match-${ids[index]}`);
  const form = block.locator('form');
  const text = (label, within = form) =>
    within.getByLabel(label, { exact: true });
  const criterion = (title) =>
    block.locator('button[aria-expanded]', { hasText: title });
  const pick = async (phrase) => {
    await button(/^Поисковые запросы/).click();
    await block.locator('button[aria-current]', { hasText: phrase }).click();
  };
  const steps = {};
  const focus = () =>
    page.evaluate(() => {
      const e = document.activeElement;
      return [
        e?.tagName,
        e?.ariaLabel ?? e?.innerText?.slice(0, 80),
        e?.type === 'file' ? null : e?.value,
        ['text', 'url', 'search', 'textarea'].includes(e?.type)
          ? e.selectionStart
          : null,
      ];
    });
  const look = async () => ({
    focus: await focus(),
    ...(await block.evaluate((node) => ({
      text: node.innerText,
      inputs: [...node.querySelectorAll('input, select, textarea')].map((e) => [
        e.type,
        ['checkbox', 'radio'].includes(e.type) ? e.checked : e.value,
        e.ariaLabel,
        e.placeholder ?? null,
      ]),
      buttons: [...node.querySelectorAll('button')].map((e) => [
        e.innerText,
        e.disabled,
        e.ariaPressed,
        e.ariaExpanded,
        e.ariaChecked,
        e.getAttribute('aria-current'),
        e.ariaLabel,
      ]),
      groups: [...node.querySelectorAll('[role=radiogroup]')].map(
        (e) => e.ariaLabel,
      ),
      links: [...node.querySelectorAll('a')].map((e) => e.href),
      images: [...node.querySelectorAll('img')].map((e) => [
        e.alt,
        e.naturalWidth,
        e.naturalHeight,
      ]),
      open: [...node.querySelectorAll('details')].map((e) => e.open),
    }))),
  });
  const step = async (name, action) => {
    await action();
    await quiet();
    steps[name] = await look();
  };
  const stepPaused = (name, action) =>
    withClockPaused(page, () => step(name, action));
  /** Hold the next write; `reached` tells when it has been sent. */
  const holdNext = async (method) => {
    let release;
    let arrived;
    const held = new Promise((resolve) => (release = resolve));
    const reached = new Promise((resolve) => (arrived = resolve));
    let holding = true;
    await page.route(`**/api${comparison}/**`, async (route) => {
      if (!holding || route.request().method() !== method)
        return route.fallback();
      holding = false;
      arrived();
      await held;
      return route.continue();
    });
    return { release, reached };
  };
  /** Come back to the window after the data has become stale. */
  const refocus = async () => {
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
    await quiet();
  };
  const file = (name, mimeType, buffer) => ({ name, mimeType, buffer });

  await installClock(page);
  await page.addInitScript(() => {
    window.copied = [];
    navigator.clipboard.writeText = async (text) => {
      if (window.copyFails) throw new Error('denied');
      window.copied.push(text);
    };
  });
  await page.goto(url);
  await block.getByText(/ответов прямых/).waitFor({ timeout: 60000 });

  // The guide.
  await step('open', () => block.locator('summary').click());
  await step('navigator', () => button(/^Поисковые запросы/).click());
  await step('navigatorEscape', () => page.keyboard.press('Escape'));
  await step('navigatorPick', () => pick(PHRASES[0]));
  await step('rate', () => block.locator('select').selectOption('low'));
  await step('rateNone', () => block.locator('select').selectOption(''));
  await step('rateFailed', async () => {
    const failing = (route) =>
      route.fulfill({
        status: 500,
        json: { error: { code: 'internal', message: 'Не сохранено.' } },
      });
    await page.route('**/demand/relevance', failing);
    await block.locator('select').selectOption('high');
    await block.getByText('Не сохранено.').waitFor();
    await page.unroute('**/demand/relevance', failing);
  });
  await step('hide', () => button('Убрать из сравнения').click());
  await step('blocked', () => pick(PHRASES[1]));
  await step('finish', () =>
    button('Завершить поиск по выбранному запросу').click(),
  );
  await step('pickEmpty', () => pick(PHRASES[4]));
  await step('finishEmpty', () =>
    button('Завершить поиск по выбранному запросу').click(),
  );
  await step('next', () => button('Следующий поисковый запрос').click());
  await stepPaused('copy', () => button('Копировать').click());
  await step('copyOver', () => page.clock.fastForward(1700));
  await stepPaused('copyFailed', async () => {
    await page.evaluate(() => (window.copyFails = true));
    await button('Копировать').click();
  });
  await page.evaluate(() => (window.copyFails = false));
  // The label leaves after 1.6 s, otherwise during any of the next steps.
  await step('copyFailedOver', () => page.clock.fastForward(1700));

  // The form.
  await step('formOpen', () => button('+ Конкурент').click());
  await step('formPrice', async () => {
    await text('Цена, ₽').first().pressSequentially('1a2,5.0');
  });
  await step('formRefused', () => button('Добавить конкурента').click());
  await step('formTyping', () => text('Домен').fill('novyi'));
  await step('formNative', async () => {
    await text('Адрес посадочной страницы · https://').fill('novyi.ru');
    await button('Добавить конкурента').click();
  });
  await step('formWithoutTitle', async () => {
    await text('Домен').fill('novyi.ru');
    await button('Добавить без посадочной страницы').click();
  });
  await step('formChoices', async () => {
    await form.getByText('Прямой', { exact: true }).click();
    await form.getByText('Да', { exact: true }).click();
    await form.getByText('Не указано', { exact: true }).click();
    await form.getByText('Нет', { exact: true }).click();
  });
  await step('formButtons', async () => {
    await button('+ Добавить CTA').click();
    await button('+ Добавить CTA').click();
    await text('CTA 2').fill('Вторая');
    await text('CTA 3').fill('Третья');
    await button('Удалить CTA 2').click();
  });
  const formPhoto = form.locator('input[type=file]');
  await step('formPhotoWrong', () =>
    formPhoto.setInputFiles(file('a.gif', 'image/gif', Buffer.from('GIF89a'))),
  );
  await step('formPhotoBroken', () =>
    formPhoto.setInputFiles(file('a.png', 'image/png', Buffer.from('нет'))),
  );
  await step('formPhoto', async () => {
    await formPhoto.setInputFiles(
      file('фото 1.png', 'image/png', png(900, 600, [90, 160, 40])),
    );
    await form.getByText('Фото сохранено').waitFor();
  });
  await step('formPhotoRemoved', () => button('Удалить фото продукта').click());
  await step('formPhotoAgain', async () => {
    await formPhoto.setInputFiles(
      file('b.png', 'image/png', png(3, 700, [90, 60, 140])),
    );
    await form.getByText('Фото сохранено').waitFor();
  });
  await step('formAdd', async () => {
    await text('Адрес посадочной страницы · https://').fill(
      'https://novyi.ru/x',
    );
    await text('Заголовок в выдаче').fill('Новый заголовок');
    await text('Наименование продукта/услуги').fill('Новый');
    const held = await holdNext('POST');
    await button('Добавить конкурента').click();
    await held.reached;
    await text('О продукте').fill('Набрано во время запроса');
    held.release();
  });
  await step('formKnown', async () => {
    await button('+ Конкурент').click();
    await text('Домен').fill('HTTPS://www.prokat.example.com/a?b');
  });
  await step('formMark', () => button('Отметить для запроса').click());
  await step('formReuse', async () => {
    await button('+ Конкурент').click();
    await text('Домен').fill('company.example.com');
    await button('Использовать данные конкурента').click();
  });
  await step('formCancel', async () => {
    await button('+ Конкурент').click();
    await button('Отмена').click();
  });

  // Marks.
  await step('pickFirst', () => pick(PHRASES[0]));
  await step('menuEscape', async () => {
    await match(0).getByText('⋯').click();
    await page.keyboard.press('Escape');
  });
  const unmark = async (index) => {
    await match(index).getByText('⋯').click();
    await page.getByRole('menuitem', { name: 'Убрать из найденных' }).click();
  };
  await step('unmarked', () => unmark(0));
  await step('undone', () => button('Отменить').click());
  await step('unmarkedAgain', async () => {
    // The clock also runs by itself, so each notice keeps some spare time.
    await unmark(1);
    await quiet();
    await page.clock.fastForward(3500);
    await unmark(0);
    await quiet();
    await page.clock.fastForward(3000);
  });
  await step('undoOver', () => page.clock.fastForward(6000));
  await step('marked', async () => {
    await match(1).getByText('⋯').click();
    await page.getByRole('menuitem', { name: 'Отметить найденным' }).click();
  });

  // The data of a competitor.
  await step('panel', () => match(0).getByText('Редактировать').click());
  await step('phraseBox', async () => {
    const held = await holdNext('PUT');
    const box = match(0).locator('ul input').last();
    await box.click();
    await held.reached;
    steps.boxWhileSaving = await box.isChecked();
    held.release();
  });
  await step('kindHeld', async () => {
    const held = await holdNext('PATCH');
    await match(0).getByText('Заменитель', { exact: true }).click();
    await held.reached;
    steps.kindWhileSaving = await look();
    held.release();
  });
  await step('similarity', () =>
    match(0).getByText('Не указано', { exact: true }).click(),
  );
  await step('kindBack', () =>
    match(0).getByText('Прямой', { exact: true }).click(),
  );
  await step('textsQueued', async () => {
    await text('Заголовок в выдаче', match(0)).fill('Первый\nзаголовок');
    await text('Рейтинг ★', match(0)).fill('5');
    await text('Количество отзывов', match(0)).fill('');
    await text('Цена', match(0)).fill('1 000 руб');
    await text('Описание', match(0)).fill('  Описание с пробелами  ');
    await text('Описание', match(0)).blur();
  });
  await step('typedDuringSave', async () => {
    const held = await holdNext('PATCH');
    await text('О продукте', match(0)).fill('Сохраняется');
    await text('Наименование продукта/услуги', match(0)).focus();
    await held.reached;
    await text('Наименование продукта/услуги', match(0)).fill('Недописано');
    held.release();
    await quiet();
  });
  await step('renamed', () => page.keyboard.press('Tab'));
  await step('ctaText', async () => {
    await text('CTA 2', match(0)).fill(' Примерить ');
    await text('CTA 2', match(0)).blur();
  });
  await step('ctaEmpty', async () => {
    await button('+ Добавить CTA', match(0)).click();
    await text('CTA 3', match(0)).focus();
    await text('CTA 3', match(0)).blur();
  });
  await step('ctaRemoved', () => button('Удалить CTA 1', match(0)).click());
  await step('ctaAllRemoved', async () => {
    await button('Удалить CTA 1', match(0)).click();
    await quiet();
  });
  await step('domainRefused', async () => {
    await text('Домен', match(0)).fill('не домен');
    await text('Домен', match(0)).blur();
    await block.getByRole('alert').first().waitFor();
  });
  await step('domainCleared', async () => {
    await text('Домен', match(0)).fill('');
    await text('Адрес посадочной страницы · https://', match(0)).fill('');
    await text('Адрес посадочной страницы · https://', match(0)).blur();
  });
  const photo = match(0).locator('input[type=file]');
  await step('photo', async () => {
    await photo.setInputFiles(
      file('c.png', 'image/png', png(20, 10, [10, 20, 30])),
    );
    await match(0).getByText('Фото сохранено').waitFor();
  });
  await step('photoUploadFailed', async () => {
    const failing = (route) =>
      route.fulfill({
        status: 413,
        json: { error: { code: 'too_large', message: 'Файл велик.' } },
      });
    await page.route('**/site-images**', failing);
    await photo.setInputFiles(
      file('d.png', 'image/png', png(10, 10, [10, 20, 30])),
    );
    await match(0).getByText('Файл велик.').waitFor();
    await page.unroute('**/site-images**', failing);
  });
  await step('photoNotSaved', async () => {
    const failing = (route) =>
      route.request().method() === 'PATCH'
        ? route.fulfill({
            status: 500,
            json: { error: { code: 'internal', message: 'Не сохранено.' } },
          })
        : route.fallback();
    await page.route(`**/api${comparison}/**`, failing);
    await photo.setInputFiles(
      file('e.png', 'image/png', png(10, 10, [10, 20, 30])),
    );
    await block.getByText('Не сохранено.').waitFor();
    await page.unroute(`**/api${comparison}/**`, failing);
  });
  await step('photoRemoved', () =>
    button('Удалить фото продукта', match(0)).click(),
  );
  await step('otherPanel', () => match(3).getByText('Редактировать').click());
  await step('panelClosed', () => match(3).getByText('Скрыть данные').click());
  await step('matchesClosed', () => button(/^Конкуренты в сравнении/).click());
  await step('matchesOpen', () => button(/^Конкуренты в сравнении/).click());

  // The queries.
  await step('queries', () => button(/^Запросы и релевантность/).click());
  await step('queriesSorted', async () => {
    await button('Релевантность').click();
    await button(/^Релевантность/).click();
  });
  await step('queriesFound', () => button('Найдено конкурентов').click());
  await step('queriesPhrase', () => button('Запрос').click());
  await step('queriesRow', () =>
    block
      .locator('button[aria-expanded]', { hasText: /^платье напрокат/ })
      .click(),
  );
  await step('queriesGo', () => button('Перейти к запросу').click());
  await step('queriesFilter', async () => {
    await button(/^Не оценена \d/).click();
    await text('Найти запрос', block).fill(' ПЛАТ');
  });
  await step('queriesNone', () =>
    text('Найти запрос', block).fill('нет такого'),
  );
  await step('queriesReset', () => button('Сбросить').click());

  // The columns.
  await step('nextPage', () => button('Следующие конкуренты').click());
  await step('narrow', () => page.setViewportSize({ width: 640, height: 900 }));
  await step('narrowNext', () => button('Следующие конкуренты').click());
  await step('wide', () => page.setViewportSize({ width: 1440, height: 900 }));
  await step('direct', () => button(/^Прямые конкуренты · /).click());
  await step('columnName', async () => {
    await text('Название конкурента 3', block).fill('Другое имя');
    await text('Название конкурента 3', block).blur();
  });
  await step('columnKind', () =>
    block
      .locator(`input[name="product-type-grid-${ids[2]}"][value="substitute"]`)
      .locator('..')
      .click(),
  );
  await step('allColumns', () => button(/^Все · /).click());
  await step('copyLink', () =>
    button('Копировать ссылку на сайт').first().click(),
  );
  await step('evidence', async () => {
    const date = text('Дата', block).first();
    await date.fill('01.12.2026');
    await text('URL / скриншот', block).first().fill('скриншот');
    await text('URL / скриншот', block).first().blur();
  });
  await step('sourceEditor', async () => {
    await block
      .locator('button', { hasText: 'Открыть источник ↗' })
      .first()
      .click();
    await page.clock.fastForward(1000);
  });

  // The criteria.
  const answer = (group, name) =>
    block
      .getByRole('radiogroup', { name: group })
      .first()
      .getByRole('radio', { name, exact: true });
  await step('ownAnswer', () =>
    answer('Доставка надёжная и в срок · Мы', 'Да').click(),
  );
  await step('theirAnswer', () =>
    answer(/^Доставка надёжная и в срок · (?!Мы)/, 'Нет').click(),
  );
  await step('sameAnswer', () =>
    answer(/^Доставка надёжная и в срок · (?!Мы)/, 'Нет').click(),
  );
  await step('details', async () => {
    await criterion('Закрывает задачу клиента').click();
    await criterion('Те же каналы продаж').click();
  });
  await step('note', async () => {
    await text('Заметка', block).first().fill('Заметка\nк ответу');
    await text('Где продаёт', block).first().fill('Маркетплейсы');
    await text('Где продаёт', block).first().blur();
  });
  await step('detailsClosed', () => criterion('Те же каналы продаж').click());

  // Another window, a failed read, the browser's memory.
  await step('elsewhere', async () => {
    await match(2).getByText('Редактировать').click();
    await text('О продукте', match(2)).fill('Не сохранено');
    await api(`${comparison}/competitors/${ids[2]}`, 'PATCH', {
      name: 'Из другого окна',
    });
    await refocus();
  });
  await step('removeCancelled', async () => {
    await match(4).getByText('⋯').click();
    await page.getByRole('menuitem', { name: 'Удалить…' }).click();
    await button('Отмена', match(4)).click();
  });
  await step('removed', async () => {
    await match(4).getByText('⋯').click();
    await page.getByRole('menuitem', { name: 'Удалить…' }).click();
    await button('Удалить', match(4)).click();
  });
  const failing = (route) =>
    route.request().method() === 'GET'
      ? route.fulfill({
          status: 500,
          json: { error: { code: 'internal', message: 'Ошибка чтения.' } },
        })
      : route.fallback();
  await button('+ Конкурент').click();
  // The failed read removes the field with the focus: its text is not saved.
  await text('О продукте', match(2)).fill('Набрано и не сохранено');
  await page.route(`**/api${comparison}`, failing);
  await refocus();
  for (let wait = 0; wait < 20; wait += 1) {
    if (await page.getByText('Ошибка чтения.').count()) break;
    await page.clock.fastForward(1000);
    await quiet();
  }
  steps.failed = [
    await page.getByText('Ошибка чтения.').count(),
    await block.count(),
  ];
  await page.unroute(`**/api${comparison}`, failing);
  await step('recovered', async () => {
    await refocus();
    await block.getByText(/ответов прямых/).waitFor();
  });
  const leaving = await holdNext('PATCH');
  await text('Заголовок в выдаче', match(2)).fill('Перед уходом');
  await page.locator(`a[href="${root}/gates/starting-point"]`).first().click();
  await leaving.reached;
  await page.waitForURL('**/gates/starting-point*');
  leaving.release();
  await quiet();
  await step('left', async () => {
    await page.goBack();
    await block.getByText(/ответов прямых/).waitFor();
  });
  // Our source of the region is a block of Gate 0.
  await criterion('Тот же регион').click();
  await button('Открыть источник →').first().click();
  await page.waitForURL('**/gates/starting-point*');
  await quiet();
  const copied = await page.evaluate(() => window.copied);
  const stored = [];
  for (const value of pictures) {
    const [path, name] = value.split('#');
    const response = await context.request.get(origin + path);
    assert(response.ok(), path);
    stored.push([name, (await response.body()).toString('base64')]);
  }
  assert.deepEqual(errors, []);
  await context.close();
  return { steps, writes, bodies, copied, stored };
}

/** Names the side of a failed step. */
const side = (origin) =>
  journey(origin).catch((error) => {
    throw new Error(`Failed on ${origin}`, { cause: error });
  });

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    side(origins.react),
    side(origins.rust),
  ]);
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 1));
  assert.deepEqual(rust, react);
  console.log(
    `G01Af journey: React and Rust observations are identical (${Object.keys(react.steps).length} steps, ${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
