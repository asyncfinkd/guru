// Where the focus is after a dialog closes, on the React reference and the Rust
// candidate against one isolated local API. Every ported kind of dialog is
// opened from its own focused trigger and closed with each of its ways: Escape,
// a close button, a press outside, a finished action. The focus in the open
// dialog and after closing must be identical:
// - native modals: keyword imports (Gate 0 company and product, the product
//   card), the import of the page semantics, the Tilda codes;
// - panels that are not modal: both CTA pickers, the intent, the segments of a
//   product, the owner of a keyword, «Источник» of a phrase;
// - forms that open in place: the step editor and its question, the forms of
//   the passport;
// - the browser's own confirmations.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { FIRST, seedDemand, seedProduct } from './rust-g01ae-fixture.mjs';
import {
  home,
  openHome,
  openSection,
  openSemantics,
  seedCtas,
  semantics,
} from './rust-g01b-fixture.mjs';
import { openService } from './rust-g02-fixture.mjs';

const account = {
  email: `dialog-focus-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка окон',
};
const browser = await chromium.launch();

async function journey(origin) {
  const opened = await openGate0(browser, origin, account, 'Другой проект');
  const { context, page, errors, api, block, quiet } = opened;
  const seeded = await seedProduct(api, 'Ателье «Нить»');
  const { root, productRoot } = await seedDemand(api, seeded);
  await seedCtas(api, seeded);
  const { categories } = await api(root + '/catalog');
  const other = await api(root + '/products', 'POST', {
    name: 'Вечернее платье',
    primary_category_id: categories[0].id,
  });
  for (const path of [root, productRoot, `${root}/products/${other.id}`])
    await api(path + '/keywords/import', 'POST', {
      mode: 'add',
      entries: [{ value: 'платье в пол', source: null, status: null }],
    });
  await api(root + '/usp', 'PUT', { unified: 'Платье за неделю' }, 0).catch(
    () => null,
  );

  let accept = true;
  page.on('dialog', (dialog) => (accept ? dialog.accept() : dialog.dismiss()));
  // The import buttons open the browser's file window.
  page.on('filechooser', (chooser) =>
    chooser.setFiles({
      name: 'фразы.csv',
      mimeType: 'text/csv',
      buffer: Buffer.from('шлейф\nкринолин\n'),
    }),
  );
  const seen = {};
  const focus = () =>
    page.evaluate(() => {
      const node = document.activeElement;
      return {
        tag: node.tagName,
        name:
          node === document.body
            ? null
            : (node.ariaLabel ?? node.innerText.slice(0, 60)),
        trigger: node === window.dialogTrigger,
        inDialog: Boolean(node.closest('dialog, [role=dialog]')),
      };
    });
  const button = (within, name) =>
    within.getByRole('button', { name, exact: typeof name === 'string' });
  /** One dialog, opened from its focused trigger, and one way to close it. */
  const check = async (name, trigger, panel, close) => {
    try {
      await trigger.scrollIntoViewIfNeeded();
      await trigger.focus();
      await trigger.evaluate((node) => {
        window.dialogTrigger = node;
      });
      await page.keyboard.press('Enter');
      if (panel) await panel.waitFor();
      await quiet();
      const inside = panel && (await focus());
      await close(panel);
      if (panel) await panel.waitFor({ state: 'detached' });
      await quiet();
      seen[name] = { inside, after: await focus() };
    } catch (error) {
      throw new Error(`${origin} ${name}`, { cause: error });
    }
  };
  const escape = () => page.keyboard.press('Escape');
  const outside = () => page.mouse.click(2, 2);
  const press = (name) => (panel) => button(panel, name).click();
  const pressByKey = (name) => async (panel) => {
    await button(panel, name).focus();
    await page.keyboard.press('Enter');
  };
  const visit = async (gate) => {
    await page.goto('about:blank');
    await page.goto(`${origin}${root}${gate}`);
  };

  const modal = page.locator('dialog');
  const imports = async (name, within, more = {}) => {
    const trigger = button(within, 'Импорт CSV/XLS/XLSX');
    for (const [way, close] of Object.entries({
      escape,
      cancel: press('Отмена'),
      cancelByKey: pressByKey('Отмена'),
      ...more,
      add: press(/^Добавить к существующим/),
      replace: press(/^Заменить полностью/),
    }))
      await check(`${name}.${way}`, trigger, modal, close);
  };

  // Gate 0.
  await visit('/gates/starting-point');
  const summary = async (key) => {
    const details = block(key);
    await details.waitFor({ timeout: 60000 });
    if (!(await details.evaluate((node) => node.open)))
      await details.locator(':scope > summary').click();
    await quiet();
    return details;
  };
  await imports('companyKeywords', await summary('keyword-foundation'));
  const product = await summary('product');
  // The overlap goes when the phrases are replaced.
  const overlap = product.getByRole('button', {
    name: /^Пересечения семантики/,
  });
  const owner = page
    .locator('div.fixed, div[style*="fixed"]')
    .filter({ has: page.getByRole('radiogroup') });
  await check('owner.escape', overlap.first(), owner, escape);
  await check('owner.outside', overlap.first(), owner, outside);
  await check('owner.cancel', overlap.first(), owner, press('Отмена'));
  await check('owner.done', overlap.first(), owner, async (panel) => {
    await panel.getByRole('radio').last().check();
    await panel.getByRole('button').last().click();
  });
  const segments = page
    .locator('div[style*="fixed"]')
    .filter({ has: page.getByRole('button', { name: 'Все сегменты' }) });
  const change = button(product, 'Изменить выбор');
  await check('segments.escape', change, segments, escape);
  await check('segments.outside', change, segments, outside);
  await check('segments.done', change, segments, async (panel) => {
    await button(panel, 'Все сегменты').click();
    await quiet();
    await escape();
  });
  await button(product, '+ Добавить оффер').click();
  await quiet();
  const reuse = button(product, /^Основной CTA: из/).first();
  const picker = product.locator('dialog');
  await check('offerCta.escape', reuse, picker, escape);
  await check('offerCta.close', reuse, picker, press('Закрыть'));
  await check('offerCta.done', reuse, picker, press(/Записаться/));
  await imports('productKeywords', product);
  await summary('marketing-system');
  const intent = button(
    block('marketing-system'),
    /^Интент страницы О нас/,
  ).first();
  const about = page.getByRole('dialog', { name: 'О нас / история бренда' });
  await check('intent.escape', intent, about, escape);
  await check('intent.outside', intent, about, outside);
  await check('intent.close', intent, about, pressByKey('Закрыть'));
  const segment = await summary('segmentation');
  for (const answer of [false, true]) {
    accept = answer;
    await check(
      `confirmSegment.${answer}`,
      button(segment, 'Удалить').first(),
      null,
      () => null,
    );
  }

  // Gate 1.
  await visit('/gates/analytics');
  const demand = page.locator('#product-demand-block');
  await demand.waitFor({ timeout: 60000 });
  await quiet();
  const source = demand
    .locator(`[data-phrase="${FIRST}"]`)
    .locator('button[aria-haspopup]');
  const places = page.getByRole('dialog', { name: 'Источник' });
  await check('source.escape', source, places, escape);
  await check('source.outside', source, places, outside);
  await check('source.trigger', source, places, () => source.click());
  await check('source.done', source, places, async (panel) => {
    await panel.getByRole('radio', { name: 'JTBD №1' }).click();
    await quiet();
    await escape();
  });
  const card = demand.locator('#product-card-candidates');
  await card.locator('summary').click();
  await imports('cardKeywords', card);
  await openHome(page);
  await openSemantics(page);
  await imports('semantics', semantics(page), {
    close: press('Закрыть'),
  });
  const hero = await openSection(page, '1. Герой-экран');
  const tilda = button(hero, 'Изменить коды Tilda');
  await check('tilda.escape', tilda, modal, escape);
  await check('tilda.cross', tilda, modal, (panel) =>
    button(panel, 'Закрыть').first().click(),
  );
  await check('tilda.close', tilda, modal, (panel) =>
    button(panel, 'Закрыть').last().click(),
  );
  await check('tilda.done', tilda, modal, async (panel) => {
    await button(panel, '+ Добавить код').click();
    await panel.getByLabel('Код блока Tilda').last().fill('T100');
    await button(panel, 'Закрыть').last().click();
  });
  const arrow = button(
    home(page),
    'Выбрать CTA из стратегической основы',
  ).first();
  await check('siteCta.escape', arrow, modal, escape);
  await check('siteCta.outside', arrow, modal, outside);
  await check('siteCta.done', arrow, modal, press(/Написать нам/));

  // Gate 2.
  await visit('/gates/traffic-readiness');
  await page.locator('#g2-group-company-site').waitFor({ timeout: 60000 });
  await quiet();
  const telegram = await openService(page, 'company-telegram-ads');
  await telegram.locator(':scope > summary button').click();
  const row = telegram.locator('ol > li').first();
  const form = telegram.locator('form');
  const edit = () => button(row, 'Изменить');
  await check('step.escape', edit(), form, escape);
  await check('step.cancel', edit(), form, press('Отмена'));
  await check('step.done', edit(), form, press('Готово'));

  // The passport.
  await visit('/passport');
  const create = page.locator('main form').filter({
    has: page.getByRole('button', { name: /^Создать/ }),
  });
  const category = button(page.locator('main'), 'Добавить категорию');
  await category.waitFor({ timeout: 60000 });
  await quiet();
  await check('category.cancel', category, create, press('Отмена'));
  await check('category.done', category, create, async (panel) => {
    await panel.getByRole('textbox').first().fill('Костюмы');
    await panel.getByRole('button', { name: /^Создать/ }).click();
  });
  const assortment = button(page.locator('main'), 'Добавить продукт/услугу');
  await check('product.cancel', assortment, create, press('Отмена'));
  await check('product.done', assortment, create, async (panel) => {
    await panel.getByRole('textbox').first().fill('Фрак');
    await page.keyboard.press('Enter');
  });

  assert.deepEqual(errors, []);
  await context.close();
  return seen;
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
  const returned = Object.values(react).filter(({ after }) => after.trigger);
  console.log(
    `Dialog focus: React and Rust are identical in ${Object.keys(react).length} closings (${returned.length} end on the trigger).`,
  );
} finally {
  await browser.close();
}
