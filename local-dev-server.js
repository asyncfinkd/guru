const fs = require('fs');
const http = require('http');
const os = require('os');
const path = require('path');
const { readUtf8RequestBody } = require('./text-integrity.js');
// GPT-сервер подхватывает свои изменения без перезапуска npm run dev: модуль
// перечитывается, когда файл изменился и предыдущая версия не выполняет запрос.
// Иначе страница с новым кодом говорила бы со старым сервером.
const gptFillServerPath = require.resolve('./gpt-fill-server.cjs');
let gptFillServer = require(gptFillServerPath);
let gptFillServerMtime = fs.statSync(gptFillServerPath).mtimeMs;
function currentGptFillServer() {
  try {
    const mtime = fs.statSync(gptFillServerPath).mtimeMs;
    if (mtime !== gptFillServerMtime && !gptFillServer.isBusy?.()) {
      delete require.cache[gptFillServerPath];
      gptFillServer = require(gptFillServerPath);
      gptFillServerMtime = mtime;
      console.log('GPT server module reloaded.');
    }
  } catch (error) {
    console.warn(`GPT server module was not reloaded: ${error.message}`);
  }
  return gptFillServer;
}
const { currentBuildVersion, renderIndex, renderBuildInfo } = require('./scripts/build-version.cjs');

const { createWorkspaceUpdate, route: workspaceUpdateRoute } = require('./workspace-update.cjs');
const root = __dirname;
const port = Number(process.env.PORT || 3000);
const liveReloadEnabled = process.env.LIVE_RELOAD === '1';
const liveReloadClients = new Set();
const liveReloadExtensions = new Set(['.html', '.css', '.js', '.json']);
const ignoredLiveReloadDirs = new Set(['.git', 'node_modules']);

function currentBuildId() {
  return currentBuildVersion();
}

const liveReloadScript = `
<script>
(() => {
  if (!("EventSource" in window)) return;
  const source = new EventSource("/__live-reload");
  // Wait for a running project save before reloading (see guruReloadAfterSave).
  const reload = () => {
    const update = window.guruReloadAfterSave;
    if (typeof update === "function" && update.requiresConfirmedCommit === true)
      return update();
    return false;
  };
  let opened = false;
  source.addEventListener("open", () => {
    if (opened) reload();
    opened = true;
  });
  source.addEventListener("reload", reload);
})();
</script>`;

const contentTypes = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.csv': 'text/csv; charset=utf-8'
};

function loadEnvFile(fileName) {
  const filePath = path.join(root, fileName);
  if (!fs.existsSync(filePath)) return;
  let lines;
  try {
    lines = fs.readFileSync(filePath, 'utf8').split(/\r?\n/);
  } catch (e) {
    if (e.code === 'EPERM' || e.code === 'EACCES') return;
    throw e;
  }
  lines.forEach(line => {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith('#')) return;
    const match = trimmed.match(/^([A-Za-z_][A-Za-z0-9_]*)=(.*)$/);
    if (!match) return;
    const key = match[1];
    let value = match[2].trim();
    if ((value.startsWith('"') && value.endsWith('"')) || (value.startsWith("'") && value.endsWith("'"))) {
      value = value.slice(1, -1);
    }
    if (process.env[key] === undefined) process.env[key] = value;
  });
}

loadEnvFile('.env');
loadEnvFile('.env.local');

function sendJson(res, statusCode, payload) {
  res.statusCode = statusCode;
  res.setHeader('Content-Type', 'application/json; charset=utf-8');
  res.end(JSON.stringify(payload));
}

// «Экспорт всего проекта» in local mode: the page posts the finished JSON
// here and the file is written into ~/Downloads. Embedded browser panes can
// leave a blob download as an unfinished temporary file; this path reports
// the real file name, location and byte count back to the page. Existing
// files are never overwritten. Same-origin requests only.
function saveProjectExport(req, res, url) {
  if (req.method !== 'POST' || req.headers['x-guru-export'] !== '1') {
    sendJson(res, 400, { ok: false, error: 'bad_request' });
    return;
  }
  const origin = req.headers.origin;
  if (origin && origin !== `http://${req.headers.host}`) {
    sendJson(res, 403, { ok: false, error: 'foreign_origin' });
    return;
  }
  const requested = path.basename(String(url.searchParams.get('name') || ''));
  if (!/^guru-project-[\p{L}\p{N}._-]+\.json$/u.test(requested)) {
    sendJson(res, 400, { ok: false, error: 'invalid_name' });
    return;
  }
  const directory = path.join(os.homedir(), 'Downloads');
  const stem = requested.slice(0, -'.json'.length);
  let target = path.join(directory, requested);
  for (let index = 1; fs.existsSync(target); index += 1)
    target = path.join(directory, `${stem} (${index}).json`);
  const temporary = `${target}.part`;
  let bytes = 0;
  let failed = false;
  const fail = (error) => {
    if (failed) return;
    failed = true;
    fs.rm(temporary, { force: true }, () => {});
    sendJson(res, 500, { ok: false, error: error?.message || 'write_failed' });
  };
  fs.mkdirSync(directory, { recursive: true });
  const output = fs.createWriteStream(temporary, { flags: 'wx' });
  req.on('data', (chunk) => { bytes += chunk.length; });
  req.on('error', fail);
  output.on('error', fail);
  output.on('finish', () => {
    if (failed) return;
    try {
      fs.renameSync(temporary, target);
      sendJson(res, 200, { ok: true, path: target, name: path.basename(target), bytes });
    } catch (error) {
      fail(error);
    }
  });
  req.pipe(output);
}

function serveLiveReload(req, res) {
  res.writeHead(200, {
    'Content-Type': 'text/event-stream; charset=utf-8',
    'Cache-Control': 'no-cache, no-transform',
    Connection: 'keep-alive'
  });
  res.write('retry: 1000\n\n');

  liveReloadClients.add(res);
  const heartbeat = setInterval(() => {
    res.write(': heartbeat\n\n');
  }, 15000);

  req.on('close', () => {
    clearInterval(heartbeat);
    liveReloadClients.delete(res);
  });
}

function notifyLiveReloadClients() {
  const payload = `event: reload\ndata: ${Date.now()}\n\n`;
  liveReloadClients.forEach(client => {
    client.write(payload);
  });
}

function shouldLiveReload(fileName) {
  if (!fileName) return false;
  const parts = path.normalize(String(fileName)).split(path.sep);
  if (parts.some(part => ignoredLiveReloadDirs.has(part))) return false;
  return liveReloadExtensions.has(path.extname(String(fileName)));
}

function injectLiveReloadScript(html) {
  if (html.includes('/__live-reload')) return html;
  if (html.includes('</body>')) {
    return html.replace('</body>', `${liveReloadScript}\n</body>`);
  }
  return `${html}\n${liveReloadScript}`;
}

function startLiveReloadWatcher() {
  if (!liveReloadEnabled) return;

  let reloadTimer = null;
  try {
    const watcher = fs.watch(root, { recursive: true }, (_eventType, fileName) => {
      if (!shouldLiveReload(fileName)) return;
      clearTimeout(reloadTimer);
      reloadTimer = setTimeout(notifyLiveReloadClients, 150);
    });
    watcher.on('error', (error) => {
      console.warn(`Live reload watcher error: ${error.message}`);
      watcher.close();
    });
    console.log('Live reload enabled for HTML/CSS/JS/JSON changes.');
  } catch (error) {
    console.warn(`Live reload watcher unavailable: ${error.message}`);
  }
}

function decorateResponse(res) {
  res.status = code => {
    res.statusCode = code;
    return res;
  };
  res.json = payload => {
    res.setHeader('Content-Type', 'application/json; charset=utf-8');
    res.end(JSON.stringify(payload));
    return res;
  };
  res.redirect = (code, location) => {
    res.statusCode = code;
    res.setHeader('Location', location);
    res.end();
    return res;
  };
}

async function serveApi(req, res, url) {
  const route = path.basename(url.pathname);
  const file = path.join(root, 'api', `${route}.js`);
  if (!fs.existsSync(file)) {
    sendJson(res, 404, { ok: false, error: 'api_not_found', route: url.pathname });
    return;
  }

  decorateResponse(res);
  req.query = Object.fromEntries(url.searchParams.entries());
  let rawBody;
  try { rawBody = await readUtf8RequestBody(req); }
  catch (_) {
    sendJson(res, 400, { ok: false, error: 'invalid_utf8' });
    return;
  }
  try {
    req.body = rawBody ? JSON.parse(rawBody) : {};
  } catch (_) {
    sendJson(res, 400, { ok: false, error: 'invalid_json' });
    return;
  }

  try {
    delete require.cache[require.resolve(file)];
    await require(file)(req, res);
  } catch (error) {
    sendJson(res, 500, { ok: false, error: 'local_server_exception', detail: error.message });
  }
}

// Static files: only public front-end assets inside the project folder.
// Secrets (.env*), .git and other dot-folders, server code, tests, reports
// and dependencies are never served. Checked case-insensitively (macOS) and
// again after resolving symlinks. Anything refused looks like a missing file.
const staticRootReal = fs.realpathSync(root);
const publicStaticExtensions = new Set([
  '.html', '.js', '.css', '.csv', '.png', '.jpg', '.jpeg', '.gif', '.svg', '.webp', '.ico', '.woff', '.woff2'
]);
const privateStaticDirs = new Set(['api', 'artifacts', 'node_modules', 'scripts']);
const privateStaticFiles = new Set(['local-dev-server.js']);

function isPublicStaticPath(segments) {
  if (!segments.length) return false;
  if (segments.some(segment => !segment || segment.startsWith('.') || /[\\\0:]/.test(segment))) return false;
  const lower = segments.map(segment => segment.toLowerCase());
  if (privateStaticDirs.has(lower[0])) return false;
  if (lower.length === 1 && privateStaticFiles.has(lower[0])) return false;
  return publicStaticExtensions.has(path.extname(lower[lower.length - 1]));
}

function sendNotFound(res) {
  res.statusCode = 404;
  res.end('Not found');
}

function serveStatic(req, res, url) {
  let relativePath;
  try {
    relativePath = url.pathname === '/' ? '/index.html' : decodeURIComponent(url.pathname);
  } catch (_) {
    sendNotFound(res);
    return;
  }
  const segments = relativePath.split('/').slice(1);
  if (!isPublicStaticPath(segments)) {
    sendNotFound(res);
    return;
  }
  const requestedPath = path.join(staticRootReal, ...segments);

  fs.realpath(requestedPath, (realpathError, filePath) => {
    const insideRoot = !realpathError && filePath.startsWith(staticRootReal + path.sep);
    if (!insideRoot || !isPublicStaticPath(path.relative(staticRootReal, filePath).split(path.sep))) {
      sendNotFound(res);
      return;
    }
    serveStaticFile(res, relativePath, filePath);
  });
}

function serveStaticFile(res, relativePath, filePath) {
  const updateAtRequest = workspaceUpdate.generation();
  fs.readFile(filePath, (error, data) => {
    if (workspaceUpdate.applying() || workspaceUpdate.generation() !== updateAtRequest) {
      res.setHeader('Cache-Control', 'no-store');
      sendJson(res, 503, { error: 'GURU updates the verified bundle' });
      return;
    }
    if (error) {
      res.statusCode = 404;
      res.end('Not found');
      return;
    }
    res.setHeader('Content-Type', contentTypes[path.extname(filePath)] || 'application/octet-stream');
    res.setHeader('Cache-Control', 'no-store');
    if (relativePath === '/index.html') {
      const html = renderIndex(data.toString('utf8'), currentBuildVersion());
      res.end(liveReloadEnabled ? injectLiveReloadScript(html) : html);
      return;
    }
    if (relativePath === '/build-info.js') {
      res.end(renderBuildInfo(data.toString('utf8'), currentBuildVersion()));
      return;
    }
    res.end(data);
  });
}

startLiveReloadWatcher();

// DNS rebinding protection: a request is handled only when it is addressed
// to this server as localhost or 127.0.0.1 with the port it actually listens
// on. Checked before every route (static files, API, export, GPT, reload).
function isAllowedHost(hostHeader) {
  if (typeof hostHeader !== 'string') return false;
  const actualPort = server.address()?.port || port;
  const host = hostHeader.toLowerCase();
  return host === `localhost:${actualPort}` || host === `127.0.0.1:${actualPort}`;
}

const workspaceUpdate = createWorkspaceUpdate(root, currentBuildId, sendJson, { sourceOnly: !liveReloadEnabled });
const server = http.createServer((req, res) => {
  if (!isAllowedHost(req.headers.host)) {
    res.statusCode = 403;
    res.setHeader('Content-Type', 'text/plain; charset=utf-8');
    res.end('Forbidden host');
    return;
  }
  let url;
  try {
    url = new URL(req.url, `http://localhost:${port}`);
  } catch (_) {
    res.statusCode = 400;
    res.end('Bad request');
    return;
  }
  if (url.pathname === workspaceUpdateRoute) {
    void workspaceUpdate.handle(req, res);
    return;
  }
  const startup = req.headers['x-guru-bundle-startup'] === '1';
  const browserFetch = req.headers['sec-fetch-dest'] === 'empty';
  // Older documents poll the build, then fall back to fetching the HTML.
  // Neither request may trigger a reload in the local files-only mode.
  if (!liveReloadEnabled && !startup && browserFetch &&
      ['/__build-id', '/', '/index.html'].includes(url.pathname)) {
    res.writeHead(204, { 'Cache-Control': 'no-store' });
    res.end();
    return;
  }
  if (url.pathname === '/__build-id') {
    if (startup && workspaceUpdate.applying()) {
      res.writeHead(503, { 'Cache-Control': 'no-store', 'Retry-After': '1' });
      res.end();
      return;
    }
    const headers = { 'Content-Type': 'text/plain; charset=utf-8', 'Cache-Control': 'no-store' };
    if (!liveReloadEnabled) headers['X-GURU-Apply-Mode'] = 'files-only';
    res.writeHead(200, headers);
    res.end(workspaceUpdate.visibleBuild());
    return;
  }
  if (url.pathname === '/__live-reload') {
    if (liveReloadEnabled) serveLiveReload(req, res);
    else { res.writeHead(204, { 'Cache-Control': 'no-store' }); res.end(); }
    return;
  }
  if (url.pathname === '/__guru-save-export') {
    saveProjectExport(req, res, url);
    return;
  }
  if (url.pathname === '/__guru-gpt-fill') {
    currentGptFillServer().handleGptFill(req, res, url, sendJson);
    return;
  }
  if (url.pathname.startsWith('/api/')) {
    serveApi(req, res, url);
    return;
  }
  if (workspaceUpdate.applying()) {
    res.setHeader('Cache-Control', 'no-store');
    sendJson(res, 503, { error: 'GURU updates the verified bundle' });
    return;
  }
  if (/\.(?:js|css)$/.test(url.pathname) && url.pathname !== '/build-info.js' &&
      workspaceUpdate.superseded(url.searchParams.get('v'))) {
    res.setHeader('Cache-Control', 'no-store');
    sendJson(res, 409, { error: 'GURU asset version has been superseded' });
    return;
  }
  serveStatic(req, res, url);
});

server.on('error', error => {
  if (error.code === 'EADDRINUSE') {
    console.error(`Cannot start GURU on http://localhost:${port}: this port is already in use.`);
    console.error('Stop the old static server on this port, then run npm run dev again.');
    return;
  }
  console.error(`GURU local dev server failed to start: ${error.message}`);
});

server.listen(port, '127.0.0.1', () => {
  console.log(`GURU local dev server: http://localhost:${port}`);
});
