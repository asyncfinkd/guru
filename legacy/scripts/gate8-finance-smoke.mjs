import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

const source = fs.readFileSync(process.env.GURU_FINANCE_SOURCE || new URL('../gate8-workbench.js', import.meta.url), 'utf8');
const fn = (name, text = source) => {
  const start = text.indexOf(`function ${name}(`);
  const end = text.indexOf('\n}', start) + 2;
  assert(start >= 0 && end > start, name);
  return text.slice(start, end);
};
class Clock extends Date {
  constructor(...args) { super(...(args.length ? args : ['2026-11-17T12:00:00Z'])); }
}
const ctx = vm.createContext({ Date: Clock, guruGateLabel: id => id });
vm.runInContext(['g8ValidValueV3', 'g8ActualForPeriodV3', 'g8ComputeV3', 'g8MissingForMetricV3', 'g8MetricTargetV3'].map(name => fn(name)).join('\n'), ctx);
const rec = (key, value) => ({ key, value, valid: true, present: true, kind: 'assumption' });
const params = { budget: rec('budget', 20000), cpc: rec('cpc', 20), clickToLead: rec('clickToLead', 2), leadToSale: rec('leadToSale', 20), averageCheck: rec('averageCheck', 4900), margin: rec('margin', 40) };
const facts = values => Object.fromEntries(['spend', 'clicks', 'leads', 'sales', 'revenue'].map(key => [key, { present: Object.hasOwn(values, key), value: values[key] ?? 0 }]));
const periods = { past: { start: '2026-10-01', end: '2026-10-31' }, current: { start: '2026-11-01', end: '2026-11-30' }, future: { start: '2026-12-01', end: '2026-12-31' } };
let checks = 0;
function check(label, run) { run(); checks++; console.log('PASS', label); }
const compute = (p, f, period) => ctx.g8ComputeV3(p, facts(f), periods[period]);
check('current period combines actual and forecast profit/ROMI', () => {
  const r = compute(params, { spend: 5000, clicks: 250, leads: 10, sales: 2, revenue: 9800 }, 'current');
  assert.equal(r.values.revenue, 24500); assert.equal(r.values.spend, 20000);
  assert.equal(r.values.profit, -10200); assert.equal(r.values.roi, -51);
});
check('future period retains the existing financial formula', () => {
  const r = compute(params, {}, 'future');
  assert.equal(r.values.sales, 4); assert.equal(r.values.profit, -12160); assert.equal(r.values.roi, -60.8);
});
check('past period uses measured values only', () => {
  const r = compute(params, { spend: 5000, sales: 2, revenue: 9800 }, 'past');
  assert.equal(r.values.sales, 2); assert.equal(r.values.revenue, 9800);
  assert.equal(r.values.profit, -1080); assert.equal(r.values.roi, -21.6);
});
check('missing past facts are unknown, not observed zeros', () => {
  const r = compute(params, {}, 'past');
  for (const key of ['spend', 'clicks', 'leads', 'sales', 'revenue', 'profit', 'roi']) assert(Number.isNaN(r.values[key]), key);
  const missing = ctx.g8MissingForMetricV3('sales', r, params, {});
  assert(missing.some(item => item.key === 'actual_sales'));
});
check('observed zero sales and revenue remain zero', () => {
  const r = compute(params, { spend: 1000, clicks: 20, leads: 0, sales: 0, revenue: 0 }, 'past');
  assert.equal(r.values.sales, 0); assert.equal(r.values.revenue, 0);
  assert.equal(r.values.profit, -1000); assert.equal(r.values.roi, -100); assert(Number.isNaN(r.values.cpa));
});
check('zero advertising spend does not create a percentage ratio', () => {
  const r = compute(params, { spend: 0, sales: 0, revenue: 0 }, 'past');
  assert.equal(r.values.profit, 0); assert(Number.isNaN(r.values.roi));
});
check('partial current facts do not fabricate measured sales/revenue', () => {
  const r = compute(params, { spend: 5000, clicks: 250 }, 'current');
  assert(Number.isNaN(r.values.sales)); assert(Number.isNaN(r.values.profit));
  assert(ctx.g8MissingForMetricV3('profit', r, params, {}).some(item => item.key === 'actual_revenue'));
});
check('actual sales do not hide an unknown remaining forecast', () => {
  const r = compute({ budget: params.budget }, { spend: 5000, sales: 2, revenue: 9800 }, 'current');
  assert(Number.isNaN(r.values.sales)); assert(Number.isNaN(r.values.revenue));
});
check('a target CPA alone cannot generate twenty sales', () => {
  const r = compute({ budget: params.budget, allowedCpa: rec('allowedCpa', 1000) }, {}, 'future');
  assert(Number.isNaN(r.values.sales));
});
check('zero future budget is a known forecast zero, not a past fact', () => {
  const r = compute({ ...params, budget: rec('budget', 0) }, {}, 'future');
  assert.equal(r.values.sales, 0); assert.equal(r.values.spend, 0);
});
check('current forecast names missing measured spend even for sales', () => {
  const r = compute(params, { sales: 2, revenue: 9800 }, 'current');
  assert(Number.isNaN(r.values.sales));
  for (const metric of ['sales', 'revenue']) assert(ctx.g8MissingForMetricV3(metric, r, params, {}).some(x => x.key === 'actual_spend'));
});
check('unknown past revenue does not claim a zero denominator', () => {
  const r = compute(params, { spend: 1000 }, 'past');
  const missing = ctx.g8MissingForMetricV3('roi', r, params, {});
  assert(missing.some(x => x.key === 'actual_revenue'));
  assert(!missing.some(x => x.key === 'ratioDenominator'));
});
check('invalid period has no values', () => {
  const r = ctx.g8ComputeV3(params, facts({}), { start: '2027-01-01', end: '2026-12-01' });
  assert(Object.values(r.values).every(Number.isNaN));
  assert.equal(r.errors[0].key, 'period');
});
check('future and incomplete facts do not become complete observed totals', () => {
  const rows = [
    { periodStart: '2026-11-01', periodEnd: '2026-11-02', spend: { valid: true, value: 0 }, sales: { valid: true, value: 2 } },
    { periodStart: '2026-11-03', periodEnd: '2026-11-04', spend: { valid: true, value: 50 } },
    { periodStart: '2026-11-20', periodEnd: '2026-11-21', spend: { valid: true, value: 1000 } },
  ];
  const actual = ctx.g8ActualForPeriodV3(rows, periods.current.start, periods.current.end);
  assert.equal(actual.rows.length, 2);
  assert.equal(actual.spend.value, 50);
  assert.equal(actual.sales.present, false);
  assert(Number.isNaN(ctx.g8ComputeV3(params, actual, periods.current).values.sales));
});
check('disjoint partial facts cannot restore an unknown current-period budget', () => {
  const actual = ctx.g8ActualForPeriodV3([
    { periodStart: '2026-11-01', periodEnd: '2026-11-02', spend: { valid: true, value: 50 } },
    { periodStart: '2026-11-03', periodEnd: '2026-11-04', clicks: { valid: true, value: 10 } },
  ], periods.current.start, periods.current.end);
  const result = ctx.g8ComputeV3(params, actual, periods.current);
  assert.equal(actual.spend.present, false);
  assert(Number.isNaN(result.futureSpend));
  assert(Number.isNaN(result.values.spend));
});
check('existing parameters each change the corresponding model result', () => {
  const cases = [
    ['budget', 10000, 'sales', 2], ['cpc', 10, 'clicks', 2000],
    ['clickToLead', 4, 'leads', 40], ['leadToSale', 40, 'sales', 8],
    ['cpl', 500, 'leads', 40], ['averageCheck', 5000, 'revenue', 20000],
    ['margin', 50, 'profit', -10200], ['cpa', 2000, 'sales', 10],
  ];
  for (const [key, value, metric, expected] of cases) {
    assert.equal(compute({ ...params, [key]: rec(key, value) }, {}, 'future').values[metric], expected, key);
  }
});
check('unaligned product goal is not compared; CPA limit remains available', () => {
  const hit = { valid: false, metric: 'sales', target: 10, source: 'Gate 4' };
  assert(Number.isNaN(ctx.g8MetricTargetV3(hit, 'sales', {}).value));
  assert.equal(ctx.g8MetricTargetV3(hit, 'cpa', { allowedCpa: rec('allowedCpa', 2000) }).value, 2000);
});
const companySource = fs.readFileSync(new URL('../gate8-company.js', import.meta.url), 'utf8');
const companyCases = ['g8CompanyAmbiguousCampaigns', 'g8CompanyTotalsV4', 'g8CompanySnapshotActualV4'];
vm.runInContext(companySource.slice(0, companySource.indexOf('function g8CompanyStateV4')) + companyCases.map(name => fn(name, companySource)).join('\n'), ctx);
check('company history excludes duplicate campaign identities across products', () => {
  const campaigns = [
    { id: 'a', cabinetId: '123', sourceKey: '["yandex_direct","1","123"]', evaluation: { accountId: '1', tool: 'yandex_search' } },
    { id: 'b', cabinetId: '123', evaluation: { accountId: '1', tool: 'yandex_rsya' } },
    { id: 'c', cabinetId: '456', evaluation: { accountId: '1', tool: 'yandex_search' } },
  ];
  Object.assign(ctx, {
    state: { gate5: { campaignRegistry: campaigns } },
    g5EvalFamily: () => 'yandex_direct',
    guruV194Product: id => ({ id }),
    g8ProductDataV3: product => ({ campaigns: campaigns.filter(row => row.id === product.id) }),
    g8ObservationsV3: product => [{ periodStart: '2026-10-01', periodEnd: '2026-10-31',
      sales: { valid: true, value: product.id === 'c' ? 4 : 7 }, impressions: { valid: false } }],
  });
  const ambiguous = ctx.g8CompanyAmbiguousCampaigns(campaigns);
  assert.deepEqual([...ambiguous], ['a', 'b']);
  const snapshot = { period: periods.past, metric: 'sales',
    contributions: ['a', 'b', 'c'].map(id => ({ product_id: id, campaign_id: id })) };
  const actual = ctx.g8CompanySnapshotActualV4(snapshot);
  assert.equal(actual.value, 4);
  assert.equal(actual.complete, false);
  assert.equal(actual.included, 1);
});
console.log(`${checks} PASS, 0 FAIL`);
