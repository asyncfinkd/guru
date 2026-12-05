import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

// Run the real renderers and delegated edit/approval handlers without opening
// a user's browser, loading a project, or reaching storage or network APIs.
const source = readFileSync(new URL('../app.js', import.meta.url), 'utf8');
function declaration(name) {
  const start = source.indexOf(`function ${name}(`);
  assert(start >= 0, `${name} missing`);
  const end = source.indexOf('\nfunction ', start + 1);
  assert(end > start, `${name} end missing`);
  return source.slice(start, end);
}
const start = source.indexOf('function guruProductDescriptionRecordV1(');
const end = source.indexOf('\nfunction guruV194UspParts(', start);
assert(start >= 0 && end > start);
const callbacks = new Map();
const timers = new Map();
const fields = [];
let timerId = 0;
let saves = 0;
const escape = value => String(value ?? '').replace(/[&<>"']/g,
  char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char]);
const projectId = 'platform-description-isolated';
const products = [
  { id: 'product-a', name: 'Шапка «Коза»' },
  { id: 'product-b', name: 'Термос' },
  { id: 'product-new', name: 'Новый товар' },
];
function record(id, productId, value, extra = {}) {
  return { id, project_id: projectId, category_id: '', product_id: productId,
    scope: 'product', field: 'product_description', value,
    confirmation_status: 'confirmed', source: { type: 'manual', label: 'Сохранено' },
    created_at: '2026-11-01T00:00:00.000Z', updated_at: '2026-11-01T00:00:00.000Z', ...extra };
}
const state = { project: { id: projectId, catalogItemsV189: products,
  gate0ScopedValuesV194: [
    record('description-a', 'product-a', 'Прежнее утверждённое описание 🐐',
      { draft: 'Существующий черновик <товара>\nБез потери строк & символов', legacy: 'Сохранить' }),
    record('description-b', 'product-b', 'Утверждённое описание термоса'),
    record('archive-a', 'product-a', 'Историческое описание', { archived_at: '2026-11-02' }),
  ],
}, gate4Rsya: { preserved: 'РСЯ' }, gate4: { smm: 'SMM' } };
const document = {
  activeElement: null,
  addEventListener(type, callback) { callbacks.set(type, callback); },
  querySelectorAll(selector) {
    if (selector.includes('data-guru-strategic-foundation')) return [];
    return fields.filter(field => selector.includes(`[${field.attribute}="${field.productId}"]`));
  },
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; },
};
const context = vm.createContext({
  state, document, activeProjectId: projectId, Date, Map, Set, Proxy, Reflect,
  window: { confirm: () => true }, CSS: { escape: value => value },
  STATUS_LABELS: { ready: 'Готово', in_progress: 'В работе', not_started: 'Не начато' },
  GURU_GATE0_SCOPE_FIELDS_V194: [['product_description']],
  GURU_GATE0_COMPANY_SCOPE_FIELDS_V347: [],
  GURU_GATE0_SCOPES_V194: [['product'], ['category'], ['project']],
  GURU_GATE0_CONFIRMATION_V194: [['draft'], ['confirmed']],
  guruV185Text: value => String(value ?? '').trim(),
  guruV194ProjectId: workspace => workspace.project.id,
  guruV194Products: workspace => workspace.project.catalogItemsV189,
  guruV194Product: (id, workspace = state) => workspace.project.catalogItemsV189.find(row => row.id === id),
  guruV194Resolve: () => ({ records: [] }),
  guruV247KeywordFoundationRecord: () => null,
  guruV247KeywordText: value => String(value ?? '').trim(),
  megaPlatformProductCategoryId: () => 'category-a',
  guruGateLabel: () => 'Gate 0',
  makeId: () => `new-description-${state.project.gate0ScopedValuesV194.length}`,
  escapeHtml: escape, escapeAttr: escape,
  flashSaving() { saves++; },
  guruInvalidateGateViewCache() {},
  guruProductHeroSyncVisibleV1() {},
  guruRenderReadCacheV470: null, guruCreateRenderReadCacheV470: () => ({}),
  guruAutosizeVisible() {},
  setTimeout(callback) { const id = ++timerId; timers.set(id, callback); return id; },
  clearTimeout(id) { timers.delete(id); },
  guruV194RefreshFieldHtml(_key, product) {
    const field = fields.find(row => row.attribute === 'data-product-description-id' && row.productId === product.id);
    if (field) field.input.value = context.guruProductDescriptionViewV1(product, state).draft;
  },
  guruStrategicFoundationRefreshV245(id) { context.guruProductDescriptionSyncVisibleV1(id, { strategic: false }); },
  guruCategoryDescriptionV1: () => 'Описание категории',
  guruCategoryDescriptionMeterV1: () => '',
  megaPlatformCommercialSource: () => '',
  megaPlatformIntentCellV1: () => '',
  megaPlatformContinuumSelect: () => '',
  megaPlatformUrlInput: () => '',
  megaPlatformManualProductCategorySelect: () => '<select data-existing-category-control></select>',
});
vm.runInContext(declaration('guruV194Records') + '\n' + source.slice(start, end) + '\n' +
  declaration('megaPlatformCommercialRow'), context);
const hash = value => createHash('sha256').update(JSON.stringify(value)).digest('hex');
const raw = id => state.project.gate0ScopedValuesV194.find(row => row.id === id);
const approved = id => context.guruProductDescriptionApprovedV1(id, state);
const draft = id => context.guruProductDescriptionViewV1(products.find(row => row.id === id), state).draft;
const flush = () => { const pending = [...timers.values()]; timers.clear(); pending.forEach(callback => callback()); };

function editor(productId, inline = false) {
  const attribute = inline ? 'data-mega-platform-product-description-id' : 'data-product-description-id';
  const classes = new Set();
  const field = {
    productId, attribute,
    dataset: inline ? { megaPlatformProductDescriptionId: productId } : { productDescriptionId: productId },
    meter: { textContent: '' }, pill: { className: '', textContent: '' },
    note: { textContent: '' }, approve: { disabled: false, textContent: '' },
    querySelector(selector) {
      if (selector === '[data-product-description-draft]') return this.input;
      if (selector === '[data-product-description-meter]') return this.meter;
      if (inline) return null;
      return ({ '.status-pill': this.pill, '[data-product-description-note]': this.note,
        '[data-product-description-approve]': this.approve })[selector] || null;
    },
  };
  field.input = { value: draft(productId), classList: {
    toggle(name, enabled) { if (enabled) classes.add(name); else classes.delete(name); },
  }, closest(selector) {
    if (selector === '[data-product-description-draft]') return this;
    if (selector === '.gate0-product-description-editor-v1' || selector.includes(attribute)) return field;
    return null;
  } };
  fields.push(field);
  return field;
}
function input(field, value) {
  document.activeElement = field.input;
  field.input.value = value;
  callbacks.get('input')({ target: field.input });
}
function click(field, action = 'approve') {
  document.activeElement = null;
  const button = { closest: () => field,
    hasAttribute: attribute => attribute === `data-product-description-${action}` };
  callbacks.get('click')({ target: { closest: () => button }, preventDefault() {} });
}

// Reads show existing drafts and approved text without creating records or
// changing a saved description, its history, another product, or campaign data.
const beforeRead = hash(state);
for (const product of products) {
  const html = context.guruProductDescriptionInlineHtmlV1(product.id, product.name);
  assert(html.includes(`data-mega-platform-product-description-id="${product.id}"`));
  assert(!html.includes('data-product-description-id='), 'source links must keep targeting the original editor');
}
assert(context.guruProductDescriptionInlineHtmlV1('product-a', products[0].name).includes(escape(draft('product-a'))));
assert(context.guruProductDescriptionInlineHtmlV1('product-b', products[1].name).includes(approved('product-b')));
assert.equal(hash(state), beforeRead, 'render changed stored data');
const commercial = context.megaPlatformCommercialRow('platform', { name: products[0].name,
  entityId: 'product-a', urlGroup: 'products', urlId: 'product-a' }, 'product', 1, 'category-a');
assert(commercial.indexOf('data-mega-platform-rename-product') < commercial.indexOf('data-product-description-draft'));
assert(commercial.includes('<span>Товар</span><span>Описание</span>'));
assert.equal((commercial.match(/<textarea\b/g) || []).length, 1);
assert(!context.megaPlatformCommercialRow('platform', { name: 'Категория', entityId: 'category-a' }, 'category')
  .includes('data-mega-platform-product-description-id'));

const sourceA = editor('product-a');
const inlineA = editor('product-a', true);
const inlineOtherCategoryA = editor('product-a', true);
const sourceB = editor('product-b');
const inlineB = editor('product-b', true);
const approvedBefore = approved('product-a');
const archivedBefore = hash(raw('archive-a'));
const productBBefore = hash(raw('description-b'));
const edited = 'Новый общий черновик 🐐\nСо строками и <разметкой>';
input(inlineA, edited);
flush();
assert.equal(raw('description-a').draft, edited);
assert.equal(sourceA.input.value, edited);
assert.equal(inlineOtherCategoryA.input.value, edited, 'same product in another category is stale');
assert.equal(inlineA.input.value, edited, 'focused input was overwritten');
assert.equal(approved('product-a'), approvedBefore, 'editing silently approved a draft');
assert.equal(hash(raw('description-b')), productBBefore, 'another product changed');
assert.equal(hash(raw('archive-a')), archivedBefore, 'archived description changed');
assert.equal(state.project.gate0ScopedValuesV194.length, 3, 'duplicate description created');
assert.equal(sourceA.pill.textContent, 'В работе');
assert.equal(sourceA.approve.disabled, false);
assert.equal(inlineOtherCategoryA.meter.textContent, `${[...edited].length} симв. · ориентир 200–300`);

input(sourceA, 'Правка из исходного блока');
flush();
assert.equal(inlineA.input.value, 'Правка из исходного блока');
assert.equal(inlineOtherCategoryA.input.value, sourceA.input.value);
// Multiple products edited within the debounce window must both synchronize.
input(inlineA, 'Быстрая правка A');
input(inlineB, 'Быстрая правка B');
flush();
assert.equal(sourceA.input.value, 'Быстрая правка A');
assert.equal(sourceB.input.value, 'Быстрая правка B');
assert.equal(approved('product-b'), 'Утверждённое описание термоса');
// An intentionally empty draft stays empty; it must not fall back to approval.
input(inlineA, '');
flush();
assert.equal(sourceA.input.value, '');
assert.equal(draft('product-a'), '');
assert.equal(approved('product-a'), approvedBefore);
input(inlineA, edited);
flush();
const persistedDraft = JSON.parse(JSON.stringify(state));
assert.equal(persistedDraft.project.gate0ScopedValuesV194[0].draft, edited);
assert.equal(persistedDraft.project.gate0ScopedValuesV194[0].value, approvedBefore);

click(sourceA);
assert.equal(approved('product-a'), edited.trim());
assert.equal(Object.hasOwn(raw('description-a'), 'draft'), false);
assert.equal(inlineA.input.value, approved('product-a'));
assert.equal(inlineOtherCategoryA.input.value, approved('product-a'));
assert.equal(raw('description-a').id, 'description-a');
assert.equal(raw('description-a').legacy, 'Сохранить');
assert.equal(hash(raw('archive-a')), archivedBefore);
assert.equal(state.project.gate0ScopedValuesV194.length, 3);

const inlineNew = editor('product-new', true);
input(inlineNew, 'Описание нового товара');
input(inlineNew, 'Уточнение нового товара');
flush();
const newRecords = state.project.gate0ScopedValuesV194.filter(row => row.product_id === 'product-new');
assert.equal(newRecords.length, 1);
assert.equal(newRecords[0].draft, 'Уточнение нового товара');
assert.equal(newRecords[0].confirmation_status, 'draft');
assert.equal(newRecords[0].value, '');
assert.equal(state.gate4Rsya.preserved, 'РСЯ');
assert.equal(state.gate4.smm, 'SMM');
assert(saves > 0, 'edit did not request persistence');
console.log('PASS: shared product descriptions, bidirectional drafts, approval preservation, category mirrors, isolated products, empty drafts, persistence and no duplicates');
