// G01Bf behavior journey of «Страница услуги · Продукт/Услуга», its photos and
// the picking of queries from «Семантика и спрос», on the React reference and
// the Rust candidate against one isolated local API. After every step the texts,
// form values, opened blocks and focus must be identical, and so must the writes
// with their bodies.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  button,
  openServiceSection,
  PICTURE,
  rate,
  seedCtas,
  seedPhrases,
  seedService,
  servePictures,
  service,
  serviceSemantics,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const account = {
  email: `g01bf-journey-${randomUUID()}@example.com`,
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
  await seedService(api, seeded, {}, { page: false });
  await seedPhrases(api, seeded, 0);
  await servePictures(page);
  // An instant answer may come before the frame in which the disabled button
  // loses the focus.
  await page.route('**/missing.png', async (route) => {
    await new Promise((done) => setTimeout(done, 300));
    await route.fulfill({ status: 404, body: '' });
  });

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
    bodies.push([
      request.method(),
      named(new URL(request.url()).pathname),
      JSON.parse(named(request.postData() ?? 'null')),
    ]);
  });

  const steps = {};
  const state = () =>
    page.evaluate((unported) => {
      const node = document.querySelector('#service-page-block');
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
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(`${origin}${root}/gates/analytics`);
    await service(page).waitFor({ timeout: 60000 });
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

  const text = (within, label) =>
    within.getByRole('textbox', { name: label, exact: true });
  const of = service(page);
  const set = (key, value) =>
    api(`${audit}/service-pages/${seeded.product}/fields`, 'PATCH', {
      key,
      value,
    });

  await step('added', () => button(of, '+ Добавить содержимое').click());
  await step('hero', () => openServiceSection(page, '1. Герой'));
  const hero = await openServiceSection(page, '1. Герой');
  await step('h1', () => type(text(hero, 'H1'), 'Платье на заказ'));
  await step('h1Lines', () => type(text(hero, 'H1'), 'Платье\nза неделю'));
  await step('button', () => type(text(hero, 'Кнопка'), 'Записаться'));
  await step('buttonPicked', async () => {
    await button(hero, 'Выбрать CTA из стратегической основы').click();
    await hero.getByRole('button', { name: /Посмотреть работы/ }).click();
  });
  const flag = (within, label) =>
    within.getByRole('combobox', { name: `Статус элемента · ${label}` });
  await step('flagImprove', () =>
    flag(hero, 'Подзаголовок').selectOption('needs_improvement'),
  );
  await step('flagNote', () =>
    type(hero.getByRole('textbox', { name: /улучш/i }).first(), 'Короче'),
  );
  await step('flagBroken', () =>
    flag(hero, 'Подзаголовок').selectOption('broken'),
  );
  await step('flagBrokenNote', () =>
    type(text(hero, 'Подзаголовок'), 'Не виден'),
  );
  await step('flagWorks', () =>
    flag(hero, 'Подзаголовок').selectOption('works'),
  );
  await step('elsewhere', async () => {
    await set('service_subhead', 'Текст из другого окна');
    await refocus();
  });

  // Photos: one with «До».
  const photo = 'Фото результата или мастера';
  const link = (n = 0) =>
    hero.getByLabel(/Прямая ссылка на изображение$/).nth(n);
  const attach = (n = 0) => button(hero, 'Добавить по ссылке').nth(n);
  await step('photoHttp', async () => {
    await link().fill('http://images.example.com/photo.png');
    await attach().click();
  });
  await step('photoMissing', async () => {
    await link().fill('https://images.example.com/missing.png');
    await attach().click();
    await hero
      .getByRole('alert')
      .getByText(/Не удалось/)
      .waitFor();
  });
  await step('photoLinked', async () => {
    await link().fill(` ${PICTURE} `);
    await attach().click();
    await hero.locator('img').waitFor();
  });
  await step('photoAlt', () =>
    type(text(hero, `${photo} · Альтернативный текст`), 'Мастер с платьем'),
  );
  await step('photoFormat', () =>
    hero
      .locator('input[type=file]')
      .last()
      .setInputFiles({
        name: 'a.gif',
        mimeType: 'image/gif',
        buffer: Buffer.from('GIF89a'),
      }),
  );
  await step('photoBefore', async () => {
    await link(1).fill(PICTURE);
    await attach(1).click();
    await hero.locator('img').nth(1).waitFor();
  });
  await step('photoRefused', async () => {
    const stop = await refuse();
    await button(hero, 'Убрать изображение').first().click();
    await button(hero, 'Повторить сохранение').waitFor();
    await stop();
  });
  await step('photoRetried', () =>
    button(hero, 'Повторить сохранение').click(),
  );
  await step('photoStale', async () => {
    await set(
      'service_hero_media',
      JSON.stringify({
        previous_media: JSON.stringify({
          after: null,
          before: { url: PICTURE, alt: '' },
        }),
        value: JSON.stringify({ after: null, before: null }),
      }),
    );
    await button(hero, 'Убрать изображение').first().click();
  });
  // The refused change stays shown.
  await step('photoReloaded', () => refocus());

  // A list text as cards.
  const pains = await openServiceSection(page, '2. Боли');
  const pain = (n) => text(pains, `2–3 формулы · ${n}`);
  await step('painFirst', () => type(pain(1), 'Не садится'));
  await step('painThird', () => type(pain(3), 'Долго\nждать'));
  await step('painMore', () => button(pains, '+ Добавить карточку').click());
  await step('painMoreAgain', () =>
    button(pains, '+ Добавить карточку').click(),
  );
  await step('painExtraRemoved', () =>
    pains.getByRole('button', { name: /^Удалить 5/ }).click(),
  );
  await step('painFourth', () => type(pain(4), 'Дорого'));
  await step('painEqual', () => type(pain(2), 'Не садится'));
  await step('painRemoved', () =>
    pains.getByRole('button', { name: /^Удалить 1/ }).click(),
  );
  await step('painEmptied', () => type(pain(1), ''));
  await step('painElsewhere', async () => {
    await set('service_pain_solutions', 'Один\nДва\nТри\nЧетыре');
    await refocus();
  });

  // Cards with photos.
  const cases = await openServiceSection(page, '3. Кейсы');
  const one = (n) => text(cases, `2–4 кейса · ${n}`);
  await step('caseText', () => type(one(1), 'Свадьба за неделю'));
  await step('casePhoto', async () => {
    await cases
      .getByLabel('Фото кейса · 1 · Прямая ссылка на изображение')
      .fill(PICTURE);
    await button(cases, 'Добавить по ссылке').first().click();
    await cases.locator('img').waitFor();
  });
  await step('caseAdded', () =>
    button(cases, '+ Добавить карточку').first().click(),
  );
  await step('caseAddedText', () => type(one(3), 'Пиджак по фото'));
  await step('caseRemovedEmpty', () =>
    cases.getByRole('button', { name: 'Удалить 2 · 2–4 кейса' }).click(),
  );
  await step('caseElsewhere', async () => {
    await set('service_cases', 'Новый кейс\nСвадьба за неделю');
    await refocus();
  });
  await step('caseMoved', () => type(one(1), 'Другой кейс'));
  await step('caseRemoved', () =>
    cases.getByRole('button', { name: 'Удалить 2 · 2–4 кейса' }).click(),
  );

  const faq = await openServiceSection(page, '7. FAQ');
  await step('faq', () =>
    type(text(faq, '6–10 вопросов · 1'), 'Сколько ждать?'),
  );
  const contacts = await openServiceSection(page, '8. Контакты');
  const phone = contacts.locator('input[type=tel]');
  for (const [i, typed] of ['8999', '1234567', '89'].entries())
    await step(`phone${i}`, async () => {
      await phone.press('End');
      await phone.pressSequentially(typed);
    });
  await step('phoneErased', async () => {
    for (let i = 0; i < 5; i++) await phone.press('Backspace');
  });

  // Queries from «Семантика и спрос».
  const queries = serviceSemantics(page);
  await step('queries', async () => {
    await api(`${audit}/semantics`, 'PUT', {
      page: `service:${seeded.product}`,
      keywords: ['сшить платье', 'ателье рядом'],
    });
    await refocus();
    await queries.locator(':scope > summary').click();
  });
  await step('sources', () =>
    button(queries, 'Выбрать из «Семантики и спроса»').click(),
  );
  await step('sourcesMedium', () =>
    queries.getByLabel(/^Показать фразы/).click(),
  );
  await step('sourcePicked', () =>
    button(queries, 'Добавить на страницу фразу «платье на заказ»').click(),
  );
  await step('sourceLinked', () =>
    queries.getByRole('button', { name: /^Связать запрос/ }).click(),
  );
  await step('sourceDropped', async () => {
    await rate(api, seeded, 'платье на заказ', 'medium');
    await rate(api, seeded, 'сшить платье', 'low');
    await refocus();
  });
  await step('notRelevant', () =>
    queries
      .getByLabel('Отметить запрос «платье на заказ» как не релевантный')
      .click(),
  );
  await step('relevantAgain', () =>
    queries
      .getByLabel('Отметить запрос «платье на заказ» как не релевантный')
      .click(),
  );
  await step('queryRemoved', () =>
    button(queries, 'Удалить запрос «платье на заказ»')
      .or(queries.getByTitle('Удалить', { exact: false }))
      .first()
      .click(),
  );
  await step('sourcesHidden', () => button(queries, 'Скрыть выбор').click());

  await step('setting', async () => {
    const heading = await openServiceSection(
      page,
      'Заголовок и описание страницы',
    );
    await type(heading.getByRole('textbox').first(), 'Платье на заказ');
  });
  const needed = of.locator('select').first();
  await step('notNeeded', () => needed.selectOption('not_needed'));
  await step('needed', () => needed.selectOption('needed'));
  await step('excluded', () => of.getByLabel('Не учитывать').click());
  await step('refused', async () => {
    const stop = await refuse();
    await of.getByLabel('Не учитывать').click();
    await of.getByText('Запись закрыта').waitFor();
    await stop();
  });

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
    `G01Bf journey: ${Object.keys(react.steps).length} React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
