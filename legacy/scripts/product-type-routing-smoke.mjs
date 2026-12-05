import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

const source = readFileSync(process.env.GURU_PRODUCT_TYPE_SOURCE || new URL('../app.js', import.meta.url), 'utf8');
function fn(name, optional = false) {
  const start = source.indexOf(`function ${name}(`);
  if (optional && start < 0) return '';
  const end = source.indexOf('\n}', start) + 2;
  assert(start >= 0 && end > start, name);
  return source.slice(start, end);
}
function between(first, last) {
  const start = source.indexOf(first), end = source.indexOf(last, start + first.length);
  assert(start >= 0 && end > start, first);
  return source.slice(start, end);
}
const product = { id: 'product-a', name: 'Куртка «Портрет в саду»', continuum: 'pure_product',
  source: { kind: 'gate1', cardId: 'card-23', rowId: 'legacy-service' } };
const other = { id: 'product-b', name: product.name, continuum: 'pure_service' };
const service = { id: 'card-23', title: 'СТРАНИЦА УСЛУГИ', status: 'ready', pageRows: [
  { id: 'legacy-service', catalogItemIdV189: product.id, contextFields: { serviceHero: 'Сохранённый текст', photos: ['saved-photo'] } },
] };
const goods = { id: 'card-24', title: 'КАРТОЧКА ТОВАРА', status: 'ready', pageRows: [
  { id: 'current-product', catalogItemIdV189: product.id, h1: 'Сохранённый H1', contextFields: { productPrice: '5000' } },
] };
const unrelated = { id: 'other-card', title: 'Независимый блок' };
const gate = { id: 'gate-1', cards: [service, goods, unrelated] };
const state = { project: { id: 'type-routing-test', catalogItemsV189: [product, other],
  gate0ScopeUiV194: { selectedProductId: product.id, selectedCategoryId: 'category-a' },
  directionPlacement: { [product.name]: 'service' } }, gates: [gate],
  gate4Rsya: { preserved: 'РСЯ' }, gate4: { smm: 'SMM' } };
let relocated = false;
let click;
let destination;
const context = vm.createContext({ state, activeProjectId: state.project.id,
  gate1AuditNavigationTargetV235: null,
  normalizeGateTitle: value => String(value || '').trim().toLowerCase().replace(/ё/g, 'е').replace(/\s+/g, ' '),
  guruV185Text: value => String(value ?? '').trim(),
  guruV194SelectedProduct: workspace => workspace.project.catalogItemsV189.find(item =>
    item.id === workspace.project.gate0ScopeUiV194.selectedProductId),
  guruV194Product: (id, workspace = state) => workspace.project.catalogItemsV189.find(item => item.id === id),
  guruV189CatalogItemById: (id, workspace) => workspace.project.catalogItemsV189.find(item => item.id === id),
  megaPlatformProductCategoryIds: () => ['category-a'],
  guruV194Ui: () => state.project.gate0ScopeUiV194,
  getGate1Sections: () => [{ key: relocated ? 'site_audit' : '__g1_product_pages', bare: !relocated,
    allInnerCards: [...gate.cards], filteredInnerCards: [...gate.cards] }],
  document: { addEventListener(_type, callback) { click = callback; } },
  openAuditPageCard: (cardId, navigation) => { destination = { cardId, ...navigation }; },
  openPlatformProductSource: () => { destination = { platform: true }; },
});
vm.runInContext(between('const GATE1_LANDING_PRODUCT_CONTINUUMS_V234 =', 'let gate1LandingTogglePendingV234 =') + '\n' +
  ['gate1LandingCardKindV234', 'gate1LandingCardsV234', 'gate1LandingPreferredKindV235', 'gate1LandingCardRelevantV235',
    'gate1LandingAuditCardV235', 'gate1LandingNavigationCardV235', 'g3ProductJourneyPageSource', 'g1pcCardKind']
    .map(name => fn(name, true)).join('\n') + '\n' +
  between('const __gate1LandingPrevGetSectionsV235 = getGate1Sections;', 'function gate1EnsureLandingContinuumLogV234('), context);
vm.runInContext(between('document.addEventListener("click", (event) => {\n  const sourceButton = event.target.closest("[data-guru-product-source-id]");',
  'function openPlatformProductSource('), context);
const visible = () => context.getGate1Sections(gate, gate.cards)[0].allInnerCards.map(card => card.id);
function auditClick() {
  const button = { dataset: { megaPlatformSourceProductAudit: product.id } };
  click({ target: { closest: selector => selector.includes('data-guru-product-source-id') ? null : button },
    preventDefault() {}, stopPropagation() {} });
  return destination;
}
if (process.env.GURU_PRODUCT_TYPE_REPRO_ONLY === '1') {
  const nav = auditClick();
  context.gate1AuditNavigationTargetV235 = { productId: product.id, cardId: 'card-23' };
  const saved = service.pageRows;
  service.pageRows = [];
  const shown = visible();
  service.pageRows = saved;
  console.log(JSON.stringify({ continuum: product.continuum, originalSource: product.source.cardId,
    auditDestination: nav.cardId, emptyServiceCardStillVisible: shown.includes('card-23') }, null, 2));
  assert.equal(nav.cardId, 'card-23');
  assert(shown.includes('card-23'));
  console.log('REPRODUCED: legacy creation source overrides pure_product; a stale audit target exposes even an empty service card');
  process.exit(0);
}

const initial = JSON.stringify(state);
assert.equal(auditClick().cardId, 'card-24', 'creation source overrode current type');
assert.equal(context.g3ProductJourneyPageSource(product).card.id, 'card-24');
assert.deepEqual(Array.from(visible()), ['card-24', 'other-card']);
const mappings = { pure_product: 'product', product_with_service: 'product', hybrid: 'service',
  service_with_product: 'service', pure_service: 'service' };
for (const [continuum, kind] of Object.entries(mappings)) {
  product.continuum = continuum;
  context.gate1AuditNavigationTargetV235 = null;
  assert.equal(context.gate1LandingPreferredKindV235(product), kind);
  assert.equal(auditClick().cardId, kind === 'product' ? goods.id : service.id);
  const sections = context.getGate1Sections(gate, gate.cards);
  assert.equal(sections[0].allInnerCards.some(card => card.id === goods.id), kind === 'product');
  assert.equal(sections[0].filteredInnerCards.some(card => card.id === service.id), kind === 'service');
}
product.continuum = 'pure_product';
// IDs carry the semantic identity; display labels and section regrouping do not.
service.title = 'СТРАНИЦА УСЛУГИ · Продукт/Услуга';
goods.title = 'КАРТОЧКА ТОВАРА · Продукт/Услуга';
assert.equal(context.gate1LandingCardKindV234(service), 'service');
assert.equal(context.g1pcCardKind(service), 'service');
relocated = true;
assert.deepEqual(Array.from(visible()), ['card-24', 'other-card']);
relocated = false;
service.title = 'СТРАНИЦА УСЛУГИ'; goods.title = 'КАРТОЧКА ТОВАРА';

// The normal audit button always opens the current type. A deliberate source
// link may still open real saved legacy content, without moving or deleting it.
context.gate1AuditNavigationTargetV235 = { productId: product.id, cardId: service.id,
  projectId: state.project.id, continuum: product.continuum };
assert(visible().includes(service.id));
assert.equal(context.gate1LandingCardRelevantV235(service, product), false,
  'legacy navigation must not change canonical readiness');
const oldRows = service.pageRows;
service.pageRows = [{ id: 'unbound', contextFields: { preserved: true } }];
assert(!visible().includes(service.id), 'empty/unbound legacy page bypassed type filtering');
assert.equal(context.gate1LandingNavigationCardV235(service, product, gate), goods);
service.pageRows = oldRows;
assert.equal(context.gate1LandingNavigationCardV235(service, product, gate), service,
  'explicit access to saved legacy content was lost');
context.gate1AuditNavigationTargetV235.projectId = 'another-project';
assert(!visible().includes(service.id));
context.gate1AuditNavigationTargetV235.projectId = state.project.id;
context.gate1AuditNavigationTargetV235.continuum = 'pure_service';
assert(!visible().includes(service.id), 'old continuum bypassed the new type');
context.gate1AuditNavigationTargetV235 = null;
// Canonical readiness and the guide must ignore the nonpreferred page even
// when a deliberate archive link temporarily reveals it in the editor.
const evaluated = [];
Object.assign(context, {
  nowGuideGate12Read: callback => ({ status: callback(state) }),
  getGate1CardMode: () => 'page_structure', gate1CompanyAuditGroupV299: () => 'structure',
  projectComparisonStatus: () => ({ total: 0 }),
  GOAT_PRODUCT_COUNTED_SECTIONS_V553: ['hero'], GOAT_PRODUCT_COUNTED_SECTION_TITLES_V553: ['Герой товара'],
  goatProductSectionExcludedV553: () => false, goatProductCardStatusV514: () => 'in_progress',
  pv140EnsureProductMaps: () => [{ product_id: product.id }],
  pv140ProductMapStatus: () => ({ status: 'ready' }),
  gate1LandingCardKindV234: context.gate1LandingCardKindV234,
  recalculateStatusForCard: card => { evaluated.push(card.id); },
  ensureUnitV130: () => ({ items: [{ product_id: product.id }] }), uv130ItemStatus: () => 'ready',
  ensureProjectComparisonProduct: () => ({}), projectComparisonProductStatus: () => ({ status: 'ready' }),
  gate1WebmasterProductV295: () => ({ landingIndexed: 'yes' }),
});
const guideSource = readFileSync(new URL('../now-guide.js', import.meta.url), 'utf8');
const guideStart = guideSource.indexOf('function nowGuideGate1Items(');
vm.runInContext(guideSource.slice(guideStart, guideSource.indexOf('\n}', guideStart) + 2) + '\n' +
  fn('guruV194ProductGateStatusesV1') + '\n' + fn('guruV194ProductGateStatusV1'), context);
product.continuum = 'pure_service';
assert.equal(context.guruV194ProductGateStatusV1(product, 'gate-1', state), 'ready');
assert.deepEqual(evaluated, ['card-23'], 'readiness evaluated the hidden product card');
let items = context.nowGuideGate1Items(gate);
assert(items.some(item => item.id === 'card-23'));
assert(!items.some(item => item.id.startsWith('card-24')), 'service guide counted product sections');
product.continuum = 'pure_product';
context.gate1AuditNavigationTargetV235 = { productId: product.id, cardId: service.id,
  projectId: state.project.id, continuum: product.continuum };
assert(visible().includes(service.id));
items = context.nowGuideGate1Items(gate);
assert(items.some(item => item.id === 'card-24:hero'));
assert(!items.some(item => item.id === 'card-23'), 'archive navigation changed the canonical guide');
context.gate1AuditNavigationTargetV235 = null;
state.project.gate0ScopeUiV194.selectedProductId = other.id;
assert.deepEqual(Array.from(visible()), ['card-23', 'other-card'], 'another product with the same name used the wrong type');
state.project.gate0ScopeUiV194.selectedProductId = product.id;
product.continuum = '';
assert(visible().includes(service.id) && visible().includes(goods.id), 'unclassified products lost existing content');
assert.equal(auditClick().cardId, service.id, 'unclassified product lost its explicit source');
const savedSource = product.source;
delete product.source;
assert.equal(auditClick().cardId, goods.id, 'unclassified product lost its legacy product-page fallback');
product.source = savedSource;
product.continuum = 'pure_product';
assert.equal(JSON.stringify(state), initial, 'routing modified stored pages or product data');
// Exercise the actual type writer as well as routing: the native Platform
// select used to call a missing function and leave the catalog unchanged.
Object.assign(context, {
  GURU_PRODUCT_CONTINUUMS_V187: Object.keys(mappings).map(key => [key, key]),
  guruV194ProductReadinessSnapshotsV1: new WeakMap(),
});
vm.runInContext(fn('guruV192SetProductContinuum'), context);
const beforeInvalid = JSON.stringify(state);
assert.equal(context.guruV192SetProductContinuum(product, 'invalid-type'), false);
assert.equal(JSON.stringify(state), beforeInvalid);
assert.equal(context.guruV192SetProductContinuum(product, 'pure_service'), true);
assert.equal(product.continuum, 'pure_service');
assert.equal(service.pageRows[0].catalogContinuumV189, 'pure_service');
assert.equal(other.continuum, 'pure_service');
// An outdated source index must never change another product's row.
const savedRows = service.pageRows;
service.pageRows = [{ id: product.source.rowId, catalogItemIdV189: other.id, catalogContinuumV189: 'hybrid' }];
assert.equal(context.guruV192SetProductContinuum(product, 'pure_product'), true);
assert.equal(service.pageRows[0].catalogContinuumV189, 'hybrid');
service.pageRows = savedRows;
delete service.pageRows[0].catalogContinuumV189;
assert.equal(JSON.stringify(state), initial, 'type writer modified unrelated saved content');
console.log('PASS: all five product types, stable IDs, audit routing, legacy source access, section regrouping, readiness and complete data preservation');
