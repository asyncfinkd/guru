#!/usr/bin/env node
// GURU browser smoke runner — управляет тестовым сервером и Chrome.
//
// Использование:
//   node scripts/browser-smoke.mjs [--port=3777] [--cdp=9444]
//
// Требования к Chrome (sandbox Claude Code блокирует автозапуск через /var/folders):
//   Запустите Chrome вручную перед этим скриптом:
//     "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
//       --headless=new --user-data-dir=/tmp/guru-chrome-test \
//       --remote-debugging-port=9444 --no-first-run --disable-default-apps &
//   Или добавьте /var/folders/.../T/ в sandbox write allowlist (/update-config).

import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const args = Object.fromEntries(
  process.argv.slice(2)
    .filter((a) => a.startsWith('--'))
    .map((a) => { const [k, v = '1'] = a.slice(2).split('='); return [k, v]; })
);

const TEST_PORT = args.port || '3777';
const CDP_PORT = args.cdp || '9444';
const CHROME_PATH = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const CHROME_DIR = '/private/tmp/guru-chrome-test';

// ── Helpers ─────────────────────────────────────────────────────────────────

const wait = (ms) => new Promise((r) => setTimeout(r, ms));

async function isChromeUp(port, retries = 15) {
  for (let i = 0; i < retries; i++) {
    try {
      const r = await fetch(`http://127.0.0.1:${port}/json/version`);
      if (r.ok) return true;
    } catch (_) {}
    await wait(300);
  }
  return false;
}

async function isPortFree(port) {
  try {
    await fetch(`http://127.0.0.1:${port}/`);
    return false;
  } catch (_) {
    return true;
  }
}

// ── Chrome ────────────────────────────────────────────────────────────────────

let chromeLaunched = false;
let chromeProc = null;

if (!(await isChromeUp(CDP_PORT, 1))) {
  console.log(`Chrome not running on port ${CDP_PORT}, attempting auto-launch…`);
  chromeProc = spawn(CHROME_PATH, [
    '--headless=new',
    `--user-data-dir=${CHROME_DIR}`,
    `--remote-debugging-port=${CDP_PORT}`,
    '--no-first-run',
    '--disable-default-apps',
    '--disable-background-networking',
    '--disable-sync',
    '--disable-extensions',
    '--no-sandbox',
    'about:blank',
  ], { stdio: ['ignore', 'pipe', 'pipe'], detached: false });
  chromeProc.stderr?.on('data', () => {});
  chromeProc.stdout?.on('data', () => {});
  chromeProc.on('exit', (code) => {
    if (code !== 0 && code !== null) {
      console.error(`\nChrome exited with code ${code}.`);
      console.error('Sandbox blocks /var/folders (macOS ProcessSingleton).');
      console.error('Fix: add your macOS temp dir to Claude Code write allowlist (/update-config),');
      console.error(`or run Chrome manually: "${CHROME_PATH}" --headless=new --user-data-dir=/tmp/guru-chrome-test --remote-debugging-port=${CDP_PORT} --no-first-run &`);
    }
  });
  chromeLaunched = true;
  if (!(await isChromeUp(CDP_PORT, 20))) {
    if (chromeProc) chromeProc.kill();
    console.error(`\nChrome не запустился на порту ${CDP_PORT}.`);
    console.error(`Запустите Chrome вручную:`);
    console.error(`  "${CHROME_PATH}" --headless=new --user-data-dir=/tmp/guru-chrome-test --remote-debugging-port=${CDP_PORT} --no-first-run &`);
    console.error(`Затем: GURU_CHROME_DEBUG_PORT=${CDP_PORT} node scripts/browser-smoke.mjs`);
    process.exit(1);
  }
  console.log(`Chrome ready on port ${CDP_PORT}`);
} else {
  console.log(`Chrome already running on port ${CDP_PORT}`);
}

// ── Test server ───────────────────────────────────────────────────────────────

if (!(await isPortFree(TEST_PORT))) {
  console.error(`Port ${TEST_PORT} already in use. Use --port=NNNN to pick another.`);
  if (chromeLaunched && chromeProc) chromeProc.kill();
  process.exit(1);
}

console.log(`Starting test server on port ${TEST_PORT}…`);
const server = spawn('node', ['local-dev-server.js'], {
  cwd: root,
  env: { ...process.env, PORT: TEST_PORT, LIVE_RELOAD: '0' },
  stdio: ['ignore', 'pipe', 'pipe'],
});

const serverReady = new Promise((resolve, reject) => {
  const timer = setTimeout(() => reject(new Error('Test server startup timeout')), 15000);
  server.stdout.on('data', (d) => {
    if (d.toString().includes('GURU local dev server:')) { clearTimeout(timer); resolve(); }
  });
  server.on('error', (e) => { clearTimeout(timer); reject(e); });
  server.on('exit', (code) => { clearTimeout(timer); if (code) reject(new Error(`Server exited ${code}`)); });
});

try {
  await serverReady;
} catch (e) {
  console.error('Test server failed:', e.message);
  server.kill();
  if (chromeLaunched && chromeProc) chromeProc.kill();
  process.exit(1);
}
console.log(`Test server ready at http://127.0.0.1:${TEST_PORT}/`);

// ── Run tests ─────────────────────────────────────────────────────────────────

let exitCode = 0;
try {
  const test = spawn('node', [join(root, 'scripts/project-restore-browser-smoke.mjs')], {
    env: {
      ...process.env,
      GURU_CHROME_DEBUG_PORT: CDP_PORT,
      GURU_APP_URL: `http://127.0.0.1:${TEST_PORT}/`,
    },
    stdio: 'inherit',
  });
  exitCode = await new Promise((resolve) => test.on('exit', resolve));
} catch (e) {
  console.error('Test run error:', e.message);
  exitCode = 1;
} finally {
  server.kill();
  if (chromeLaunched && chromeProc) chromeProc.kill();
}

process.exit(exitCode);
