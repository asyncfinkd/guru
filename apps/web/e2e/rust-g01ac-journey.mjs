// G01Ac behavior journey of «Сравнение проектов · Компания» on the React
// reference and the Rust candidate against one isolated local API. After every
// step the whole block (texts, values, pressed, disabled and opened controls),
// the focus and the requests with their bodies must be identical.
// - the guide: finish, relevance, next phrase, its refusals and its order;
// - the form: hints, refusals, a new, a known and a marked competitor;
// - marks, types and texts saved one after another, a refused domain, removal;
// - a row that moves while its select has the focus, text typed during a save;
// - the overviews, «Без оценки релевантности», the columns and their pages;
// - values changed in another window, a failed read, leaving during a save.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  openGate0,
  origins,
  register,
  withClockPaused,
} from './rust-g00-gate0-page.mjs';
import {
  PHRASES,
  seedCompetitors,
  seedPhrases,
} from './rust-g01ac-fixture.mjs';

const account = {
  email: `g01ac-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 1',
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  const comparison = root + '/company-comparison';
  await seedPhrases(api, { root });
  const ids = await seedCompetitors(api, { root, comparison });
  const names = [[root.split('/')[2], 'project']].concat(
    ids.map((id, i) => [id, `competitor${i}`]),
  );
  const named = (text) =>
    names.reduce((all, [id, name]) => all.replaceAll(id, name), text);

  const bodies = [];
  page.on('request', (request) => {
    if (['GET', 'HEAD'].includes(request.method())) return;
    const url = new URL(request.url());
    if (!url.pathname.startsWith('/api' + root)) return;
    // React leaves out what it does not change, Rust sends null; both keep it.
    const body = Object.entries(JSON.parse(request.postData() ?? '{}'));
    bodies.push([
      named(url.pathname).replace(/[0-9a-f-]{36}/, 'added'),
      Object.fromEntries(
        body
          // The default text of a type is empty as well.
          .filter(
            ([key, value]) => value !== null && (key !== 'value' || value),
          )
          .map(([key, value]) => [
            key,
            typeof value === 'string'
              ? named(value).replace(/^[0-9a-f-]{36}$/, 'added')
              : value,
          ]),
      ),
    ]);
  });
  const dialogs = [];
  let accept = true;
  page.on('dialog', (dialog) => {
    dialogs.push(dialog.message());
    return accept ? dialog.accept() : dialog.dismiss();
  });

  const url = origin + root + '/gates/analytics';
  const block = page.locator('#analytics-company-comparison');
  const button = (name, within = block) =>
    within.getByRole('button', { name, exact: typeof name === 'string' });
  const details = (title) =>
    block
      .locator('details')
      .filter({ has: page.locator('summary', { hasText: title }) })
      .last();
  const toggle = (title) => details(title).locator(':scope > summary').click();
  const steps = {};
  const focus = () =>
    page.evaluate(() => {
      const e = document.activeElement;
      return [
        e?.tagName,
        e?.ariaLabel ?? e?.innerText?.slice(0, 80),
        e?.value,
        ['INPUT', 'TEXTAREA'].includes(e?.tagName) && e.type !== 'radio'
          ? e.selectionStart
          : null,
      ];
    });
  const step = async (name, action) => {
    await action();
    await quiet();
    steps[name] = {
      focus: await focus(),
      ...(await block.evaluate((node) => ({
        text: node.innerText,
        inputs: [...node.querySelectorAll('input, select, textarea')].map(
          (e) => [
            e.type,
            ['checkbox', 'radio'].includes(e.type) ? e.checked : e.value,
            e.ariaLabel,
          ],
        ),
        buttons: [...node.querySelectorAll('button')].map((e) => [
          e.innerText,
          e.disabled,
          e.ariaPressed,
          e.ariaExpanded,
          e.getAttribute('aria-current'),
          e.title,
        ]),
        open: [...node.querySelectorAll('details')].map((e) => e.open),
      }))),
    };
  };
  const stepPaused = (name, action) =>
    withClockPaused(page, () => step(name, action));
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

  await page.clock.install();
  await page.addInitScript(() => {
    window.copied = [];
    navigator.clipboard.writeText = async (text) => {
      if (window.copyFails) throw new Error('denied');
      window.copied.push(text);
    };
  });
  await page.goto(url);
  await block.getByText(/ответов/).waitFor({ timeout: 60000 });
  await step('summary', () => quiet());

  // «Без оценки релевантности» opens the block with its filter, every time.
  const unrated = page.getByRole('button', { name: /^Без оценки/ });
  await step('unrated', async () => {
    await unrated.click();
    await button('Не оценена 3').waitFor();
    await page.waitForTimeout(1500);
  });
  steps.unratedTop = await details('Запросы и релевантность').evaluate((e) =>
    Math.round(e.getBoundingClientRect().top),
  );
  await step('unratedChanged', async () => {
    await button('Высокая 1').click();
    await block.getByLabel('Запрос или компания').fill('купить');
  });
  await step('unratedAgain', async () => {
    await unrated.click();
    await page.waitForTimeout(1500);
  });
  await step('queriesReset', () =>
    button('Сбросить', details('Запросы и релевантность')).click(),
  );

  // The guide.
  await step('nextBlockedByList', async () => {
    await toggle('Запросы без конкурентов');
    await button('лекала', details('Запросы без конкурентов')).click();
  });
  await step('navigator', () => button(/^Обработано/).click());
  await step('navigatorEscape', () => page.keyboard.press('Escape'));
  await step('navigatorPick', async () => {
    await button(/^Обработано/).click();
    await button(/^3/, block.locator('.absolute')).click();
  });
  await step('finish', () =>
    button('Завершить поиск по выбранному запросу').click(),
  );
  const guideRelevance = block.locator('section select').first();
  await step('rateFailed', async () => {
    const failing = (route) =>
      route.fulfill({
        status: 500,
        json: { error: { code: 'internal', message: 'Запись закрыта' } },
      });
    await page.route(`**/api${comparison}/phrase`, failing);
    await guideRelevance.selectOption('low');
    await block.getByText('Запись закрыта').waitFor();
    await page.unroute(`**/api${comparison}/phrase`, failing);
  });
  await step('rate', async () => {
    const held = await holdNext('PUT');
    await guideRelevance.selectOption('medium');
    await held.reached;
    // The select shows the saved value until the answer, too.
    steps.rateWhileSaving = await guideRelevance.inputValue();
    held.release();
  });
  await step('show', () =>
    button(/^(Показать у конкурентов|Убрать из сравнения)$/).click(),
  );
  await step('next', () => button('Следующий поисковый запрос').click());
  await step('demandOrder', async () => {
    await page.locator('#analytics-company-demand > summary').click();
    const rows = page
      .locator('#analytics-company-demand details')
      .filter({ hasText: 'Показать строки' });
    await rows.locator(':scope > summary').click();
    await rows.getByRole('combobox').first().selectOption('asc');
    await button(/^Обработано/).click();
  });
  await stepPaused('copy', async () => {
    await button(/^Обработано/).click();
    await button('Копировать').first().click();
  });
  await stepPaused('copyFailed', async () => {
    await page.evaluate(() => (window.copyFails = true));
    await button(/^(Копировать|Скопировано)$/)
      .first()
      .click();
  });
  await page.evaluate(() => (window.copyFails = false));

  // The form.
  const form = block.locator('form');
  const domain = form.getByLabel('Домен', { exact: true });
  await step('formOpen', () => button('+ Конкурент').click());
  await step('formNative', () => button('Добавить конкурента').click());
  await step('formDigits', () => domain.fill(' http://123. '));
  await step('formRefused', async () => {
    await form.getByLabel('Название').fill('Число');
    await form.getByText('Сосед по выдаче').click();
    await button('Добавить конкурента').click();
  });
  await step('formGuards', async () => {
    await button(/^Обработано/).click();
    await button(/^2/, block.locator('.absolute')).click();
  });
  await step('formFinishGuard', () =>
    button(/^(Завершить поиск|Поиск завершён)/)
      .first()
      .click({ force: true }),
  );
  await step('formKnown', () => domain.fill('HTTPS://www.blizkie.ru/a'));
  await step('formMark', () => button('Отметить для запроса').click());
  await step('formAlready', async () => {
    await button('+ Конкурент').click();
    await domain.fill('blizkie.ru');
  });
  await step('formCancel', () => button('Отмена').click());
  await step('formAdd', async () => {
    await button('+ Конкурент').click();
    await domain.fill('dobavlen.ru');
    await form.getByLabel('Заголовок в выдаче').fill('Добавлен');
    await form.getByLabel('Название').fill('Добавлен');
    await form.getByText('Дальний конкурент').click();
    const held = await holdNext('POST');
    await button('Добавить конкурента').click();
    await held.reached;
    await form.getByLabel('Название').fill('Набрано во время запроса');
    held.release();
  });

  // Marks, types, texts.
  const matches = details('Конкуренты в сравнении');
  const mark = matches.locator('input[type=checkbox]').first();
  await step('markHeld', async () => {
    const held = await holdNext('PUT');
    await mark.click();
    await held.reached;
    // The box shows the saved value until the answer.
    steps.markWhileSaving = await mark.isChecked();
    held.release();
  });
  await step('kind', () =>
    matches.locator('select').nth(3).selectOption('far'),
  );
  await step('kindEmpty', () =>
    matches.locator('select').first().selectOption(''),
  );
  await step('panel', () =>
    button(/^Данные и запросы/)
      .first()
      .click(),
  );
  const panelDomain = matches.getByLabel('Домен', { exact: true });
  await step('domainRefused', async () => {
    await panelDomain.fill('не домен');
    await page.keyboard.press('Tab');
  });
  // The error of a panel stays when the guide goes to another phrase and back;
  // the browser remembers the opened panels of every phrase.
  const pick = async (phrase) => {
    await button(/^Обработано/).click();
    await block.locator('.absolute button', { hasText: phrase }).click();
  };
  await step('otherPhrase', () => pick(PHRASES[4]));
  await step('sameDomainError', () => pick(PHRASES[1]));
  await step('reloaded', async () => {
    await page.reload();
    await block.getByText(/ответов/).waitFor();
    // Opened by the link of the demand block, which nobody remembers.
    steps.openAfterReload = await block.evaluate((e) => e.open);
    await block.locator(':scope > summary').click();
    await pick(PHRASES[1]);
  });
  await step('textsQueued', async () => {
    const held = await holdNext('PATCH');
    await matches.getByLabel('Заголовок в выдаче').fill('Первый');
    await page.keyboard.press('Tab');
    await held.reached;
    await page.keyboard.type(' второй');
    await page.keyboard.press('Tab');
    await page.waitForTimeout(200);
    steps.queuedWrites = bodies.length;
    held.release();
  });
  await step('queryBoxes', () => matches.locator('ul input').last().click());

  // The columns.
  const answers = block.locator('section .overflow-x-auto');
  await step('typedDuringSave', async () => {
    const held = await holdNext('PATCH');
    await answers.getByLabel('Сильные стороны').first().fill('Цена');
    await page.keyboard.press('Tab');
    await held.reached;
    await page.keyboard.type('Печатаю дальше');
    held.release();
  });
  await step('columnsPage', () => button('Следующие конкуренты').click());
  await step('columnsSelect', () =>
    block.getByRole('combobox', { name: 'Выбрать группу' }).selectOption('0'),
  );
  await step('columnsFilter', () => button(/^Дальние конкуренты · /).click());
  await step('columnsAll', () => button(/^Все · /).click());
  await step('copyLink', () => button('Копировать ссылку').first().click());
  const yandex = details('Что вставить в Яндекс');
  await step('yandex', () => toggle('Что вставить в Яндекс'));
  await step('rowMoves', async () => {
    const select = yandex.getByLabel(`Релевантность ${PHRASES[4]}`);
    await select.focus();
    await select.evaluate((e) => (window.g01acSelect = e));
    await select.selectOption('high');
  });
  steps.sameSelect = await page.evaluate(
    () => document.activeElement === window.g01acSelect,
  );
  await step('pickPhrase', () => button(PHRASES[3], yandex).click());

  // The overviews.
  await step('companies', async () => {
    await details('Компании').locator('[aria-expanded]').first().click();
    await button('Конкурент').click();
    await button('Конкурент ↑').click();
    await block.getByLabel('Конкурент или запрос').fill(' ПЛАТЬ ');
  });
  await step('goTo', async () => {
    await details('Запросы и релевантность')
      .locator('section button', { hasText: PHRASES[0] })
      .click();
    await button('Перейти к запросу').click();
  });

  // Another window, removal, a failed read, leaving during a save.
  await step('elsewhere', async () => {
    await answers.getByLabel('Слабые стороны').first().fill('Не сохранено');
    await api(`${comparison}/competitors/${ids[0]}`, 'PATCH', {
      field: 'strengths',
      value: 'Другое окно',
    });
    await api(comparison + '/phrase', 'PUT', {
      key: PHRASES[0],
      relevance: 'low',
    });
    await refocus();
  });
  accept = false;
  await step('removeDismissed', () =>
    button('Удалить', answers).first().click(),
  );
  accept = true;
  await step('removed', () => button('Удалить', answers).first().click());
  let failing = true;
  await page.route(`**/api${comparison}`, (route) =>
    failing && route.request().method() === 'GET'
      ? route.fulfill({
          status: 500,
          json: { error: { code: 'internal', message: 'Чтение закрыто' } },
        })
      : route.fallback(),
  );
  await step('failed', async () => {
    await button('+ Конкурент').click();
    await domain.fill('nabrano.ru');
    // The failed read removes the field with the focus: its text is not saved.
    await answers.getByLabel('Слабые стороны').first().fill('Не сохранено');
    await refocus();
    await block.getByText('Чтение закрыто').waitFor({ timeout: 30000 });
  });
  failing = false;
  await step('recovered', async () => {
    await refocus();
    await form.waitFor();
  });
  const leaving = await holdNext('PATCH');
  await answers.getByLabel('Слабые стороны').first().fill('Сохранено по пути');
  await page.locator(`a[href="${root}/gates/starting-point"]`).first().click();
  await leaving.reached;
  await page.waitForURL('**/gates/starting-point*');
  leaving.release();
  await quiet();
  await step('left', async () => {
    await page.goBack();
    await block.getByText(/ответов/).waitFor();
  });
  // The link of a block without a region leads to Gate 0.
  await button('Открыть источник →').first().click();
  await page.waitForURL('**/gates/starting-point*');
  await quiet();
  const copied = await page.evaluate(() => window.copied);
  assert.deepEqual(errors, []);
  await context.close();
  return { steps, writes, bodies, dialogs, copied };
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  if (process.env.GURU_JOURNEY_PRINT)
    console.log(JSON.stringify({ react, rust }, null, 1));
  assert.deepEqual(rust, react);
  console.log(
    `G01Ac journey: React and Rust observations are identical (${Object.keys(react.steps).length} steps, ${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
