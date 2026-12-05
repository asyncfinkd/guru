import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
const source = fs.readFileSync(process.env.GURU_CARD_SOURCE || new URL('../app.js', import.meta.url), 'utf8');
const start = source.indexOf('document.addEventListener("click", (event) => {\n  const button = event.target?.closest?.("[data-g1pc-scoped-add]")');
const end = source.indexOf('\n});', start) + 4;
assert(start >= 0 && end > start);
let click, sequence = 0;
const product = { id: 'goat', source: { kind: 'gate1', cardId: 'card-24', rowId: 'missing', rowIndex: 0 } };
const other = { id: 'other', catalogItemIdV189: 'other', h1: 'Чужая ручная правка' };
const card = { id: 'card-24', pageRows: [other] };
const state = { project: { catalogItemsV189: [product] } };
const context = vm.createContext({ state, document: { addEventListener: (_type, fn) => { click = fn; } },
  g1pcFindCard: () => card, guruV194SelectedProduct: () => product,
  guruV194Ui: () => (state.ui ||= {}), createPageStructureRow: () => ({ id: 'new-' + ++sequence }),
  defaultPageNameForCard: () => 'Карточка товара', flashSaving() {}, renderGate() {} });
const helper = source.indexOf('function gate1EnsureScopedContentV1(');
if (helper >= 0) vm.runInContext(source.slice(helper, source.indexOf('\n}', helper) + 2), context);
vm.runInContext(source.slice(start, end), context);
const event = { target: { closest: () => ({ dataset: { g1pcScopedAdd: 'card-24', g1pcScopedCategory: 'category' } }) } };
click(event);
assert.equal(card.pageRows.length, 2);
assert.equal(product.source.rowId, card.pageRows[1].id, 'explicit Add must update the stale source pointer');
assert.equal(product.source.rowIndex, 1);
click(event);
assert.equal(card.pageRows.length, 2, 'repeated Add must reuse the bound row');
assert.equal(other.h1, 'Чужая ручная правка');
assert.equal(other.catalogItemIdV189, 'other');
console.log('PASS explicit Add repairs its source, preserves the other product and is idempotent');
const row = card.pageRows.pop(); delete row.catalogItemIdV189; row.title = 'Сохранённый SEO-текст';
card.pageRows.push(row); click(event);
assert.equal(card.pageRows.length, 2); assert.equal(row.catalogItemIdV189, product.id);
assert.equal(row.title, 'Сохранённый SEO-текст');
console.log('PASS legacy row is bound by exact rowId without losing content');
const before = JSON.stringify(card);
state.project.catalogItemsV189 = []; click(event);
assert.equal(JSON.stringify(card), before);
console.log('PASS missing product does not create a phantom row');
