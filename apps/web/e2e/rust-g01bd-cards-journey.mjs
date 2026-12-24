// G01Bd behavior journey of the site audit cards on the shared page model,
// «Доставка / гарантии», «Хедер» and «Лендинг» on the React reference and the
// Rust candidate against one isolated local API. After every step the texts,
// form values, opened blocks and focus must be identical, and so must the writes
// with their bodies.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  block,
  button,
  cardOf,
  LEGAL,
  openAll,
  openCard,
  openWithin,
  seedCtas,
  seedTerms,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const account = {
  email: `g01bd-journey-${randomUUID()}@example.com`,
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
  await seedTerms(api, seeded);
  /** «Условия проекта» changed in another window. */
  const terms = async (call, placement, legal = {}) => {
    const system = await call(root + '/marketing-system');
    await call(
      root + '/marketing-system',
      'PUT',
      {
        platform: {
          fixed: { contacts: 'https://example.com/kontakty' },
          legal: { ...LEGAL, site_rules_placement: placement, ...legal },
        },
        infra: [],
        channels: [],
      },
      system.version,
    );
  };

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

  const text = (within, label) =>
    within.getByRole('textbox', { name: label, exact: true });
  const flag = (within, label) =>
    within.getByRole('combobox', { name: `Статус элемента · ${label}` });
  const usage = (within) => within.getByLabel('Использование страницы').first();

  // «О нас»: elements with a flag and a note.
  const about = cardOf('about')(page);
  await step('about', () => openAll(page, 'about'));
  await step('aboutText', () => type(text(about, 'Основатель'), 'Анна'));
  await step('aboutImprove', () =>
    flag(about, 'Основатель').selectOption('needs_improvement'),
  );
  await step('aboutNote', () =>
    type(text(about, 'Вариант улучшения'), 'Добавить фото'),
  );
  await step('aboutBroken', () =>
    flag(about, 'Основатель').selectOption('broken'),
  );
  await step('aboutBrokenNote', () =>
    type(text(about, 'Основатель'), 'Фото не открывается'),
  );
  await step('aboutWorks', () =>
    flag(about, 'Основатель').selectOption('works'),
  );
  await step('aboutDimmed', () =>
    flag(about, 'H1').first().selectOption('not_needed'),
  );
  await step('aboutPicker', () =>
    button(
      about.getByRole('group', { name: 'Финальный CTA', exact: true }),
      'Выбрать CTA из стратегической основы',
    ).click(),
  );
  await step('aboutPicked', () =>
    page.getByRole('dialog').getByRole('button').first().click(),
  );
  await step('aboutElsewhere', async () => {
    await text(about, 'Команда').fill('недописанная');
    await api(`${audit}/cards/about/fields`, 'PATCH', {
      key: 'about_backstage',
      value: 'Мастерская',
    });
    await refocus();
  });
  await step('aboutRefused', async () => {
    const stop = await refuse();
    await flag(about, 'Команда').selectOption('works');
    await block(page).getByText('Запись закрыта').waitFor();
    await stop();
  });
  await step('aboutNotNeeded', () => usage(about).selectOption('not_needed'));
  await step('aboutNeeded', () => usage(about).selectOption('needed'));
  await step('aboutExcluded', () => about.getByLabel('Не учитывать').click());

  // Pages without a legal notice of their own rules and with one.
  const contacts = cardOf('contacts')(page);
  await step('contacts', () => openAll(page, 'contacts'));
  await step('contactsPhone', () =>
    type(text(contacts, 'Телефон'), '+7 495 000-00-00'),
  );
  await step('contactsAddress', () =>
    type(text(contacts, 'Адрес + схема проезда'), 'Москва, Тверская, 1'),
  );
  await step('contactsCopied', () =>
    button(contacts, 'Копировать все').nth(1).click(),
  );
  await step('contactsCopyFailed', async () => {
    await page.evaluate(() => (window.copyFails = true));
    await button(contacts, 'Копировать все').first().click();
  });
  await page.evaluate(() => (window.copyFails = false));
  const mode = (within) => within.getByLabel('Нужна ли секция');
  await step('contactsSectionOff', () =>
    mode(contacts).nth(1).selectOption('not_needed'),
  );
  await step('contactsSectionOn', () =>
    mode(contacts).nth(1).selectOption('needed'),
  );
  await step('contactsResult', () =>
    type(text(contacts, 'Результат секции').nth(1), 'Проверено'),
  );
  await step('contactsProofFlag', () =>
    flag(contacts, 'Доказательство').nth(1).selectOption('missing'),
  );
  await step('contactsCta', () =>
    type(text(contacts, 'Текст финального CTA'), 'Позвонить мастеру'),
  );
  await step('contactsNoCta', () =>
    contacts.getByLabel('Нужен ли финальный CTA').selectOption('not_needed'),
  );
  await step('offer', () => openAll(page, 'legal-offer'));
  const agreement = cardOf('legal-user-agreement')(page);
  await step('agreement', () => openAll(page, 'legal-user-agreement'));
  await step('agreementInOffer', async () => {
    await terms(api, 'offer');
    await refocus();
  });
  await step('offerOpened', async () => {
    await cardOf('legal-offer')(page)
      .locator(':scope > summary > span')
      .first()
      .click();
    await button(agreement, 'Открыть правила в публичной оферте').click();
  });
  const consent = cardOf('data-consent')(page);
  await step('consent', () => openAll(page, 'data-consent'));
  await step('formsZone', () =>
    consent.getByLabel('Правовая зона').first().selectOption('ru_eu'),
  );
  await step('formsAnswer', () =>
    consent.getByLabel('Главная · ПДн').selectOption('not_required'),
  );
  await step('formsStatus', () =>
    consent.getByLabel('Другое · Статус').selectOption('works'),
  );
  await step('formsEvidence', () =>
    type(consent.getByLabel('Контакты · Источник'), 'скрин 1'),
  );

  // «Доставка / гарантии»: contacts and documents of the other cards.
  const delivery = cardOf('delivery')(page);
  await step('delivery', () => openAll(page, 'delivery'));
  await step('deliveryH1', () =>
    type(text(delivery, 'H1 страницы'), 'Доставка'),
  );
  await step('deliveryIntro', () =>
    type(text(delivery, 'Краткое описание').first(), 'Привозим по Москве'),
  );
  await step('deliveryCopied', () =>
    button(delivery, 'Копировать все').first().click(),
  );
  await step('deliveryImplemented', () =>
    delivery.getByLabel('Реализовано').click(),
  );
  await step('deliveryTerms', async () => {
    await terms(api, 'page', { sale_type: null, contract: null });
    await refocus();
  });
  if (await button(delivery, 'Подтвердить результат проверки сайта').count())
    throw new Error('the confirmation is a link');

  // «Хедер».
  const header = cardOf('header')(page);
  await step('header', () => openAll(page, 'header'));
  const check = (name) => header.getByRole('checkbox', { name });
  await step('headerLogo', () => check(/^Логотип/).click());
  await step('headerCategory', () => check(/^Костюмы/).click());
  await step('headerSpecial', () => check(/^Показать СПЕЦИАЛ/).click());
  await step('headerSpecialName', () =>
    type(text(header, 'Название пункта'), 'Новинки'),
  );
  await step('headerSpecialOff', () => check(/^Показать СПЕЦИАЛ/).click());
  await step('headerCategoryElsewhere', async () => {
    await api(`${root}/categories`, 'POST', { name: 'Пальто' });
    await refocus();
  });

  for (const name of ['thank-you', 'not-found'])
    await step(name, () => openAll(page, name));

  // «Лендинг»: the default page, then pages added by hand.
  const landing = cardOf('landing')(page);
  const landingPage = (n) => landing.locator(':scope > div > section').nth(n);
  const name = (n) => text(landingPage(n), 'Название страницы');
  await step('landing', () => openCard(page, cardOf('landing')));
  await step('landingAdded', () =>
    button(landing, '+ Добавить страницу').click(),
  );
  await step('landingAddedOther', () =>
    button(landing, '+ Добавить страницу').click(),
  );
  await step('landingNamed', () => type(name(0), ' Свадебный сезон '));
  await step('landingNameSame', () => type(name(0), 'Свадебный сезон  '));
  await step('landingNeeded', async () => {
    await usage(landingPage(0)).selectOption('needed');
    await quiet();
    await openWithin(landingPage(0));
  });
  await step('landingText', () =>
    type(text(landingPage(0), 'Подзаголовок'), 'Платье за семь дней'),
  );
  await step('landingFlag', () =>
    flag(landingPage(0), 'Визуал').selectOption('missing'),
  );
  await step('landingRenamed', () => type(name(0), 'Весна'));
  await step('landingRemoved', () =>
    landingPage(1)
      .getByRole('button', { name: /^Удалить страницу/ })
      .click(),
  );
  steps.copies = await page.evaluate(() => window.copied);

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
    `G01Bd journey: ${Object.keys(react.steps).length} React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
