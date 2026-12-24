import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { mkdtemp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import { chromium } from 'playwright';
import {
  capturePair,
  captureVisualPage,
  comparePng,
  focusedScreenshot,
  openVisualPage,
} from './visual-browser.mjs';
import {
  compareVisualEvidence,
  loadVisualEvidence,
} from './visual-evidence.mjs';
import { requiredVisualCases } from './visual-cases.mjs';

const require = createRequire(import.meta.url);
const { version: playwright } = require('playwright/package.json');
const hash = (bytes) => createHash('sha256').update(bytes).digest('hex');

async function png(page, width, height, point = false) {
  const base64 = await page.evaluate(
    ({ width, height, point }) => {
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      const context = canvas.getContext('2d');
      context.fillStyle = 'rgb(35, 40, 45)';
      context.fillRect(0, 0, width, height);
      if (point) {
        context.fillStyle = 'rgb(36, 40, 45)';
        context.fillRect(1, 0, 1, 1);
      }
      return canvas.toDataURL('image/png').split(',')[1];
    },
    { width, height, point },
  );
  return Buffer.from(base64, 'base64');
}

test('exact pixel comparison includes one-channel and dimension differences', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    const original = await png(page, 2, 2);
    const same = await comparePng(page, original, original);
    assert.equal(same.differingPixels, 0);
    assert.equal(same.diff, null);
    const point = await comparePng(page, original, await png(page, 2, 2, true));
    assert.equal(point.differingPixels, 1);
    assert.equal(point.maxChannelDelta, 1);
    assert.deepEqual(point.bounds, { left: 1, top: 0, right: 1, bottom: 0 });
    assert.deepEqual(point.points, [
      {
        x: 1,
        y: 0,
        reference: [35, 40, 45, 255],
        candidate: [36, 40, 45, 255],
      },
    ]);
    assert(Buffer.isBuffer(point.diff));
    const larger = await comparePng(page, original, await png(page, 3, 2));
    assert.equal(larger.differingPixels, 2);
    assert.equal(larger.maxChannelDelta, 255);
    assert.deepEqual(larger.bounds, { left: 2, top: 0, right: 2, bottom: 1 });
  } finally {
    await browser.close();
  }
});

test('paired actions use separate contexts and run cleanup after capture', async () => {
  const html =
    '<!doctype html><html><script>document.documentElement.dataset.theme=localStorage.getItem("guru:theme")</script><main><button>State</button></main></html>';
  const servers = [
    createServer((_, response) => {
      response.setHeader('Content-Type', 'text/html');
      response.end(html);
    }),
    createServer((_, response) => {
      response.setHeader('Content-Type', 'text/html');
      response.end(html);
    }),
  ];
  for (const server of servers) {
    server.listen(0, '127.0.0.1');
    await once(server, 'listening');
  }
  const browser = await chromium.launch();
  let cleanups = 0;
  try {
    const side = (server) => ({
      origin: `http://127.0.0.1:${server.address().port}`,
      action: async ({ page, origin }) => {
        await page.goto(origin.href);
        await page.getByRole('button', { name: 'State' }).focus();
        return {
          cleanup: async () => {
            assert(!page.isClosed());
            cleanups++;
          },
        };
      },
    });
    const result = await capturePair(browser, {
      reference: side(servers[0]),
      candidate: side(servers[1]),
      theme: 'dark',
      viewport: { width: 390, height: 844 },
    });
    assert.equal(cleanups, 2);
    assert.deepEqual(result.stateDifferences, []);
    assert.equal(result.comparison.differingPixels, 0);
  } finally {
    await browser.close();
    await Promise.all(
      servers.map((server) => new Promise((resolve) => server.close(resolve))),
    );
  }
});

test('WASM response evidence survives fixed timing and SPA navigation, and resets on document navigation', async () => {
  const wasm = Buffer.from('0061736d01000000', 'hex');
  let revalidated = false;
  const server = createServer((request, response) => {
    if (request.url === '/fixture.wasm') {
      response.setHeader('Content-Type', 'application/wasm');
      response.setHeader('ETag', '"fixture-wasm"');
      response.setHeader('Cache-Control', 'no-cache');
      if (request.headers['if-none-match'] === '"fixture-wasm"') {
        revalidated = true;
        response.writeHead(304);
        response.end();
      } else {
        response.end(wasm);
      }
    } else if (request.url === '/missing.wasm') {
      response.writeHead(404, { 'Content-Type': 'application/wasm' });
      response.end();
    } else if (request.url === '/wrong-type.wasm') {
      response.setHeader('Content-Type', 'text/html');
      response.end('<html></html>');
    } else {
      response.setHeader('Content-Type', 'text/html');
      response.end('<!doctype html><main>Visual state</main>');
    }
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const browser = await chromium.launch();
  try {
    const { page, context, origin } = await openVisualPage(browser, {
      origin: `http://127.0.0.1:${server.address().port}`,
      theme: 'dark',
      viewport: { width: 390, height: 844 },
    });
    try {
      await page.goto(origin.href);
      await page.evaluate(async () => {
        Object.defineProperty(performance, 'getEntriesByType', {
          value: () => [],
        });
        await WebAssembly.instantiateStreaming(fetch('/fixture.wasm'));
        await fetch('/missing.wasm');
        await fetch('/wrong-type.wasm');
      });
      assert.deepEqual((await captureVisualPage(page)).wasmAssets, [
        '/fixture.wasm',
      ]);
      await page.evaluate(() => history.pushState({}, '', '/spa'));
      assert.deepEqual((await captureVisualPage(page)).wasmAssets, [
        '/fixture.wasm',
      ]);
      await page.goto(new URL('/new-document', origin).href);
      assert.deepEqual((await captureVisualPage(page)).wasmAssets, []);
      await page.evaluate(() =>
        WebAssembly.instantiateStreaming(fetch('/fixture.wasm')),
      );
      assert(revalidated, 'Expected browser cache revalidation');
      assert.deepEqual((await captureVisualPage(page)).wasmAssets, [
        '/fixture.wasm',
      ]);
    } finally {
      await context.close();
    }
  } finally {
    await browser.close();
    await new Promise((resolve) => server.close(resolve));
  }
});

test('a full-page capture that blurs the focused field is taken again', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.setContent('<input id="field" /><div style="height: 2000px">');
    await page.locator('#field').focus();
    const screenshot = page.screenshot.bind(page);
    const expected = await focusedScreenshot(page, { fullPage: true });
    let captures = 0;
    // Chromium does this in about one of thirty full-page captures.
    page.screenshot = async (options) => {
      captures += 1;
      if (captures < 3)
        await page.evaluate(() => document.activeElement.blur());
      return screenshot(options);
    };
    const bytes = await focusedScreenshot(page, { fullPage: true });
    assert.equal(captures, 3);
    assert.equal((await comparePng(page, expected, bytes)).differingPixels, 0);
    assert.equal(await page.evaluate(() => document.activeElement.id), 'field');
  } finally {
    await browser.close();
  }
});

test('a page without a focused field is captured once, with the same pixels', async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.setContent(
      '<h1>Page</h1><input /><div style="height: 2000px; background: linear-gradient(red, blue)">',
    );
    const screenshot = page.screenshot.bind(page);
    let captures = 0;
    page.screenshot = (options) => {
      captures += 1;
      return screenshot(options);
    };
    for (const fullPage of [true, false]) {
      captures = 0;
      const bytes = await focusedScreenshot(page, { fullPage });
      assert.equal(captures, 1);
      assert.deepEqual(bytes, await screenshot({ fullPage }));
    }
  } finally {
    await browser.close();
  }
});

test('paired manifest requires matching environment, complete captures, verified bytes and exact state', async () => {
  const browser = await chromium.launch();
  const root = await mkdtemp(join(tmpdir(), 'guru-visual-check-'));
  try {
    const page = await browser.newPage();
    const themes = ['light', 'dark'];
    const viewports = [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ];
    const fixture = {
      projectId: 'fixture-project',
      categoryId: 'fixture-category',
      productId: 'fixture-product',
      controlProductId: 'fixture-control',
    };
    const slice = 'auth-projects';
    const meta = {
      version: 2,
      reference: 'a'.repeat(40),
      browser: browser.version(),
      playwright,
      os: process.platform,
      arch: process.arch,
      node: process.version,
      fixedTime: '2026-12-22T12:00:00.000Z',
      locale: 'ru-RU',
      timezone: 'Europe/Moscow',
      deviceScaleFactor: 1,
      themes,
      viewports,
      fixture,
      slice,
      buildVerified: true,
    };
    const manifests = {};
    for (const implementation of ['react', 'rust']) {
      const directory = join(root, implementation);
      await mkdir(directory);
      const revision = (implementation === 'react' ? 'a' : 'b').repeat(40);
      const manifest = {
        ...meta,
        implementation,
        revision,
        buildId: `${revision.slice(0, 12)}-checker`,
        images: [],
        journeys: [],
      };
      for (const theme of themes) {
        for (const viewport of viewports) {
          const bytes = await png(page, viewport.width, viewport.height);
          const run = `${theme}-${viewport.width}`;
          await mkdir(join(directory, run));
          manifest.journeys.push({
            name: run,
            theme,
            viewport,
            status: 'passed',
            pageErrors: [],
            failedRequests: [],
            writes: [],
          });
          for (const name of requiredVisualCases(slice, fixture)) {
            const file = `${run}/${name}.png`;
            await writeFile(join(directory, file), bytes);
            manifest.images.push({
              name,
              theme,
              viewport,
              file,
              sha256: hash(bytes),
              bytes: bytes.length,
              dimensions: viewport,
              fullPage: false,
              path: '/login',
              scroll: { x: 0, y: 0 },
              document: viewport,
              font: { family: 'sans-serif', size: '16px', faces: [] },
              selected: [],
              open: [],
              wasmAssets:
                implementation === 'rust' ? ['/checker-fixture.wasm'] : [],
            });
          }
        }
      }
      const manifestFile = join(directory, 'manifest.json');
      await writeFile(manifestFile, JSON.stringify(manifest));
      manifests[implementation] = { path: manifestFile, data: manifest };
    }
    const load = (side) => loadVisualEvidence(manifests[side].path);
    const saveCandidate = () =>
      writeFile(manifests.rust.path, JSON.stringify(manifests.rust.data));
    const reference = await load('react');
    const output = join(root, 'comparison');
    await mkdir(output);
    const exact = await compareVisualEvidence(
      reference,
      await load('rust'),
      output,
    );
    assert.equal(exact.status, 'matched-slice');
    assert.equal(exact.compared, 24);
    const candidate = manifests.rust.data;
    candidate.images[0].scroll = { x: 0, y: 1 };
    await saveCandidate();
    const state = await compareVisualEvidence(
      reference,
      await load('rust'),
      output,
    );
    assert.equal(state.status, 'differences');
    assert.deepEqual(state.pairs[0].stateDifferences, ['scroll']);
    candidate.images[0].scroll = { x: 0, y: 0 };
    const image = candidate.images[0];
    const changed = await png(
      page,
      image.viewport.width,
      image.viewport.height,
      true,
    );
    await writeFile(join(root, 'rust', image.file), changed);
    await assert.rejects(load('rust'), /Image (size|hash) changed/);
    image.sha256 = hash(changed);
    image.bytes = changed.length;
    await saveCandidate();
    const pixels = await compareVisualEvidence(
      reference,
      await load('rust'),
      output,
    );
    assert.equal(pixels.status, 'differences');
    assert.equal(pixels.pairs[0].differingPixels, 1);
    assert((await readFile(join(output, pixels.pairs[0].diffFile))).length > 0);
    image.wasmAssets = [];
    await saveCandidate();
    await assert.rejects(load('rust'), /No Rust WASM resource evidence/);
    image.wasmAssets = ['/checker-fixture.wasm'];
    candidate.journeys[0].status = 'failed';
    await saveCandidate();
    await assert.rejects(load('rust'), /Incomplete journey/);
    candidate.journeys[0].status = 'passed';
    const removed = candidate.images.pop();
    await saveCandidate();
    await assert.rejects(load('rust'), /Missing required capture/);
    candidate.images.push(removed);
    candidate.fixture = { ...fixture, projectId: 'another-project' };
    await saveCandidate();
    await assert.rejects(
      compareVisualEvidence(reference, await load('rust'), output),
      /Fixture differs/,
    );
  } finally {
    await browser.close();
    await rm(root, { recursive: true, force: true });
  }
});
