import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

// Existing browser runner owns the synthetic workspace and a new BrowserContext.
if (process.env.GURU_REPORT_SOURCES_BROWSER === '1') {
  process.env.GURU_REPORT_JOURNAL_BROWSER = '1';
  await import('./gate7-company-strategic-foundation-smoke.mjs');
} else {
  const app = fs.readFileSync('app.js', 'utf8');
  const state = { project: { companyGoalsV360: [{ id: 'g', goalDescription: 'Сейчас' }],
    gate0ScopedValuesV194: [{ id: 's', field: 'jtbd', value: 'Записанный текст', scope: 'product', product_id: 'a' }] },
    gates: [{ id: 'gate-2', cards: [{ id: 'card', title: 'Проверка' }] }],
    gate5: { goals: [{ id: 'pg', product_id: 'a', description: 'Цель' }],
      campaignRegistry: [{ id: 'c', product_id: 'a', implementationKeysByTool: { yandex_search: 'plan' } }],
      links: [], iterations: [], yandexDirect: { imports: [] } },
    gate4Production: { campaigns: { plan: { budget: 77, tool: 'yandex_search', product_id:'a' } } },
    gate7Journal: { tasks: [{ id: 't', task: 'Задача', product_id: 'a' }] },
    unitV130: { items: [{ id: 'unit', product_id: 'a' }] } };
  const facts = [{ id: 'f', campaignId: 'c', periodStart: '2026-01-01', periodEnd: '2026-01-07', spend: 14, evaluation: { tool: 'yandex_search' } }];
  const forecast = { id: 'forecast', product_id: 'a', createdAt: '2026-01-01', value: 33 };
  const checkpoint = { id: 'cp', at: '2026-01-02' };
  const context = vm.createContext({ state, activeProjectId: 'project', G8_PROJECT_GOAL_CARD_ID: 'goal-card',
    G2_SERVICE_BLOCK_CONFIGS: new Map([['service', { id: 'service', title: 'Метрика', scope: 'product' }]]),
    guruV194Product: id => ['a','b'].includes(id) ? { id } : null,
    g7ReportCampaignProduct: row => row?.product_id ?? '', g6CalendarProjectOwners: row => { const ids=[row.product_id,row.productId,row.product].filter(Boolean); return ids.every(id=>id===ids[0]) ? ids[0]||'' : null; }, g7ReportImportRows: () => facts,
    g7ReportForecasts: id => id === 'a' ? [forecast] : [], g7ReportCheckpoints: () => [checkpoint],
    g7ReportTaskHasScope: (row, id) => row.product_id === id, g6CalendarEntries: () => [],
    g3ProductJourneyPrepareSource:()=>{}, g8PrepareSourceV3:()=>{}, guruV194Ui:()=>({}), guruV194PersistProductSelectionV1:()=>{},
    guruInvalidateGateViewCache:()=>{}, guruNavigateToGate:()=>{}, activeGateId:'gate-7', requestAnimationFrame:()=>{}, CSS:{escape:x=>x},
    g7ReportTime: x => x, guruGateLabel: x => x, escapeHtml: x => String(x), escapeAttr: x => String(x) });
  vm.runInContext(app.slice(app.indexOf('function g7ReportResolveSource('), app.indexOf('function g7ReportFormat(')), context);
  const resolve = ref => context.g7ReportResolveSource(ref);
  for (const [kind, id, gate] of [['strategy','s','gate-0'], ['readiness','service','gate-2'], ['economics','unit','gate-1'],
    ['fact','f','gate-5'], ['forecast','forecast','gate-8'], ['task','t','gate-7'], ['checkpoint','cp','gate-7']]) {
    assert.equal(resolve({ kind, id, productId: 'a' })?.gate, gate, kind);
    assert(!resolve({ kind, id, productId: 'missing' }));
  }
  assert.equal(resolve({ kind:'goal', id:'g', gate:'gate-0' }).target.goalId, 'g');
  assert(!resolve({ kind:'goal', id:'pg', gate:'gate-5', productId:'b' }));
  assert(!resolve({ kind:'strategy', id:'s', productId:'b' }));
  assert(!resolve({ kind:'fact', id:'f', productId:'b' }));
  assert(!resolve({ kind:'fact', id:'f', productId:'a', campaignId:'other' }));
  assert.equal(resolve({ kind:'plan', id:'plan', productId:'a', campaignId:'c', tool:'yandex_search' }).record.budget, 77);
  assert(!resolve({ kind:'plan', id:'plan', productId:'a', campaignId:'c', tool:'google_search' }));
  assert(!resolve({ kind:'fact', id:'f', projectId:'other' }));
  assert.match(context.g7ReportSource(null), /Источник не установлен/);
  const missing = context.g7ReportSource({ kind:'fact', id:'lost' });
  assert.match(missing, /Источник недоступен/);
  assert(!missing.includes('data-g7-report-ref'));
  const beforeNavigate=JSON.stringify(facts);
  context.g7ReportNavigateSource({kind:'fact',id:'f',productId:'a'},{});
  assert.equal(state.gate5.ui.filters.campaignId,'c');
  assert.equal(JSON.stringify(facts),beforeNavigate);
  state.gate4Production.campaigns.plan.product_id='b';
  assert(!resolve({kind:'plan',id:'plan',productId:'a',campaignId:'c',tool:'yandex_search'}));
  state.gate4Production.campaigns.plan.product_id='a';
  state.gate4Production.campaigns.plan.productId='b';
  assert(!resolve({kind:'plan',id:'plan',productId:'a',campaignId:'c',tool:'yandex_search'}));
  state.unitV130.items[0].product_id='b'; state.unitV130.items[0].sourceItemId='a';
  assert(!resolve({kind:'economics',id:'unit',productId:'a'}));
  const copy = JSON.stringify(state);
  context.g7ReportSourceList([{ kind:'fact', id:'f' }, { kind:'fact', id:'f' }]);
  assert.equal(JSON.stringify(state), copy);
  assert.equal(context.g7ReportEventRef({ gate:'gate-0', ref:'g', sourceKind:'goal' }, { productId:'' }).id, 'g');
  assert.equal(context.g7ReportEventRef({ gate:'gate-6', ref:'event', target:'["event","2026-01-02"]' }, { productId:'a' }).date, '2026-01-02');
  // Existing checkpoint values remain the sole baseline read model.
  const baseline = app.slice(app.indexOf('function g7ReportBaselineHtml('), app.indexOf('function g7ReportHistoryHtml('));
  assert(baseline.includes('Object.entries(item.metrics)'));
  assert(baseline.includes('item.strategy.map'));
  assert(!baseline.includes('g7ReportSources('));
  console.log('PASS report source IDs, tool/ownership/project guards, unknown/deleted source, immutable read and historical references');
}
