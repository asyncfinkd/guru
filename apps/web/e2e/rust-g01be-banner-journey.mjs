// G01Be behavior journey of the site audit cards «Cookie-баннер» and «Футер»
// on the React reference and the Rust candidate against one isolated local API. After every step the texts,
// form values, opened blocks and focus must be identical, and so must the writes
// with their bodies.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  banner,
  block,
  button,
  cardOf,
  CONTACTS,
  LEGAL,
  openAll,
  openWithin,
  seedFields,
  seedTerms,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const account = {
  email: `g01be-journey-${randomUUID()}@example.com`,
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
  const choice = (within, label) =>
    within.getByRole('combobox', { name: label, exact: true });
  const cookie = cardOf('cookie')(page);
  const save = (fields) => seedFields(api, seeded, 'cookie', fields);

  // The widget of Tilda: consent is required.
  await step('widget', () => openAll(page, 'cookie'));
  await step('widgetHeading', () =>
    type(text(cookie, 'Заголовок виджета'), 'Мы используем cookie'),
  );
  await step('widgetHeadingEmpty', () =>
    type(text(cookie, 'Заголовок виджета'), ''),
  );
  await step('widgetHeadingAgain', () =>
    type(text(cookie, 'Заголовок виджета'), 'Cookie на сайте'),
  );
  const usage = (n) => choice(cookie, 'Использование на сайте').nth(n);
  await step('categoryUsed', () => usage(0).selectOption('yes'));
  await step('categoryTitle', () =>
    type(text(cookie, 'Заголовок категории').nth(1), 'Счётчики'),
  );
  await step('categoryOther', () => usage(1).selectOption('no'));
  await step('policy', () =>
    type(text(cookie, 'Подпись первой ссылки'), 'Наша политика'),
  );
  await step('zone', () =>
    choice(cookie, 'Правовая зона').selectOption('ru_eu'),
  );
  await step('previewSettings', () =>
    button(cookie, 'COOKIE SETTINGS')
      .or(cookie.locator('section section button').nth(2))
      .first()
      .click(),
  );
  await step('previewChoice', () =>
    cookie.locator('section section input[type=checkbox]').nth(1).click(),
  );
  await step('previewConfirmed', () =>
    cookie.locator('section section button').first().click(),
  );
  await step('previewOpened', () =>
    button(cookie, 'Открыть постоянный виджет').click(),
  );
  await step('previewAccepted', () =>
    cookie.locator('section section button').first().click(),
  );
  await step('widgetHidden', () =>
    cookie.getByLabel(/^Всегда показывать виджет/).selectOption('no'),
  );
  await step('widgetCopied', () =>
    button(cookie, 'Копировать настройки для Tilda').click(),
  );
  await step('widgetCopyFailed', async () => {
    await page.evaluate(() => (window.copyFails = true));
    await button(cookie, 'Копировать настройки для Tilda').click();
  });
  await page.evaluate(() => (window.copyFails = false));
  await step('approved', async () => {
    const approve = button(cookie, 'Согласовать требования');
    if (await approve.count()) await approve.click();
  });
  await step('changedElsewhere', async () => {
    await save(
      banner({
        intro: 'Новый текст',
        hero__result: 'Коротко',
        hero__proof: 'Бриф',
      }),
    );
    await refocus();
  });
  await step('notes', async () => {
    const notes = cookie.getByText('Ранее сохранённые заметки');
    if (await notes.count()) await notes.click();
  });

  // A mode without buttons of its own has the plain layout.
  await step('plain', async () => {
    await terms(api, 'page', { tracking_consent: false });
    await save({ cookie_mode: 'notice_only' });
    await refocus();
    await openWithin(cookie);
  });
  await step('plainText', () =>
    type(text(cookie, 'Текст уведомления'), 'Только необходимые cookie'),
  );
  await step('plainCopied', () =>
    button(cookie, 'Копировать для сайта').click(),
  );
  await step('plainResult', () =>
    type(text(cookie, 'Указание для черновика').first(), 'Без жаргона'),
  );
  await step('plainMode', () =>
    choice(cookie, 'Учитывать раздел при генерации ИИ')
      .nth(1)
      .selectOption('not_needed'),
  );
  // The select is in a closed section, which opens.
  await step('plainFocused', async () => {
    await button(cookie, 'Выбрать действия баннера').click();
    await page.waitForFunction(
      () => document.activeElement?.id === 'cookie-mode',
    );
  });
  await step('plainElsewhere', async () => {
    await text(cookie, 'Заголовок').fill('недописанный');
    await save(banner({ heading: 'Другой заголовок' }));
    await refocus();
  });
  await step('refused', async () => {
    const stop = await refuse();
    await choice(cookie, 'Правовая зона').selectOption('eu');
    await block(page).getByText('Запись закрыта').waitFor();
    await stop();
  });

  // Leaving the draft saves it and takes the notice away, which moves the page:
  // done apart, or the next click would miss.
  await step('draftSaved', async () => {
    await text(cookie, 'Заголовок').blur();
    await block(page)
      .getByText('Запись закрыта')
      .waitFor({ state: 'detached' });
  });

  // «Футер».
  const footer = cardOf('footer')(page);
  const item = (label) => footer.getByRole('checkbox', { name: label }).first();
  await step('footer', () => openAll(page, 'footer'));
  await step('footerChecked', () => item(/^О нас/).click());
  await step('footerUnchecked', () => item(/^О нас/).click());
  await step('footerCategory', () => item(/^Платья/).click());
  await step('footerCopied', () =>
    footer
      .getByRole('button', { name: /^Копировать название/ })
      .first()
      .click(),
  );
  await step('footerSocial', () =>
    type(text(footer, 'Что показать в футере'), 'Телефон, Telegram'),
  );
  const others = footer.getByText(/^Остальные причины/);
  await step('footerReasons', async () => {
    if (await others.count()) await others.first().click();
  });
  await step('footerUnmarked', () =>
    button(footer, 'Проверьте наличие на сайте и поставьте отметку')
      .first()
      .click(),
  );
  await step('footerContacts', () =>
    button(footer, 'Открыть «Контакты»').click(),
  );
  await step('footerContactsFilled', async () => {
    await seedFields(api, seeded, 'contacts', CONTACTS);
    await refocus();
  });
  await step('footerExcluded', () => footer.getByLabel('Не учитывать').click());
  steps.copies = await page.evaluate(() => window.copied);

  // Links inside the application.
  const sources = button(cookie, 'Сценарий и источники');
  if (await sources.count()) throw new Error('the sources are a disclosure');
  await step('passport', async () => {
    const href = await cookie
      .getByRole('link', { name: 'Основной адрес · Паспорт проекта' })
      .getAttribute('href');
    if (href !== `${root}/passport`) throw new Error(href);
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
    `G01Be journey: ${Object.keys(react.steps).length} React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
