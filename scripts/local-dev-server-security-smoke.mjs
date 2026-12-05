// Regression check: the local dev server must serve the GURU front end and
// nothing private (secrets, .git, server code, tests, reports, dependencies),
// including via ../, encoded paths, case tricks and symlinks; and must refuse
// every route unless Host is localhost/127.0.0.1 with its own port (DNS
// rebinding). Also checks API, GPT, export guard and live reload still work.
// Starts its own server on a free temporary port; never prints file contents.
//   node scripts/local-dev-server-security-smoke.mjs
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

function freePort() {
  return new Promise((resolve, reject) => {
    const probe = net.createServer();
    probe.once('error', reject);
    probe.listen(0, '127.0.0.1', () => {
      const { port } = probe.address();
      probe.close(() => resolve(port));
    });
  });
}

// Raw request path, no client-side normalisation of ../ or %2e.
// Event streams resolve on headers (stream: true) and are closed at once.
function request(port, requestPath, { method = 'GET', headers = {}, stream = false, body } = {}) {
  return new Promise((resolve, reject) => {
    const req = http.request({ host: '127.0.0.1', port, path: requestPath, method, headers, agent: false }, res => {
      const result = { status: res.statusCode, type: res.headers['content-type'] || '' };
      if (stream && res.statusCode === 200) {
        req.destroy();
        resolve({ ...result, body: Buffer.alloc(0) });
        return;
      }
      const chunks = [];
      res.on('data', chunk => chunks.push(chunk));
      res.on('end', () => resolve({ ...result, body: Buffer.concat(chunks) }));
    });
    req.setTimeout(10000, () => req.destroy(new Error(`timeout ${requestPath}`)));
    req.on('error', reject);
    req.end(body);
  });
}
const get = (port, requestPath) => request(port, requestPath);

// Raw HTTP so malformed, missing and duplicate Host headers reach the server.
function rawStatus(port, head) {
  return new Promise((resolve, reject) => {
    const socket = net.connect(port, '127.0.0.1', () => socket.write(head));
    let data = '';
    socket.on('data', chunk => {
      data += chunk;
      if (/\r\n\r\n/.test(data)) socket.destroy();
    });
    socket.on('close', () => resolve(Number((data.match(/^HTTP\/1\.[01] (\d{3})/) || [])[1] || 0)));
    socket.on('error', reject);
    socket.setTimeout(10000, () => socket.destroy());
  });
}

function rawRequestTarget(port, target) {
  return new Promise((resolve, reject) => {
    const socket = net.connect(port, '127.0.0.1', () => {
      socket.write(`GET ${target} HTTP/1.1\r\nHost: 127.0.0.1:${port}\r\nConnection: close\r\n\r\n`);
    });
    let data = '';
    socket.on('data', chunk => { data += chunk; });
    socket.on('end', () => resolve(Number((data.match(/^HTTP\/1\.1 (\d{3})/) || [])[1] || 0)));
    socket.on('error', reject);
    socket.setTimeout(10000, () => socket.destroy(new Error('raw timeout')));
  });
}

const allowed = [
  ['/', 'text/html'],
  ['/index.html', 'text/html'],
  ['/index.html?v=1', 'text/html'],
  ['/app.js', 'text/javascript'],
  ['/build-info.js', 'text/javascript'],
  ['/gate-order.js', 'text/javascript'],
  ['/styles.css', 'text/css'],
  ['/favicon.png?v=3', ''],
  ['/prototip_roi_brown.html?embed=1', 'text/html'],
  ['/data/original-guru.csv', 'text/csv'],
];

const denied = [
  // secrets and dot-folders
  '/.env', '/.env.local', '/.env.example', '/.ENV.LOCAL', '/%2eenv.local', '/%2Eenv%2Elocal',
  '/.git/config', '/.git/HEAD', '/%2egit/config', '/.GIT/config', '/.gitignore', '/.vercelignore',
  '/.vercel/project.json', '/.claude/settings.local.json', '/.DS_Store',
  '/.worktrees/group-save-fix/app.js', '/.guru-backups/',
  // server code, configs, tests, reports, dependencies
  '/package.json', '/package-lock.json', '/vercel.json', '/local-dev-server.js', '/LOCAL-DEV-SERVER.JS',
  '/gpt-fill-server.cjs', '/supabase_workspace_setup.sql', '/supabase_workspace_egress_migration.sql',
  '/README.md', '/start.sh', '/scripts/build-version.cjs', '/Scripts/stamp-build.mjs',
  '/scripts/check-interface-color-policy.mjs', '/node_modules/xlsx/package.json', '/NODE_MODULES/xlsx/package.json',
  '/artifacts/interaction-performance-20261112.md',
  // traversal: plain, encoded, double-encoded, backslash, NUL, sibling-prefix, absolute
  '/../package.json', '/..%2f..%2f..%2fetc%2fpasswd', '/%2e%2e/%2e%2e/%2e%2e/etc/passwd',
  '/%2e%2e%2f%2e%2e%2fetc%2fpasswd', '/..%2Fguru-platform%2Fapp.js', '/..%2Fguru-platform-probe%2Fx.js',
  '/data/..%2f.env.local', '/data/%2e%2e/.env.local', '/index.html/..%2f.env.local',
  '/%252e%252e%252fetc%252fpasswd', '/..%5c..%5cetc%5cpasswd', '/data%5c..%5c.env.local',
  '/app.js%00.png', '/%2fetc%2fpasswd', '//etc/passwd', '/data/', '/data',
  // malformed encoding must not crash the server
  '/%E0%A4%A', '/%', '/%zz.js',
];

const probeTag = `zz-security-probe-${process.pid}`;
const outsideDir = fs.mkdtempSync(path.join(os.tmpdir(), 'guru-security-'));
fs.writeFileSync(path.join(outsideDir, 'outside.png'), 'outside-root');
fs.writeFileSync(path.join(outsideDir, 'outside.js'), 'outside-root');
// Extensions chosen so the running servers' live-reload watcher ignores them.
const links = {
  [`${probeTag}-outside.png`]: path.join(outsideDir, 'outside.png'),
  [`${probeTag}-dotfile.png`]: path.join(root, '.gitignore'),
  [`${probeTag}-dir`]: outsideDir,
};
const symlinkCases = [`/${probeTag}-outside.png`, `/${probeTag}-dotfile.png`, `/${probeTag}-dir/outside.js`];

const failures = [];
let checks = 0;
let hostSummary = '';
const expect = (ok, message) => { checks += 1; if (!ok) failures.push(message); };

const port = await freePort();
const child = spawn(process.execPath, ['local-dev-server.js'], {
  cwd: root,
  env: { ...process.env, PORT: String(port), LIVE_RELOAD: '1' },
  stdio: ['ignore', 'pipe', 'pipe'],
});
let serverLog = '';
child.stdout.on('data', chunk => { serverLog += chunk; });
child.stderr.on('data', chunk => { serverLog += chunk; });

try {
  for (const [name, target] of Object.entries(links)) fs.symlinkSync(target, path.join(root, name));

  const started = Date.now();
  while (!serverLog.includes('GURU local dev server:')) {
    if (child.exitCode !== null || Date.now() - started > 15000) throw new Error('server did not start');
    await new Promise(resolve => setTimeout(resolve, 50));
  }

  for (const [requestPath, type] of allowed) {
    const res = await get(port, requestPath);
    expect(res.status === 200 && res.body.length > 0, `allowed ${requestPath} -> ${res.status}`);
    if (type) expect(res.type.startsWith(type), `allowed ${requestPath} content-type ${res.type}`);
  }
  const index = (await get(port, '/')).body.toString('utf8');
  expect(index.includes('app.js') && index.includes('<script'), 'index.html renders with scripts');

  const buildId = await get(port, '/__build-id');
  expect(buildId.status === 200 && buildId.body.length > 0, `/__build-id -> ${buildId.status}`);
  const api = await get(port, '/api/zz-not-a-route');
  expect(api.status === 404 && api.body.toString().includes('api_not_found'), `api routing -> ${api.status}`);
  // API handlers are executed, never served as source.
  for (const requestPath of ['/api/gpt.js', '/api/workspace-sync.js', '/api/..%2f.env.local']) {
    const res = await get(port, requestPath);
    expect(res.status === 404 && !/process\.env|module\.exports/.test(res.body.toString()), `api source ${requestPath} -> ${res.status}`);
  }

  for (const requestPath of [...denied, ...symlinkCases]) {
    const res = await get(port, requestPath);
    expect(res.status === 404 && res.body.toString() === 'Not found', `denied ${requestPath} -> ${res.status}`);
  }

  expect(await rawRequestTarget(port, 'http://a:b/') === 400, 'invalid request target -> 400');
  // ---- Host header (DNS rebinding) ----
  const allowedHosts = [`localhost:${port}`, `127.0.0.1:${port}`, `LOCALHOST:${port}`, `LocalHost:${port}`];
  const deniedHosts = [
    'evil.com', `evil.com:${port}`, 'localhost', '127.0.0.1', 'localhost:80', `localhost:${port + 1}`,
    `127.0.0.1:${port + 1}`, `127.0.0.2:${port}`, `0.0.0.0:${port}`, `[::1]:${port}`, `localhost.:${port}`,
    `LOCALHOST.:${port}`, `evil.localhost:${port}`, `localhost.evil.com:${port}`, `127.0.0.1.nip.io:${port}`,
    `user@localhost:${port}`, `localhost:${port}@evil.com`, `localhost:0${port}`, `localhost:${port}x`,
    `localhost:${port}/`, `localhost:${port},evil.com`, `localhost :${port}`, `2130706433:${port}`,
    `0x7f000001:${port}`, `127.1:${port}`,
  ];
  const routes = [
    ['GET', '/', {}], ['GET', '/app.js', {}], ['GET', '/__build-id', {}], ['GET', '/.env.local', {}],
    ['GET', '/api/gpt', {}], ['GET', '/api/zz-not-a-route', {}], ['GET', '/__live-reload', {}],
    ['GET', '/__guru-gpt-fill?progress=zz-probe', { 'x-guru-gpt-fill': '1' }],
    ['POST', '/__guru-save-export', { 'x-guru-export': '1' }],
  ];
  for (const host of deniedHosts) {
    for (const [method, routePath, extra] of routes) {
      const res = await request(port, routePath, { method, headers: { Host: host, ...extra } });
      expect(res.status === 403 && res.body.toString() === 'Forbidden host', `host "${host}" ${method} ${routePath} -> ${res.status}`);
    }
  }
  hostSummary = `${deniedHosts.length} denied hosts x ${routes.length} routes, ${allowedHosts.length} allowed hosts`;
  for (const host of allowedHosts) {
    const res = await request(port, '/', { headers: { Host: host } });
    expect(res.status === 200 && res.type.startsWith('text/html'), `allowed host "${host}" -> ${res.status}`);
  }
  const http10NoHost = await rawStatus(port, 'GET / HTTP/1.0\r\n\r\n');
  expect(http10NoHost === 403, `HTTP/1.0 without Host -> ${http10NoHost}`);
  const http11NoHost = await rawStatus(port, 'GET / HTTP/1.1\r\nConnection: close\r\n\r\n');
  expect(http11NoHost === 400 || http11NoHost === 403, `HTTP/1.1 without Host -> ${http11NoHost}`);
  // Node's client substitutes its own Host for an empty one, so send it raw.
  const emptyHost = await rawStatus(port, 'GET / HTTP/1.1\r\nHost: \r\nConnection: close\r\n\r\n');
  expect(emptyHost === 400 || emptyHost === 403, `empty Host -> ${emptyHost}`);
  const duplicateHost = await rawStatus(port, `GET / HTTP/1.1\r\nHost: evil.com\r\nHost: localhost:${port}\r\nConnection: close\r\n\r\n`);
  expect(duplicateHost === 400 || duplicateHost === 403, `duplicate Host (evil first) -> ${duplicateHost}`);

  // ---- existing features still work for the real host ----
  const self = { Host: `localhost:${port}` };
  const origin = `http://localhost:${port}`;
  const apiGpt = await request(port, '/api/gpt', { headers: self });
  expect(apiGpt.status === 200 && apiGpt.body.toString().includes('method_not_allowed'), `API handler runs -> ${apiGpt.status}`);
  const gptProgress = await request(port, '/__guru-gpt-fill?progress=zz-probe', { headers: { ...self, 'x-guru-gpt-fill': '1' } });
  expect(gptProgress.status === 200 && gptProgress.type.startsWith('application/json'), `GPT progress -> ${gptProgress.status}`);
  // Invalid JSON stops before any GPT call; proves Host + Origin checks pass for the page itself.
  const gptSameOrigin = await request(port, '/__guru-gpt-fill', { method: 'POST', body: 'not-json', headers: { ...self, Origin: origin, 'x-guru-gpt-fill': '1' } });
  expect(gptSameOrigin.status === 400 && gptSameOrigin.body.toString().includes('invalid_json'), `GPT same-origin reaches body check -> ${gptSameOrigin.status}`);
  const gptForeign = await request(port, '/__guru-gpt-fill', { method: 'POST', body: 'not-json', headers: { ...self, Origin: 'http://evil.com', 'x-guru-gpt-fill': '1' } });
  expect(gptForeign.status === 403 && gptForeign.body.toString().includes('foreign_origin'), `GPT foreign origin -> ${gptForeign.status}`);
  // No name: rejected before anything is written to ~/Downloads.
  const exportSameOrigin = await request(port, '/__guru-save-export', { method: 'POST', headers: { ...self, Origin: origin, 'x-guru-export': '1' } });
  expect(exportSameOrigin.status === 400 && exportSameOrigin.body.toString().includes('invalid_name'), `export same-origin reaches name check -> ${exportSameOrigin.status}`);
  const exportForeign = await request(port, '/__guru-save-export', { method: 'POST', headers: { ...self, Origin: 'http://evil.com', 'x-guru-export': '1' } });
  expect(exportForeign.status === 403 && exportForeign.body.toString().includes('foreign_origin'), `export foreign origin -> ${exportForeign.status}`);

  // Live reload: script injected, stream opens, a watched file change sends "reload".
  const indexWithReload = (await request(port, '/', { headers: self })).body.toString();
  expect(indexWithReload.includes('/__live-reload'), 'live reload script injected');
  const reloadReceived = await new Promise(resolve => {
    const socket = net.connect(port, '127.0.0.1', () => {
      socket.write(`GET /__live-reload HTTP/1.1\r\nHost: localhost:${port}\r\nAccept: text/event-stream\r\n\r\n`);
    });
    let data = '';
    let touched = false;
    const done = result => { clearTimeout(timer); socket.destroy(); resolve(result); };
    const timer = setTimeout(() => done(false), 8000);
    socket.on('data', chunk => {
      data += chunk;
      if (!touched && data.includes('retry:')) {
        touched = true;
        setTimeout(() => fs.writeFileSync(path.join(root, `${probeTag}-reload.json`), '{}'), 300);
      }
      if (data.includes('event: reload')) done(true);
    });
    socket.on('error', () => done(false));
  });
  expect(reloadReceived, 'live reload event delivered');

  expect(child.exitCode === null, 'server survived malformed requests');
  expect((await get(port, '/app.js')).status === 200, 'server still serves after attacks');
} catch (error) {
  failures.push(`fatal: ${error.message}`);
} finally {
  child.kill();
  fs.rmSync(path.join(root, `${probeTag}-reload.json`), { force: true });
  for (const name of Object.keys(links)) fs.rmSync(path.join(root, name), { force: true });
  fs.rmSync(outsideDir, { recursive: true, force: true });
}

const leftovers = fs.readdirSync(root).filter(name => name.startsWith(probeTag));
expect(leftovers.length === 0, `probe symlinks left behind: ${leftovers.join(', ')}`);

if (failures.length) {
  console.error(`FAIL local-dev-server security: ${failures.length} of ${checks} checks`);
  failures.forEach(message => console.error(`  - ${message}`));
  process.exit(1);
}
console.log(`PASS local-dev-server security: ${checks} checks (${allowed.length} allowed paths, ${denied.length + symlinkCases.length} denied paths, ${hostSummary})`);
