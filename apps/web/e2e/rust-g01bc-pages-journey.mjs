// G01Bc behavior journey of the site audit cards «Каталог (хаб)», «Категории»
// and «Страница блога» on the React reference and the Rust candidate against one
// isolated local API. After every step the texts, form values, opened blocks and
// focus must be identical, and so must the writes with their bodies.
// - hub: texts, pictures, CTAs, reviews, linked pages, picker, confirmation,
//   pagination, «Использование страницы» and decisions;
// - categories: pages of the registry and added ones, copy, names, products with
//   their order, settings and problems, reviews, related pages, removal;
// - blog: settings that show and hide its parts;
// - values changed in another window, a refusal, blocks opened again on reload.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  block,
  blog,
  button,
  categoriesCard,
  categoryPage,
  hub,
  openCard,
  openCategoryPage,
  openWithin,
  PICTURE,
  sectionIn,
  seedCategoryPages,
  seedCtas,
  seedHub,
  seedPlatform,
  servePictures,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const account = {
  email: `g01bc-journey-${randomUUID()}@example.com`,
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
  const products = await seedPlatform(api, seeded, 11);
  await seedHub(api, seeded);
  await seedCategoryPages(api, seeded, products);
  await servePictures(page);

  // Ids differ between the projects; each gets the number of its first use.
  const ids = new Map();
  const named = (text) =>
    text.replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, (id) => {
      if (!ids.has(id)) ids.set(id, `id${ids.size}`);
      return ids.get(id);
    });
  const bodies = [];
  page.on('request', (request) => {
    if (request.method() === 'GET' || !request.url().includes(audit)) return;
    bodies.push([
      request.method(),
      named(new URL(request.url()).pathname),
      JSON.parse(named(request.postData() ?? 'null')),
    ]);
  });

  const steps = {};
  const state = () =>
    page.evaluate((unported) => {
      const node = document.querySelector('#site-audit');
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
        anchors: all('[id^="catalog-hub-field-"], [id^="category-desc"]').map(
          (e) => e.id,
        ),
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
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(`${origin}${root}/gates/analytics`);
    await block(page).waitFor({ timeout: 60000 });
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

  // «Каталог (хаб)».
  const own = () => hub(page);
  await step('hub', () => openCard(page, hub));
  await step('hubSections', () => openWithin(own()));
  const text = (within, label) =>
    within.getByRole('textbox', { name: label, exact: true });
  await step('hubText', () => type(text(own(), 'H1').first(), 'Все вещи'));
  await step('hubPicture', async () => {
    const card = own().locator('article').nth(1);
    await card.getByText('Вставить URL').click();
    await type(card.getByRole('textbox', { name: /^Картинка/ }), PICTURE);
  });
  await step('hubCategoryText', () =>
    type(
      own().getByRole('textbox', { name: 'Описание · Продукт/Услуга' }).nth(1),
      'Костюмы по меркам',
    ),
  );
  await step('hubOrderElsewhere', async () => {
    await api(`${audit}/categories/${categories[0]}/move`, 'POST', {
      direction: 'down',
    });
    await refocus();
  });
  const reviews = (within) => within.getByLabel('Есть отзывы/кейсы');
  await step('hubReviewsNo', () => reviews(own()).selectOption('no'));
  await step('hubReviewsUnset', () => reviews(own()).selectOption(''));
  await step('hubReviewsRefused', async () => {
    const stop = await refuse();
    await reviews(own()).selectOption('yes');
    await block(page).getByText('Запись закрыта').waitFor();
    await stop();
  });
  await step('hubReviewsYes', () => reviews(own()).selectOption('yes'));
  const links = (within) => sectionIn(within, '5. Пагинация + перелинковка');
  const add = (within) =>
    button(links(within), 'Добавить страницу в перелинковку');
  const pick = (within, name) =>
    links(within).getByRole('menuitemradio', { name }).click();
  const confirm = (within) => button(links(within), 'Подтвердить').click();
  await step('hubLinkRemoved', () =>
    links(own()).getByTitle('Убрать из перелинковки').last().click(),
  );
  await step('hubApproved', () =>
    button(links(own()), 'Подтвердить готовность').click(),
  );
  await step('hubPicker', () => add(own()).click());
  await step('hubPicked', () => pick(own(), /О нас/));
  await step('hubPickedOther', () => pick(own(), /Костюмы/));
  await step('hubConfirmed', () => confirm(own()));
  await step('hubPickerClosed', async () => {
    await add(own()).click();
    await add(own()).click();
  });
  await step('hubPage2', () => button(links(own()), '2').click());
  await step('hubMore', () => button(links(own()), 'Показать ещё').click());
  await step('hubPage1', () => button(links(own()), '1').click());
  await step('hubNoLinks', async () => {
    const remove = links(own()).getByTitle('Убрать из перелинковки');
    while (await remove.count()) {
      await remove.first().click();
      await quiet();
    }
  });
  await step('hubSuggested', () =>
    button(links(own()), 'Костюмы').first().click(),
  );
  await step('hubSuggestedConfirmed', () => confirm(own()));
  const usage = (within) => within.getByLabel('Использование страницы').first();
  await step('hubNotNeeded', () => usage(own()).selectOption('not_needed'));
  await step('hubNeeded', () => usage(own()).selectOption('needed'));
  await step('hubImplemented', () => own().getByLabel('Реализовано').click());
  await step('hubClosed', () =>
    own().locator(':scope > summary > span').first().click(),
  );

  // «Категории».
  await step('categories', () => openCard(page, categoriesCard));
  const dresses = () =>
    categoriesCard(page)
      .locator(':scope > div > section')
      .filter({ has: page.locator('input[readonly][value]') })
      .nth(1);
  await step('copied', async () => {
    await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
    await button(dresses(), 'Копировать').click();
    await dresses().getByText('Скопировано').waitFor();
  });
  await step('copiedOver', async () => {
    await page.clock.runFor(1600);
    await page.evaluate(() => (window.copyFails = true));
    await button(dresses(), 'Копировать').click();
  });
  await step('copyFailedOver', async () => {
    await page.clock.runFor(1600);
    await page.clock.resume();
  });
  steps.copied.text = await page.evaluate(() => window.copied);
  // The order of the registry was changed above: «Платья» are second.
  await step('category', () => openCategoryPage(page, 1));
  await step('categorySections', () => openWithin(categoryPage(page, 1)));
  const dress = () => categoryPage(page, 1);
  const card = (n) =>
    sectionIn(dress(), '2. Товары · список').locator('article').nth(n);
  await step('categoryIntro', () =>
    type(text(dress(), 'Intro'), 'Платья для любого события'),
  );
  await step('categoryH1', () => type(text(dress(), 'H1').first(), 'Платья'));
  await step('categorySecondButton', () =>
    type(text(dress(), 'Вторая кнопка'), 'Написать мастеру'),
  );
  await step('problemShown', () =>
    button(dress(), 'Заполнить описание').first().click(),
  );
  await step('productDescription', async () => {
    await page.keyboard.type('Шёлк в пол');
    await leave();
  });
  await step('productDown', () =>
    card(0).getByRole('button', { name: /ниже$/ }).click(),
  );
  await step('productDownByKey', () => page.keyboard.press('Enter'));
  await step('productUp', () =>
    card(1).getByRole('button', { name: /выше$/ }).click(),
  );
  await step('productSettings', () =>
    card(0).getByText('Настроить карточку').click(),
  );
  await step('productPrice', () =>
    type(card(0).getByLabel('Цена'), 'от 30 000 ₽'),
  );
  await step('productPicture', () =>
    type(card(0).getByLabel('Прямая ссылка на фото'), PICTURE),
  );
  await step('productPictureWrong', () =>
    type(card(0).getByLabel('Прямая ссылка на фото'), 'не ссылка'),
  );
  await step('productOrder', () => card(0).getByLabel('Кнопка заказа').click());
  await step('productOrderEscape', () => page.keyboard.press('Escape'));
  await step('productOrderTyped', () =>
    type(card(0).getByLabel('Кнопка заказа'), 'Сшить такое'),
  );
  await step('productElsewhere', async () => {
    await card(0).getByLabel('Цена').fill('недописанная');
    await api(`${audit}/category-pages/${categories[0]}/fields`, 'PATCH', {
      key: `product:${products[1]}:price`,
      value: '1 ₽',
    });
    await refocus();
  });
  await step('reviewText', () => type(text(dress(), 'Имя').nth(1), 'Ольга'));
  await step('categoryReviewsNo', () => reviews(dress()).selectOption('no'));
  await step('relatedHeading', () =>
    type(text(dress(), 'H2: Заголовок'), 'Ещё посмотрите'),
  );
  await step('relatedRemoved', async () => {
    const remove = links(dress()).getByTitle('Убрать из перелинковки');
    while (await remove.count()) {
      await remove.first().click();
      await quiet();
    }
  });
  await step('relatedPicker', () => add(dress()).click());
  await step('relatedAdded', async () => {
    await links(dress()).getByRole('menuitemradio').first().click();
    await confirm(dress());
  });
  await step('categoryClosed', () =>
    dress()
      .getByRole('button', { name: /^Показать или скрыть/ })
      .click(),
  );
  const needed = (within) =>
    within.getByLabel('Использование страницы в проекте');
  // The reference repeats the saved value instead of sending the choice.
  await step('categoryUndecided', () =>
    needed(dress()).selectOption('undecided'),
  );

  // Pages added by hand.
  await step('pageAdded', () =>
    button(categoriesCard(page), '+ Добавить страницу').click(),
  );
  const last = () => categoryPage(page, 4);
  const name = (within) =>
    within.getByLabel('Название страницы', { exact: true });
  await step('pageNamed', () => type(name(last()), 'Подарочные карты'));
  await step('pageNameSame', () => type(name(last()), ' Подарочные карты '));
  await step('pageNeeded', () => needed(last()).selectOption('not_needed'));
  await step('pageOpened', async () =>
    openWithin(await openCategoryPage(page, 4)),
  );
  await step('pageRenamed', () => type(name(last()), 'Сертификаты'));
  await step('pageIntro', () => type(text(last(), 'Intro'), 'На любую сумму'));
  await step('pageRemoved', () =>
    last()
      .getByRole('button', { name: /^Удалить страницу/ })
      .click(),
  );

  // «Страница блога».
  await step('blog', async () => {
    await openCard(page, blog);
    await openWithin(blog(page));
  });
  const option = (label) =>
    blog(page).getByRole('combobox', { name: label, exact: true });
  await step('blogCover', () => option('Обложка').selectOption('yes'));
  await step('blogCoverUrl', () =>
    type(text(blog(page), 'URL обложки').last(), PICTURE),
  );
  await step('blogBreadcrumbs', () =>
    option('Хлебные крошки').selectOption('yes'),
  );
  await step('blogRubrics', () =>
    option('Использовать рубрики').selectOption('yes'),
  );
  await step('blogNavigation', () => option('Навигация').selectOption('more'));
  await step('blogPortion', () =>
    option('Публикаций за один раз').selectOption('12'),
  );
  await step('blogComponent', () =>
    option('Компонент списка').selectOption('IX02'),
  );
  await step('blogFeed', () => option('Способ вывода').selectOption('fd'));
  await step('blogList', () => option('Способ вывода').selectOption('ix'));
  await step('blogDates', () => option('Даты публикаций').selectOption('yes'));
  await step('blogTitle', () =>
    type(text(blog(page), 'Главный заголовок блога').first(), 'Статьи'),
  );
  await step('blogCoverOff', () => option('Обложка').selectOption('no'));

  // What was opened by hand is open again.
  await step('again', () => visit());
  await context.close();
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
    `G01Bc journey: ${Object.keys(react.steps).length} React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
