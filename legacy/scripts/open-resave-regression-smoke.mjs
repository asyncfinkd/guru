// Regression checks for three faults that made an opened project re-save:
//  1. Editing server-only code (dev server, api/*) changed the page build id,
//     so open tabs reloaded and re-saved the project.
//  2. Migration v298 "repaired" its own log, appending an entry on every open.
//  3. Gate 1 evidence was built against the global `state` instead of the
//     workspace being opened, so page URLs became "URL не указан".
// Uses only temporary folders and in-memory fixtures; never touches project data.
// Optional: GURU_REGRESSION_DUMP=<localStorage dump .json> also runs check 2
// read-only on every workspace in that dump (e.g. an extracted backup).
//   node scripts/open-resave-regression-smoke.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import vm from 'node:vm';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);
const read = file => fs.readFileSync(path.join(root, file), 'utf8');
let checks = 0;
const ok = (value, message) => { checks += 1; assert.ok(value, message); };
// Values from the vm context have their own prototypes; compare as plain JSON.
const plain = value => (value && typeof value === 'object' ? JSON.parse(JSON.stringify(value)) : value);
const eq = (a, b, message) => { checks += 1; assert.deepEqual(plain(a), plain(b), message); };

function fn(source, name) {
  const start = source.indexOf(`function ${name}(`);
  const end = source.indexOf('\n}', start) + 2;
  assert(start >= 0 && end > start, `${name} missing`);
  return source.slice(start, end);
}
function block(source, first, last = '\n};') {
  const start = source.indexOf(first);
  const end = source.indexOf(last, start) + last.length;
  assert(start >= 0 && end > start, `${first} missing`);
  return source.slice(start, end);
}

// ---- 1. build fingerprint covers page files only ----
{
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'guru-build-version-'));
  try {
    fs.mkdirSync(path.join(dir, 'scripts'));
    fs.mkdirSync(path.join(dir, 'api'));
    fs.copyFileSync(path.join(root, 'scripts/build-version.cjs'), path.join(dir, 'scripts/build-version.cjs'));
    const files = {
      'index.html': '<script defer src="build-info.js?v=x"></script><script defer src="app.js?v=x"></script>',
      'build-info.js': 'const displayVersion = "x";',
      'app.js': 'app', 'styles.css': 'css', 'local-dev-server.js': 'server', 'gpt-fill-server.cjs': 'gpt',
      'api/gpt.js': 'api', 'package.json': '{}',
    };
    for (const [file, body] of Object.entries(files)) fs.writeFileSync(path.join(dir, file), body);
    const version = () => {
      const modulePath = path.join(dir, 'scripts/build-version.cjs');
      delete require.cache[modulePath];
      return require(modulePath).currentBuildVersion();
    };
    const base = version();
    for (const file of ['local-dev-server.js', 'gpt-fill-server.cjs', 'api/gpt.js', 'package.json']) {
      fs.appendFileSync(path.join(dir, file), '\n// edit');
      eq(version(), base, `server-only edit must not change build id: ${file}`);
    }
    fs.writeFileSync(path.join(dir, 'api/new-route.js'), 'new');
    eq(version(), base, 'new api route must not change build id');
    let previous = base;
    for (const file of ['app.js', 'styles.css', 'index.html', 'build-info.js']) {
      fs.appendFileSync(path.join(dir, file), '\n/* edit */');
      const next = version();
      ok(next !== previous, `page edit must change build id: ${file}`);
      previous = next;
    }
    fs.writeFileSync(path.join(dir, 'new-module.js'), 'module');
    ok(version() !== previous, 'new page script must change build id');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

// ---- 2. v298 repair: idempotent and never rewrites its own log ----
const seoCentral = read('gate1-seo-central.js');
const repairSource = [
  block(seoCentral, 'const GATE1_JTBD_ENCODING_REPAIR_V298', ';'),
  fn(seoCentral, 'gate1SeoCentralTextV298'),
  fn(seoCentral, 'gate1RepairJtbdStringV298'),
  fn(seoCentral, 'gate1RepairJtbdTreeV298'),
  fn(seoCentral, 'gate1RepairJtbdEncodingV298'),
].join('\n');
const repairContext = vm.createContext({ state: null });
vm.runInContext(repairSource, repairContext);
const repair = workspace => repairContext.gate1RepairJtbdEncodingV298(workspace);
{
  const broken = 'Но��ить одежду';
  const oldLog = [{ id: 'gate1-jtbd-encoding-repair-v298', at: '2026-01-01T00:00:00.000Z', status: 'completed', count: 1,
    repairs: [{ path: 'project.jtbd', before: broken, after: 'Ноить одежду' }] }];
  const workspace = { project: { jtbd: broken, other: broken, _jtbdEncodingRepairLogV298: structuredClone(oldLog) },
    painV130: { productMaps: [{ jtbd: 'Порадовать?? близких' }] }, gate4Production: {} };
  const first = repair(workspace);
  eq(first.map(item => item.path), ['project.jtbd', 'painV130.productMaps.0.jtbd'], 'first run repairs user JTBD text only');
  eq(workspace.project.other, broken, 'non-JTBD text is left as is');
  eq(workspace.project._jtbdEncodingRepairLogV298.length, 2, 'one log entry per run that repaired something');
  eq(workspace.project._jtbdEncodingRepairLogV298[0], oldLog[0], 'existing log entries are not rewritten');
  const afterFirst = JSON.stringify(workspace);
  eq(repair(workspace), [], 'second run finds nothing to repair');
  eq(JSON.stringify(workspace), afterFirst, 'second run leaves the workspace byte-identical');
  // A log holding only broken "before" text must not trigger a repair.
  const logOnly = { project: { _jtbdEncodingRepairLogV298: structuredClone(oldLog) } };
  const logOnlyBefore = JSON.stringify(logOnly);
  eq(repair(logOnly), [], 'log content alone is never repaired');
  eq(JSON.stringify(logOnly), logOnlyBefore, 'log-only workspace unchanged');
}
if (process.env.GURU_REGRESSION_DUMP) {
  const dump = JSON.parse(fs.readFileSync(process.env.GURU_REGRESSION_DUMP, 'utf8'));
  for (const [key, raw] of Object.entries(dump)) {
    if (!key.startsWith('guru-platform-workspace-v02-')) continue;
    const workspace = JSON.parse(raw);
    const logBefore = JSON.stringify(workspace.project?._jtbdEncodingRepairLogV298 || null);
    repair(workspace);
    const once = JSON.stringify(workspace);
    eq(repair(workspace), [], `${key}: second run finds nothing`);
    eq(JSON.stringify(workspace), once, `${key}: idempotent`);
    eq(JSON.stringify(workspace.project?._jtbdEncodingRepairLogV298 || null).startsWith(logBefore.replace(/]$/, '')), true,
      `${key}: existing log entries kept`);
  }
}

// ---- 3. evidence uses the workspace being opened, not global state ----
const app = read('app.js');
const evidenceSource = [
  block(app, 'const MEGA_PLATFORM_FIXED_URLS', '\n});'),
  fn(app, 'megaPlatformAuditUrlKey'),
  fn(app, 'megaPlatformAuditRowUrl'),
  fn(app, 'syncEvidenceTexts'),
  block(app, 'const __guruPrevTypedDataPlainV22 = typedDataPlain;'),
  block(app, 'const __guruPrevTypedDataPlainV23 = typedDataPlain;'),
  block(app, 'const __guruPrevTypedDataPlainV24 = typedDataPlain;'),
].join('\n');
function evidenceContext(globalState) {
  const context = vm.createContext({
    state: globalState,
    typedDataPlain: () => 'base',
    getGate1CardMode: card => card.mode || '',
    ensureGate1TypedData() {}, snippetForPage: () => '', auditChipText: () => 'не проверено',
    isToolStatusCard: () => false, composeEvidenceText: () => 'composed', isMegaMarketingCard: () => false,
    // Stand-in for the platform URL store: reads only the workspace it is given.
    megaPlatformUrl: (group, id, workspace) => workspace?.urls?.[group]?.[id] || '',
  });
  vm.runInContext(evidenceSource, context);
  return context;
}
const project = (site, name) => ({
  project: { id: name },
  urls: { fixed: { contacts: `https://${site}/contacts`, catalog: `https://${site}/catalog` },
    categories: { 'cat-1': `https://${site}/category` }, products: { 'item-1': `https://${site}/product` } },
  gates: [{ id: 'gate-1', cards: [
    { id: 'card-27', mode: 'page_structure', pageRows: [{ name: 'Контакты' }] },
    { id: 'card-22-hub', mode: 'page_structure', pageRows: [{ name: 'Каталог' }] },
    { id: 'card-22', mode: 'page_structure', pageRows: [{ name: 'Категория', categoryId: 'cat-1' }] },
    { id: 'card-24', mode: 'page_structure', pageRows: [{ name: 'Товар', catalogItemIdV189: 'item-1' }] },
    { id: 'card-99', mode: 'page_structure', pageRows: [{ name: 'Своя', url: `https://${site}/own` }] },
    { id: 'card-1', mode: '', pageRows: [] },
  ] }],
});
for (const [label, globalState] of [['state empty', null], ['other project open', project('other.example', 'B')]]) {
  const context = evidenceContext(globalState);
  const workspace = project('opened.example', 'A');
  const sourceBefore = JSON.stringify(workspace.urls);
  context.syncEvidenceTexts(workspace);
  const evidence = Object.fromEntries(workspace.gates[0].cards.map(card => [card.id, card.evidence.split('\n')[0]]));
  eq(evidence, {
    'card-27': 'Контакты: https://opened.example/contacts',
    'card-22-hub': 'Каталог: https://opened.example/catalog',
    'card-22': 'Категория: https://opened.example/category',
    'card-24': 'Товар: https://opened.example/product',
    'card-99': 'Своя: https://opened.example/own',
    'card-1': 'composed',
  }, `${label}: evidence URLs come from the opened workspace`);
  ok(!JSON.stringify(workspace.gates).includes('other.example'), `${label}: no URL from another project`);
  eq(JSON.stringify(workspace.urls), sourceBefore, `${label}: source URLs untouched`);
  if (globalState) ok(!JSON.stringify(globalState.gates).includes('evidence'), `${label}: open project not modified`);
}
{
  // Without a workspace argument the current project is still used.
  const current = project('current.example', 'C');
  const context = evidenceContext(current);
  const card = current.gates[0].cards[0];
  eq(context.typedDataPlain(card).split('\n')[0], 'Контакты: https://current.example/contacts', 'default stays the open project');
}

console.log(`PASS open/re-save regression: ${checks} checks`);

// Keep the confirmed-commit update contract in the existing Harness selection
// for app.js, build-info.js and local-dev-server.js. Synthetic data only.
await import('./workspace-managed-reload-smoke.mjs');
