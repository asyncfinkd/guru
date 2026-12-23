import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { stripTypeScriptTypes } from 'node:module';
import { chromium } from 'playwright';
import {
  stepAnchor,
  stepTitleKey,
} from '../src/features/gates/sidebar-anchors.ts';

const origin = new URL(
  process.env.GURU_SIDEBAR_PROBE_ORIGIN || 'http://127.0.0.1:58210',
);
assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
const reference = stripTypeScriptTypes(
  await readFile(
    new URL('../src/features/gates/sidebar-anchors.ts', import.meta.url),
    'utf8',
  ),
);
const cases = {
  'starting-point': [
    'basic-info',
    'project-goal',
    'brand-purpose',
    'keyword-foundation',
  ],
  analytics: [
    'target-audience',
    'company-demand',
    'site-audit:home',
    'site-audit:thank-you',
    'site-audit:catalog-hub',
    'site-audit:privacy',
  ],
  'traffic-readiness': [
    'company-vk',
    'company-vk-ads',
    'company-counter',
    'company-goal',
    'company-webmaster',
    'company-yandex-business',
    'company-yandex-direct',
    'company-ga4',
    'company-gsc',
    'company-google-ads',
    'company-domain',
    'company-telegram-ads',
  ],
  implementation: [
    'message',
    'blog',
    'tool:loyalty',
    'tool:abandoned_cart',
    'missing',
  ],
  evaluation: ['setup'],
  forecasting: ['forecast'],
  calendar: ['calendar'],
  reports: ['work:0190', 'work:', 'missing', 'new:1:ignored'],
};
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 800, height: 500 } });
try {
  await page.goto(origin.origin);
  await page.evaluate(async (source) => {
    const probe = await import(new URL('probe.js', location.href).href);
    await probe.default();
    window.anchorProbe = probe;
    const url = URL.createObjectURL(
      new Blob([source], { type: 'text/javascript' }),
    );
    try {
      window.anchorReference = await import(url);
    } finally {
      URL.revokeObjectURL(url);
    }
  }, reference);
  for (const [gate, keys] of Object.entries(cases)) {
    for (const key of keys) {
      const actual = await page.evaluate(
        ({ gate, key }) => ({
          anchor: JSON.parse(window.anchorProbe.resolve(gate, key)),
          title: window.anchorProbe.title_key(gate, key),
        }),
        { gate, key },
      );
      assert.deepEqual(actual, {
        anchor: stepAnchor(gate, key),
        title: stepTitleKey(gate, key),
      });
    }
  }
  async function scenario(implementation) {
    await page.evaluate(() => {
      document.body.innerHTML =
        '<div style="height:1200px"></div><details id="parent"><summary>parent</summary><div id="lazy"></div></details><div style="height:1000px"></div>';
      window.scrollTo(0, 0);
      const parent = document.getElementById('parent');
      parent.addEventListener('toggle', () => {
        if (parent.open && !document.getElementById('target')) {
          window.setTimeout(() => {
            document.getElementById('lazy').innerHTML =
              '<details id="nested"><summary>nested</summary><details id="target"><summary>target</summary>content</details></details>';
          }, 100);
        }
      });
      window.scrollEvents = [];
      const native = Element.prototype.scrollIntoView;
      Element.prototype.scrollIntoView = function (options) {
        window.scrollEvents.push({
          id: this.id,
          behavior: options.behavior,
          block: options.block,
        });
        native.call(this, options);
      };
      window.restoreScroll = () => {
        Element.prototype.scrollIntoView = native;
      };
    });
    try {
      await page.evaluate((implementation) => {
        if (implementation === 'rust')
          window.anchorProbe.show('target', 'parent', 5000);
        else window.anchorReference.reveal({ id: 'target', parent: 'parent' });
      }, implementation);
      await page.waitForFunction(() => window.scrollEvents.length === 1);
      await page.waitForFunction(
        () =>
          Math.abs(
            document.getElementById('target').getBoundingClientRect().top,
          ) < 2,
      );
      return await page.evaluate(() => ({
        parent: document.getElementById('parent').open,
        nested: document.getElementById('nested').open,
        target: document.getElementById('target').open,
        scroll: window.scrollEvents,
      }));
    } finally {
      await page.evaluate(() => window.restoreScroll());
    }
  }
  const react = await scenario('react');
  const rust = await scenario('rust');
  assert.deepEqual(rust, react);
  assert.deepEqual(rust, {
    parent: true,
    nested: true,
    target: true,
    scroll: [{ id: 'target', behavior: 'smooth', block: 'start' }],
  });
  await page.evaluate(() => {
    window.anchorProbe.show('missing', undefined, 100);
  });
  await page.waitForTimeout(200);
  assert.equal(await page.evaluate(() => window.scrollEvents.length), 1);
  console.log(
    'Sidebar anchors: all reference mapping/title cases plus actual lazy nested details and smooth scroll matched',
  );
} finally {
  await browser.close();
}
