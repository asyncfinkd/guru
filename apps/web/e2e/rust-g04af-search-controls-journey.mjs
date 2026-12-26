// The ordinary Search workspace on React and Leptos, against the same local API.
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { chromium } from 'playwright';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import {
  scopeOf,
  searchCampaignIds,
  searchCampaignSources,
  searchXlsx,
  unknownFile,
} from './rust-g04-fixture.mjs';

const account = {
  email: `g04af-search-${randomUUID()}@example.com`,
  name: 'Проверка поиска',
  password: randomUUID(),
};
const IMPORT = 'Импортировать отчёт';

async function journey(browser, origin) {
  const { context, page, errors, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Кофейня',
  );
  try {
    await seedProducts(api, root);
    const imports = `**/api${root}/evaluation/imports`;
    const bodies = [];
    page.on('request', (request) => {
      const match = new URL(request.url()).pathname.match(
        /\/evaluation\/imports(\/preview)?$/,
      );
      if (request.method() !== 'POST' || !match) return;
      const body = request.postDataJSON();
      bodies.push([
        match[1] ? 'preview' : 'commit',
        body.file_name,
        body.search_kind,
        body.placement_confirmed ?? false,
        body.revision_confirmed ?? false,
        body.sheets,
      ]);
      assert.equal(body.entry ?? null, null);
    });
    const steps = {};
    let workspace;
    const panel = (kind = 'search') =>
      workspace.locator(`[data-search-panel=${kind}]`);
    const preview = (kind) => panel(kind).locator('[data-search-preview]');
    const step = async (label, action, kind) => {
      await action();
      await quiet();
      steps[label] = await panel(kind).evaluate((panel) => {
        const review = panel.querySelector('[data-search-preview]');
        return {
          preview: review?.innerText ?? null,
          checks: [
            ...(review?.querySelectorAll('input[type=checkbox]') ?? []),
          ].map((input) => input.checked),
          saveDisabled:
            [...(review?.querySelectorAll('button') ?? [])][0]?.disabled ??
            null,
          alerts: [
            ...panel.querySelectorAll('[role=alert], [data-evaluation-notice]'),
          ].map((message) => message.innerText),
        };
      });
    };
    const openSearch = async (scope) => {
      const current = scopeOf(page, scope);
      await current.platform('yandex').click();
      await current.direct.click();
      await current.tool('yandex_search').click();
      workspace = current
        .card('yandex_search')
        .locator('[data-evaluation-search-workspace]');
      await workspace.waitFor();
    };
    const pick = (file, kind) =>
      panel(kind).locator('input[type=file]').setInputFiles(file);
    const save = () => preview().getByRole('button', { name: IMPORT }).click();
    const placement = () => preview().getByRole('checkbox').first();
    const revision = () => preview().getByRole('checkbox').last();
    const check = () => placement().check();

    const url = origin + root + '/gates/evaluation';
    await page.goto(url);
    await openSearch('company');

    await step('nonXlsx', () => pick(unknownFile));
    assert.equal(bodies.length, 0);
    await step('unreadableWorkbook', () =>
      pick({ ...unknownFile, name: 'corrupt.xlsx' }),
    );
    assert.match(
      steps.unreadableWorkbook.alerts.join(' '),
      /Не удалось прочитать файл/,
    );
    assert.equal(bodies.length, 0);
    await step(
      'wrongTemplate',
      () => pick(searchXlsx('3000'), 'queries'),
      'queries',
    );
    assert.deepEqual(
      bodies.map(([operation]) => operation),
      ['preview'],
    );
    await step('preview', () => pick(searchXlsx('3000')));
    assert.equal(steps.preview.saveDisabled, true);
    assert.deepEqual(steps.preview.checks, [false]);
    await step('placementConfirmed', check);
    assert.equal(steps.placementConfirmed.saveDisabled, false);
    await step('cancelled', () =>
      preview().getByRole('button', { name: 'Отменить' }).click(),
    );
    await step('sameFileAgain', () => pick(searchXlsx('3000')));
    assert.deepEqual(steps.sameFileAgain.checks, [false]);
    await check();
    await page.route(
      imports,
      (route) =>
        route.fulfill({
          status: 500,
          json: {
            error: { code: 'internal', message: 'Отчёт временно недоступен.' },
          },
        }),
      { times: 1 },
    );
    await step('failedCommitStillEditable', save);
    const failure = steps.failedCommitStillEditable;
    assert.deepEqual(failure.checks, [true]);
    assert.match(failure.alerts.join(' '), /Отчёт временно недоступен/);
    await step('saved', save);
    assert.match(steps.saved.alerts.join(' '), /Отчёт сохранён/);
    await panel().locator('[data-search-loaded]').waitFor();

    await step('duplicateReview', () => pick(searchXlsx('3000')));
    assert.deepEqual(steps.duplicateReview.checks, [false, false]);
    await check();
    await step('duplicate', save);
    assert.match(steps.duplicate.alerts.join(' '), /Дубликат не добавлен/);
    await pick(searchXlsx('3100'));
    await check();
    await step('revisedReview', () => revision().check());
    assert.deepEqual(steps.revisedReview.checks, [true, true]);
    await step('revised', save);
    assert.match(steps.revised.alerts.join(' '), /Отчёт сохранён/);
    assert.deepEqual(
      bodies.filter(([op]) => op === 'commit').map((data) => data.slice(3, 5)),
      [
        [true, false],
        [true, false],
        [true, false],
        [true, true],
      ],
    );

    // Omit external API authorization in the fixture. Add two API registry
    // campaigns to the real scoped evaluation data and a superseded third.
    await page.route(`**/api${root}/evaluation/data*`, async (route) => {
      const response = await route.fetch();
      const json = await response.json();
      const source = json.search.find((panel) => panel.current)?.current.import;
      if (source) {
        const [first, second, superseded] = searchCampaignSources(source);
        for (const own of json.search) {
          own.imports = [...own.imports, first, second, superseded];
        }
      }
      await route.fulfill({ response, json });
    });
    await page.goto('about:blank');
    await page.goto(url);
    // Gate 4 keeps the last active Search card.
    workspace = scopeOf(page, 'company')
      .card('yandex_search')
      .locator('[data-evaluation-search-workspace]');
    await workspace.waitFor();
    const chooser = workspace.getByLabel('Кампания из API Директа');
    await chooser.waitFor();
    steps.campaignOptions = await chooser.locator('option').allTextContents();
    assert.deepEqual(steps.campaignOptions, [
      'Последние отчёты',
      'Кампания 1 · coffee-shop · № 701',
      '702 · coffee-shop · № 702',
    ]);
    // Keep latest as the default after a manually uploaded report. A campaign
    // switch remounts each panel, clearing the unfinished review.
    assert.equal(await chooser.inputValue(), 'latest');
    await pick(searchXlsx('3200'));
    await preview().waitFor();
    await chooser.selectOption(searchCampaignIds[1]);
    assert.equal(await chooser.inputValue(), searchCampaignIds[1]);
    await preview().waitFor({ state: 'hidden' });
    await chooser.selectOption('latest');
    await quiet();
    steps.campaignThenLatest = await chooser.inputValue();

    await openSearch('product');
    await step(
      'productWrongTemplate',
      () => pick(searchXlsx('3000'), 'queries'),
      'queries',
    );
    assert.deepEqual(steps.productWrongTemplate, steps.wrongTemplate);
    await step('productPreview', () => pick(searchXlsx('3300')));
    assert.equal(steps.productPreview.saveDisabled, true);
    assert.equal(steps.productPreview.checks[0], false);
    await step('productCancelled', () =>
      preview().getByRole('button', { name: 'Отменить' }).click(),
    );
    assert.equal(steps.productCancelled.preview, null);
    assert.deepEqual(errors, [], origin);
    return { steps, bodies };
  } finally {
    await context.close();
  }
}

const browser = await chromium.launch();
try {
  await register(browser, account);
  const react = await journey(browser, origins.react);
  const rust = await journey(browser, origins.rust);
  assert.deepEqual(rust, react);
  console.log(
    `Matched ${Object.keys(react.steps).length} Search states and ${react.bodies.length} import requests.`,
  );
} finally {
  await browser.close();
}
