// G04Ac behavior journey of the report imports of Gate 4 on the React reference
// and the Rust candidate against one isolated local API. The observed requests,
// bodies and values must be identical.
// - a report: its recognised fields, corrected and checked again, a typed field
//   kept during a refresh, a cancelled preview, the import with its history;
// - the same report again, skipped and as a new revision;
// - a failed preview and a failed import; a held one after the tool was left;
// - a file that is not recognised, kept in the history as an error;
// - the shared import of a product, and a removed import.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import {
  installClock,
  openGate0,
  origins,
  register,
} from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  UNPORTED,
  pickFile,
  reportFile,
  scopeOf,
  structureFile,
  unknownFile,
} from './rust-g04-fixture.mjs';

const account = {
  email: `g04ac-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка Gate 4',
};
const browser = await chromium.launch();

/** React leaves out what it did not set; the API fills the same defaults. */
const body = (data) =>
  data &&
  Object.fromEntries(
    Object.entries(data).filter(
      ([, value]) => value !== null && value !== false && value !== 'skip',
    ),
  );

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await installClock(page);
  const { first, second } = await seedProducts(api, root);
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id')
        // The time of an import is the server's.
        .replaceAll(/\d{2}\.\d{2}\.\d{4}, \d{1,2}:\d{2}:\d{2}/g, ':time'),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  let catalogReads = 0;
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '');
    if (request.method() !== 'GET') {
      // Playwright omits a Blob body on the React upload. The real parser's
      // output is compared in the subsequent structured preview request.
      const data =
        path === '/api/spreadsheet/rows' ? null : body(request.postDataJSON());
      bodies.push([request.method(), path, data]);
    } else if (path === '/catalog') {
      // The product card consults the cached catalog. The two clients can
      // refresh it on different steps, so check the total with the journey.
      catalogReads++;
    } else if (/^\/(evaluation\/(tools|data)|sidebar)/.test(path)) {
      reads.push(path + url.search);
    }
  });
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  const dialogs = [];
  let accept = true;
  page.on('dialog', async (dialog) => {
    dialogs.push(dialog.message());
    await (accept ? dialog.accept() : dialog.dismiss());
  });
  const company = scopeOf(page, 'company');
  const product = scopeOf(page, 'product');
  let card = company.card('yandex_rsya');
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/evaluation');
    await product
      .platform('yandex')
      .waitFor({ state: 'attached', timeout: 60000 });
    await page.addStyleTag({ content: `${UNPORTED} { display: none; }` });
    await quiet();
  };
  const look = () =>
    card.evaluate((node, unported) => {
      const shown = (selector) =>
        [...node.querySelectorAll(selector)].filter(
          (item) => !item.closest(unported),
        );
      const active = document.activeElement;
      return {
        text: node.innerText,
        fields: shown('input:not([type=file]), select').map((field) => [
          field.closest('label')?.innerText.split('\n')[0],
          field.type === 'checkbox' ? field.checked : field.value,
        ]),
        buttons: shown('button').map((button) => [
          button.textContent,
          button.disabled,
        ]),
        open: shown('details').map((item) => item.open),
        focus: [active.tagName, active.value ?? active.innerText.slice(0, 20)],
      };
    }, UNPORTED);
  const step = async (name, action) => {
    read();
    await action();
    await quiet();
    observed[name] = [await look(), read()];
  };
  const refresh = async () => {
    await page.clock.fastForward(60000);
    await page.evaluate(() => {
      window.dispatchEvent(new Event('focus'));
      window.dispatchEvent(new Event('visibilitychange'));
      document.dispatchEvent(new Event('visibilitychange'));
    });
  };
  const form = () => card.locator('[data-evaluation-preview]');
  const field = (name) => form().getByLabel(name, { exact: true });
  const press = (index) => form().getByRole('button').nth(index).click();
  const [IMPORT, CHECK, CANCEL] = [0, 1, 2];
  const imports = `**/api${root}/evaluation/imports`;
  const posts = (path, handler) =>
    page.route(
      path,
      (route) =>
        route.request().method() === 'POST' ? handler(route) : route.fallback(),
      { times: 1 },
    );
  const failed = (route) =>
    route.fulfill({
      status: 500,
      json: { error: { code: 'internal', message: 'Нет ответа.' } },
    });

  await visit();
  await company.platform('yandex').click();
  await company.direct.click();
  await step('opened', () => company.tool('yandex_rsya').click());

  // The report: its fields, corrected and checked again.
  await step('picked', () => pickFile(card, reportFile()));
  await step('typed', async () => {
    await field('Валюта ISO').fill('usd');
    await form().locator('summary').click();
    await form().locator('input[type=date]').first().fill('2026-11-02');
    await refresh();
  });
  await step('checked', () => press(CHECK));
  await step('corrected', async () => {
    await field('Валюта ISO').fill('RUB');
    await form().locator('input[type=date]').first().fill('2026-11-01');
    await form().getByRole('checkbox').check();
    await press(CHECK);
  });
  await step('ofProduct', async () => {
    await form()
      .locator('select')
      .filter({ has: page.locator('option[value=product]') })
      .selectOption('product');
    await press(CHECK);
  });
  await step('ofFirst', async () => {
    await form()
      .locator('select')
      .filter({ has: page.locator(`option[value="${first}"]`) })
      .selectOption(first);
    await press(CHECK);
  });
  await step('cancelled', () => press(CANCEL));
  const confirm = async (file, shared = false) => {
    await pickFile(card, file, shared);
    await form().waitFor();
    await form().getByRole('checkbox').check();
    await press(CHECK);
    await quiet();
  };
  await posts(imports, failed);
  await step('importFailed', async () => {
    await confirm(reportFile());
    await press(IMPORT);
  });
  await step('imported', () => press(IMPORT));
  await step('repeated', () => confirm(reportFile()));
  await step('unchanged', () => press(IMPORT));
  await step('repeatChanged', () => confirm(reportFile('3500')));
  await step('skipped', () => press(IMPORT));
  await step('revision', async () => {
    await confirm(reportFile('4000'));
    await form()
      .locator('select')
      .filter({ has: page.locator('option[value=update]') })
      .selectOption('update');
    await press(IMPORT);
  });

  // Failures and a file that is not recognised.
  await posts(imports + '/preview', failed);
  await step('previewFailed', () => pickFile(card, reportFile()));
  await step('unknown', () => pickFile(card, unknownFile));
  await step('structure', () => pickFile(card, structureFile));
  await step('structureImported', () => press(IMPORT));
  await step('structureAgain', async () => {
    await pickFile(card, structureFile);
    await form().waitFor();
  });
  await step('structureUnchanged', () => press(IMPORT));

  // An import that ends after its card was left is written and shown.
  let release;
  await posts(imports, async (route) => {
    await new Promise((resolve) => (release = resolve));
    await route.continue();
  });
  await confirm(reportFile('5000', { name: 'late.csv' }));
  await form()
    .locator('select')
    .filter({ has: page.locator('option[value=update]') })
    .selectOption('update');
  await press(IMPORT);
  await card.getByRole('status').waitFor();
  observed.saving = await look();
  await company.tool('yandex_metrika').click();
  await page.waitForTimeout(300);
  release();
  await quiet();
  await step('late', () => company.tool('yandex_rsya').click());

  // The shared import of the selected product.
  card = product.card('yandex_rsya');
  await product.platform('yandex').click();
  await product.direct.click();
  await step('product', () => product.tool('yandex_rsya').click());
  await step('shared', () => pickFile(card, reportFile('700'), true));
  await step('sharedCancelled', () => press(CANCEL));
  await step('productPicked', () => pickFile(card, reportFile('700')));

  // A removed import.
  card = company.card('yandex_rsya');
  await company.tool('yandex_rsya').click();
  await quiet();
  const remove = card.locator('tbody button').first();
  accept = false;
  await step('kept', () => remove.click());
  accept = true;
  await step('removed', () => remove.click());
  await step('reloaded', () => visit());

  observed.catalogReads = catalogReads;
  observed.dialogs = dialogs;
  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await context.close();
  return plain(observed);
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert(react.typed[0].fields.some(([, value]) => value === 'USD'));
  assert(react.typed[0].fields.some(([, value]) => value === '2026-11-02'));
  assert.match(react.importFailed[0].text, /Нет ответа\./);
  assert.match(react.imported[0].text, /Обновлено кампаний: 1/);
  assert.match(react.unchanged[0].text, /изменений нет/);
  assert.match(react.skipped[0].text, /Уже импортировано/);
  assert.match(react.revision[0].text, /Обновлён с историей/);
  assert.match(react.unknown[0].text, /notes\.txt — /);
  assert.match(react.structureImported[0].text, /Структура импортирована/);
  assert.match(react.structureUnchanged[0].text, /изменений нет/);
  assert.match(react.late[0].text, /late\.csv/);
  assert.equal(react.dialogs.length, 2);
  assert.deepEqual(react.errors, []);
  const { catalogReads: reactCatalogReads, ...reactActions } = react;
  const { catalogReads: rustCatalogReads, ...rustActions } = rust;
  assert.deepEqual(rustActions, reactActions);
  console.log(
    `G04Ac journey: matching import observations. Catalog reads: React ${reactCatalogReads}, Rust ${rustCatalogReads}.`,
  );
} finally {
  await browser.close();
}
