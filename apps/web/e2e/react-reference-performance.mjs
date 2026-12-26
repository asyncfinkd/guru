import assert from 'node:assert/strict';
import { readFile, readdir, mkdir, writeFile } from 'node:fs/promises';
import { platform, arch, cpus, totalmem } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync, brotliCompressSync } from 'node:zlib';
import { chromium } from 'playwright';

// Run against a production-style `vite build` and its local preview
// with an isolated, synthetic API account, never a production installation.
const origin = new URL(
  process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5187',
);
assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
assert(process.env.GURU_REFERENCE_FIXTURE, 'Set GURU_REFERENCE_FIXTURE');
assert(process.env.GURU_REFERENCE_OUTPUT, 'Set GURU_REFERENCE_OUTPUT');
const fixture = JSON.parse(
  await readFile(process.env.GURU_REFERENCE_FIXTURE, 'utf8'),
);
const output = process.env.GURU_REFERENCE_OUTPUT;
const dist = process.env.GURU_REFERENCE_DIST
  ? resolve(process.env.GURU_REFERENCE_DIST)
  : fileURLToPath(new URL('../dist/', import.meta.url));
const frontend = process.env.GURU_REFERENCE_FRONTEND ?? 'react';
assert(['react', 'rust'].includes(frontend));
const runs = Number(process.env.GURU_REFERENCE_RUNS ?? 3);
assert(Number.isInteger(runs) && runs >= 1);
const root = `/projects/${fixture.projectId}`;
const routes = [
  'starting-point',
  'analytics',
  'traffic-readiness',
  'implementation',
  'evaluation',
  'forecasting',
  'reports',
  'passport',
];
const round = (n) => Math.round(n * 10) / 10;

async function bundle(initialRequests) {
  const files = new Set(['index.html']);
  for (const { url } of initialRequests) {
    const parsed = new URL(url);
    if (
      parsed.origin !== origin.origin ||
      (!parsed.pathname.startsWith('/assets/') &&
        parsed.pathname !== '/version.json' &&
        (frontend !== 'rust' || !/\.(?:js|css|wasm)$/.test(parsed.pathname)))
    )
      continue;
    files.add(parsed.pathname.slice(1));
  }
  // Capture static HTML/CSS references too, even if a browser did not need
  // the asset for this viewport. Dynamic lazy chunks belong to full inventory.
  for (const file of files) {
    if (!/\.(css|html)$/.test(file)) continue;
    const data = await readFile(join(dist, file), 'utf8');
    const references = data.matchAll(
      /(?:url\(\s*|(?:src|href)=["'])([^"'()\s>]+|["'][^"']+["'])/g,
    );
    for (const [, raw] of references) {
      const source = raw.replace(/^["']|["']$/g, '');
      if (/^(data:|https?:|\/\/|#)/.test(source)) continue;
      const safe = new URL(
        source,
        `http://assets.local/${file}`,
      ).pathname.slice(1);
      try {
        await readFile(join(dist, safe));
        files.add(safe);
      } catch {
        /* Non-asset links and inline refs. */
      }
    }
  }
  const inventory = [];
  for (const entry of await readdir(dist, {
    recursive: true,
    withFileTypes: true,
  })) {
    if (!entry.isFile() || entry.name === 'manifest.json') continue;
    const file = relative(dist, join(entry.parentPath, entry.name));
    const data = await readFile(join(dist, file));
    inventory.push({
      file,
      initial: files.has(file),
      raw: data.length,
      gzip: gzipSync(data, { level: 9 }).length,
      brotli: brotliCompressSync(data).length,
    });
  }
  inventory.sort((a, b) => a.file.localeCompare(b.file));
  const records = inventory.filter((record) => record.initial);
  assert(records.some((record) => record.file.endsWith('.js')));
  assert(records.some((record) => record.file.endsWith('.css')));
  if (frontend === 'rust') {
    assert(records.some((record) => record.file.endsWith('.wasm')));
  }
  const totals = (filter) =>
    Object.fromEntries(
      ['raw', 'gzip', 'brotli'].map((key) => [
        key,
        records.filter(filter).reduce((sum, record) => sum + record[key], 0),
      ]),
    );
  return {
    files: records,
    fullInventory: inventory,
    javascript: totals((a) => a.file.endsWith('.js')),
    css: totals((a) => a.file.endsWith('.css')),
    wasm: totals((a) => a.file.endsWith('.wasm')),
    assets: totals((a) => !/\.(js|css|wasm|html)$/.test(a.file)),
    all: totals(() => true),
  };
}

function observe(page) {
  const requests = [];
  const pending = new Set();
  const errors = [];
  let lastActivity = performance.now();
  page.on('request', (req) => {
    requests.push({
      method: req.method(),
      url: req.url(),
      type: req.resourceType(),
    });
    pending.add(req);
    lastActivity = performance.now();
  });
  const done = (req) => {
    pending.delete(req);
    lastActivity = performance.now();
  };
  page.on('requestfinished', done);
  page.on('requestfailed', (req) => {
    done(req);
    errors.push({
      type: 'requestfailed',
      url: req.url(),
      text: req.failure()?.errorText,
    });
  });
  page.on('pageerror', (err) =>
    errors.push({ type: 'pageerror', text: err.message }),
  );
  page.on('console', (msg) => {
    if (msg.type() === 'error' || msg.type() === 'warning')
      errors.push({ type: msg.type(), text: msg.text() });
  });
  page.on('response', (res) => {
    if (res.status() >= 400)
      errors.push({ type: 'http', status: res.status(), url: res.url() });
  });
  return {
    requests,
    errors,
    async quiet() {
      // Distinct from the usable timing. Count additional requests until a 250ms
      // quiet window; bounded to expose polling/errors rather than hanging.
      const start = performance.now();
      while (pending.size || performance.now() - lastActivity < 250) {
        assert(performance.now() - start < 15000, 'Requests did not settle');
        await new Promise((resolve) => setTimeout(resolve, 25));
      }
    },
  };
}

const paint = (page) =>
  page.evaluate(
    () =>
      new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(resolve)),
      ),
  );
async function measure(page, observer, label, action, usable) {
  await observer.quiet();
  const offset = observer.requests.length;
  const started = performance.now();
  await action();
  await usable();
  await paint(page);
  const usableMs = round(performance.now() - started);
  await observer.quiet();
  const requests = observer.requests.slice(offset);
  return {
    label,
    usableMs,
    settledMs: round(performance.now() - started),
    requests: requests.length,
    apiRequests: requests.filter((r) =>
      new URL(r.url).pathname.startsWith('/api/'),
    ).length,
    requestList: requests,
  };
}

async function memory(page, cdp) {
  const { metrics } = await cdp.send('Performance.getMetrics');
  const { documents, nodes, jsEventListeners } = await cdp.send(
    'Memory.getDOMCounters',
  );
  const { backingStorageSize } = await cdp.send('Runtime.getHeapUsage');
  const selected = [
    'JSHeapUsedSize',
    'JSHeapTotalSize',
    'LayoutCount',
    'RecalcStyleCount',
  ];
  return {
    ...Object.fromEntries(
      metrics
        .filter((m) => selected.includes(m.name))
        .map((m) => [m.name, m.value]),
    ),
    documents,
    nodes,
    jsEventListeners,
    backingStorageBytes: backingStorageSize,
    exportedWasmMemoryBytes: await page.evaluate(
      () => window.__guruWasmMemoryBytes,
    ),
    userAgent: await page.evaluate(() => navigator.userAgent),
  };
}

async function inputLatency(page) {
  const field = page.getByRole('textbox', {
    name: 'Название проекта',
    exact: true,
  });
  await field.focus();
  const samples = [];
  for (let i = 0; i < 10; i += 1) {
    await field.evaluate((el) => {
      window.__referenceInput = new Promise((resolve) =>
        el.addEventListener(
          'keydown',
          (event) => {
            const start = event.timeStamp;
            requestAnimationFrame(() =>
              requestAnimationFrame(() => resolve(performance.now() - start)),
            );
          },
          { once: true },
        ),
      );
    });
    await field.press(i % 2 ? 'Backspace' : 'a');
    samples.push(round(await page.evaluate(() => window.__referenceInput)));
    assert.equal(await field.inputValue(), i % 2 ? '' : 'a');
  }
  return samples;
}

async function gateReady(page, gate, title) {
  const heading = title
    ? page.locator('main h1').filter({ hasText: title })
    : page.locator('main h1');
  await heading.waitFor();
  if (title) assert.equal((await heading.textContent()).trim(), title);
  if (gate === 'passport') return;
  if (gate === 'forecasting')
    await page.getByLabel('Объект анализа', { exact: true }).waitFor();
  else
    await page.waitForFunction(
      (id) =>
        [...document.querySelectorAll('main select')].some(
          (el) => el.value === id,
        ),
      fixture.productId,
    );
  if (gate === 'traffic-readiness')
    await page.locator('#g2-group-company-site > summary').waitFor();
  if (gate === 'evaluation')
    await page
      .locator('main [data-gate-scope="company"] section[aria-labelledby] > h3')
      .first()
      .waitFor({ state: 'attached' });
  if (gate === 'reports')
    await page
      .locator('#report-company-history')
      .waitFor({ state: 'attached' });
}

async function denseTable(page, observer) {
  const path = `${root}/gates/analytics`;
  await page.goto(`${origin.origin}${path}`, { waitUntil: 'domcontentloaded' });
  await gateReady(page, 'analytics');
  const block = page.locator('#product-demand-block');
  const grid = block.locator('#gate1-product-jtbd');
  const rows = grid.locator('[data-phrase]');
  await grid.waitFor({ state: 'attached' });
  await grid.evaluate((el) => {
    for (let p = el.parentElement; p; p = p.parentElement) {
      if (p instanceof HTMLDetailsElement) p.open = true;
    }
  });
  await grid.waitFor();
  const expected = fixture.demandRows;
  assert(Number.isInteger(expected) && expected > 0);
  await page.waitForFunction(
    (count) =>
      document.querySelectorAll('#gate1-product-jtbd [data-phrase]').length ===
      count,
    expected,
  );
  const search = block.locator('input[type=search]');
  const narrow = await measure(
    page,
    observer,
    'dense-filter-no-match',
    () => search.fill('reference-impossible-match-000000'),
    async () => {
      await page.waitForFunction(
        () =>
          document.querySelectorAll('#gate1-product-jtbd [data-phrase]')
            .length === 0,
      );
    },
  );
  const restore = await measure(
    page,
    observer,
    'dense-restore-all-rows',
    () => search.fill(''),
    async () => {
      await page.waitForFunction(
        (count) =>
          document.querySelectorAll('#gate1-product-jtbd [data-phrase]')
            .length === count,
        expected,
      );
    },
  );
  return {
    narrow,
    restore,
    visibleRows: await rows.count(),
    domNodes: await grid.evaluate((el) => el.querySelectorAll('*').length),
    columns: await grid
      .locator(':scope > div > div')
      .first()
      .evaluate((el) => el.children.length),
  };
}

async function sample(browser, viewport) {
  const ctx = await browser.newContext({
    viewport,
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
    colorScheme: 'light',
    deviceScaleFactor: 1,
  });
  try {
    await ctx.addInitScript(() => {
      const memories = new Set();
      for (const method of ['instantiate', 'instantiateStreaming']) {
        const original = WebAssembly[method];
        if (!original) continue;
        WebAssembly[method] = async function (...args) {
          const result = await original.apply(this, args);
          for (const entry of Object.values(
            (result.instance ?? result).exports,
          )) {
            if (entry instanceof WebAssembly.Memory) memories.add(entry);
          }
          return result;
        };
      }
      Object.defineProperty(window, '__guruWasmMemoryBytes', {
        get: () =>
          [...memories].reduce(
            (sum, memory) => sum + memory.buffer.byteLength,
            0,
          ),
      });
    });
    const page = await ctx.newPage();
    const observer = observe(page);
    const cdp = await ctx.newCDPSession(page);
    await cdp.send('Performance.enable');
    const login = await measure(
      page,
      observer,
      'cold-login',
      () =>
        page.goto(`${origin.origin}/login`, { waitUntil: 'domcontentloaded' }),
      () => page.locator('input[type=email]').waitFor(),
    );
    const coldTransfer = await page.evaluate(() =>
      performance
        .getEntriesByType('resource')
        .map(
          ({
            name,
            transferSize,
            encodedBodySize,
            decodedBodySize,
            duration,
          }) => ({
            name,
            transferSize,
            encodedBodySize,
            decodedBodySize,
            duration,
          }),
        ),
    );
    await page.locator('input[type=email]').fill(fixture.email);
    await page.locator('input[type=password]').fill(fixture.password);
    const projectPath = `${root}/gates/starting-point`;
    const projectLink = page
      .locator(`main a[href="${projectPath}"], main a[href="${root}"]`)
      .first();
    const projects = await measure(
      page,
      observer,
      'login-to-project-list',
      () => page.locator('button[type=submit]').click(),
      () => projectLink.waitFor(),
    );
    const input = await inputLatency(page);
    const measurements = [];
    measurements.push(
      await measure(
        page,
        observer,
        'open-project',
        () => projectLink.click(),
        () => gateReady(page, 'starting-point'),
      ),
    );
    const projectMemory = await memory(page, cdp);
    for (const gate of routes.slice(1)) {
      const path = `${root}/${gate === 'passport' ? gate : `gates/${gate}`}`;
      const link = page.locator(`aside a[href="${path}"]`).first();
      if (!(await link.isVisible()))
        await page.locator('aside > button').click();
      const title =
        gate === 'passport'
          ? (await link.innerText()).trim()
          : (
              await link.locator('span.leading-snug > span').first().innerText()
            ).trim();
      measurements.push(
        await measure(
          page,
          observer,
          gate,
          async () => {
            await link.click();
            await page.waitForURL((url) => url.pathname === path);
          },
          () => gateReady(page, gate, title),
        ),
      );
    }
    const table = await denseTable(page, observer);
    const finalMemory = await memory(page, cdp);
    return {
      viewport,
      login,
      coldTransfer,
      projects,
      inputLatencyMs: input,
      routeNavigation: measurements,
      denseTable: table,
      memory: { afterProject: projectMemory, afterRoutesAndTable: finalMemory },
      errors: observer.errors,
      writes: observer.requests.filter(
        (item) => !['GET', 'HEAD', 'OPTIONS'].includes(item.method),
      ),
    };
  } finally {
    await ctx.close();
  }
}

function summarize(samples) {
  const median = (values) => {
    const sorted = [...values].sort((a, b) => a - b);
    const i = Math.floor(sorted.length / 2);
    return round(
      sorted.length % 2 ? sorted[i] : (sorted[i - 1] + sorted[i]) / 2,
    );
  };
  const metrics = (rows) =>
    Object.fromEntries(
      ['usableMs', 'settledMs', 'requests', 'apiRequests'].map((key) => [
        key,
        median(rows.map((row) => row[key])),
      ]),
    );
  const result = [];
  for (const width of new Set(samples.map((sample) => sample.viewport.width))) {
    const items = samples.filter((sample) => sample.viewport.width === width);
    const inputs = items
      .flatMap((item) => item.inputLatencyMs)
      .sort((a, b) => a - b);
    result.push({
      viewport: items[0].viewport,
      runs: items.length,
      login: metrics(items.map((item) => item.login)),
      projects: metrics(items.map((item) => item.projects)),
      routes: items[0].routeNavigation.map(({ label }, index) => ({
        label,
        ...metrics(items.map((item) => item.routeNavigation[index])),
      })),
      dense: {
        narrow: metrics(items.map((item) => item.denseTable.narrow)),
        restore: metrics(items.map((item) => item.denseTable.restore)),
        rows: items[0].denseTable.visibleRows,
        columns: items[0].denseTable.columns,
      },
      inputLatencyMs: {
        median: median(inputs),
        p95: inputs[Math.ceil(inputs.length * 0.95) - 1],
        count: inputs.length,
      },
      memoryBytes: {
        afterProjectHeapUsed: median(
          items.map((item) => item.memory.afterProject.JSHeapUsedSize),
        ),
        afterDenseHeapUsed: median(
          items.map((item) => item.memory.afterRoutesAndTable.JSHeapUsedSize),
        ),
        afterProjectBackingStorage: median(
          items.map((item) => item.memory.afterProject.backingStorageBytes),
        ),
        afterDenseBackingStorage: median(
          items.map(
            (item) => item.memory.afterRoutesAndTable.backingStorageBytes,
          ),
        ),
      },
      pageErrors: items
        .flatMap((item) => item.errors)
        .filter((error) => error.type === 'pageerror').length,
      consoleErrors: items
        .flatMap((item) => item.errors)
        .filter((error) => error.type === 'error').length,
      httpErrors: items
        .flatMap((item) => item.errors)
        .filter((error) => error.type === 'http').length,
    });
  }
  return result;
}

const browser = await chromium.launch();
try {
  const report = {
    generatedAt: new Date().toISOString(),
    frontend,
    referenceVersion: JSON.parse(
      await readFile(join(dist, 'version.json'), 'utf8'),
    ),
    browser: browser.version(),
    environment: {
      origin: origin.origin,
      platform: platform(),
      architecture: arch(),
      cpu: cpus()[0]?.model,
      logicalCpus: cpus().length,
      ramBytes: totalmem(),
      node: process.version,
      network:
        'unthrottled local preview + real isolated API; fresh nonpersistent browser context per run',
      browserMode:
        'headless Chromium; no CPU throttling; deviceScaleFactor 1, light theme, ru-RU, Europe/Moscow',
    },
    methodology: {
      usable:
        'Node monotonic time from Playwright action through specific visible/attached UI readiness and two animation frames; includes automation overhead',
      requests:
        'all browser requests from action start until 250ms without pending/new requests',
      input:
        'keydown event timestamp to second requestAnimationFrame, controlled project name field, 10 alternating keys; approximation to presentation, no save/submit',
      memory:
        'CDP JS heap, backing storage, DOM counters, and exported Wasm linear memory capacity measured separately; no forced GC',
      dense:
        'Gate 1 real product-demand grid; search to zero matches and clear search to render all fixture rows, no persisted mutations',
      compression:
        'cold login browser initial request assets plus static HTML/CSS references, gzip level 9 and Brotli default quality; Vite preview transport may be uncompressed',
    },
    bundle: null,
    denseFixture: { demandRows: fixture.demandRows },
    samples: [],
  };
  for (const viewport of [
    { width: 1440, height: 900 },
    { width: 390, height: 844 },
  ]) {
    for (let i = 0; i < runs; i += 1) {
      report.samples.push(await sample(browser, viewport));
      report.summary = summarize(report.samples);
      console.log(
        `${viewport.width} × ${viewport.height}, ${i + 1}/${runs} complete`,
      );
      await mkdir(dirname(output), { recursive: true });
      await writeFile(output, JSON.stringify(report, null, 2) + '\n');
    }
  }
  report.bundle = await bundle(report.samples[0].login.requestList);
  await writeFile(output, JSON.stringify(report, null, 2) + '\n');
} finally {
  await browser.close();
}
