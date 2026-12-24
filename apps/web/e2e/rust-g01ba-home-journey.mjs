// G01Ba behavior journey of «Структура сайта — аудит · Компания» with the card
// «Главная», on the React reference and the Rust candidate against one isolated
// local API. After every step the text, form values, opened blocks and focus of
// the block and of the Tilda dialog must be identical, and so must the writes
// with their bodies and statuses.
// - the address hash, the sidebar, remembered blocks;
// - texts: save on blur, typing during a save, refusals, a value changed in
//   another window while its field is being typed in;
// - the CTA picker, pictures by link and by file, facts, categories, cases;
// - the Tilda dialog: autosave, order by keyboard and by dragging, drafts,
//   a failed save, closing during a save, leaving the page with unsaved codes;
// - decisions, a failed read, leaving by a link and by «Back».
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import {
  block,
  button,
  home,
  openHome,
  openSection,
  openSections,
  PICTURE,
  section,
  seedCtas,
  seedHome,
  servePictures,
  UNPORTED,
} from './rust-g01b-fixture.mjs';

const account = {
  email: `g01ba-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка аудита сайта',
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
  await seedCtas(api, { root });
  await seedHome(api, { audit, categories });
  await servePictures(page);

  // Ids differ between the projects; each gets the number of its first use.
  const ids = new Map();
  const named = (text) =>
    text.replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, (id) => {
      if (!ids.has(id)) ids.set(id, `id${ids.size}`);
      return ids.get(id);
    });
  const bodies = [];
  if (process.env.GURU_JOURNEY_PRINT)
    page.on('pageerror', (error) =>
      console.error(origin, Object.keys(steps).at(-1), error.stack),
    );
  page.on('request', (request) => {
    if (request.method() === 'GET' || !request.url().includes(audit)) return;
    const { pathname } = new URL(request.url());
    const upload = pathname.endsWith('/site-images');
    bodies.push([
      request.method(),
      named(pathname),
      upload ? 'picture' : named(request.postData() ?? ''),
    ]);
  });

  const steps = {};
  if (process.env.GURU_JOURNEY_PRINT)
    page.on('console', (message) => {
      if (message.type() === 'error') console.error(origin, message.text());
    });
  const state = () =>
    page.evaluate((unported) => {
      const hidden = (e) => e.closest(unported);
      const read = (node) =>
        node && {
          text: node.innerText,
          inputs: [...node.querySelectorAll('input, select, textarea')]
            .filter((e) => !hidden(e))
            .map((e) => [
              e.type,
              e.type === 'checkbox' ? e.checked : e.value,
              e.ariaLabel,
              e.placeholder,
            ]),
          buttons: [...node.querySelectorAll('button')]
            .filter((e) => !hidden(e))
            .map((e) => [e.innerText, e.disabled, e.ariaLabel, e.ariaExpanded]),
          open: [...node.querySelectorAll('details')]
            .filter((e) => !hidden(e))
            .map((e) => e.open),
          images: [...node.querySelectorAll('img')]
            .filter((e) => !hidden(e))
            .map((e) => e.getAttribute('src')),
        };
      const active = document.activeElement;
      return {
        path: location.pathname + location.hash,
        focus: [
          active?.tagName,
          active?.ariaLabel ?? active?.innerText?.slice(0, 60),
          active?.value,
        ],
        block: read(document.querySelector('#site-audit')),
        dialog: read(document.querySelector('dialog[aria-labelledby^=tilda-]')),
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
    await block(page).waitFor({ timeout: 60000 });
    await quiet();
  };
  const leave = () => page.evaluate(() => document.activeElement?.blur());
  const route = async (handler) => {
    const matches = (url) => url.pathname.startsWith('/api' + audit);
    const own = (route) =>
      route.request().method() === 'GET' ? route.fallback() : handler(route);
    await page.route(matches, own);
    return () => page.unroute(matches, own);
  };
  /** Hold the next write until `release`. */
  const hold = async () => {
    let release;
    let arrived;
    const held = new Promise((resolve) => (release = resolve));
    const reached = new Promise((resolve) => (arrived = resolve));
    let holding = true;
    const stop = await route(async (request) => {
      if (!holding) return request.fallback();
      holding = false;
      arrived();
      await held;
      await request.continue();
    });
    return { release, reached, stop };
  };
  const refuse = () =>
    route((request) =>
      request.fulfill({
        status: 500,
        json: { error: { code: 'internal', message: 'Запись закрыта' } },
      }),
    );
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
  const field = (key, value) =>
    api(`${audit}/cards/home/fields`, 'PATCH', { key, value });

  // The React blocks that are not ported take no space, also while the page
  // scrolls to the address hash; with room below, it can scroll there.
  await page.addInitScript((unported) => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(
      `${unported} { display: none; } main { padding-bottom: 1200px !important; }`,
    );
    document.adoptedStyleSheets = [sheet];
  }, UNPORTED);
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
  });

  // The address opens the block, also one that was closed by hand.
  await step('plain', () => visit());
  await step('hash', () => visit('#site-audit'));
  // The blocks above are still loading: React stops up to 84 px from the top.
  steps.hashScrolled = await block(page).evaluate(
    (e) => Math.abs(e.getBoundingClientRect().top) < 100,
  );
  await step('closedByHand', () =>
    block(page).locator(':scope > summary').click(),
  );
  await step('closedStays', () => visit());
  // React scrolls to the card only if it has loaded by then: no position here.
  await step('hashInside', () => visit('#site-audit-home'));
  await step('hashOther', () => visit('#site-auditx'));

  // The sidebar opens the closed block and the card in it, at the target it
  // shares with the navigator.
  const aside = page.locator('aside');
  await step('sidebar', async () => {
    await visit();
    await aside
      .getByRole('button', { name: 'Показать блоки гейта «1. ' })
      .click();
    await aside.getByRole('link', { name: /^Главная · Компания/ }).click();
    await home(page).waitFor();
    await page.waitForTimeout(1500);
  });
  steps.sidebarTop = await home(page).evaluate((e) =>
    Math.round(e.getBoundingClientRect().top),
  );
  await step('home', () => openHome(page));
  await step('sections', () => openSections(page));

  // Texts typed in place.
  const h1 = () => home(page).getByLabel('H1', { exact: true }).last();
  const proof = () => home(page).getByLabel('Соцдоказательство').last();
  await step('unchanged', async () => {
    await h1().focus();
    await leave();
  });
  await step('text', async () => {
    await h1().fill('Платья на заказ');
    await proof().focus();
  });
  await step('textDuringSave', async () => {
    const held = await hold();
    await h1().fill('Платья на заказ за неделю');
    await proof().focus();
    await held.reached;
    await proof().fill('5,0 на картах');
    held.release();
    await quiet();
    await held.stop();
    await leave();
  });
  await step('sameFieldDuringSave', async () => {
    const held = await hold();
    await h1().fill('Первый вариант');
    await leave();
    await held.reached;
    await h1().fill('Второй вариант');
    held.release();
    await quiet();
    await held.stop();
  });
  await step('sameFieldLeft', () => leave());
  const title = () => home(page).getByLabel('Title', { exact: true });
  await step('settingDuringSave', async () => {
    const held = await hold();
    await title().fill('Первый заголовок');
    await leave();
    await held.reached;
    await title().fill('Второй заголовок');
    held.release();
    await quiet();
    await held.stop();
  });
  await step('settingLeft', () => leave());
  await step('refused', async () => {
    const stop = await refuse();
    await h1().fill('Не сохранится');
    await leave();
    await block(page).getByText('Запись закрыта').waitFor();
    await stop();
  });
  await step('tooLong', async () => {
    await title().fill('я'.repeat(2001));
    await leave();
  });
  await step('errorCleared', async () => {
    await title().fill('Короткий заголовок');
    await leave();
  });
  await step('elsewhere', async () => {
    await h1().fill('Недописанный');
    await field('h1', 'Из другого окна');
    await refocus();
  });
  await step('settingElsewhere', async () => {
    await title().fill('Недописанный заголовок');
    await field('seo_title', 'Заголовок из другого окна');
    await refocus();
  });
  await step('settingElsewhereLeft', () => leave());

  // The CTA picker.
  const cta = () => home(page).getByLabel('Основная кнопка').first();
  await step('picker', () => cta().click());
  await step('pickerEscape', () => page.keyboard.press('Escape'));
  await step('pickerOutside', async () => {
    await cta().click();
    await proof().click();
  });
  await step('pickerPick', async () => {
    await cta().click();
    await page
      .locator('dialog[open]')
      .getByRole('button', { name: /Написать нам/ })
      .click();
  });
  await step('pickerArrow', async () => {
    const process = section(page, '5. Процесс работы');
    await button(process, 'Выбрать CTA из стратегической основы').click();
    await page
      .locator('dialog[open]')
      .getByRole('button', { name: /Посмотреть работы/ })
      .click();
  });

  // Pictures.
  const picture = () => section(page, '1. Герой-экран');
  const file = () => home(page).getByLabel('Загрузить изображение').first();
  await step('pictureLink', async () => {
    await picture().getByText('Вставить URL').click();
    const link = picture().getByRole('textbox', { name: 'Изображение' });
    await link.fill('javascript:alert(1)');
    await leave();
  });
  await step('pictureRefused', () =>
    file().setInputFiles({
      name: 'a.txt',
      mimeType: 'text/plain',
      buffer: Buffer.from('текст'),
    }),
  );
  await step('pictureFile', async () => {
    const buffer = await page.screenshot({
      clip: { x: 0, y: 0, width: 40, height: 20 },
    });
    await file().setInputFiles({
      name: 'Моё фото.png',
      mimeType: 'image/png',
      buffer,
    });
    await picture().getByText('Моё фото.png').waitFor();
  });
  await step('pictureBack', async () => {
    const link = picture().getByRole('textbox', { name: 'Изображение' });
    await link.fill(PICTURE);
    await leave();
  });

  // Facts, categories, cases.
  await step('fact', async () => {
    await home(page).getByLabel('Факт 2', { exact: true }).last().fill('');
    await leave();
  });
  await step('factsOutside', async () => {
    await home(page).getByLabel('Факт 1', { exact: true }).last().fill('Полов');
    await field('about_facts', 'Одна строка');
    await refocus();
  });
  await step('categoryDown', () =>
    button(home(page), 'Переместить Платья ниже').click(),
  );
  await step('categoryLast', () =>
    button(home(page), 'Переместить Платья ниже').click(),
  );
  const describe = () =>
    home(page).getByRole('textbox', { name: 'Описание · Продукт/Услуга' });
  await step('categoryCount', () => describe().first().fill('Костюм 🤵'));
  await step('categoryText', () => leave());
  await step('categoryMovedAway', async () => {
    await describe().first().fill('Недописанное');
    await api(`${audit}/categories/${categories[1]}/move`, 'POST', {
      direction: 'down',
    });
    await refocus();
  });
  await leave();
  await step('caseAdded', () => button(home(page), '+ Добавить кейс').click());
  const caseTitle = () =>
    home(page).getByRole('textbox', { name: 'Название кейса' });
  await step('caseText', async () => {
    await caseTitle().last().fill('Пальто');
    await home(page).getByRole('textbox', { name: 'Результат' }).last().focus();
  });
  await step('caseRemovedByKey', async () => {
    const remove = button(home(page), 'Убрать кейс').first();
    await remove.focus();
    await page.keyboard.press('Enter');
  });
  await step('caseRemovedElsewhere', async () => {
    await caseTitle().first().fill('Недописанный кейс');
    const { home: saved } = await api(audit);
    await api(`${audit}/cards/home/cases/${saved.cases[0].id}/remove`, 'POST');
    await refocus();
  });

  // The Tilda dialog.
  const dialog = page.locator('dialog[aria-labelledby^="tilda-"]');
  const code = () => dialog.getByLabel('Код блока Tilda');
  const handle = (name) => button(dialog, `Изменить порядок кода ${name}`);
  await step('tilda', () =>
    button(section(page, '1. Герой-экран'), 'Изменить коды Tilda').click(),
  );
  await step('tildaAdd', () => button(dialog, '+ Добавить код').click());
  // Saved 0.8 seconds after the last key.
  await step('tildaAutosave', async () => {
    await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
    await code().last().fill('st34');
    await page.clock.runFor(700);
    await code().last().fill('st340');
    await page.clock.runFor(790);
    steps.tildaBefore = bodies.length;
    await page.clock.runFor(20);
    await quiet();
    await page.clock.resume();
  });
  await step('tildaOrderKeys', async () => {
    await handle('BF504').focus();
    await page.keyboard.press('ArrowDown');
  });
  await step('tildaOrderEdge', async () => {
    await page.keyboard.press('ArrowDown');
    await quiet();
    await page.keyboard.press('ArrowDown');
  });
  await step('tildaDrag', () =>
    handle('BF504').dragTo(handle('T183'), { steps: 8 }),
  );
  await step('tildaRemove', () =>
    button(dialog, 'Удалить код').first().click(),
  );
  await step('tildaInvalid', async () => {
    await code().first().fill('T?');
    await code().last().focus();
  });
  await step('tildaFailed', async () => {
    const stop = await refuse();
    await code().first().fill('T200');
    await code().last().focus();
    await dialog.getByRole('alert').waitFor();
    await stop();
  });
  await step('tildaRetry', () =>
    button(dialog, 'Повторить сохранение').click(),
  );
  await step('tildaClosing', async () => {
    const held = await hold();
    await code().first().fill('T201');
    await button(dialog, 'Закрыть').last().click();
    await held.reached;
    steps.tildaOpenWhileSaving = await dialog.count();
    held.release();
    await quiet();
    await held.stop();
  });
  await step('tildaEmptied', async () => {
    await button(section(page, '7. Отзывы'), 'Изменить коды Tilda').click();
    await button(dialog, 'Удалить код').first().click();
    await button(dialog, 'Удалить код').first().click();
  });
  await step('tildaEscape', () => page.keyboard.press('Escape'));

  // Leaving while the codes wait for the end of typing.
  await step('tildaLeft', async () => {
    await button(section(page, '4. Кейсы'), 'Изменить коды Tilda').click();
    await code().first().fill('ST777');
    await page.goBack();
    await quiet();
    await page.clock.runFor(1000);
  });
  await step('back', async () => {
    await visit();
    await openHome(page);
  });

  // Decisions and «Использование страницы».
  const box = (name) => home(page).getByRole('checkbox', { name });
  await step('implemented', async () => {
    const held = await hold();
    await box('Реализовано').click();
    await held.reached;
    steps.checkedWhileSaving = await box('Реализовано').isChecked();
    held.release();
    await quiet();
    await held.stop();
  });
  await step('excluded', () => box('Не учитывать').click());
  await step('counted', () => box('Не учитывать').click());
  await step('decisionRefused', async () => {
    const stop = await refuse();
    await box('Реализовано').click();
    await block(page).getByText('Запись закрыта').waitFor();
    await stop();
  });
  const needed = home(page).getByLabel('Использование страницы');
  await step('notNeeded', () => needed.selectOption('not_needed'));
  await step('undecided', () => needed.selectOption('undecided'));
  await step('needed', () => needed.selectOption('needed'));

  // The page is taken away from under the field.
  await step('pageElsewhere', async () => {
    await openSection(page, '1. Герой-экран');
    await h1().fill('Недописанный H1');
    await api(`${audit}/cards/home/page-needed`, 'PUT', {
      page_needed: 'not_needed',
    });
    await refocus();
  });
  await api(`${audit}/cards/home/page-needed`, 'PUT', {
    page_needed: 'needed',
  });
  await refocus();
  await step('failedRead', async () => {
    const failing = (request) =>
      request.request().method() === 'GET'
        ? request.fulfill({
            status: 500,
            json: { error: { code: 'internal', message: 'Чтение закрыто' } },
          })
        : request.fallback();
    const matches = (url) => url.pathname === '/api' + audit;
    await page.route(matches, failing);
    await refocus();
    // The read is tried again after a growing pause.
    for (let i = 0; i < 4; i++) {
      await page.clock.runFor(10000);
      await quiet();
    }
    await block(page).getByText('Чтение закрыто').waitFor();
    await page.unroute(matches, failing);
  });
  await step('readAgain', () => refocus());

  // Leaving with typed text: «Back» drops it, a link saves it.
  await page.goto(origin + '/projects');
  await visit();
  await openHome(page);
  await openSection(page, '1. Герой-экран');
  await step('linkOut', async () => {
    await h1().fill('Сохранено по пути');
    await page.locator('main a[href*="/gates/"], nav a').first().click();
  });
  await step('backAgain', async () => {
    await visit();
    await openHome(page);
    await openSection(page, '1. Герой-экран');
  });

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
    `G01Ba journey: ${Object.keys(react.steps).length} React and Rust observations are identical (${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
