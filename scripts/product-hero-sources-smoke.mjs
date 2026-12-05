import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

// Exercise the actual field readers/renderers and live synchronization in
// memory. No browser profile, saved user project, or network API is accessed.
const source = readFileSync(new URL('../app.js', import.meta.url), 'utf8');
function declaration(name) {
  const start = source.indexOf(`function ${name}(`);
  const end = source.indexOf('\nfunction ', start + 1);
  assert(start >= 0 && end > start, `${name} missing`);
  return source.slice(start, end);
}
function rendererAssignment(marker) {
  const start = source.indexOf(marker);
  const end = source.indexOf('\n};', start);
  assert(start >= 0 && end > start, `${marker} missing`);
  return source.slice(start, end + 3);
}
const escape = value => String(value ?? '').replace(/[&<>"']/g,
  char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[char]);
const products = [
  { id: 'product-a', name: 'Текстильная ёлочка' },
  { id: 'product-b', name: 'Текстильная ёлочка' }, // Same name, different ID.
  { id: 'product-draft', name: 'Новый товар' },
];
const description = 'Авторская ёлочка 🐐\nКомпактный <новогодний> декор & подарок';
const records = [
  { product_id: 'product-a', scope: 'product', field: 'product_description',
    value: 'Архивный текст', confirmation_status: 'confirmed', archived_at: '2026-11-01' },
  { product_id: 'product-a', scope: 'product', field: 'product_description',
    value: description, draft: 'Неутверждённая правка', confirmation_status: 'confirmed' },
  { product_id: 'product-b', scope: 'product', field: 'product_description',
    value: 'Описание второго товара', confirmation_status: 'confirmed' },
  { product_id: 'product-draft', scope: 'product', field: 'product_description',
    value: '', draft: 'Ещё не утверждено', confirmation_status: 'draft' },
];
const row = { id: 'page-a', catalogItemIdV189: 'product-a', h1: '', contextFields: {} };
const rowB = { id: 'page-b', catalogItemIdV189: 'product-b', h1: '', contextFields: {} };
const adapted = { id: 'page-adapted', catalogItemIdV189: 'product-a', h1: 'Ручной заголовок',
  contextFields: { productHeroShortDescriptionV254: 'Адаптация описания для страницы' } };
const card = { id: 'card-24', pageRows: [row, rowB, adapted] };
const state = { project: { catalogItemsV189: products, gate0ScopedValuesV194: records },
  gates: [{ id: 'gate-1', cards: [card] }], gate4Rsya: { untouched: true }, gate4: { smm: 'Сохранить' } };
const controls = [];
const context = vm.createContext({
  state, Map, Set, Proxy,
  escapeHtml: escape, escapeAttr: escape, CSS: { escape: value => value },
  guruV185Text: value => String(value ?? '').trim(),
  guruV194Product: (id, workspace = state) => workspace.project.catalogItemsV189.find(item => item.id === id),
  guruV194Records: workspace => workspace.project.gate0ScopedValuesV194,
  guruReadinessValue: value => value,
  guruV247KeywordFingerprint: value => createHash('sha256').update(value).digest('hex'),
  findCard: id => id === card.id ? card : null,
  autosizeTextarea() {},
  document: { activeElement: null,
    querySelectorAll(selector) {
      return selector.includes('data-goat-product-row-field-v514') ? controls : [];
    } },
  rowInputField() {}, contextInputField() {},
});
const names = ['guruProductDescriptionApprovedMapV1', 'guruProductDescriptionApprovedV1',
  'guruProductHeroFieldValueV1', 'guruProductHeroSyncVisibleV1',
  'guruProductDescriptionSyncVisibleV1', 'v22GetFieldValue',
  'goatProductCardContextFieldV514', 'goatProductCardRowFieldV514',
  'productCardContextFieldV253', 'productCardRowFieldV253', 'guruGate1MiddleSnapshotV257'];
vm.runInContext(names.map(declaration).join('\n') + '\n' +
  rendererAssignment('const __g1PrevRowInput = rowInputField;') + '\n' +
  rendererAssignment('const __g1PrevContextInput = contextInputField;'), context);
const value = (page, kind, key, workspace = state) => context.guruProductHeroFieldValueV1(page, kind, key, workspace);
const short = page => value(page, 'context', 'productHeroShortDescriptionV254');
const hash = object => createHash('sha256').update(JSON.stringify(object)).digest('hex');
const before = hash(state);
assert.equal(value(row, 'row', 'h1'), products[0].name);
assert.equal(short(row), description);
assert.equal(short(rowB), 'Описание второго товара');
assert.equal(short({ catalogItemIdV189: 'product-draft' }), '', 'unapproved draft leaked into hero');
assert.equal(short({ catalogItemIdV189: 'missing' }), '');
assert.equal(value({ h1: 'Отдельная страница' }, 'row', 'h1'), 'Отдельная страница');
assert.equal(value({ categoryId: 'product-a', h1: '' }, 'row', 'h1'), '', 'category used a product source');
assert.equal(value(row, 'context', 'productPrice'), undefined);
assert.equal(value(adapted, 'row', 'h1'), adapted.h1);
assert.equal(short(adapted), adapted.contextFields.productHeroShortDescriptionV254);

const html = context.goatProductCardRowFieldV514(card, row, 0, 'h1', 'H1', 'Название товара');
const textarea = context.goatProductCardContextFieldV514(card, row, 0,
  'productHeroShortDescriptionV254', 'Краткое описание', '', true);
assert(html.includes(`value="${escape(products[0].name)}"`));
assert(textarea.includes(escape(description)));
assert(textarea.includes('is-filled'));
assert(!textarea.includes('<новогодний>'));
assert(context.productCardRowFieldV253(card, 0, row, 'h1', 'H1', '').includes(products[0].name));
assert(context.productCardContextFieldV253(card, 0, row, 'productHeroShortDescriptionV254', 'Описание', '')
  .includes(escape(description)));
assert(context.rowInputField(card, 0, row, 'h1', 'H1', '').includes(products[0].name));
assert(context.contextInputField(card, 0, row, 'productHeroShortDescriptionV254', 'Описание', '')
  .includes(escape(description)));
assert.equal(context.v22GetFieldValue(row, { kind: 'row', field: 'h1' }), products[0].name);
assert.equal(context.v22GetFieldValue(row, { kind: 'context', key: 'productHeroShortDescriptionV254' }), description);
const middle = context.guruGate1MiddleSnapshotV257(row);
assert.equal(middle.fields[0].values[0], products[0].name);
assert.equal(middle.fields[0].values[1], description);
assert.equal(hash(state), before, 'render or readiness copied source values into saved project');

function control(index, key, legacy = false) {
  const classes = new Set();
  const item = { value: 'Старое отображение', tagName: key === 'h1' ? 'INPUT' : 'TEXTAREA',
    dataset: key === 'h1' ? legacy
      ? { gate1PageCardId: card.id, gate1PageIndex: String(index), gate1PageField: key }
      : { goatProductCardIdV514: card.id, goatProductPageIndexV514: String(index), goatProductRowFieldV514: key }
      : { pageContextCardId: card.id, pageContextIndex: String(index), pageContextKey: key },
    classList: { toggle(name, present) { if (present) classes.add(name); else classes.delete(name); } }, classes };
  controls.push(item);
  return item;
}
const heading = control(0, 'h1');
const legacyHeading = control(0, 'h1', true);
const summary = control(0, 'productHeroShortDescriptionV254');
const other = control(1, 'productHeroShortDescriptionV254');
const manualHeading = control(2, 'h1');
const manualDescription = control(2, 'productHeroShortDescriptionV254');
context.guruProductDescriptionSyncVisibleV1('product-a');
assert.equal(heading.value, products[0].name);
assert.equal(legacyHeading.value, products[0].name);
assert.equal(summary.value, description);
assert.equal(manualHeading.value, adapted.h1);
assert.equal(manualDescription.value, adapted.contextFields.productHeroShortDescriptionV254);
assert.equal(other.value, 'Старое отображение', 'another product control changed');
assert(heading.classes.has('is-filled'));
assert.equal(hash(state), before, 'live synchronization wrote page data');

products[0].name = 'Актуальное название';
records[1].value = 'Заново утверждённое описание';
const afterSourceEdit = hash(state);
context.guruProductDescriptionSyncVisibleV1('product-a');
assert.equal(heading.value, products[0].name);
assert.equal(summary.value, records[1].value);
const previousDraft = records[1].draft;
records[1].draft = 'Новый черновик';
context.guruProductDescriptionSyncVisibleV1('product-a');
assert.equal(summary.value, records[1].value, 'draft replaced the approved description');
records[1].draft = previousDraft;
assert.equal(hash(state), afterSourceEdit, 'sync added a persisted hero copy');

context.document.activeElement = heading;
heading.value = 'Текущий ввод';
context.guruProductHeroSyncVisibleV1('product-a');
assert.equal(heading.value, 'Текущий ввод', 'sync replaced focused text');
context.document.activeElement = null;
context.guruProductHeroSyncVisibleV1('product-a');
assert.equal(heading.value, products[0].name);
const restored = JSON.parse(JSON.stringify(state));
assert.equal(value(restored.gates[0].cards[0].pageRows[0], 'row', 'h1', restored), products[0].name);
assert.equal(value(restored.gates[0].cards[0].pageRows[0], 'context', 'productHeroShortDescriptionV254', restored), records[1].value);
assert.equal(row.h1, '');
assert.deepEqual(row.contextFields, {});
console.log('PASS: product hero reads live name and approved description by ID; drafts, overrides, project data, readiness, legacy renderers and focused input preserved');
