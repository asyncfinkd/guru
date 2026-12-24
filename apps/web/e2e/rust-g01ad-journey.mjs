// G01Ad behavior journey of «Целевая аудитория · Компания» on the React
// reference and the Rust candidate against one isolated local API. After every
// step the whole block (texts, values, disabled and opened controls), the
// focus and the requests with their bodies must be identical.
// - arriving from the Gate 0 portrait link: the block, the tab, the scroll;
// - tabs, sources, adding, duplicating, removing;
// - texts edited in place, queued saves, a refused save;
// - the link to a Gate 0 segment: Escape, a taken segment, a refused save;
// - approving the offer and a CTA: empty, unchanged, refused, saved; history;
// - values changed in another window, a failed read during editing, leaving
//   the page during a save, links to the Gate 0 sources.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  installClock,
  openGate0,
  origins,
  register,
} from './rust-g00-gate0-page.mjs';
import { seedPortraits, seedSegments } from './rust-g01ad-fixture.mjs';

const account = {
  email: `g01ad-journey-${randomUUID()}@example.com`,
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
  const audience = root + '/target-audience';
  const seeded = await seedSegments(api, root);
  const ids = await seedPortraits(api, root, seeded);
  const named = (text) =>
    text.replaceAll(root.split('/')[2], 'project').replace(UUID, (id) => {
      const portrait = ids.indexOf(id);
      const segment = seeded.segments.indexOf(id);
      if (portrait >= 0) return `portrait${portrait}`;
      return segment >= 0 ? `segment${segment}` : 'other';
    });
  const bodies = [];
  page.on('request', (request) => {
    if (['GET', 'HEAD'].includes(request.method())) return;
    const { pathname } = new URL(request.url());
    if (!pathname.startsWith('/api' + root)) return;
    const body = JSON.parse(named(request.postData() ?? '{}'));
    bodies.push([request.method(), named(pathname), body]);
  });

  const block = page.locator('#gate1-target-audience');
  const button = (name) =>
    block.getByRole('button', { name, exact: typeof name === 'string' });
  const area = block.locator('textarea');
  const select = block.locator('select');
  const steps = {};
  const look = async () => ({
    focus: await page.evaluate(() => {
      const e = document.activeElement;
      return [
        e?.tagName,
        e?.ariaLabel ?? e?.innerText?.slice(0, 80),
        e?.matches('textarea, input') ? [e.value, e.selectionStart] : null,
      ];
    }),
    ...(await block.evaluate((node) => ({
      // Approval times are of this run.
      text: node.innerText.replace(
        /\d\d\.\d\d\.\d{4}, \d\d:\d\d:\d\d/g,
        'время',
      ),
      inputs: [...node.querySelectorAll('input, textarea')].map((e) => [
        e.value,
        e.ariaLabel,
        e.placeholder,
        e.validationMessage,
      ]),
      selects: [...node.querySelectorAll('select')].map((e) => [
        e.selectedOptions[0]?.text,
        [...e.options].map((o) => [o.text, o.disabled]),
      ]),
      buttons: [...node.querySelectorAll('button')].map((e) => [
        e.innerText,
        e.disabled,
        e.ariaExpanded,
        e.getAttribute('aria-current'),
        e.ariaLabel,
        e.title,
      ]),
      sections: [...node.querySelectorAll('section, nav')].map(
        (e) => e.ariaLabel,
      ),
      open: [...node.querySelectorAll('details')].map((e) => e.open),
    }))),
  });
  const step = async (name, action) => {
    await action();
    await quiet();
    steps[name] = await look();
  };
  /** Refuse the next write, or hold it until `release`. */
  const refuse = async (action) => {
    const handler = (route) =>
      route.request().method() === 'GET'
        ? route.fallback()
        : route.fulfill({
            status: 500,
            json: { error: { code: 'internal', message: 'Не сохранено.' } },
          });
    await page.route(`**/api${audience}/**`, handler);
    await action();
    await block.getByText('Не сохранено.').waitFor();
    await quiet();
    await page.unroute(`**/api${audience}/**`, handler);
  };
  const holdNext = async () => {
    let release;
    let arrived;
    const held = new Promise((resolve) => (release = resolve));
    const reached = new Promise((resolve) => (arrived = resolve));
    let holding = true;
    await page.route(`**/api${audience}/**`, async (route) => {
      if (!holding || route.request().method() === 'GET')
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
  /** Where the smooth scroll of the page has ended. */
  const position = async () => {
    await page.clock.fastForward(700);
    const top = () =>
      page.evaluate(() =>
        Math.round(
          document
            .querySelector('#gate1-target-audience article')
            .getBoundingClientRect().top,
        ),
      );
    const before = await top();
    let last = before;
    for (let same = 0; same < 4;) {
      await page.waitForTimeout(150);
      const next = await top();
      same = next === last ? same + 1 : 0;
      last = next;
    }
    return [before !== last, last];
  };

  // From the Gate 0 segment to its portrait.
  await installClock(page);
  await page.goto(origin + root + '/gates/starting-point');
  const segmentation = page.locator('#gate0-block-segmentation');
  await segmentation.locator(':scope > summary').click();
  // The third portrait belongs to the second segment.
  await segmentation
    .getByRole('button', { name: /^Мамы невест/ })
    .first()
    .click();
  await segmentation
    .getByRole('button', { name: 'Открыть связанный портрет' })
    .click();
  await page.waitForURL('**/gates/analytics*');
  await block.getByText('В работе').first().waitFor({ timeout: 60000 });
  await quiet();
  const storage = () =>
    page.evaluate(() => [
      sessionStorage.getItem('guru:audience-portrait') !== null,
      Object.keys(localStorage).filter((k) => k.startsWith('guru:open:'))
        .length,
    ]);
  await step('arrived', async () => {});
  steps.pending = await storage();
  await step('open', async () => {
    if (!(await block.evaluate((e) => e.open)))
      await block.locator(':scope > summary').click();
    await button('+ Добавить сегмент').waitFor();
  });
  steps.taken = await storage();
  steps.scrolled = await position();

  // Tabs and rows.
  await step('missingOffer', async () => {
    await button('Сегмент 1').click();
  });
  await step('expand', () => button(/^Платье без суеты/).click());
  await step('expandCriteria', () => button(/^цена/).click());
  await step('collapse', () => button(/^Платье без суеты/).click());
  await step('otherTab', () => button('Сегмент 2').click());
  await step('back', () => button('Сегмент 1').click());

  // Texts edited in place.
  await step('nameOpen', () => button('Невесты').click());
  await step('nameSaved', async () => {
    await area.fill('Невесты и пары');
    await area.blur();
  });
  await step('addValue', () => button('Добавить').first().click());
  await step('addedNothing', () => area.blur());
  await step('objections', async () => {
    await button('Добавить').first().click();
    await area.fill('Не успеете; Дорого\nНе по фигуре');
    await area.blur();
  });
  await step('queued', async () => {
    const held = await holdNext();
    await button('Изменить поле «Мешает»').click();
    await area.fill('Первое');
    await button('Изменить поле «Хотят»').click();
    await held.reached;
    await area.fill('Второе');
    await area.blur();
    held.release();
  });
  await step('refused', () =>
    refuse(async () => {
      await button('Изменить поле «Мешает»').click();
      await area.fill('Не сохранится');
      await area.blur();
    }),
  );
  await step('cleared', async () => {
    await button('Изменить поле «Мешает»').click();
    await area.fill('');
    await area.blur();
  });

  // The link.
  await step('linkOpen', () => button('Связать с сегментом компании').click());
  steps.linkFocused = await select.evaluate(
    (e) => e === document.activeElement,
  );
  await step('linkEscape', () => page.keyboard.press('Escape'));
  await step('linkToggle', async () => {
    await button('Связать с сегментом компании').click();
    await button('Связать с сегментом компании').click();
  });
  await step('linkRefused', async () => {
    await button('Связать с сегментом компании').click();
    await refuse(() => select.selectOption({ label: 'Подруги' }));
  });
  await step('linkHeld', async () => {
    const held = await holdNext();
    await select.selectOption({ label: 'Подруги' });
    await held.reached;
    steps.linkWaiting = await look();
    held.release();
  });
  await step('unlink', async () => {
    await button('Связать с сегментом компании').click();
    await select.selectOption({ label: 'Не связан' });
  });
  await step('missingLink', () =>
    button('Связать с сегментом компании').last().click(),
  );
  await step('linkAgain', () => select.selectOption({ label: 'Невесты' }));

  // Approval.
  const draft = block.getByLabel('Новая версия оффера');
  await step('approveOpen', () => button('Уточнить оффер').click());
  await step('approveEmpty', async () => {
    await draft.fill('  ');
    await button('Утвердить').click();
  });
  await step('approveTyped', () => draft.pressSequentially('Т'));
  await step('approveCancel', () => button('Отмена').click());
  await step('approveUnchanged', async () => {
    await button('Уточнить оффер').click();
    await button('Утвердить').click();
  });
  await step('approveRefused', async () => {
    await button('Уточнить оффер').click();
    await draft.fill('Новый оффер\nв две строки');
    await block.getByLabel('Основание изменения').fill('Интервью');
    await refuse(() => button('Утвердить').click());
  });
  await step('approved', async () => {
    const held = await holdNext();
    await button('Утвердить').click();
    await held.reached;
    // A button loses the focus some frames after it has been disabled.
    await page.waitForTimeout(300);
    steps.approving = await look();
    held.release();
  });
  await step('history', () => button(/^Новый оффер/).click());
  await step('historyNeed', () =>
    block.locator('ol details > summary').first().click(),
  );
  await step('ctaEmpty', async () => {
    await button('Добавить').last().click();
    await button('Утвердить').click();
  });
  await step('ctaApproved', async () => {
    await block.getByLabel('Новая версия Вторичный CTA').fill('Каталог');
    await button('Утвердить').click();
  });
  await step('ctaHistory', () => button('Каталог').click());

  // Portraits.
  await step('duplicated', () => button('Дублировать сегмент').click());
  await step('removed', () => button('Удалить сегмент').click());
  await step('sourceAdded', () => button('+ Подруги').click());
  await step('unnamedAdded', () => button('+ Сегмент Gate 0').click());
  await step('added', () => button('+ Добавить сегмент').click());
  await step('named', async () => {
    await button('Добавить название').click();
    await area.fill('Новый портрет');
    await area.blur();
  });
  await step('ownOffer', async () => {
    await button('Сегмент 2').click();
    await button('Изменить поле «Оффер»').click();
    await area.fill('Наряд; Аксессуары; Обувь');
    await area.blur();
  });

  // Another window, a failed read during editing.
  await step('elsewhere', async () => {
    await button('Добавить').first().click();
    await area.fill('Не сохранено');
    await api(`${audience}/segments/${ids[1]}`, 'PATCH', {
      field: 'name',
      value: 'Из другого окна',
    });
    await refocus();
  });
  const failing = (route) =>
    route.fulfill({
      status: 500,
      json: { error: { code: 'internal', message: 'Ошибка чтения.' } },
    });
  await page.route(`**/api${audience}`, failing);
  await refocus();
  for (let wait = 0; wait < 20; wait += 1) {
    if (await block.getByText('Ошибка чтения.').count()) break;
    await page.clock.fastForward(1000);
    await quiet();
  }
  await step('failed', async () => {});
  await page.unroute(`**/api${audience}`, failing);
  await step('recovered', async () => {
    await refocus();
    await button('+ Добавить сегмент').waitFor();
  });

  // Leaving during a save, then the sources in Gate 0.
  const leaving = await holdNext();
  await button('Из другого окна').click();
  await area.fill('Перед уходом');
  await page.locator(`a[href="${root}/gates/starting-point"]`).first().click();
  await leaving.reached;
  await page.waitForURL('**/gates/starting-point*');
  leaving.release();
  await quiet();
  await step('left', async () => {
    await page.goBack();
    await button('+ Добавить сегмент').waitFor();
  });
  const opened = [];
  for (const [name, key] of [
    ['Открыть связанный сегмент в Gate 0', 'segmentation'],
    [/^Открыть источник поля «Рациональное»/, 'offer'],
  ]) {
    await button('Сегмент 1').click();
    await button(name).click();
    await page.waitForURL('**/gates/starting-point*');
    // Both apps open the block 400 ms after it appears, on a loaded machine
    // possibly later than the last request.
    await page.locator(`#gate0-block-${key}[open]`).waitFor();
    await quiet();
    opened.push(
      await page.evaluate(() => [
        location.hash,
        [...document.querySelectorAll('details[open][id]')].map((e) => e.id),
      ]),
    );
    await page.goBack();
    await button('+ Добавить сегмент').waitFor();
  }
  const saved = await api(audience);
  const stored = JSON.parse(named(JSON.stringify(saved)), (key, value) =>
    key === 'approved_at' ? null : value,
  );
  assert.deepEqual(errors, []);
  await context.close();
  return { steps, writes, bodies, opened, stored };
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
    `G01Ad journey: React and Rust observations are identical (${Object.keys(react.steps).length} steps, ${react.writes.length} writes).`,
  );
} finally {
  await browser.close();
}
