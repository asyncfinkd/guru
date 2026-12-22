import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const origin = new URL(
  process.env.GURU_DRAFT_PROBE_ORIGIN || 'http://127.0.0.1:5189',
);
assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
const browser = await chromium.launch();
const key =
  'guru:unit-economics-draft:fixture-user:fixture-project:fixture-product';
const draft = (id, version, price) => ({
  id,
  version,
  model: { pricing: { actual: price } },
  delay: 500,
});
async function open(page) {
  await page.goto(origin.origin);
  await page.evaluate(async () => {
    const probeUrl = new URL('probe.js', window.location.href);
    const probe = await import(probeUrl.href);
    await probe.default();
    window.draftProbe = probe;
  });
}
const write = (page, value) =>
  page.evaluate(
    (encoded) => window.draftProbe.write_draft(encoded),
    JSON.stringify(value),
  );
const read = (page) =>
  page.evaluate(() => JSON.parse(window.draftProbe.read_draft() || 'null'));
const apply = (page, expectedId, value) =>
  page.evaluate(
    ({ expectedId, encoded }) =>
      window.draftProbe.apply_draft(expectedId, encoded),
    { expectedId, encoded: value === null ? '' : JSON.stringify(value) },
  );
try {
  const context = await browser.newContext();
  const first = await context.newPage();
  const second = await context.newPage();
  await open(first);
  await open(second);
  const original = draft('old', 4, '1700');
  assert(await write(first, original));
  assert.deepEqual(await read(first), original);
  await open(first);
  assert.deepEqual(
    await read(first),
    original,
    'reload preserves exact draft, version and delay',
  );
  assert.equal(
    await read(second),
    null,
    'independently opened tab has its own sessionStorage',
  );
  const other = draft('other-tab', 4, '1890');
  assert(await write(second, other));
  const latest = draft('newer', 4, '1900');
  assert(await write(first, latest));
  assert.equal(
    await apply(first, 'old', null),
    false,
    'stale cleanup must not remove newer draft',
  );
  assert.deepEqual(await read(first), latest);
  const rebased = { ...latest, version: 5 };
  assert(await apply(first, 'newer', rebased));
  assert.deepEqual(
    await read(first),
    rebased,
    'accepted update keeps model and rebases version',
  );
  assert(await first.evaluate(() => window.draftProbe.clear_draft()));
  assert.equal(await read(first), null);
  assert.deepEqual(
    await read(second),
    other,
    'clearing one tab cannot clear another',
  );
  await first.evaluate(
    (key) => sessionStorage.setItem(key, '{invalid JSON'),
    key,
  );
  assert.equal(await read(first), null, 'malformed storage is recoverable');
  assert.equal(await apply(first, 'old', null), false);
  await context.close();
  const blockedContext = await browser.newContext();
  await blockedContext.addInitScript(() => {
    Object.defineProperty(window, 'sessionStorage', {
      get() {
        throw new DOMException('Storage blocked', 'SecurityError');
      },
    });
  });
  const blocked = await blockedContext.newPage();
  await open(blocked);
  assert.equal(
    await write(blocked, original),
    false,
    'storage failure signals immediate-save fallback',
  );
  assert.equal(await read(blocked), null);
  assert.equal(await apply(blocked, 'old', null), false);
  await blockedContext.close();
  console.log(
    'WASM browser draft storage: reload, tab isolation, stale CAS, accepted CAS, clear, malformed data and storage denial verified',
  );
} finally {
  await browser.close();
}
