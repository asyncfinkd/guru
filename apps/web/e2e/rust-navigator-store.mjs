import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const reactOrigin = new URL(
  process.env.GURU_NAVIGATOR_REACT_ORIGIN || 'http://127.0.0.1:58223',
);
const rustOrigin = new URL(
  process.env.GURU_NAVIGATOR_RUST_ORIGIN || 'http://127.0.0.1:58224',
);
for (const origin of [reactOrigin, rustOrigin]) {
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
}
const project = 'project-a';
const storageKey = (id = project) => `guru.navigator.v1:${id}`;
const empty = {
  view: 'form',
  form: { direction: null, goal: null, level: null, productId: null },
  active: null,
  viewed: {},
  quick: {},
  quickProductId: null,
};
const browser = await chromium.launch();
const errors = [];

async function instrument(context, blocked = null) {
  await context.addInitScript((mode) => {
    window.navigatorWrites = 0;
    const setItem = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key, value) {
      if (key.startsWith('guru.navigator.v1:')) {
        window.navigatorWrites++;
        if (mode === 'write')
          throw new DOMException('Quota', 'QuotaExceededError');
      }
      return setItem.call(this, key, value);
    };
    if (mode === 'read') {
      Object.defineProperty(window, 'localStorage', {
        get() {
          throw new DOMException('Denied', 'SecurityError');
        },
      });
    }
  }, blocked);
}

async function open(page, side) {
  if (side === 'react') {
    await page.goto(
      new URL('/e2e/navigator-store/reference.html', reactOrigin).href,
    );
  } else {
    await page.goto(rustOrigin.href);
    await page.evaluate(async () => {
      const probe = await import(new URL('probe.js', location.href).href);
      await probe.default();
      window.navigatorProbe = probe;
      probe.mount();
    });
  }
  await page.locator('#primary').waitFor();
}

async function read(page, id = 'primary') {
  return JSON.parse(await page.locator('#' + id).textContent());
}

async function raw(page, id = project) {
  return page.evaluate((key) => localStorage.getItem(key), storageKey(id));
}

async function waitSynced(page) {
  await page.waitForFunction(
    ({ empty, prefix }) => {
      const sorted = (value) => {
        if (Array.isArray(value)) return value.map(sorted);
        if (value && typeof value === 'object')
          return Object.fromEntries(
            Object.keys(value)
              .sort()
              .map((key) => [key, sorted(value[key])]),
          );
        return value;
      };
      return [
        ['primary', 'project-a'],
        ['mirror', 'project-a'],
        ['other', 'project-b'],
      ].every(([id, project]) => {
        try {
          const raw = localStorage.getItem(prefix + project);
          let persisted = empty;
          try {
            if (raw) persisted = { ...empty, ...JSON.parse(raw) };
          } catch {
            // A malformed legacy record uses the default state.
          }
          const rendered = JSON.parse(document.getElementById(id).textContent);
          return (
            JSON.stringify(sorted(rendered)) ===
            JSON.stringify(sorted(persisted))
          );
        } catch {
          return false;
        }
      });
    },
    { empty, prefix: 'guru.navigator.v1:' },
  );
}

async function act(page, side, action, id = project) {
  return page.evaluate(
    ({ side, action: [kind, ...args], id }) => {
      if (side === 'react') {
        const ref = window.navigatorReference;
        if (kind === 'edit') return ref.edit(id, { [args[0]]: args[1] });
        return ref[kind](id, ...args);
      }
      const probe = window.navigatorProbe;
      switch (kind) {
        case 'edit':
          return probe.edit(id, args[0], JSON.stringify(args[1]));
        case 'canOpen':
          return probe.can_open(id, JSON.stringify(args[0]));
        case 'openRoute':
          return probe.open_route(id, JSON.stringify(args[0]));
        case 'rememberCompany':
          return probe.remember_company(id, ...args);
        case 'rememberProduct':
          return probe.remember_product(id, ...args);
        case 'setViewed':
          return probe.set_viewed(id, ...args);
        case 'setQuickProduct':
          return probe.set_quick_product(id, ...args);
        default:
          throw new Error('Unknown action ' + kind);
      }
    },
    { side, action, id },
  );
}

const writes = (page) => page.evaluate(() => window.navigatorWrites);
const sides = ['react', 'rust'];
const contexts = await Promise.all(sides.map(() => browser.newContext()));
try {
  for (const context of contexts) await instrument(context);
  const primary = await Promise.all(
    contexts.map((context) => context.newPage()),
  );
  const secondary = await Promise.all(
    contexts.map((context) => context.newPage()),
  );
  for (const page of [...primary, ...secondary])
    page.on('pageerror', (error) => errors.push(error.message));
  await Promise.all(primary.map((page, i) => open(page, sides[i])));
  await Promise.all(secondary.map((page, i) => open(page, sides[i])));
  for (const page of [...primary, ...secondary]) {
    assert.deepEqual(await read(page), empty);
    assert.equal(await raw(page), null);
    assert.equal(await writes(page), 0);
  }

  async function compare(action, id = project, pages = primary) {
    const results = await Promise.all(
      pages.map((page, i) => act(page, sides[i], action, id)),
    );
    assert.deepEqual(results[0], results[1], action[0]);
    await Promise.all([...primary, ...secondary].map(waitSynced));
    for (const group of [primary, secondary]) {
      for (const id of ['primary', 'mirror', 'other'])
        assert.deepEqual(
          await read(group[0], id),
          await read(group[1], id),
          action[0],
        );
      for (const project of ['project-a', 'project-b'])
        assert.deepEqual(
          JSON.parse(await raw(group[0], project)),
          JSON.parse(await raw(group[1], project)),
        );
    }
    return results[0];
  }

  for (const [field, value] of [
    ['direction', 'practice'],
    ['goal', 'direct'],
    ['level', 'product'],
    ['productId', 'p1'],
  ])
    await compare(['edit', field, value]);
  assert.equal(await compare(['canOpen', ['gone']]), false);
  assert.equal(await compare(['canOpen', ['p1', 'p2']]), true);
  await compare(['openRoute', ['p1']]);
  await compare(['setViewed', 3]);
  await compare(['rememberCompany', 'analytics', 'setup']);
  await compare(['rememberProduct', 'p1', 'unit-economics', 'model']);
  await compare(
    ['rememberProduct', 'p2', 'traffic-readiness', 'page'],
    project,
    secondary,
  );
  await compare(
    ['rememberCompany', 'starting-point', 'basic-info'],
    'project-b',
  );
  const before = await Promise.all(primary.map(writes));
  await compare(['edit', 'direction', 'practice']);
  assert.deepEqual(
    await Promise.all(primary.map(writes)),
    before,
    'identical edit never writes',
  );
  await compare(['edit', 'goal', 'rsya']);
  await compare(['edit', 'level', 'company']);
  await compare(['openRoute', []]);
  await compare(['setViewed', 1]);
  await compare(['setQuickProduct', 'p2']);
  await compare(['edit', 'direction', 'foundation']);
  const expected = await read(primary[0]);
  assert.equal(expected.viewed['direct:product:p1'], 3);
  assert.equal(expected.viewed['rsya:company'], 1);
  assert.equal(expected.quick['product:p2'], 'traffic-readiness:page');
  assert.equal(expected.form.goal, null);
  assert.equal(expected.quickProductId, 'p2');
  assert.equal(expected.view, 'product');
  assert.deepEqual(Object.keys(expected).sort(), Object.keys(empty).sort());

  // Read records emitted by the other implementation, then reload both
  // contexts to exercise their actual browser initialization paths.
  const legacyRaw = await raw(primary[0]);
  const rustRaw = await raw(primary[1]);
  await Promise.all(
    primary.map((page, i) =>
      page.evaluate(({ raw, key }) => localStorage.setItem(key, raw), {
        raw: i === 0 ? rustRaw : legacyRaw,
        key: storageKey(),
      }),
    ),
  );
  await Promise.all(primary.map((page, i) => open(page, sides[i])));
  await Promise.all(primary.map(waitSynced));
  for (const page of primary) assert.deepEqual(await read(page), expected);
  for (const value of ['{"view":"company"}', '{malformed']) {
    await Promise.all(
      primary.map((page) =>
        page.evaluate(
          ({ key, value }) => {
            localStorage.setItem(key, value);
            window.dispatchEvent(new Event('guru:navigator'));
          },
          { key: storageKey(), value },
        ),
      ),
    );
    await Promise.all([...primary, ...secondary].map(waitSynced));
    assert.deepEqual(await read(primary[0]), await read(primary[1]));
  }

  // The legacy implementation's localStorage getter can throw. The Rust
  // adapter preserves usable in-memory preferences in the same page view.
  for (const mode of ['read', 'write']) {
    const context = await browser.newContext();
    try {
      await instrument(context, mode);
      const page = await context.newPage();
      page.on('pageerror', (error) => errors.push(error.message));
      await open(page, 'rust');
      await act(page, 'rust', ['edit', 'direction', 'practice']);
      await act(page, 'rust', ['edit', 'goal', 'direct']);
      await act(page, 'rust', ['rememberCompany', 'analytics', 'setup']);
      await page.waitForFunction(
        () =>
          JSON.parse(document.getElementById('primary').textContent).quick
            .company === 'analytics:setup',
      );
      const current = await read(page);
      assert.equal(current.form.direction, 'practice');
      assert.equal(current.form.goal, 'direct');
      assert.deepEqual(await read(page, 'mirror'), current);
      assert.deepEqual(await read(page, 'other'), empty);
      if (mode === 'write') assert.equal(await raw(page), null);
    } finally {
      await context.close();
    }
  }
  assert.deepEqual(errors, [], 'Browser page errors');
  console.log(
    'React/WASM navigator store: form resets, route/quick contexts, project isolation, no-op writes, two-tab reactive updates, reload and legacy schema, malformed and denied storage verified.',
  );
} finally {
  await Promise.all(contexts.map((context) => context.close()));
  await browser.close();
}
