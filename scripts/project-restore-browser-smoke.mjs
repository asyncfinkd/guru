// Requires: Chrome with CDP on GURU_CHROME_DEBUG_PORT (default 9444)
// and GURU app server on GURU_APP_URL (default http://127.0.0.1:3777/)
// Run via browser-smoke.mjs or manually with pre-launched Chrome.

import { writeFile, unlink } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const debugPort = process.env.GURU_CHROME_DEBUG_PORT || '9444';
const appUrl = process.env.GURU_APP_URL || 'http://127.0.0.1:3777/';

class Cdp {
  constructor(url) {
    this.socket = new WebSocket(url);
    this.id = 0;
    this.pending = new Map();
    this.ready = new Promise((resolve, reject) => {
      this.socket.addEventListener('open', resolve, { once: true });
      this.socket.addEventListener('error', reject, { once: true });
    });
    this.socket.addEventListener('message', (e) => {
      const msg = JSON.parse(e.data);
      const p = this.pending.get(msg.id);
      if (!p) return;
      this.pending.delete(msg.id);
      if (msg.error) p.reject(new Error(msg.error.message));
      else p.resolve(msg.result);
    });
  }
  async call(method, params = {}) {
    await this.ready;
    return new Promise((resolve, reject) => {
      this.pending.set(++this.id, { resolve, reject });
      this.socket.send(JSON.stringify({ id: this.id, method, params }));
    });
  }
  close() { this.socket.close(); }
}

// Connect to browser
let browserInfo;
try {
  browserInfo = await (await fetch(`http://127.0.0.1:${debugPort}/json/version`)).json();
} catch (e) {
  throw new Error(`Chrome not accessible on port ${debugPort}. Start it first:\n  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --user-data-dir=/tmp/guru-chrome --remote-debugging-port=${debugPort} --no-first-run &`);
}

const browser = new Cdp(browserInfo.webSocketDebuggerUrl);
const { browserContextId } = await browser.call('Target.createBrowserContext');
const { targetId } = await browser.call('Target.createTarget', { url: 'about:blank', browserContextId });
const allTargets = await (await fetch(`http://127.0.0.1:${debugPort}/json`)).json();
const pageWs = allTargets.find((t) => t.id === targetId)?.webSocketDebuggerUrl;
if (!pageWs) throw new Error('CDP page target not found');
const page = new Cdp(pageWs);
await page.call('Runtime.enable');

const evaluate = async (expr) => {
  const r = await page.call('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails)
    throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
  return r.result.value;
};

const waitFor = async (expr, ms = 10000) => {
  const deadline = Date.now() + ms;
  while (Date.now() < deadline) {
    if (await evaluate(expr)) return;
    await new Promise((r) => setTimeout(r, 150));
  }
  throw new Error(`Timeout waiting for: ${expr}`);
};

// Minimal valid guru-project-content-v1 fixture
const fixture = {
  format: 'guru-project-content-v1',
  exportedAt: '2026-11-01T10:00:00.000Z',
  project: { id: 'pr-smoke-src', name: 'Тест восстановления' },
  gateCount: 1,
  gates: [{ exportedGateId: 'gate-0', structure: { cards: [] } }],
  workspace: { project: { id: 'pr-smoke-src', name: 'Тест восстановления' } },
};
const fixturePath = join(tmpdir(), 'guru-pr-smoke-fixture.json');
const invalidPath = join(tmpdir(), 'guru-pr-smoke-invalid.json');

const existingProjects = [
  { id: 'existing-p1', name: 'Старый проект А', type: '', niche: '', description: '', website: '',
    icon: 'С', archived: false, lifecycleStatus: 'active', createdAt: '2026-01-01T00:00:00.000Z', updatedAt: '2026-01-01T00:00:00.000Z' },
  { id: 'existing-p2', name: 'Старый проект Б', type: '', niche: '', description: '', website: '',
    icon: 'С', archived: false, lifecycleStatus: 'active', createdAt: '2026-01-01T00:00:00.000Z', updatedAt: '2026-01-01T00:00:00.000Z' },
];

const errors = [];
let passed = 0;

function ok(label) { passed++; console.log(`  ✓ ${label}`); }
function fail(label, detail) { errors.push(`${label}: ${detail}`); console.error(`  ✗ ${label}: ${detail}`); }

try {
  await writeFile(fixturePath, JSON.stringify(fixture));
  await writeFile(invalidPath, 'not valid json {{{');

  // Inject access key before GURU loads (needed for access gate)
  // Projects are injected AFTER load to avoid being cleared by GURU initialization
  const accessSetup = JSON.stringify({ 'guru-platform-access-v01': 'unlocked' });
  await page.call('Page.addScriptToEvaluateOnNewDocument', {
    source: `(() => {
      const setup = ${accessSetup};
      Object.entries(setup).forEach(([k, v]) => localStorage.setItem(k, v));
    })();`,
  });
  // Stub Supabase/cloud sync
  await page.call('Page.addScriptToEvaluateOnNewDocument', {
    source: `(() => {
      const nf = window.fetch?.bind(window);
      if (nf) window.fetch = (u, i) => String(u).includes('/api/')
        ? Promise.resolve(new Response('{}', { status: 200, headers: { 'Content-Type': 'application/json' } }))
        : nf(u, i);
    })();`,
  });

  await page.call('Page.navigate', { url: appUrl });
  await waitFor('typeof loadProjects !== "undefined" || typeof saveState !== "undefined"', 12000);
  // Stub sync after load
  await evaluate(`(() => {
    ['scheduleCloudSync','scheduleProjectsCloudSync','pushProjectsToSupabase',
     'scheduleAutoSave','guruScheduleAutoSave'].forEach(fn => {
      try { if (typeof window[fn] !== 'undefined') window[fn] = fn.includes('async') ? async () => {} : () => {}; } catch(_) {}
    });
    return true;
  })()`);

  // Inject existing projects AFTER GURU initialization to avoid being cleared
  await evaluate(`localStorage.setItem('guru-platform-projects-v02', ${JSON.stringify(JSON.stringify(existingProjects))}); true`);

  // ── Test 1: Restore button visible ──────────────────────────────────────────
  console.log('\n1. Кнопка восстановления');
  await waitFor('!document.getElementById("projectLauncher")?.hidden', 8000);
  await waitFor('Boolean(document.querySelector("[data-pr-btn]"))', 5000);
  if (await evaluate('Boolean(document.querySelector("[data-pr-btn]"))')) {
    ok('кнопка «Восстановить из копии» видна в лаунчере');
  } else {
    fail('кнопка', 'не найдена в DOM после ожидания');
  }

  // ── Test 2: Modal opens ──────────────────────────────────────────────────────
  console.log('\n2. Диалог открывается');
  await evaluate('document.querySelector("[data-pr-btn]").click(); true');
  await waitFor('document.getElementById("projectRestoreModal") && !document.getElementById("projectRestoreModal").hidden', 5000);
  if (await evaluate('!document.getElementById("projectRestoreModal")?.hidden')) {
    ok('диалог открылся');
  } else {
    fail('диалог', 'не открылся после клика');
  }

  // ── Test 3: File import → preview ───────────────────────────────────────────
  console.log('\n3. Загрузка JSON → предпросмотр');
  await page.call('DOM.enable');
  const docRoot = await page.call('DOM.getDocument', { depth: 0 });
  const { nodeId: fileInputId } = await page.call('DOM.querySelector', {
    nodeId: docRoot.root.nodeId,
    selector: '#prFileInput',
  });
  if (!fileInputId) {
    fail('file input', 'nodeId = 0, элемент не найден');
  } else {
    await page.call('DOM.setFileInputFiles', { nodeId: fileInputId, files: [fixturePath] });
    await waitFor('!document.getElementById("prStep2")?.hidden', 5000);

    const preview = await evaluate(`({
      step2: !document.getElementById('prStep2')?.hidden,
      tableRows: document.querySelectorAll('.pr-info-table tr').length,
      newNameText: document.querySelector('.pr-info-table td strong')?.textContent || '',
    })`);

    const today = new Date();
    const dd = String(today.getDate()).padStart(2, '0');
    const mm = String(today.getMonth() + 1).padStart(2, '0');
    const yyyy = today.getFullYear();
    const expectedName = `Тест восстановления (восстановлено ${dd}.${mm}.${yyyy})`;

    if (preview.step2) ok('предпросмотр отображён'); else fail('предпросмотр', 'не появился');
    if (preview.tableRows >= 5) ok(`таблица с ${preview.tableRows} строками`); else fail('таблица', `только ${preview.tableRows} строк`);
    if (preview.newNameText === expectedName) ok(`имя: «${expectedName}»`); else fail('имя', `ожидалось «${expectedName}», получено «${preview.newNameText}»`);
  }

  // ── Test 4: Restore creates new project ─────────────────────────────────────
  console.log('\n4. Восстановление создаёт проект');
  const beforeRestore = await evaluate('JSON.parse(localStorage.getItem("guru-platform-projects-v02") || "[]")');
  const preP1 = Array.isArray(beforeRestore) && beforeRestore.find(p => p.id === 'existing-p1');
  const preP2 = Array.isArray(beforeRestore) && beforeRestore.find(p => p.id === 'existing-p2');
  if (preP1 && preP2) ok('существующие проекты доступны до восстановления');
  else fail('существующие проекты до восстановления', `p1=${!!preP1}, p2=${!!preP2}`);
  const countBefore = Array.isArray(beforeRestore) ? beforeRestore.length : 0;
  await evaluate('document.getElementById("prConfirmBtn")?.click(); true');
  await waitFor('!document.getElementById("prStep3")?.hidden', 5000);

  const projects = await evaluate('JSON.parse(localStorage.getItem("guru-platform-projects-v02") || "[]")');
  const today2 = new Date();
  const expectedNameFinal = `Тест восстановления (восстановлено ${String(today2.getDate()).padStart(2,'0')}.${String(today2.getMonth()+1).padStart(2,'0')}.${today2.getFullYear()})`;

  if (Array.isArray(projects) && projects.length === countBefore + 1) ok(`список: ${countBefore} → ${projects.length}`);
  else fail('счётчик', `ожидалось ${countBefore + 1}, получено ${Array.isArray(projects) ? projects.length : 'не массив'}`);

  const restoredP = projects.find((p) => p.name === expectedNameFinal);
  if (restoredP) ok(`восстановленный проект найден: «${restoredP.name}»`);
  else fail('восстановленный проект', `не найден в списке; names=${JSON.stringify(projects.map(p=>p.name))}`);

  const orig1 = projects.find((p) => p.id === 'existing-p1');
  const orig2 = projects.find((p) => p.id === 'existing-p2');
  if (orig1 && orig2) ok('существующие проекты не затронуты');
  else fail('существующие проекты', `p1=${!!orig1}, p2=${!!orig2}`);

  // ── Test 5: Persistence after reload ────────────────────────────────────────
  console.log('\n5. Сохранение после перезагрузки');
  await evaluate('document.getElementById("prCloseSuccessBtn")?.click(); true');
  await page.call('Page.reload', {});
  await waitFor('typeof loadProjects !== "undefined" || typeof saveState !== "undefined"', 12000);
  await waitFor('!document.getElementById("projectLauncher")?.hidden', 8000);

  const projectsReload = await evaluate('JSON.parse(localStorage.getItem("guru-platform-projects-v02") || "[]")');
  if (Array.isArray(projectsReload) && projectsReload.length === projects.length) {
    ok(`${projectsReload.length} проектов после перезагрузки (не задвоились)`);
  } else {
    fail('после перезагрузки', `ожидалось ${projects.length}, получено ${Array.isArray(projectsReload) ? projectsReload.length : '?'}`);
  }
  const restoredReload = projectsReload.find((p) => p.name === expectedNameFinal);
  if (restoredReload) ok('восстановленный проект сохранился');
  else fail('проект после перезагрузки', 'не найден');

  // ── Test 6: Error on invalid JSON ────────────────────────────────────────────
  console.log('\n6. Ошибка при невалидном JSON');
  await waitFor('Boolean(document.querySelector("[data-pr-btn]"))', 3000);
  await evaluate('document.querySelector("[data-pr-btn]").click(); true');
  await waitFor('!document.getElementById("projectRestoreModal")?.hidden', 3000);

  await page.call('DOM.enable');
  const docRoot2 = await page.call('DOM.getDocument', { depth: 0 });
  const { nodeId: fileInputId2 } = await page.call('DOM.querySelector', {
    nodeId: docRoot2.root.nodeId,
    selector: '#prFileInput',
  });
  if (fileInputId2) {
    await page.call('DOM.setFileInputFiles', { nodeId: fileInputId2, files: [invalidPath] });
    await waitFor('!document.getElementById("prError")?.hidden', 5000);
    const errText = await evaluate('document.getElementById("prError")?.textContent || ""');
    if (errText) ok(`ошибка отображена: «${errText.slice(0, 60)}»`);
    else fail('ошибка', 'текст не найден');
  } else {
    fail('file input (тест ошибки)', 'nodeId = 0');
  }

} finally {
  await unlink(fixturePath).catch(() => {});
  await unlink(invalidPath).catch(() => {});
  try { await browser.call('Target.disposeBrowserContext', { browserContextId }); } catch (_) {}
  browser.close();
  page.close();
}

// ── Report ───────────────────────────────────────────────────────────────────
console.log(`\nproject-restore-browser-smoke: ${passed} PASS, ${errors.length} FAIL`);
if (errors.length) {
  errors.forEach((e) => console.error(`  ✗ ${e}`));
  process.exit(1);
}
