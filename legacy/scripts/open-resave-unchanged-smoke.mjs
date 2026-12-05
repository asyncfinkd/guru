// Regression checks for four faults that changed a project merely by opening it:
//  1. A unit-economics catalog position (productKey "item:…" / sourceItemId)
//     was treated as a renamed product, merged into its direction, and the
//     direction's filled values were overwritten.
//  2. The only empty «КАТЕГОРИИ» row was removed and then recreated with a new
//     id on every open.
//  3. Re-reading the same link stamped a new linkBank updatedAt.
//  4. Every open wrote the project back (an intermediate write in
//     migrateWorkspace plus a final save), even when nothing had changed.
// Runs functions from app.js in a vm with in-memory fixtures; never touches project data.
//   node scripts/open-resave-unchanged-smoke.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';

const root = process.env.GURU_ROOT || path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const source = fs.readFileSync(path.join(root, 'app.js'), 'utf8');
let checks = 0;
const ok = (value, message) => { checks += 1; assert.ok(value, message); };
const eq = (a, b, message) => { checks += 1; assert.deepEqual(a, b, message); };

function fn(name) {
  const start = source.indexOf(`\nfunction ${name}(`);
  const end = source.indexOf('\n}', start + 1) + 2;
  assert(start >= 0 && end > start, `${name} missing`);
  return source.slice(start + 1, end);
}
function slice(first, last) {
  const start = source.indexOf(first);
  const end = source.indexOf(last, start);
  assert(start >= 0 && end > start, `${first} missing`);
  return source.slice(start, end);
}
function context(extra = {}) {
  const ctx = vm.createContext({ console, Date, Math, JSON, Map, Set, Promise, ...extra });
  return { ctx, run: code => vm.runInContext(code, ctx) };
}

// ---- 1. catalog positions are not product names ----
{
  const { run } = context();
  run(fn('guruReferencedProductNames'));
  const names = run(`guruReferencedProductNames(${JSON.stringify({
    unitV130: { items: [
      { productKey: 'Уборка квартир', name: 'Уборка квартир' },
      { productKey: 'item:Уборка квартир:catalog-item-1', name: 'Генеральная уборка' },
      { sourceItemId: 'catalog-item-2', productKey: 'Уборка квартир', name: 'Мойка окон' },
    ] },
  })})`);
  ok(names.includes('Уборка квартир'), 'a direction stays a product name');
  for (const name of ['item:Уборка квартир:catalog-item-1', 'Генеральная уборка', 'Мойка окон'])
    ok(!names.includes(name), `catalog position "${name}" is not a product name`);
}

// ---- 2. the only empty «КАТЕГОРИИ» row is kept ----
{
  let ids = 0;
  const { run } = context({
    makeId: prefix => `${prefix}-test-${++ids}`,
    recalculateStatusForCard: () => {},
  });
  run([
    slice('const GURU_CATALOG_HUB_CARD_ID_V496', '\n'),
    fn('v22IsFilled'), fn('guruV185Text'), fn('createPageStructureRow'),
    fn('guruCatalogEmptyPageV496'), fn('guruCatalogHubSplitV496'),
  ].join('\n'));
  const workspace = rows => ({ gates: [{ id: 'gate-1', title: 'G1', cards: [{ id: 'card-22', title: 'КАТЕГОРИИ', pageRows: rows }] }] });
  const empty = { id: 'page-empty', name: 'КАТЕГОРИИ', contextFields: {} };
  const filled = { id: 'page-filled', name: 'Окна', url: '/okna', contextFields: {} };

  const single = workspace([{ ...empty }]);
  const once = run(`(() => { const w = ${JSON.stringify(single)}; guruCatalogHubSplitV496(w); return JSON.stringify(w); })()`);
  const twice = run(`(() => { const w = JSON.parse(${JSON.stringify(once)}); const changed = guruCatalogHubSplitV496(w); return { changed, json: JSON.stringify(w) }; })()`);
  const rowsAfter = JSON.parse(once).gates[0].cards.find(c => c.id === 'card-22').pageRows;
  eq(rowsAfter.map(r => r.id), ['page-empty'], 'the only empty category row keeps its id');
  eq(twice.changed, false, 'second split pass reports no change');
  eq(twice.json, once, 'second split pass leaves the workspace identical');

  const both = run(`(() => { const w = ${JSON.stringify(workspace([{ ...empty }, { ...filled }]))}; guruCatalogHubSplitV496(w); return JSON.stringify(w); })()`);
  eq(JSON.parse(both).gates[0].cards.find(c => c.id === 'card-22').pageRows.map(r => r.id), ['page-filled'],
    'an empty category row next to real rows is still removed');
}

// ---- 3. linkBank updatedAt only on a real change ----
{
  const { run } = context({
    makeId: prefix => `${prefix}-test`,
    megaPlatformPageRefForUrl: () => null,
    guruCanonStatus: status => status,
  });
  run([fn('normalizeUrlValue'), fn('linkStatusToSeoPatch'), fn('defaultSeoStatus'), fn('addOrUpdateProjectLink')].join('\n'));
  const out = run(`(() => {
    const w = { linkBank: [] };
    const link = addOrUpdateProjectLink('https://site.test/a', { comment: 'c', status: 'works' }, w);
    link.updatedAt = '2026-01-01T00:00:00.000Z';
    addOrUpdateProjectLink('https://site.test/a', { comment: 'c', status: 'works' }, w);
    const same = link.updatedAt;
    addOrUpdateProjectLink('https://site.test/a', {}, w);
    const empty = link.updatedAt;
    addOrUpdateProjectLink('https://site.test/a', { comment: 'новый' }, w);
    return { same, empty, changed: link.updatedAt, count: w.linkBank.length };
  })()`);
  eq(out.same, '2026-01-01T00:00:00.000Z', 'same link and patch keep updatedAt');
  eq(out.empty, '2026-01-01T00:00:00.000Z', 'an empty patch keeps updatedAt');
  ok(out.changed !== '2026-01-01T00:00:00.000Z', 'a changed comment sets a new updatedAt');
  eq(out.count, 1, 'the link is updated in place');
}

// ---- 4. a save writes only real changes ----
{
  const store = new Map();
  const writes = [];
  const localStorage = {
    getItem: key => (store.has(key) ? store.get(key) : null),
    setItem: (key, value) => { writes.push(key); store.set(key, String(value)); },
    removeItem: key => store.delete(key),
  };
  const listeners = {};
  const idbCommits = [];
  const { run } = context({
    localStorage,
    window: { addEventListener: (type, handler) => { listeners[type] = handler; } },
    els: { saveStatus: {}, autosaveDot: { style: {} } },
    reportStorageFailure: (key, error) => { throw error; },
  });
  run(`var WORKSPACE_STORAGE_PREFIX = 'guru-platform-workspace-v02-'; var WORKSPACE_IDB_MARKER_PREFIX = 'guru-workspace-idb-v1-'; var __idb = [];`);
  run([
    slice('const guruStorageWriteVersions', 'function reportStorageFailure('),
    slice('window.addEventListener("storage"', '\n});') + '\n});',
    fn('guruCommitWorkspaceSave'),
    'let state = null; let activeProjectId = null;',
  ].join('\n'));
  run(`function guruWorkspaceIdbCommit(projectId, serialized) { __idb.push(projectId); return Promise.resolve(true); }`);
  const pid = 'project-test';
  const key = 'guru-platform-workspace-v02-' + pid;
  const base = { project: { id: pid, name: 'Тест' }, updatedAt: '2026-11-01T00:00:00.000Z', _guruTabId: 'tab-a', value: 1 };
  const save = workspace => {
    const json = JSON.stringify(workspace);
    return run(`guruCommitWorkspaceSave(${json}, ${JSON.stringify(pid)}, ${JSON.stringify(json)}, { quiet: true })`);
  };
  // As openProject: the stored copy is read and remembered.
  store.set(key, JSON.stringify(base));
  run(`guruRememberStoredWorkspaceV1(${JSON.stringify(pid)}, localStorage.getItem(${JSON.stringify(key)}), guruSaveMetaV1(JSON.parse(localStorage.getItem(${JSON.stringify(key)}))))`);

  eq(save(base), true, 'identical save reports success');
  eq(writes.length, 0, 'identical content is not written');
  save({ ...base, updatedAt: '2026-11-17T10:00:00.000Z', _guruTabId: 'tab-b' });
  eq(writes.length, 0, 'a save that changes only updatedAt/_guruTabId is not written');
  eq(store.get(key), JSON.stringify(base), 'stored copy stays byte-identical');

  save({ ...base, value: 2 });
  eq(writes.length, 1, 'a real change is written');
  save({ ...base, value: 2, updatedAt: '2026-11-17T11:00:00.000Z' });
  eq(writes.length, 1, 'after writing, a bookkeeping-only save is skipped again');

  // Another tab wrote a different copy: never skip on stale memory.
  store.set(key, JSON.stringify({ ...base, value: 3 }));
  save({ ...base, value: 2 });
  eq(writes.length, 2, 'a copy changed outside this tab is overwritten as before');
  listeners.storage({ key });
  save({ ...base, value: 2 });
  eq(writes.length, 3, 'a storage event forgets the remembered copy');

  // Large projects (IndexedDB): identical saves skip the commit, changes commit.
  const big = 'project-big';
  const bigBase = { ...base, project: { id: big } };
  run(`guruWorkspaceIdbMode.add(${JSON.stringify(big)}); guruRememberStoredWorkspaceV1(${JSON.stringify(big)}, ${JSON.stringify(JSON.stringify(bigBase))}, guruSaveMetaV1(${JSON.stringify(bigBase)}))`);
  const saveBig = workspace => {
    const json = JSON.stringify(workspace);
    return run(`guruCommitWorkspaceSave(${json}, ${JSON.stringify(big)}, ${JSON.stringify(json)}, { quiet: true })`);
  };
  saveBig({ ...bigBase, updatedAt: '2026-11-17T12:00:00.000Z' });
  eq(run('__idb.length'), 0, 'identical IndexedDB project is not committed');
  await saveBig({ ...bigBase, value: 9 });
  eq(run('__idb.length'), 1, 'changed IndexedDB project is committed');
  run(`guruWorkspaceIdbWrites.set(${JSON.stringify(big)}, Promise.resolve())`);
  await saveBig({ ...bigBase, value: 9 });
  eq(run('__idb.length'), 2, 'a save is never skipped while an IndexedDB write is pending');
}

// ---- 4b. opening a project: one guarded write after migration ----
{
  const open = fn('openProject');
  ok(/guruRememberStoredWorkspaceV1\(projectId, localSerialized,/.test(open), 'openProject remembers the localStorage copy');
  ok(/guruRememberStoredWorkspaceV1\(projectId, entry\.serialized,/.test(open), 'openProject remembers the IndexedDB copy');
  const loaded = fn('guruOpenProjectLoaded');
  ok(/guruOpeningProjectV1 = true;\s*try \{ state = loadState\(projectId, localWorkspace\); \}\s*finally \{ guruOpeningProjectV1 = false; \}/.test(loaded),
    'loadState runs with guruOpeningProjectV1 set and always reset');
  ok(/g4sbV566HydrateGate4PhraseViews\(\);\s*(\/\/[^\n]*\n\s*)*guruPersistStateFast\(\{ quiet: true \}\);/.test(loaded),
    'finishLoad saves once after migration (skipped when identical)');
  const migrate = slice('workspace.schemaVersion = PLATFORM_VERSION;', 'return workspace;');
  ok(/!guruOpeningProjectV1\)/.test(migrate), 'migrateWorkspace does not write while a project is opening');
  ok(/localStorage\.getItem\(key\) !== serialized/.test(migrate), 'migrateWorkspace does not write back an identical copy');
}

console.log(`open-resave-unchanged: ${checks} checks passed`);
