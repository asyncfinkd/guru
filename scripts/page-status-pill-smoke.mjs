// Page header status pill refreshes after field edits (display only, no writes).
import assert from 'node:assert/strict';
import vm from 'node:vm';
import {readFileSync} from 'node:fs';

const pill = (text) => ({ className: 'status-pill status-in_progress', textContent: text });
const makeHead = (index, p) => ({ querySelector: (sel) => sel === ':scope > .status-pill' ? p : sel === '[data-gate1-page-index]' ? { dataset: { gate1PageIndex: String(index) } } : null });
const pills = [pill('В работе'), pill('В работе'), pill('Под вопросом')];
const heads = [makeHead(0, pills[0]), makeHead(1, pills[1]), makeHead(2, pills[2])];
const card = { id: 'card-28', pageRows: [{ title: 'T', description: 'D' }, { title: 'T' }, { title: 'T', description: 'D', pageNeeded: 'undecided' }] };
const writes = [];
const c = {
  STATUS_LABELS: { ready: 'Готово', in_progress: 'В работе' },
  CSS: { escape: (s) => s },
  document: { querySelectorAll: (sel) => { assert.equal(sel, '[data-card="card-28"] .route-card-head'); return heads; }, addEventListener() {} },
  pageStructureStatus: (row) => row.title && row.description ? 'ready' : 'in_progress',
  g1PointUpdateBadge: (cardArg) => { if (cardArg) writes.push(cardArg.id); },
  recalculateStatusForCard() {}, cardUserFieldsHtml: () => '', g1CardStatusLabel: () => '', getSectionStatus: () => '', getSectionProgressText: () => '',
};
vm.createContext(c);
vm.runInContext(readFileSync('gate1-site-audit-decisions.js', 'utf8'), c);
const before = JSON.stringify(card);
c.g1PointUpdateBadge(card, { nav: false });
assert.deepEqual(writes, ['card-28'], 'previous badge update still runs');
assert.equal(pills[0].textContent, 'Готово');
assert.equal(pills[0].className, 'status-pill status-ready');
assert.equal(pills[1].textContent, 'В работе', 'missing description keeps work in progress');
assert.equal(pills[2].textContent, 'Под вопросом', 'need selector labels are untouched');
assert.equal(JSON.stringify(card), before, 'display only: page rows unchanged');
c.g1PointUpdateBadge({ id: 'card-x' });
c.g1PointUpdateBadge(null);
console.log('PASS page header status pill refreshes after field edits; need labels and data untouched');
