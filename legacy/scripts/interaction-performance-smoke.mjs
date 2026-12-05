import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import vm from 'node:vm';

// Node mode checks isolated algorithms; opt-in browser mode measures only
// synthetic projects in a fresh BrowserContext. No user storage or APIs.
if(process.env.GURU_PERF_BROWSER==='1') { await runBrowserPerformance(); } else {
const app = readFileSync(new URL('../app.js', import.meta.url), 'utf8');
const guide = readFileSync(new URL('../now-guide.js', import.meta.url), 'utf8');
function fn(source, name) {
  const start = source.indexOf(`function ${name}(`);
  const end = source.indexOf('\n}', start) + 2;
  assert(start >= 0 && end > start, `${name} missing`);
  return source.slice(start, end);
}
function between(source, first, last) {
  const start = source.indexOf(first);
  const end = source.indexOf(last, start + first.length);
  assert(start >= 0 && end > start, first);
  return source.slice(start, end);
}
function eventLoop() {
  const frames = new Map(), timers = new Map();
  let next = 0;
  return { frames, timers,
    requestAnimationFrame(callback) { const id = ++next; frames.set(id, callback); return id; },
    setTimeout(callback) { const id = ++next; timers.set(id, callback); return id; },
    clearTimeout(id) { timers.delete(id); },
    frame() { const batch = [...frames.values()]; frames.clear(); batch.forEach(callback => callback()); },
    tasks() { const batch = [...timers.values()]; timers.clear(); batch.forEach(callback => callback()); },
  };
}
const sections = ['hero', 'gallery', 'delivery', 'meaning', 'creation', 'reviews', 'finalCta',
  'related', 'semantics', 'page_heading', 'seo'];
function fixture(count = 128, mediaBytes = 0) {
  const products = Array.from({ length: count }, (_, index) => ({ id: `p-${index}`, name: `Товар ${index}` }));
  return { project: { id: 'isolated-performance', catalogItemsV189: products,
    gate0ScopeUiV194: { selectedProductId: 'p-0' } },
    painV130: { productMaps: products.map(product => ({ product_id: product.id })) },
    unitV130: { items: products.map(product => ({ product_id: product.id })) },
    gates: [{ id: 'gate-1', cards: [{ id: 'card-24', pageRows: products.map(product => ({
      catalogItemIdV189: product.id, contextFields: {
        productCardImplementedSectionsV554: Object.fromEntries(sections.map(section => [section, true])),
        productCardExcludedSectionsV553: {},
      },
    })) }] }], media: 'x'.repeat(mediaBytes), gate4Rsya: { preserved: true }, gate4: { smm: 'Сохранить' } };
}
function selectorContext(source, state, modern) {
  const loop = eventLoop();
  const metrics = { calculations: 0, fullClones: 0, refreshes: 0 };
  const context = vm.createContext({
    ...loop, performance, state, activeProjectId: state.project.id, activeGateId: 'gate-1',
    window: {}, document: { querySelector: () => true },
    guruReadinessCollector: null, nowGuideReadPass: null,
    nowGuidePrivateSourcesV1: new WeakMap(), nowGuideSourceWorkspaceV1: workspace => workspace,
    guruRenderReadCacheV470: null, guruCreateRenderReadCacheV470: () => ({ productReadiness: new WeakMap() }),
    guruV194Products: workspace => workspace.project.catalogItemsV189,
    guruV194Product: (id, workspace) => workspace.project.catalogItemsV189.find(item => item.id === id),
    guruExportWithoutPersistenceV223: callback => callback(),
    guruScheduleUiPreferenceSave() {},
    nowGuideWithReadPass(callback) {
      const previous = context.nowGuideReadPass;
      context.nowGuideReadPass ||= new Map();
      try { return callback(); } finally { context.nowGuideReadPass = previous; }
    },
    nowGuideGate12Read(callback, workspace) {
      metrics.fullClones++;
      const copy = structuredClone(workspace);
      return { status: context.nowGuideGate12WithView(callback, copy) };
    },
    pv140EnsureProductMaps: () => context.state.painV130.productMaps,
    pv140ProductMapStatus: () => ({ status: 'ready' }),
    gate1LandingCardKindV234: card => card.id === 'card-24',
    gate1LandingCardRelevantV235: () => true,
    recalculateStatusForCard(card) { metrics.calculations++; card.status = 'ready'; },
    GOAT_PRODUCT_COUNTED_SECTIONS_V553: sections,
    GOAT_PRODUCT_COUNTED_SECTION_SET_V553: new Set(sections),
    goatProductSectionExcludedV553: (row, section) => row.contextFields.productCardExcludedSectionsV553[section] === true,
    goatProductCardStatusV514: (row, section) => row.contextFields.productCardImplementedSectionsV554[section] ? 'ready' : 'in_progress',
    ensureUnitV130: () => context.state.unitV130,
    uv130ItemStatus: () => 'ready',
    projectComparisonProductStatus: () => ({ status: 'ready' }),
    ensureProjectComparisonProduct: () => ({}),
    gate1WebmasterProductV295: () => ({ landingIndexed: 'yes' }),
    flashSaving(options) { metrics.saveRequests = (metrics.saveRequests || 0) + 1; metrics.saveOptions = options; },
  });
  vm.runInContext(fn(app, 'guruReadinessInspect') + '\n' + fn(guide, 'nowGuideGate12WithView'), context);
  const mapStart = modern ? source.indexOf('const guruV194ProductReadinessSnapshotsV1 =')
    : source.indexOf('function guruV194ProductReadinessMapV1(');
  const mapEnd = source.indexOf('function guruV194ProductSelectHtml(', mapStart);
  vm.runInContext(fn(source, 'guruV194ProductGateStatusV1') + '\n' +
    fn(source, 'guruV194ProductGateStatusesV1') + '\n' + source.slice(mapStart, mapEnd), context);
  context.guruV194RefreshProductSelectorsV1 = () => {
    metrics.refreshes++;
    context.displayed = context.guruV194ProductReadinessMapV1(context.state, 'gate-1');
  };
  if (modern) vm.runInContext(fn(source, 'guruAfterNextPaintV1') + '\n' +
    between(source, 'function guruV194RefreshProductDecisionSelectorsV1(',
      'const guruV194PreviousFlashSavingForProductSelectorV1 =') + '\n' +
    between(source, 'const guruV194PreviousFlashSavingForProductSelectorV1 =',
      'document.addEventListener("click",'), context);
  return { context, metrics, loop };
}

// Bulk counts must match independent product checks, including old catalog names
// which collide with another product's ID. Each pass must read fresh channels.
{
  const catalog = [{id:'a',name:'A'}, {id:'b',name:'a'}, {id:'c',name:'C'}];
  const workspace = {project:{catalogItemsV189:catalog}, gate4Production:{campaigns:{
    'a/search':{launchStatus:'launched'}, 'b/search':{decision:'hold'},
    'c/search':{launchStatus:'launched'}
  }}};
  const {context:ctx} = selectorContext(app, workspace, true);
  let reads = 0, channels = [{key:'search'}];
  Object.assign(ctx, {
    g4LaunchChannels:()=>{reads++;return channels;}, g4CampaignWritableChannelsV301:rows=>rows,
    g4CampaignStateKey:(product,key)=>product+'/'+key,
    megaPlatformUrl:(_group,id)=>id?'https://example.test/'+id:'',
    megaPlatformProductUrl:key=>catalog.filter(p=>p.id===key||p.name===key).length===1?'https://example.test/'+key:'',
    guruReadinessValue:Boolean
  });
  vm.runInContext(fn(app,'g4CampaignStatus'),ctx);
  for (const expected of [['not_started','ready','ready'], ['not_started','not_started','not_started']]) {
    const individual=catalog.map(p=>ctx.guruV194ProductGateStatusV1(p,'gate-4',workspace));
    reads=0;
    const bulk=ctx.guruV194ProductReadinessMapV1(workspace,'gate-4');
    assert.equal(reads,1);
    assert.deepEqual([...bulk.values()],individual);
    assert.deepEqual(individual,expected);
    channels=[{key:'other'}];
  }
}

const state = fixture();
const { context, metrics, loop } = selectorContext(app, state, true);
context.guruV194RefreshProductSelectorsV1();
assert.equal(metrics.calculations, 128);
state.gates[0].cards[0].pageRows[0].contextFields.productCardImplementedSectionsV554.hero = false;
const afterCheckbox = JSON.stringify(state);
metrics.calculations = metrics.fullClones = 0;
context.guruV194ScheduleProductSelectorRefreshV1({ productId: 'p-0', gateId: 'gate-1' });
context.guruV194ScheduleProductSelectorRefreshV1({ productId: 'p-0', gateId: 'gate-1' });
assert.equal(loop.frames.size, 1, 'duplicate refresh frames');
loop.frame();
assert.equal(metrics.calculations, 0, 'readiness work ran before the checkbox painted');
loop.tasks();
assert.equal(metrics.calculations, 1, 'local change reassessed other products');
assert.equal(metrics.fullClones, 0, 'local change cloned the full workspace');
assert.equal(context.displayed.get('p-0'), 'not_started');
assert.equal(context.displayed.get('p-1'), 'ready');
assert.equal(JSON.stringify(state), afterCheckbox, 'readiness normalized live project data');
for (let index = 0; index < 6; index++) {
  const row = state.gates[0].cards[0].pageRows[0];
  row.contextFields.productCardImplementedSectionsV554.hero = index % 2 === 0;
  if (index === 3) row.contextFields.productCardExcludedSectionsV553.hero = true;
  else delete row.contextFields.productCardExcludedSectionsV553.hero;
  context.guruV194ScheduleProductSelectorRefreshV1({ productId: 'p-0', gateId: 'gate-1' });
  loop.frame(); loop.tasks();
  const actual = [...context.displayed];
  const fresh = context.guruV194ProductReadinessMapV1(state, 'gate-1');
  assert.equal(JSON.stringify(actual), JSON.stringify([...fresh]), 'incremental readiness differs from full calculation');
}
// Invoke the real checkbox handler, including its persistence request, in
// both directions and with exclusion. The existing local DOM patch stays a
// stub here; data and derived readiness are checked against the full reader.
let checkboxChange;
context.document.addEventListener = (_type, callback) => { checkboxChange = callback; };
context.goatProductCardFindRowV514 = () => ({ card: state.gates[0].cards[0], row: state.gates[0].cards[0].pageRows[0] });
context.goatProductRefreshDecisionV554 = () => {};
context.goatProductUpdateGateProgressV554 = () => {};
context.nowGuideProductDecisionChangedV554 = () => {};
vm.runInContext(between(app,
  'document.addEventListener("change", (event) => {\n  const input = event.target?.closest?.("[data-goat-product-implemented-v554]',
  'document.addEventListener("input", (event) => {\n  const field = event.target?.closest?.("[data-goat-hero-cta-v515]'), context);
for (const excluded of [false, true]) for (const checked of [true, false, true, false]) {
  const input = { checked, dataset: excluded
    ? { goatProductExcludeV553: 'hero' } : { goatProductImplementedV554: 'hero' },
    matches: () => !excluded };
  checkboxChange({ target: { closest: () => input } });
  const fields = state.gates[0].cards[0].pageRows[0].contextFields;
  assert.equal(excluded ? Boolean(fields.productCardExcludedSectionsV553.hero)
    : fields.productCardImplementedSectionsV554.hero, checked);
  assert.equal(metrics.saveOptions.skipDerivedRefresh, true);
  assert.equal(metrics.saveOptions.productSelectorProductId, 'p-0');
  loop.frame(); loop.tasks();
  const shown = [...context.displayed];
  assert.equal(JSON.stringify(shown), JSON.stringify([...context.guruV194ProductReadinessMapV1(state, 'gate-1')]));
}
assert(metrics.saveRequests >= 8, 'checkbox did not request persistence');
assert.equal(state.gate4Rsya.preserved, true);
assert.equal(state.gate4.smm, 'Сохранить');
// Any ordinary pending edit must win over a narrower checkbox refresh.
metrics.calculations = 0;
context.guruV194ScheduleProductSelectorRefreshV1({ productId: 'p-0', gateId: 'gate-1' });
context.flashSaving();
loop.frame(); loop.tasks();
assert.equal(metrics.calculations, 128, 'ordinary edit incorrectly reused a local snapshot');
context.saveState = () => true;
vm.runInContext(between(app, 'const __guruPrevSaveStateReadCacheV470 = saveState;',
  '// Status badges share the same product and record projections'), context);
context.saveState();
metrics.calculations = 0;
context.guruV194ScheduleProductSelectorRefreshV1({ productId: 'p-0', gateId: 'gate-1' });
loop.frame(); loop.tasks();
assert.equal(metrics.calculations, 128, 'explicit save left a stale product snapshot');
context.guruV194ScheduleProductSelectorRefreshV1({ productId: 'p-0', gateId: 'gate-1' });
context.state = fixture(4);
context.activeProjectId = 'different-project';
metrics.calculations = 0;
loop.frame(); loop.tasks();
assert.equal(metrics.calculations, 0, 'old refresh ran in another project');

// A model counts layout flushes when a height read follows layout writes.
// It proves batching/deduplication; it does not simulate browser frame time.
function layoutFixture(count) {
  let dirty = false, flushes = 0, reads = 0;
  const fields = Array.from({ length: count }, () => {
    let height = '';
    return { dataset: {}, isConnected: true, offsetParent: {}, closest: () => null, rows: 3,
      style: { get height() { return height; }, set height(value) { height = value; dirty = true; } },
      get scrollHeight() { reads++; if (dirty) { flushes++; dirty = false; } return 42; } };
  });
  return { fields, metrics: () => ({ flushes, reads }) };
}
const sizingLoop = eventLoop();
const sizing = vm.createContext({ ...sizingLoop });
vm.runInContext(between(app, 'let guruAutosizeJob = 0;', 'const __guruPrevBindCardInputsV120 =') + '\n' +
  fn(app, 'guruAutosizeProgressively'), sizing);
const layout = layoutFixture(96);
const root = { querySelectorAll: () => layout.fields };
sizing.guruAutosizeProgressively(root);
sizing.guruAutosizeProgressively(root);
assert.equal(sizingLoop.frames.size, 1);
assert.equal(layout.metrics().reads, 0, 'layout forced in the event handler');
sizingLoop.frame();
assert.equal(layout.metrics().reads, 32, 'one frame processed too many fields');
while (sizingLoop.frames.size) sizingLoop.frame();
assert.deepEqual(layout.metrics(), { flushes: 3, reads: 96 });
assert(layout.fields.every(field => field.style.height === '42px'));
const discarded = layoutFixture(4);
discarded.fields[0].dataset.autosize = 'off';
discarded.fields[1].isConnected = false;
discarded.fields[2].offsetParent = null;
sizing.guruAutosizeProgressively({ querySelectorAll: () => discarded.fields });
vm.runInContext('guruAutosizeJob += 1', sizing);
sizingLoop.frame();
assert.equal(discarded.metrics().reads, 0, 'old screen layout callback survived navigation');
sizing.guruAutosizeProgressively({ querySelectorAll: () => discarded.fields });
sizingLoop.frame();
assert.equal(discarded.metrics().reads, 1, 'hidden/detached/manual fields were measured');

const navigationJobs = [];
const flushNavigation = () => navigationJobs.splice(0).forEach(job => job());
const navigation = vm.createContext({ queueMicrotask: job => navigationJobs.push(job), state: {}, activeProjectId: 'project-a',
  activeView: 'gate', activeGateId: 'gate-1' });
vm.runInContext('let guruNavigationRenderTicket = 0;\n' + fn(app, 'guruRenderAfterNavigationPaint'), navigation);
const destinations = [];
navigation.guruRenderAfterNavigationPaint('gate', 'gate-1', () => destinations.push('old'));
assert.deepEqual(destinations, []);
navigation.activeGateId = 'gate-2';
navigation.guruRenderAfterNavigationPaint('gate', 'gate-2', () => destinations.push('new'));
flushNavigation();
assert.deepEqual(destinations, ['new'], 'rapid navigation committed an old screen');
navigation.guruRenderAfterNavigationPaint('gate', 'gate-2', () => destinations.push('another-project'));
navigation.state = {};
flushNavigation();
assert.deepEqual(destinations, ['new'], 'a navigation callback survived a project switch');

const panel = { innerHTML: '' };
let missingCalls = 0;
const guideState = { gates: [] };
const current = { key: 'unchanged-demand', gateId: 'gate-1', status: 'in_progress', title: 'Спрос' };
const guideContext = vm.createContext({ state: guideState, activeProjectId: 'guide-test',
  document: { getElementById: id => id === 'nowGuide' ? panel : null },
  nowGuideWithReadPass: callback => callback(), nowGuideCurrent: path => path[0],
  nowGuideContextKey: '', nowGuideScopeModel: registry => ({path:registry,area:{scope:'company',label:'Компания'},ambiguous:[]}),
  nowGuideCompletion: () => guideContext.nowGuideLaunchReadiness(), nowGuideIsPreflight: () => true,
  nowGuideLaunchReadiness: () => ({ total: 2, done: 0, percent: 25 }),
  nowGuideAfterLaunch: () => [], nowGuideDisplayTitle: item => item.title,
  nowGuideMissingDetails() { missingCalls++; return { items: [{ label: 'Данные спроса' }] }; },
  nowGuideMissingHtml: (_item, details) => JSON.stringify(details),
  nowGuideStatusText: status => status, nowGuideSafeText: value => value,
  escapeHtml: value => value, guruGateLabel: () => 'Gate 1', NOW_GATE_NAMES: {},
});
vm.runInContext('let nowGuideMissingPresentationV1 = null, nowGuideWorkspaceRevision = 0, nowGuideNavigationSnapshot = null, nowGuideReadPass = null;\n' +
  fn(guide, 'nowGuideMarkWorkspaceChanged') + '\n' + fn(guide, 'nowGuideRender'), guideContext);
guideContext.nowGuideRender([current], [current]);
const firstPanel = panel.innerHTML;
guideContext.nowGuideRender([current], [current], { onlyGateId: 'gate-1', reuseMissingDetails: true });
assert.equal(missingCalls, 1);
assert.equal(panel.innerHTML, firstPanel, 'reused guide changed its content');
guideContext.nowGuideRender([current], [current]);
assert.equal(missingCalls, 2, 'ordinary edits reused stale missing fields');
guideContext.state = { gates: [] };
guideContext.nowGuideRender([current], [current], { reuseMissingDetails: true });
assert.equal(missingCalls, 3, 'another project reused a missing-field assessment');
current.status = 'ready';
guideContext.nowGuideRender([current], [current], { reuseMissingDetails: true });
assert.equal(missingCalls, 4, 'a changed current status reused old missing fields');
guideContext.nowGuideLaunchReadiness = () => ({ total: 2, done: 2, percent: 100 });
guideContext.nowGuideRender([current], [current], { reuseMissingDetails: true });
guideContext.nowGuideLaunchReadiness = () => ({ total: 2, done: 1, percent: 75 });
guideContext.nowGuideRender([current], [current], { reuseMissingDetails: true });
assert.equal(missingCalls, 5, 'finished guide hid missing-field presentation after reopening');
guideContext.nowGuideMarkWorkspaceChanged();
guideContext.nowGuideRender([current], [current], { reuseMissingDetails: true });
assert.equal(missingCalls, 6, 'a pending ordinary edit reused the last displayed missing fields');
guideContext.nowGuideMarkWorkspaceChanged({ keepMissingDetails: true });
guideContext.nowGuideRender([current], [current], { reuseMissingDetails: true });
assert.equal(missingCalls, 6, 'a local checkbox discarded an unaffected missing-field presentation');

// Native JTBD toggle persists just its UI preference, once per change.
let toggleHandler,uiWrites=0;const preference={openByContext:{}};
const toggle=vm.createContext({document:{addEventListener:(_event,fn)=>{toggleHandler=fn}},state:{source:'unchanged'},
 guruV185Text:v=>String(v||'').trim(),guruStrategicFoundationUiV286:()=>preference,guruScheduleUiPreferenceSave:()=>uiWrites++});
vm.runInContext(between(app,'document.addEventListener("toggle", (event) => {\n  const details = event.target?.matches?.("details[data-guru-strategic-jtbd-v286]")','function guruStrategicFoundationRefreshV245'),toggle);
const disclosure={open:true,matches:()=>true,dataset:{guruStrategicContextV286:'product:p0',guruStrategicJtbdV286:'j0'}};
toggleHandler({target:disclosure});toggleHandler({target:disclosure});assert.equal(uiWrites,1);disclosure.open=false;toggleHandler({target:disclosure});assert.equal(uiWrites,2);assert.equal(toggle.state.source,'unchanged');
// Navigation binding excludes persistent controls carrying Gate metadata.
let navBindings=0;const navButtons=[{dataset:{gateId:'gate-0'},addEventListener(){navBindings++}}];
const navFixture=vm.createContext({state:{gates:[{id:'gate-0'}]},activeView:'project',activeGateId:'gate-0',guruUserEditDispatchActive:false,guruFastGateNavigation:false,
 guruGateReadinessCache:new Map([['gate-0',{total:1,percent:0}]]),escapeAttr:v=>v,escapeHtml:v=>v,
 els:{gateNav:{innerHTML:'',querySelectorAll:()=>navButtons}},document:{getElementById:()=>null,querySelectorAll(){throw Error('bound a persistent export control')}},guruNavigateToGate:()=>{}});
vm.runInContext(readFileSync(new URL('../gate-order.js',import.meta.url),'utf8'),navFixture);
vm.runInContext(fn(app,'renderGateNav'),navFixture);navFixture.renderGateNav({recalculate:false});assert.equal(navBindings,1);
// Pure cache invariants: exact raw title, bounded retention and source identity.
const classify=vm.createContext({normalizeGateTitle:value=>String(value||'').toLowerCase().trim()});
vm.runInContext(fn(app,'gate1LandingCardKindV234'),classify);
const heading={id:'custom',title:'Карточка товара'};
assert.equal(classify.gate1LandingCardKindV234(heading),'product');heading.title='Страница услуги';
assert.equal(classify.gate1LandingCardKindV234(heading),'service');heading.title='Другая';assert.equal(classify.gate1LandingCardKindV234(heading),'');
for(let i=0;i<300;i++)classify.gate1LandingCardKindV234({title:String(i)});
assert(classify.gate1LandingCardKindV234.titleCache.size<=128);
const versions=vm.createContext({state:{project:{gate0ScopeUiV194:{selectedProductId:'p0'}}},activeProjectId:'source',nowGuideReadPass:null,
 nowGuideWorkspaceRevision:1,nowGuideNextWorkspaceId:0,nowGuideWorkspaceIds:new WeakMap(),nowGuidePrivateSourcesV1:new WeakMap(),g6CalendarClock:()=>({day:'2026-11-20'})});
vm.runInContext(fn(guide,'nowGuideSourceWorkspaceV1')+'\n'+fn(guide,'nowGuideDataVersion'),versions);
const original=versions.state,firstVersion=versions.nowGuideDataVersion();versions.state=structuredClone(original);versions.nowGuidePrivateSourcesV1.set(versions.state,original);
assert.equal(versions.nowGuideDataVersion(),firstVersion);versions.state.project.gate0ScopeUiV194.selectedProductId='p1';assert.notEqual(versions.nowGuideDataVersion(),firstVersion);
versions.state=original;original._guruDurableMutationAt='new-confirmed-import';assert.notEqual(versions.nowGuideDataVersion(),firstVersion);
const report = { isolated: true, browserMeasurements: false,
  checkbox: { products: 128, fullCalculations: 128, localCalculations: 1, localFullWorkspaceClones: 0 },
  layoutModel: { fields: 96, previousFlushes: 96, batchedFlushes: 3, duplicateRequests: 2, reads: 96 },
  navigation: { workBeforePaint: 0, obsoleteDestinations: 0 },
  guide: { unrelatedCheckboxMissingAssessments: 0, contentIdentical: true },
};
if (process.env.GURU_PERF_BASELINE_APP) {
  const baseline = readFileSync(process.env.GURU_PERF_BASELINE_APP, 'utf8');
  const oldLayout = layoutFixture(96);
  const oldSizing = vm.createContext({});
  vm.runInContext(fn(baseline, 'guruAutosizeNewTextareas'), oldSizing);
  oldSizing.guruAutosizeNewTextareas({ nodeType: 1, matches: () => false,
    querySelectorAll: () => oldLayout.fields });
  assert.deepEqual(oldLayout.metrics(), { flushes: 96, reads: 96 });
  const samples = { before: [], after: [] };
  for (let run = 0; run < 5; run++) {
    for (const modern of [false, true]) {
      const model = fixture(128, 8 * 1024 * 1024);
      const harness = selectorContext(modern ? app : baseline, model, modern);
      harness.context.guruV194RefreshProductSelectorsV1();
      model.gates[0].cards[0].pageRows[0].contextFields.productCardImplementedSectionsV554.hero = false;
      harness.metrics.calculations = harness.metrics.fullClones = 0;
      const started = performance.now();
      if (modern) harness.context.guruV194RefreshProductDecisionSelectorsV1({ workspace: model,
        projectId: model.project.id, gateId: 'gate-1', productIds: new Set(['p-0']) });
      else harness.context.guruV194RefreshProductSelectorsV1();
      samples[modern ? 'after' : 'before'].push(performance.now() - started);
      assert.equal(harness.context.displayed.get('p-0'), 'not_started');
      assert.equal(harness.metrics.calculations, modern ? 1 : 128);
      assert.equal(harness.metrics.fullClones, modern ? 0 : 1);
    }
  }
  const median = values => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];
  report.nodeBenchmark = { products: 128, mediaBytes: 8 * 1024 * 1024, trials: 5,
    beforeMedianMs: median(samples.before), afterMedianMs: median(samples.after), samples };
}
if (process.env.GURU_PERF_OUTPUT) writeFileSync(process.env.GURU_PERF_OUTPUT, JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify(report, null, 2));
console.log('PASS: localized decisions, coalescing, isolated reads, save invalidation, batched layout, rapid navigation and guide cache boundaries');

}

async function runBrowserPerformance(){
 const browserPort=process.env.GURU_CHROME_DEBUG_PORT||'39584';
 const appUrl=process.env.GURU_APP_URL||'http://localhost:36884/';
 const phase=process.env.GURU_PERF_PHASE||'before';
 const quick=process.env.GURU_PERF_QUICK==='1';
 const gateResponse=process.env.GURU_PERF_GATE_RESPONSE==='1';
 const wait=ms=>new Promise(r=>setTimeout(r,ms));
 const output={phase,appUrl,cases:[]};
class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.sequence = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener("open", resolve, { once: true });
      this.socket.addEventListener("error", reject, { once: true });
    });
    this.socket.addEventListener("message", (event) => {
      const message = JSON.parse(event.data);
      if (message.method === "Page.javascriptDialogOpening") {
        console.error("UNEXPECTED SYNTHETIC DIALOG", message.params.type, message.params.message);
        this.call("Page.handleJavaScriptDialog", { accept: false }).catch(() => {});
      }
      if (!message.id) return;
      const pending = this.pending.get(message.id);
      if (!pending) return;
      this.pending.delete(message.id);
      if (message.error) pending.reject(new Error(message.error.message));
      else pending.resolve(message.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      const id = ++this.sequence;
      const timeout = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`CDP timeout: ${method}`));
      }, 20000);
      this.pending.set(id, {
        resolve: (value) => { clearTimeout(timeout); resolve(value); },
        reject: (error) => { clearTimeout(timeout); reject(error); },
      });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }
  close() { this.socket.close(); }
}

let browser;
let page;
let browserContextId;
let targetId;
const evaluate = async (expression) => {
  const response = await page.call("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })
    .catch((error) => { throw new Error(error.message + " during " + expression.slice(0, 130)); });
  if (response.exceptionDetails) throw new Error(response.exceptionDetails.exception?.description || response.exceptionDetails.text);
  return response.result.value;
};
const waitFor = async (expression, timeout = 15000) => {
  const started = Date.now();
  while (Date.now() - started < timeout) {
    if (await evaluate(`Boolean(${expression})`)) return;
    await wait(100);
  }
  throw new Error(`Timeout: ${expression}; diagnostics ` + JSON.stringify(await evaluate(`({gate:typeof activeGateId==='undefined'?'':activeGateId,view:typeof activeView==='undefined'?'':activeView,errors:window.smokeErrors,body:document.body.innerText.slice(-900)})`)));
};

async function press(key) {
  const code = key === " " ? "Space" : key;
  const windowsVirtualKeyCode = key === " " ? 32 : key === "Tab" ? 9 : key === "Escape" ? 27 : 13;
  await page.call("Input.dispatchKeyEvent", { type: key === "Enter" ? "keyDown" : "rawKeyDown", key, code, windowsVirtualKeyCode,
    nativeVirtualKeyCode: key === "Enter" ? 36 : key === "Tab" ? 48 : key === "Escape" ? 53 : 49, ...(key === "Enter" ? { text: "\r" } : {}) });
  await page.call("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode, nativeVirtualKeyCode: key === "Enter" ? 36 : key === "Tab" ? 48 : key === "Escape" ? 53 : 49 });
}

async function click(selector) {
  if(selector!=='#sidebarToggle'&&await evaluate(`(()=>{const n=document.querySelector(${JSON.stringify(selector)});return !!n?.closest('#appSidebar')&&!document.getElementById('appShell').classList.contains('sidebar-open')&&document.getElementById('appSidebar').getBoundingClientRect().right<=0})()`))await click('#sidebarToggle');
  const point = await evaluate(`(async () => {
    const node = document.querySelector(${JSON.stringify(selector)});
    if (!node) throw new Error("Missing control " + ${JSON.stringify(selector)});
    for (let frame = 0; frame < 60; frame++) {
      const target = document.querySelector(${JSON.stringify(selector)});
      target.scrollIntoView({ block: "center", behavior: "instant" });
      await new Promise(resolve => requestAnimationFrame(resolve));
      const box = target.getBoundingClientRect();
      for(const fraction of [.5,.3,.7]) {
        const x = box.x + box.width * fraction;
        const y = box.y + box.height / 2;
        if (box.width && box.height && target.contains(document.elementFromPoint(x, y))) return { x, y };
      }
    }
    const target=document.querySelector(${JSON.stringify(selector)});const box=target.getBoundingClientRect();throw new Error("Control is not clickable: " + ${JSON.stringify(selector)} + JSON.stringify({box:box.toJSON(),at:document.elementFromPoint(box.x+box.width/2,box.y+box.height/2)?.outerHTML,shell:document.getElementById("appShell").className}));
  })()`);
  for (const type of ["mousePressed", "mouseReleased"])
    await page.call("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
}

 try {
  const base=`http://127.0.0.1:${browserPort}/json`;
  const v=await(await fetch(base+'/version')).json();browser=new Cdp(v.webSocketDebuggerUrl);await browser.ready;
  ({browserContextId}=await browser.call('Target.createBrowserContext'));
  ({targetId}=await browser.call('Target.createTarget',{url:'about:blank',browserContextId}));
  page=new Cdp((await(await fetch(base)).json()).find(t=>t.id===targetId).webSocketDebuggerUrl);await page.ready;
  await page.call('Page.enable');await page.call('Page.bringToFront');await page.call('Emulation.setFocusEmulationEnabled',{enabled:true});
  await page.call('Performance.enable');await page.call('Profiler.enable');
  await page.call('Emulation.setDeviceMetricsOverride',{width:1800,height:1000,deviceScaleFactor:1,mobile:false});
  await page.call('Page.addScriptToEvaluateOnNewDocument',{source:`{
   window.perfDocumentToken=crypto.randomUUID();window.smokeErrors=[];addEventListener('error',e=>smokeErrors.push(e.message));addEventListener('unhandledrejection',e=>smokeErrors.push(String(e.reason)));
   const f=fetch.bind(window);window.fetch=(input,init)=>String(input?.url||input).includes('/api/')?Promise.resolve(new Response('{}',{status:200})):f(input,init);
  }`});
  await page.call('Page.navigate',{url:appUrl});
  await waitFor('document.readyState==="complete" && typeof createFreshWorkspace==="function" && !document.body.inert');
  await evaluate('Promise.resolve(window.guruLocalBundleReady).then(()=>true)');
  await evaluate(`(()=>{
   rememberAccessUnlocked();setAccessState(true);bootstrapAppOnce();
   window.perfStats={};window.perfLong=[];window.perfEvents=[];
   new PerformanceObserver(list=>perfLong.push(...list.getEntries().map(e=>({start:e.startTime,duration:e.duration})))).observe({type:'longtask',buffered:false});
   window.perfReset=()=>{perfStats={};perfLong=[];perfEvents=[]};
   const names=['renderGate','renderGateNav','nowGuideRender','nowGuideScopeModel','nowGuideBuildAllBlocks','g8AnalysisV3','g8CompanyAnalysisV4','guruExportDiagnosticCloneV223','guruReadinessInspect','guruPrepareWorkspaceSave','guruWorkspaceIdbWriteV1','guruQueueWorkspaceSave','guruPersistStateFast','renderGate3Redesign','nowGuideMarkWorkspaceChanged','flashSaving','saveState'];
   for(const name of names){const original=window[name];if(typeof original!=='function')continue;window[name]=function(...args){const t=performance.now();try{return original.apply(this,args)}finally{const s=perfStats[name]||={n:0,ms:0};s.n++;s.ms+=performance.now()-t;}}}
   const starts=new WeakMap();for(const type of ['click','change','input']){
    window.addEventListener(type,e=>starts.set(e,performance.now()),true);
    window.addEventListener(type,e=>perfEvents.push({type,ms:performance.now()-(starts.get(e)||performance.now())}));
   }
   return true;
  })()`);
  const documentToken=await evaluate('perfDocumentToken');
  const metrics=async()=>Object.fromEntries((await page.call('Performance.getMetrics')).metrics.map(m=>[m.name,m.value]));
  if(phase!=='before') {
   output.forecastParity=await evaluate(`(()=>{
    const saved=state,project=activeProjectId,checks=[];
    try{for(const mode of ['missing','assumption','invalid','fact']){
     const meta={id:'perf-parity-'+mode,name:'Parity'};activeProjectId=meta.id;state=createFreshWorkspace(meta);
     state.project.catalogItemsV189=[{id:'parity-product',name:'Parity'}];state.project.gate0ScopeUiV194={selectedProductId:'parity-product',selectedCategoryId:'__uncategorized__'};
     state.gate5=gate5BlankState();const root=ensureGate8Workspace();root.product_id='parity-product';root.resultMetric='leads';
     Object.assign(g8CompactStateV3(guruV194SelectedProduct(state),null,root),{periodStart:mode==='fact'?'2026-11-01':'2050-01-01',periodEnd:mode==='fact'?'2026-11-07':'2050-01-07'});
     const params=state.gate4Production.forecastAssumptionsByProduct||={};params['parity-product']=mode==='missing'?{}:{budget:mode==='invalid'?'-3':'10000',cpc:'10',siteConversion:'10'};
     if(mode==='fact'){
      const evaluation={tool:'yandex_search',accountId:'parity',currency:'RUB',timeZone:'Europe/Moscow',conversionDefinition:'Заявки',conversionKind:'lead',salesDefinition:'paid_sales',confirmed:true};
      state.gate5.campaignRegistry=[{id:'parity-campaign',product_id:'parity-product',name:'Parity',cabinetId:'123',evaluation}];
      state.gate5.periodSnapshots=[{id:'parity-fact',campaignId:'parity-campaign',periodStart:'2026-11-01',periodEnd:'2026-11-07',reportType:'perf',spend:100,clicks:10,conversions:2,evaluation}];
     }
     nowGuideMarkWorkspaceChanged();
     const result=nowGuidePlainRead(()=>{const fast=g8ProductStatusV4();const full=g8AnalysisV3();const again=g8ProductStatusV4();const select=a=>({value:a.value,state:g8CalculationStateV3(a),errors:a.calculation.errors,missing:a.calculation.missing,used:a.calculation.used});return {same:JSON.stringify(select(fast))===JSON.stringify(select(full))&&JSON.stringify(select(again))===JSON.stringify(select(full)),mode,status:g8CalculationStateV3(full).systemStatus}});
     checks.push(result);
    }}finally{state=saved;activeProjectId=project;nowGuideMarkWorkspaceChanged()}
    return checks;
   })()`);
   assert(output.forecastParity.every(r=>r.same),JSON.stringify(output.forecastParity));
   assert.deepEqual(output.forecastParity.map(r=>r.status),['not_started','in_progress','problem','ready']);
  }
  const reportCase=async(count,padding)=>{
   await evaluate(`(async()=>{
    const meta={id:'perf-${count}-${padding}',name:'Синтетика ${count}',createdAt:'2026-11-20T00:00:00Z',lifecycleStatus:'active'};
    projects=[meta];activeProjectId=meta.id;state=createFreshWorkspace(meta);
    state.project.catalogItemsV189=Array.from({length:${count}},(_,i)=>({id:'perf-p'+i,name:'Продукт '+i,continuum:i%2?'pure_service':'pure_product'}));
    state.project.gate0ScopeUiV194={selectedProductId:'perf-p0',selectedCategoryId:'__uncategorized__'};
    state.padding='x'.repeat(${padding});state.perfManual='сохранить';
    state.gate7Journal={tasks:[{id:'perf-task',task:'Связь Gate 0 → 8',product_id:'perf-p0',status:'not_started',sectionId:'new'}],ui:{}};
    saveProjects();els.launcher.hidden=true;els.appShell.hidden=false;activeView='project';renderProject();renderGateNav();
    await guruFlushUiPreferenceSave({cloud:false,synchronous:true});await guruPersistStateFast({durable:true,cloud:false});return true;
   })()`);
   await page.call('HeapProfiler.collectGarbage');const memoryBefore=await metrics();
   const row={products:count,padding,samples:[],memoryBefore};
   const op=async(name,action,condition='true')=>{
    await evaluate('perfReset();true');const wall=performance.now();await action();await waitFor(condition,60000);
    await evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');
    const data=await evaluate('({stats:perfStats,long:perfLong,events:perfEvents,gate:activeGateId,view:activeView,manual:state.perfManual})');
    row.samples.push({name,displayMs:performance.now()-wall,...data});
   };
   const gates=await evaluate("Array.from(els.gateNav.querySelectorAll('.gate-btn[data-gate-id]'), button=>button.dataset.gateId)");
   assert.deepEqual(gates,['gate-0','gate-1','gate-2','gate-4','gate-5','gate-3','gate-7']);
   const rounds=quick?1:3;
   if(count===65&&(!quick||process.env.GURU_PERF_TRACE==='1'))await page.call('Profiler.start');
   for(let run=0;run<rounds;run++)for(const gate of gates){
    await op('Gate',()=>click(`[data-gate-id="${gate}"]`),`activeGateId==='${gate}'&&guruRenderedGateId==='${gate}'`);
    if(run===0)process.stdout.write(`${phase} ${count}/${padding} ${gate} ${Math.round(row.samples.at(-1).displayMs)}ms\n`);
   }
   if(count===65&&!quick&&process.env.GURU_PERF_TRACE!=='1'){const {profile}=await page.call('Profiler.stop');writeFileSync(`/private/tmp/guru-perf-${phase}.cpuprofile`,JSON.stringify(profile));}
   if(gateResponse){
    // Revisit the same screens to measure the native DOM cache separately.
    for(const gate of gates)await op('Gate revisit',()=>click(`[data-gate-id="${gate}"]`),`guruRenderedGateId==='${gate}'`);
    for(const gate of gates.filter(id=>id!=='gate-3')){
     await evaluate(`guruNavigateToGate('${gate}');true`);
     await waitFor(`guruRenderedGateId==='${gate}'`);
     for(const scope of ['company','product']){
      const selector=`[data-gate0-section-toggle="${scope}"]`;
      const items=await evaluate(`guruGateScopeItemsV526(document.querySelector('${selector}')?.closest('[data-gate0-section-heading]')).length`);
      if(phase==='before'&&items===0){console.log(`before ${gate} ${scope} has no owned blocks`);continue}
      assert(items>0,`${gate} ${scope} scope has no owned blocks`);
      const expanded=await evaluate(`document.querySelector('${selector}').getAttribute('aria-expanded')==='true'`);
      for(const open of [!expanded,expanded]){
       await op(open?'Scope expand':'Scope collapse',()=>click(selector),
        `document.querySelector('${selector}')?.getAttribute('aria-expanded')==='${open}' &&
          document.querySelector('${selector}')?.closest('[data-gate0-section-heading]').nextElementSibling?.classList.contains('gate0-section-content-hidden')===${!open}`);
       const sample=row.samples.at(-1);
       if(phase!=='before'&&!open&&gate==='gate-1')
        assert.equal(sample.stats.renderGate?.n||0,0,'Collapsing Gate 1 must retain the mounted DOM');
       console.log(`${phase} ${gate} ${scope} ${open?'open':'close'} ${Math.round(sample.displayMs)}ms`);
      }
     }
    }
    const preserved=await evaluate(`(async()=>{
     await guruFlushUiPreferenceSave({cloud:false,synchronous:true});
     await guruPersistStateFast({durable:true,cloud:false});
     await openProject(activeProjectId);
     return {products:state.project.catalogItemsV189.length,padding:state.padding.length,
      task:state.gate7Journal.tasks.some(t=>t.id==='perf-task'&&t.product_id==='perf-p0'),manual:state.perfManual};
    })()`);
    assert.deepEqual(preserved,{products:count,padding,task:true,manual:'сохранить'});
    assert.deepEqual(await evaluate('smokeErrors'),[]);
    row.summaries=Object.fromEntries([...new Set(row.samples.map(sample=>sample.name))].map(name=>{
     const values=row.samples.filter(sample=>sample.name===name).map(sample=>sample.displayMs).sort((a,b)=>a-b);
     return [name,{median:values[Math.floor(values.length/2)],max:values.at(-1)}];
    }));
    output.cases.push(row);
    console.log(JSON.stringify({phase,products:count,padding,summary:row.summaries}));
    return;
   }
   await evaluate('guruNavigateToGate("gate-3");true');await waitFor('guruRenderedGateId==="gate-3" && document.querySelector("[data-gsf-context]")');
   for(let i=0;i<(quick?2:6);i++)await op('Product',()=>evaluate(`(()=>{const s=document.querySelector('[data-gsf-context]');s.value='perf-p${i%2}';s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`));
   for(let i=0;i<(quick?2:6);i++)await op('Scope',()=>click(`[data-now-scope="${i%2?'company':'product'}"]`));
   for(let i=0;i<(quick?1:3);i++)await op('Navigator',()=>evaluate('nowGuideRender();true'));
   for(const gate of ['passport',...gates]){
    await evaluate(gate==='passport'?'guruNavigateToProject();true':`guruNavigateToGate('${gate}');true`);
    await waitFor(gate==='passport'?'activeView==="project"':`guruRenderedGateId==='${gate}'`);
    const selector=await evaluate(`(()=>{const root=els.contentArea;const n=[...root.querySelectorAll('details>summary,.gate0-section-heading-toggle,[data-gate1-toggle-section],.g8-forecast-toggle')].find(n=>n.getBoundingClientRect().height>0);if(!n)return null;n.dataset.perfDisclosure='target';return '[data-perf-disclosure=target]'})()`);
    if(!selector && gate==='gate-3'){assert(await evaluate('!!document.querySelector("[data-gsf-context]")'));continue;}
    if(!selector)throw Error('No disclosure '+gate);
    for(let i=0;i<(quick?2:6);i++)await op(i%2?'Collapse':'Expand',()=>click(selector));
   }
   // Last of several native transitions must win; source data and context remain.
   await op('Rapid',()=>evaluate(`(()=>{for(const id of ['gate-0','gate-2','gate-4','gate-1','gate-3'])guruNavigateToGate(id);return true})()`),'guruRenderedGateId==="gate-3" && activeGateId==="gate-3"');
   for(let i=0;i<(quick?1:3);i++)await op('Save',()=>evaluate(`(async()=>{state.perfManual='сохранить-${i}';await guruFlushUiPreferenceSave({cloud:false,synchronous:true});const ok=await guruPersistStateFast({durable:true,cloud:false});if(ok!==true)throw Error('Save rejected');return true})()`));
   if(count===65&&process.env.GURU_PERF_TRACE==='1'){const {profile}=await page.call('Profiler.stop');writeFileSync(`/private/tmp/guru-perf-${phase}.cpuprofile`,JSON.stringify(profile));}
   const preserved=await evaluate(`(async()=>{const id=activeProjectId;await openProject(id);return {padding:state.padding.length,manual:state.perfManual,task:state.gate7Journal.tasks.some(t=>t.id==='perf-task'&&t.product_id==='perf-p0'),products:state.project.catalogItemsV189.length}})()`);
   assert.equal(preserved.padding,padding);assert.equal(preserved.products,count);assert.equal(preserved.task,true);assert.match(preserved.manual,/сохранить-/);
   await page.call('HeapProfiler.collectGarbage');row.memoryAfter=await metrics();
   // Compare the same warm view after repeated product replacements.
   await evaluate('guruNavigateToGate("gate-3");true');await waitFor('guruRenderedGateId==="gate-3" && document.querySelector("[data-gsf-context]")');
   const productCount=await evaluate('document.querySelector("[data-gsf-context]").options.length');
   assert.equal(productCount,count+1);
   const warmCycle=async()=>{for(let j=0;j<(quick?2:6);j++)await evaluate(`(()=>{const s=document.querySelector('[data-gsf-context]');s.value='perf-p${j%2}';s.dispatchEvent(new Event('change',{bubbles:true}));return true})()`);await evaluate('guruFlushUiPreferenceSave({cloud:false,synchronous:true})');await waitFor('!guruUserEditDispatchActive && !nowGuideGate12RefreshTimer && !nowGuideGate12RefreshIdle && !guruUiPreferencePending && !guruUiPreferenceInFlight.size && !guruWorkspaceSaveJobs.size');await evaluate('new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))');await page.call('HeapProfiler.collectGarbage');return metrics()};
   const warm=await warmCycle(),repeat=await warmCycle();
   assert.deepEqual(await evaluate('Array.from(document.querySelector("[data-gsf-context]").options, o=>o.value)'),['',...Array.from({length:count},(_,i)=>'perf-p'+i)]);
   row.warmRepeat={listenerDelta:repeat.JSEventListeners-warm.JSEventListeners,nodeDelta:repeat.Nodes-warm.Nodes,heapDelta:repeat.JSHeapUsedSize-warm.JSHeapUsedSize};
   assert(row.warmRepeat.listenerDelta<=0,JSON.stringify(row.warmRepeat));
   assert(row.warmRepeat.nodeDelta<=30,JSON.stringify(row.warmRepeat));
   row.keyboard=[];
   for(const gate of ['passport',...gates]){
    await evaluate(gate==='passport'?'guruNavigateToProject();true':`guruNavigateToGate('${gate}');true`);
    await waitFor(gate==='passport'?'activeView==="project"':`guruRenderedGateId==='${gate}'`);
    if(gate==='gate-3'){await evaluate('document.querySelector("[data-gsf-context]").focus()');await press('Tab');assert(await evaluate('!!document.activeElement?.closest("[data-gsf-workspace]")'));row.keyboard.push(gate);continue;}
    const initial=await evaluate(`(()=>{const n=[...els.contentArea.querySelectorAll('details>summary')].find(n=>n.getBoundingClientRect().height>0);if(!n)throw Error('Missing keyboard disclosure');n.dataset.perfKeyboard='target';n.scrollIntoView({block:'center'});n.focus();return n.parentElement.open})()`);
    await press('Enter');await waitFor(`document.querySelector('[data-perf-keyboard=target]').parentElement.open===${!initial}`);
    await press(' ');await waitFor(`document.querySelector('[data-perf-keyboard=target]').parentElement.open===${initial}`);row.keyboard.push(gate);
   }
   await waitFor('document.querySelector("[data-debug-export-gate]")?.dataset.gateId===activeGateId');
   await evaluate(`(()=>{window.perfOriginalExport=guruExportGateContentV120;window.perfOriginalNavigate=guruNavigateToGate;window.perfExportCalls=[];window.perfExportNavigation=0;guruExportGateContentV120=id=>perfExportCalls.push(id);guruNavigateToGate=function(...args){perfExportNavigation++;return perfOriginalNavigate.apply(this,args)};return true})()`);
   try{const gate=await evaluate('activeGateId');await click('[data-debug-export-gate]');assert.deepEqual(await evaluate('perfExportCalls'),[gate]);assert.equal(await evaluate('perfExportNavigation'),0);}
   finally{await evaluate('guruExportGateContentV120=perfOriginalExport;guruNavigateToGate=perfOriginalNavigate;true')}
   await page.call('HeapProfiler.collectGarbage');row.postVerificationMetrics=await metrics();row.errors=await evaluate('smokeErrors');assert.deepEqual(row.errors,[]);
   row.summaries=Object.fromEntries([...new Set(row.samples.map(s=>s.name))].map(name=>{const samples=row.samples.filter(s=>s.name===name);const values=samples.map(s=>s.displayMs).sort((a,b)=>a-b);return [name,{n:values.length,median:values[Math.floor(values.length/2)],p95:values.length>=20?values[Math.ceil(values.length*.95)-1]:null,max:values.at(-1),longTasks:samples.flatMap(s=>s.long).length,renderCount:samples.reduce((n,s)=>n+(s.stats.renderGate?.n||0),0),saveCount:samples.reduce((n,s)=>n+(s.stats.guruPersistStateFast?.n||0),0)}]}));
   output.cases.push(row);console.log(JSON.stringify({phase,products:count,padding,summary:row.summaries,heapDelta:row.memoryAfter.JSHeapUsedSize-memoryBefore.JSHeapUsedSize,listenerDelta:row.memoryAfter.JSEventListeners-memoryBefore.JSEventListeners}));
  };
  for(const [count,pad] of (quick?[[65,0],[2,39000000]]:[[2,0],[65,0],[2,39000000]]).filter(([n])=>!process.env.GURU_PERF_CASES||String(n)===process.env.GURU_PERF_CASES))await reportCase(count,pad);
  assert.equal(await evaluate('perfDocumentToken'),documentToken,'unexpected document reload');
  assert.equal(await evaluate('guruReloadAfterSave.requiresConfirmedCommit'),true);
  output.build=await evaluate('GURU_BUILD_INFO.version');
  if(process.env.GURU_PERF_OUTPUT)writeFileSync(process.env.GURU_PERF_OUTPUT,JSON.stringify(output,null,2));
  console.log('PASS browser Performance API, CDP CPU profile, native Gate/scope/product/disclosures, rapid navigation and durable preservation');
  if(new URL(appUrl).port==='3000')console.log('PASS working browser '+output.build);
 }finally{page?.close();if(browserContextId)await browser?.call('Target.disposeBrowserContext',{browserContextId}).catch(()=>{});browser?.close();}
}
