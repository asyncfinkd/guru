// Confirmed business and finance on the full Gate 4 page.
import { api, blur, runPairs } from './rust-g00-pair-runner.mjs';
import { seedProject } from './rust-g02-fixture.mjs';
import { seedBusiness } from './rust-g04-business-fixture.mjs';
import { scopeOf } from './rust-g04-fixture.mjs';

const ledgerTitle = 'Подтвердить заявку или операцию';

async function openDetails(details) {
  if (!(await details.evaluate((node) => node.open)))
    await details
      .locator(':scope > summary')
      .click({ position: { x: 5, y: 5 } });
}

async function openWorkspace(page, { scopeName, tool, seeded }) {
  const { target, product } = seeded;
  const report = `section[data-business-report-id="${target.report_id}"]`;
  if (tool === 'yandex_search') {
    const hash = `g4-report-fact/yandex_search/${scopeName === 'product' ? product : 'company'}/finance`;
    const finance = page.locator(`details[id="${hash}"]`);
    await page.goto(new URL(`#${hash}`, page.url()).href);
    const link = finance
      .locator(report)
      .getByRole('link', { name: 'К заявкам' });
    const anchor = (await link.getAttribute('href')).slice(1);
    await link.click();
    const period = page.locator(
      `section[id="${anchor}"][data-business-report-id="${target.report_id}"]`,
    );
    await period.waitFor();
    return { finance, period };
  }
  const scope = scopeOf(page, scopeName);
  await scope.platform('yandex').click();
  await scope.direct.click();
  await scope.tool(tool).click();
  const card = scope.card(tool);
  const bridge = card.locator('[data-evaluation-block=bridge]');
  const finance = card.locator('[data-evaluation-block=finance]');
  await openDetails(bridge);
  const period = bridge.locator(report);
  await period.waitFor();
  return { finance, period };
}

// Every case only edits local fields. Reuse its persisted report so the
// visible report IDs and confirmation dates are identical in both captures.
const projects = new Map();
function seed(context, origin, { tool, customer, exact }) {
  const key = `${tool}:${exact ?? (customer ? 'customer' : 'ordinary')}`;
  if (!projects.has(key)) {
    const call = (...args) => api(context, origin, ...args);
    projects.set(
      key,
      (async () => {
        const { root } = await seedProject(
          call,
          'Ателье подтверждённых результатов',
        );
        if (customer)
          await call(root + '/segments', 'POST', { name: 'Покупатели ателье' });
        return {
          root,
          ...(await seedBusiness(call, root, tool, exact === 'archived')),
        };
      })(),
    );
  }
  return projects.get(key);
}

async function openExactReport(page, { target, product }, revision) {
  const identity = [
    target.campaign_id,
    target.page_key,
    target.report_id,
    '2026-11-01',
    '2026-11-14',
  ].map(encodeURIComponent);
  const fragment = `g4-report-fact/${target.placement}/${product}/report/${identity.join('/')}`;
  await page.goto(new URL(`#${fragment}`, page.url()).href);
  const report = page.locator(
    `[data-exact-direct-report="${target.report_id}"]`,
  );
  await report.waitFor();
  if (revision === 'archived')
    await report.getByText(/Архивная версия/).waitFor();
}

const scenarios = [
  { name: 'company-rsya-finance', scopeName: 'company', tool: 'yandex_rsya' },
  {
    name: 'product-rsya-ledger',
    scopeName: 'product',
    tool: 'yandex_rsya',
    editor: true,
  },
  {
    name: 'product-rsya-customer',
    scopeName: 'product',
    tool: 'yandex_rsya',
    customer: true,
  },
  {
    name: 'company-search-finance',
    scopeName: 'company',
    tool: 'yandex_search',
  },
  {
    name: 'product-search-ledger',
    scopeName: 'product',
    tool: 'yandex_search',
    editor: true,
  },
  {
    name: 'product-search-exact-current',
    tool: 'yandex_search',
    exact: 'current',
  },
  {
    name: 'product-rsya-exact-archived',
    tool: 'yandex_rsya',
    exact: 'archived',
  },
];

await runPairs({
  gate: 'evaluation',
  seed,
  ready: (page) => page.locator('[data-gate-scope=product]'),
  section: (page) => page.locator('main'),
  scenarios: scenarios.map((scenario) => ({
    ...scenario,
    async action({ page, seeded }) {
      if (scenario.exact) {
        await openExactReport(page, seeded, scenario.exact);
        return blur(page);
      }
      const { finance, period } = await openWorkspace(page, {
        ...scenario,
        seeded,
      });
      if (scenario.editor || scenario.customer) {
        const editor = period.locator('details').filter({
          has: page.getByText(ledgerTitle, { exact: true }),
        });
        await openDetails(editor);
        if (scenario.customer) {
          const record = editor.locator('select').first();
          const paid = record
            .locator('option')
            .filter({ hasText: 'fixture-paid' });
          await record.selectOption(await paid.getAttribute('value'));
          await editor
            .getByText('Подтверждённая связь с клиентом', { exact: true })
            .click();
        } else {
          const form = editor.locator('form').last();
          await form.locator('[name=id]').fill('Пробная заявка');
          await form.locator('[name=date]').fill('2026-11-06');
        }
      } else {
        await openDetails(finance);
        await finance.locator('[data-business-report-id]').waitFor();
      }
      await blur(page);
    },
  })),
});
