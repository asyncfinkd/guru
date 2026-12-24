// G01Bg behavior journey of «Карточка товара · Продукт/Услуга» and of the links
// to the places of the audit, on the React reference and the Rust candidate
// against one isolated local API. After every step the texts, form values,
// opened blocks and focus must be identical, and so must the writes with their
// bodies.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  button,
  card,
  cardSemantics,
  openCardSection,
  png,
  rate,
  seedCard,
  seedCtas,
  seedPhrases,
  seedProductCtas,
  seedSource,
  setCard,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const account = {
  email: `g01bg-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка страниц аудита',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const audit = root + '/site-audit';
  const categories = [];
  for (const name of ['Платья', 'Костюмы', 'Ремонт одежды'])
    categories.push((await api(root + '/categories', 'POST', { name })).id);
  const seeded = { root, audit, categories };
  await seedCtas(api, seeded);
  await seedCard(api, seeded, {}, { page: false });
  seeded.card = `${audit}/product-pages/${seeded.product}`;
  await seedProductCtas(api, seeded);
  await seedPhrases(api, seeded, 0);

  // Ids differ between the projects; each gets the number of its first use.
  const ids = new Map();
  const named = (text) =>
    text.replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, (id) => {
      if (!ids.has(id)) ids.set(id, `id${ids.size}`);
      return ids.get(id);
    });
  const bodies = [];
  page.on('request', (request) => {
    if (request.method() === 'GET' || !request.url().includes(root)) return;
    const url = new URL(request.url());
    bodies.push([
      request.method(),
      named(url.pathname) + url.search,
      url.pathname.endsWith('/site-images')
        ? 'a picture'
        : JSON.parse(named(request.postData() ?? 'null')),
    ]);
  });

  const steps = {};
  const state = () =>
    page.evaluate((unported) => {
      const node = document.querySelector('#product-card-block');
      const all = (selector) =>
        [...node.querySelectorAll(selector)].filter(
          (e) => !e.closest(unported),
        );
      const active = document.activeElement;
      return {
        path: location.pathname + location.hash,
        focus: [
          active?.tagName,
          active?.ariaLabel ?? active?.innerText?.slice(0, 60),
          active?.value,
        ],
        text: node.innerText,
        inputs: all('input, select, textarea').map((e) => [
          e.type,
          e.type === 'checkbox' ? e.checked : e.value,
          e.ariaLabel,
          e.placeholder,
          e.readOnly,
        ]),
        buttons: all('button').map((e) => [
          e.innerText,
          e.disabled,
          e.title,
          e.ariaLabel,
          e.ariaExpanded,
          e.ariaChecked,
          e.ariaCurrent,
        ]),
        open: all('details').map((e) => e.open),
        links: all('a').map((e) => e.getAttribute('href')),
        images: all('img').map((e) => [e.getAttribute('src'), e.alt]),
        anchors: all('[id^="semantics:"]').map((e) => e.id),
      };
    }, UNPORTED);
  const step = async (name, action) => {
    try {
      await action();
    } catch (error) {
      error.message = `${origin} step ${name}: ${error.message}`;
      throw error;
    }
    await quiet();
    steps[name] = JSON.parse(
      named(JSON.stringify(await state())).replaceAll(origin, ''),
    );
  };
  const visit = async (hash = '') => {
    await page.goto('about:blank');
    await page.goto(`${origin}${root}/gates/analytics${hash}`);
    await card(page).waitFor({ timeout: 60000 });
    await page.addStyleTag({
      content: `${UNPORTED} { display: none; }`,
    });
    await quiet();
  };
  const leave = () => page.evaluate(() => document.activeElement?.blur());
  const type = async (field, text) => {
    await field.fill(text);
    await leave();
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
  const refuse = async () => {
    const matches = (url) => url.pathname.startsWith('/api' + audit);
    const own = (route) =>
      route.request().method() === 'GET'
        ? route.fallback()
        : route.fulfill({
            status: 500,
            json: { error: { code: 'internal', message: 'Запись закрыта' } },
          });
    await page.route(matches, own);
    return () => page.unroute(matches, own);
  };

  // Playwright's clock counts timers from 1e12, which the i32 handles of Rust
  // cannot clear; browsers count from 1.
  await page.clock.install();
  await page.addInitScript(() => {
    const base = 1e12;
    for (const kind of ['Timeout', 'Interval']) {
      const set = window[`set${kind}`].bind(window);
      const clear = window[`clear${kind}`].bind(window);
      window[`set${kind}`] = (...args) => {
        const id = set(...args);
        return id > base ? id - base : id;
      };
      window[`clear${kind}`] = (id) =>
        clear(typeof id === 'number' && id < base ? id + base : id);
    }
    if (!navigator.clipboard) return;
    window.copied = [];
    navigator.clipboard.writeText = async (text) => {
      if (window.copyFails) throw new Error('denied');
      window.copied.push(text);
    };
  });
  await visit();

  const questions = [];
  let agree = true;
  page.on('dialog', (dialog) => {
    questions.push(dialog.message());
    return agree ? dialog.accept() : dialog.dismiss();
  });
  const text = (within, label) =>
    within.getByRole('textbox', { name: label, exact: true });
  const of = card(page);
  const set = (key, value) => setCard(api, seeded, { [key]: value });
  const files = (...names) =>
    names.map((name, i) => ({
      name,
      mimeType: 'image/png',
      buffer: png(30 + 10 * i, 20, [200, 40 * i, 90]),
    }));

  await step('added', () => button(of, '+ Добавить содержимое').click());
  const hero = await openCardSection(page, '1. Герой');
  await step('hero', () => leave());
  await step('h1', () => type(text(hero, 'H1'), 'Платье изо льна'));
  await step('h1Empty', () => type(text(hero, 'H1'), ''));
  await step('price', () => type(text(hero, 'Цена'), '18 000 ₽'));
  await step('button', () =>
    type(text(hero, 'Текст основной кнопки'), 'Купить'),
  );
  await step('buttonPicked', async () => {
    await button(hero, 'Выбрать CTA из стратегической основы').last().click();
    await hero.getByRole('button', { name: /Спросить о ткани/ }).click();
  });
  await step('buttonEmpty', () =>
    type(text(hero, 'Текст основной кнопки'), ''),
  );
  await step('description', () =>
    type(text(hero, 'Краткое описание'), 'Лён\nДве примерки'),
  );

  // Photos, shown by the first screen and by the gallery.
  const gallery = await openCardSection(page, '2. Галерея');
  const picker = (within) => within.locator('input[type=file]');
  const photos = async (within, count) => {
    await within
      .getByRole('button', { name: /^Удалить фотографию/ })
      .nth(count - 1)
      .waitFor();
  };
  await step('photoAdded', async () => {
    await picker(hero).setInputFiles(files('one.png'));
    await photos(gallery, 1);
  });
  await step('photosAdded', async () => {
    await picker(gallery).setInputFiles(files('two.png', 'three.png'));
    await photos(gallery, 3);
  });
  await step('photoMain', () =>
    button(gallery, 'Сделать фотографию 3 главной').click(),
  );
  await step('photoFormat', async () => {
    await picker(gallery).setInputFiles({
      name: 'a.gif',
      mimeType: 'image/gif',
      buffer: Buffer.from('not a picture'),
    });
    await gallery.getByRole('alert').waitFor();
  });
  await step('photosTooMany', async () => {
    await picker(gallery).setInputFiles(files('four.png', 'five.png'));
    await photos(gallery, 4);
    await gallery.getByRole('alert').waitFor();
  });
  await step('photoMainRemoved', () =>
    button(gallery, 'Удалить фотографию 3').click(),
  );
  await step('photoRemoved', () =>
    button(hero, 'Удалить фотографию 1').click(),
  );

  const delivery = await openCardSection(page, '3. Доставка');
  await step('copyAbsent', () => leave());
  await step('copyOffered', async () => {
    await seedSource(api, seeded);
    await refocus();
  });
  const choose = (within) => within.locator('label select').first();
  await step('copyChosen', () =>
    choose(delivery).selectOption({ label: 'Шерстяное пальто' }),
  );
  await step('copied', () => button(delivery, 'Скопировать блок').click());
  await step('copyDeclined', async () => {
    agree = false;
    await choose(delivery).selectOption({ label: 'Шерстяное пальто' });
    await button(delivery, 'Скопировать блок').click();
  });
  await step('copiedAgain', async () => {
    agree = true;
    await button(delivery, 'Скопировать блок').click();
  });
  const conditions = delivery.locator('article');
  await step('conditionAdded', () =>
    button(delivery, '+ Добавить условие').click(),
  );
  await step('conditionTitle', () =>
    type(text(conditions.last(), 'Заголовок'), 'Возврат'),
  );
  await step('conditionText', () =>
    type(text(conditions.last(), 'Описание'), 'Семь дней\nбез вопросов'),
  );
  await step('conditionKept', async () => {
    agree = false;
    await button(delivery, 'Удалить условие 1').click();
  });
  await step('conditionRemoved', async () => {
    agree = true;
    await button(delivery, 'Удалить условие 1').click();
  });

  const meaning = await openCardSection(page, '4. Смысл');
  await step('meaningCopied', async () => {
    await choose(meaning).selectOption({ label: 'Шерстяное пальто' });
    await button(meaning, 'Скопировать блок').click();
  });
  await step('meaningPhoto', async () => {
    await picker(meaning).setInputFiles(files('meaning.png'));
    await meaning.locator('img').waitFor();
  });
  await step('meaningPhotoRemoved', () =>
    button(meaning, 'Удалить фото смыслового блока').click(),
  );

  const reviews = await openCardSection(page, '6. Отзывы');
  const review = reviews.locator('article').nth(1);
  await step('reviewName', () => type(text(review, 'Имя'), 'Ольга'));
  await step('reviewText', () =>
    type(text(review, 'Текст отзыва'), 'Село\nидеально'),
  );
  await step('reviewPhoto', async () => {
    await picker(review).setInputFiles(files('olga.png'));
    await review.locator('img').waitFor();
  });
  await step('reviewPhotoReplaced', async () => {
    const old = await review.locator('img').getAttribute('src');
    await picker(review).setInputFiles(files('olga-2.png'));
    await page.waitForFunction(
      (src) =>
        [...document.querySelectorAll('#product-card-block article img')].every(
          (image) => image.getAttribute('src') !== src,
        ),
      old,
    );
  });
  await step('reviewPhotoRemoved', () =>
    button(review, 'Удалить фото').click(),
  );
  await step('casesYes', () => button(reviews, 'Да').click());
  await step('casesNo', () => button(reviews, 'Нет').click());

  const final = await openCardSection(page, '7. Финальный CTA');
  const phone = final.locator('input[type=tel]');
  for (const [i, typed] of ['8999', '123456', '789'].entries())
    await step(`phone${i}`, async () => {
      await phone.press('End');
      await phone.pressSequentially(typed);
    });
  await step('phoneErased', async () => {
    for (let i = 0; i < 5; i++) await phone.press('Backspace');
  });
  await step('finalOpened', () =>
    final.getByText('Редактировать тексты и CTA').click(),
  );
  await step('finalHeading', () =>
    type(text(final, 'Заголовок'), 'Обсудим платье'),
  );
  await step('finalElsewhere', async () => {
    await set('final_cta_consent', 'Согласен');
    await refocus();
  });

  // Queries from «Семантика и спрос».
  const queries = cardSemantics(page);
  await step('queries', async () => {
    await api(`${audit}/semantics`, 'PUT', {
      page: `product:${seeded.product}`,
      keywords: ['сшить платье', 'ателье рядом'],
    });
    await refocus();
    await queries.locator(':scope > summary').click();
  });
  await step('sources', () =>
    button(queries, 'Выбрать из «Семантики и спроса»').click(),
  );
  await step('sourcePicked', () =>
    button(queries, 'Добавить на страницу фразу «платье на заказ»').click(),
  );
  await step('sourceDropped', async () => {
    await rate(api, seeded, 'платье на заказ', 'low');
    await refocus();
  });

  // The decisions of a block, of the queries and of the card.
  const decision = (within) => within.getByLabel('Не учитывать').last();
  await step('blockExcluded', () => decision(gallery).click());
  await step('blockIncluded', () => decision(gallery).click());
  await step('queriesExcluded', () => decision(queries).click());
  await step('cardExcluded', () => decision(of).click());
  await step('refused', async () => {
    const stop = await refuse();
    await decision(of).click();
    await of.getByText('Запись закрыта').waitFor();
    await stop();
  });

  // What was opened by hand is open again.
  await step('again', () => visit());
  await page.evaluate(() => {
    window.localStorage.clear();
    window.sessionStorage.clear();
  });
  // Links open the block around their place and scroll to it.
  const places = [
    'product-card-price',
    'product-card-description',
    'product-card-result',
    'product-card-conditions',
    'site-audit',
    'site-audit-home',
    'site-audit-catalog-hub',
    'site-audit-categories',
    'site-audit-about',
    'site-audit-delivery',
    'site-audit-cookie',
    'site-audit-header',
    'site-audit-landing',
    'site-audit-footer',
    'site-audit-unknown',
  ];
  const opened = () =>
    page.evaluate(() =>
      [...document.querySelectorAll('main details')].map((e) => [
        e.querySelector('summary')?.innerText,
        e.open,
      ]),
    );
  const links = {};
  for (const place of places) {
    await step(`link:${place}`, () => visit(`#${place}`));
    await page.clock.fastForward(6000);
    await quiet();
    links[place] = { open: await opened() };
  }
  // The position only on a page that has loaded: the blocks above it load in any
  // order.
  await visit();
  for (const place of places) {
    await page.evaluate((hash) => (location.hash = hash), place);
    await quiet();
    await page.clock.fastForward(6000);
    await quiet();
    links[place].top = await page.evaluate(async (id) => {
      // Inside a closed block the place has no position: its block has.
      let node = document.getElementById(id);
      while (node && !node.checkVisibility()) node = node.parentElement;
      return node && Math.round(node.getBoundingClientRect().top);
    }, place);
    links[place].after = await opened();
  }
  steps.links = links;
  steps.questions = questions;
  await context.close();
  // Files picked together are sent together, in any order.
  const isUpload = (body) => body?.[1].includes('/site-images?');
  for (let i = 1; i < bodies.length; i++)
    if (
      isUpload(bodies[i - 1]) &&
      isUpload(bodies[i]) &&
      bodies[i - 1][1] > bodies[i][1]
    )
      [bodies[i - 1], bodies[i]] = [bodies[i], bodies[i - 1]];
  return { steps, writes, bodies, errors };
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 1));
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log(
    `G01Bg journey: ${Object.keys(react.steps).length} React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
