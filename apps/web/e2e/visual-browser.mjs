import assert from 'node:assert/strict';
import { isDeepStrictEqual } from 'node:util';

export const FIXED_VISUAL_TIME = '2026-12-22T12:00:00.000Z';

export function localVisualOrigin(value) {
  const origin = new URL(value);
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
  assert(['http:', 'https:'].includes(origin.protocol));
  return origin;
}

/** Load uploaded assets from the signed-in fixture when testing the CI preview. */
export async function routeStandaloneFixtureImages(page, origin) {
  const fixture = localVisualOrigin(origin);
  await page.route(
    (url) =>
      url.origin === 'https://guru-api.example.test' &&
      /^\/api\/projects\/[0-9a-f-]{36}\/site-images\/[0-9a-f-]{36}$/i.test(
        url.pathname,
      ),
    async (route) => {
      const request = route.request();
      if (request.method() !== 'GET' || request.resourceType() !== 'image')
        return route.fallback();
      const { pathname } = new URL(request.url());
      const response = await page.context().request.get(
        new URL(pathname, fixture).href,
        { maxRedirects: 0 },
      );
      assert.equal(response.status(), 200, 'Uploaded fixture image');
      await route.fulfill({ response });
    },
  );
}

const wasmEvidence = new WeakMap();

/** Capture complete, successful same-origin WASM network responses independently
 * of browser resource timing, which the fixed-clock fixture can suppress. */
function observeWasmAssets(page, origin) {
  let document = { assets: new Set(), checks: [] };
  const requests = new WeakMap();
  const verified = new Set();
  page.on('request', (request) => {
    if (
      request.isNavigationRequest() &&
      request.resourceType() === 'document' &&
      request.frame() === page.mainFrame()
    ) {
      document = { assets: new Set(), checks: [] };
    }
    const url = new URL(request.url());
    if (url.origin === origin.origin && url.pathname.endsWith('.wasm')) {
      requests.set(request, document);
    }
  });
  page.on('requestfinished', (request) => {
    const evidence = requests.get(request);
    if (!evidence) return;
    evidence.checks.push(
      request.response().then((response) => {
        const path = new URL(request.url()).pathname;
        if (
          response?.ok() &&
          response.headers()['content-type']?.split(';')[0].trim() ===
            'application/wasm'
        ) {
          verified.add(path);
          evidence.assets.add(path);
        } else if (response?.status() === 304 && verified.has(path)) {
          evidence.assets.add(path);
        }
      }),
    );
  });
  wasmEvidence.set(page, async () => {
    await Promise.all(document.checks);
    return [...document.assets].sort();
  });
}

const apiIdle = new WeakMap();

/** Returns a wait for the moment when no API request is open. `networkidle`
 * resolves at once after a page's first idle moment, so on its own it misses
 * the requests that follow an action or start late on a busy machine. */
export function trackApi(page, seen) {
  const open = new Set();
  let last = 0;
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (!url.pathname.startsWith('/api/')) return;
    open.add(request);
    last = Date.now();
    seen?.(request, url);
  });
  for (const event of ['requestfinished', 'requestfailed'])
    page.on(event, (request) => {
      if (open.delete(request)) last = Date.now();
    });
  return async () => {
    // Counted from this call: the request of the action before it may not have
    // been reported yet.
    last = Date.now();
    const until = last + 60000;
    while (open.size || Date.now() - last < 400) {
      assert(
        Date.now() < until,
        `API requests still open: ${[...open].map((r) => r.url()).join(', ')}`,
      );
      await page.waitForTimeout(50);
    }
  };
}

/** Each side receives a fresh browser context with the original reference settings. */
export async function openVisualPage(
  browser,
  { origin, theme, viewport, fixedTime = FIXED_VISUAL_TIME },
) {
  const url = localVisualOrigin(origin);
  const context = await browser.newContext({
    viewport,
    colorScheme: theme,
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
    deviceScaleFactor: 1,
    reducedMotion: 'reduce',
  });
  await context.addInitScript(
    (theme) => localStorage.setItem('guru:theme', theme),
    theme,
  );
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  observeWasmAssets(page, url);
  apiIdle.set(page, trackApi(page));
  await page.clock.setFixedTime(new Date(fixedTime));
  return { page, context, errors, origin: url };
}

/** The original S0.3 settling criteria. Pending-response tests may explicitly
 * skip network idle after independently proving the held response/state. */
export async function settleVisualPage(
  page,
  { waitForNetworkIdle = true } = {},
) {
  if (waitForNetworkIdle) {
    await page.waitForLoadState('networkidle', { timeout: 60000 });
    await apiIdle.get(page)?.();
  }
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(
      [...document.images]
        .filter((image) => image.complete)
        .map((image) => image.decode().catch(() => undefined)),
    );
  });
  let previous;
  let stable = 0;
  for (let attempt = 0; attempt < 40; attempt++) {
    const current = await page.evaluate(() =>
      JSON.stringify([
        document.body.scrollHeight,
        document.body.scrollWidth,
        document.body.innerText,
        [...document.querySelectorAll('details')].map((e) => e.open),
      ]),
    );
    stable = current === previous ? stable + 1 : 0;
    if (stable >= 2) return;
    previous = current;
    await page.waitForTimeout(150);
  }
  throw new Error(`Layout did not settle at ${page.url()}`);
}

/** `page.screenshot` that keeps the focus. For a full page Chromium can shrink the
 * viewport to 1 x 1 for a moment: what a narrow screen hides is hidden then, and
 * a focused field in it is blurred. Such a picture is taken again. */
export async function focusedScreenshot(page, options) {
  const focused = await page.evaluateHandle(() => document.activeElement);
  if (
    await focused.evaluate((element) => !element || element === document.body)
  )
    return page.screenshot(options);
  for (let attempt = 0; attempt < 10; attempt++) {
    const bytes = await page.screenshot(options);
    const kept = await focused.evaluate(
      (element) => document.activeElement === element,
    );
    if (kept) return bytes;
    // The field can take the focus once the viewport has its size again.
    await page.waitForFunction((element) => {
      element.focus({ preventScroll: true });
      return document.activeElement === element;
    }, focused);
  }
  throw new Error('The focus was lost in every screenshot');
}

/** Capture the actual route, scroll, layout, font and interaction state. */
export async function captureVisualPage(
  page,
  { fullPage = false, target, top = false, waitForNetworkIdle = true } = {},
) {
  await settleVisualPage(page, { waitForNetworkIdle });
  if (target) {
    await target.waitFor({ state: 'visible', timeout: 60000 });
    await target.evaluate((node) =>
      node.scrollIntoView({ block: 'start', behavior: 'instant' }),
    );
  } else if (top) {
    await page.evaluate(() => window.scrollTo(0, 0));
  }
  await settleVisualPage(page, { waitForNetworkIdle });
  const state = await page.evaluate(() => ({
    path: location.pathname + location.search + location.hash,
    scroll: { x: scrollX, y: scrollY },
    document: {
      width: document.documentElement.scrollWidth,
      height: document.documentElement.scrollHeight,
    },
    font: {
      family: getComputedStyle(document.body).fontFamily,
      size: getComputedStyle(document.body).fontSize,
      faces: [...document.fonts].map((font) => ({
        family: font.family,
        weight: font.weight,
        status: font.status,
      })),
    },
    theme: document.documentElement.dataset.theme,
    selected: [...document.querySelectorAll('main select')]
      .filter((element) => element.getClientRects().length)
      .map((element) => ({
        label:
          element.getAttribute('aria-label') ??
          element.labels?.[0]?.textContent?.trim() ??
          '',
        value: element.value,
      })),
    open: [...document.querySelectorAll('main details[open] > summary')].map(
      (element) => element.innerText.trim(),
    ),
  }));
  const bytes = await focusedScreenshot(page, {
    fullPage,
    animations: 'disabled',
    caret: 'hide',
    scale: 'css',
  });
  const readWasmEvidence = wasmEvidence.get(page);
  const wasmAssets = (await readWasmEvidence?.()) ?? [];
  return {
    bytes,
    state,
    wasmAssets,
    dimensions: {
      width: bytes.readUInt32BE(16),
      height: bytes.readUInt32BE(20),
    },
    fullPage,
  };
}

/** Compare every decoded RGBA channel; dimension differences are pixels too. */
export async function comparePng(page, leftBytes, rightBytes) {
  const result = await page.evaluate(
    async ({ reference, candidate }) => {
      async function decode(data) {
        const image = new Image();
        image.src = `data:image/png;base64,${data}`;
        await image.decode();
        const canvas = document.createElement('canvas');
        canvas.width = image.naturalWidth;
        canvas.height = image.naturalHeight;
        const context = canvas.getContext('2d', { willReadFrequently: true });
        context.drawImage(image, 0, 0);
        return {
          width: canvas.width,
          height: canvas.height,
          rgba: context.getImageData(0, 0, canvas.width, canvas.height).data,
        };
      }
      const left = await decode(reference);
      const right = await decode(candidate);
      const width = Math.max(left.width, right.width);
      const height = Math.max(left.height, right.height);
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      const context = canvas.getContext('2d');
      const diff = context.createImageData(width, height);
      let differingPixels = 0;
      let maxChannelDelta = 0;
      let bounds = null;
      const points = [];
      for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
          const offset = (y * width + x) * 4;
          let delta = 255;
          if (
            x < left.width &&
            x < right.width &&
            y < left.height &&
            y < right.height
          ) {
            const l = (y * left.width + x) * 4;
            const r = (y * right.width + x) * 4;
            delta = Math.max(
              Math.abs(left.rgba[l] - right.rgba[r]),
              Math.abs(left.rgba[l + 1] - right.rgba[r + 1]),
              Math.abs(left.rgba[l + 2] - right.rgba[r + 2]),
              Math.abs(left.rgba[l + 3] - right.rgba[r + 3]),
            );
          }
          if (delta !== 0) {
            differingPixels++;
            maxChannelDelta = Math.max(maxChannelDelta, delta);
            bounds ??= { left: x, top: y, right: x, bottom: y };
            bounds.left = Math.min(bounds.left, x);
            bounds.top = Math.min(bounds.top, y);
            bounds.right = Math.max(bounds.right, x);
            bounds.bottom = Math.max(bounds.bottom, y);
            if (points.length < 128) {
              const color = (image) => {
                if (x >= image.width || y >= image.height) return null;
                const start = (y * image.width + x) * 4;
                return Array.from(image.rgba.subarray(start, start + 4));
              };
              points.push({
                x,
                y,
                reference: color(left),
                candidate: color(right),
              });
            }
          }
          // Unchanged pixels are white; every changed/missing pixel is red.
          diff.data[offset] = 255;
          diff.data[offset + 1] = delta === 0 ? 255 : 0;
          diff.data[offset + 2] = delta === 0 ? 255 : 0;
          diff.data[offset + 3] = 255;
        }
      }
      let diffBase64 = null;
      if (differingPixels > 0) {
        context.putImageData(diff, 0, 0);
        diffBase64 = canvas.toDataURL('image/png').split(',')[1];
      }
      return {
        reference: { width: left.width, height: left.height },
        candidate: { width: right.width, height: right.height },
        differingPixels,
        maxChannelDelta,
        bounds,
        points,
        diffBase64,
      };
    },
    {
      reference: leftBytes.toString('base64'),
      candidate: rightBytes.toString('base64'),
    },
  );
  const { diffBase64, ...metrics } = result;
  return {
    ...metrics,
    diff: diffBase64 ? Buffer.from(diffBase64, 'base64') : null,
  };
}

const stateFields = [
  'path',
  'scroll',
  'document',
  'font',
  'theme',
  'selected',
  'open',
  'fullPage',
  'dimensions',
];

export function visualStateDifferences(reference, candidate) {
  return stateFields.filter(
    (field) => !isDeepStrictEqual(reference[field], candidate[field]),
  );
}

/** Feature agents reuse this with real, independently seeded local origins and
 * explicit page actions. Returning differences leaves the caller responsible
 * for persisting evidence and asserting their exact acceptance criteria. */
export async function capturePair(
  browser,
  {
    reference,
    candidate,
    theme,
    viewport,
    fixedTime = FIXED_VISUAL_TIME,
    screenshotOptions = {},
  },
) {
  assert.notEqual(
    localVisualOrigin(reference.origin).origin,
    localVisualOrigin(candidate.origin).origin,
  );
  const captures = [];
  for (const side of [reference, candidate]) {
    const opened = await openVisualPage(browser, {
      origin: side.origin,
      theme,
      viewport,
      fixedTime,
    });
    let cleanup;
    try {
      const { cleanup: afterCapture, ...sideOptions } =
        (await side.action(opened)) ?? {};
      cleanup = afterCapture;
      const captured = await captureVisualPage(opened.page, {
        ...screenshotOptions,
        ...sideOptions,
      });
      assert.equal(captured.state.theme, theme);
      assert.deepEqual(opened.errors, [], 'Browser page errors');
      captures.push(captured);
    } finally {
      try {
        await cleanup?.();
      } finally {
        await opened.context.close();
      }
    }
  }
  const comparisonPage = await browser.newPage();
  try {
    return {
      reference: captures[0],
      candidate: captures[1],
      stateDifferences: visualStateDifferences(
        {
          ...captures[0].state,
          fullPage: captures[0].fullPage,
          dimensions: captures[0].dimensions,
        },
        {
          ...captures[1].state,
          fullPage: captures[1].fullPage,
          dimensions: captures[1].dimensions,
        },
      ),
      comparison: await comparePng(
        comparisonPage,
        captures[0].bytes,
        captures[1].bytes,
      ),
    };
  } finally {
    await comparisonPage.close();
  }
}
