import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { realpathSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { isAbsolute, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

import { localVisualOrigin } from './visual-browser.mjs';

// Run against a temporary release store and two loopback SPAs sharing a
// disposable API. The CLI switches only the temporary Rust release symlink.
const origin = localVisualOrigin(process.env.GURU_ROLLBACK_RUST_ORIGIN).origin;
const react = localVisualOrigin(process.env.GURU_ROLLBACK_REACT_ORIGIN).origin;
assert.notEqual(origin, react);
const release = fileURLToPath(
  new URL('../../../deploy/rust-web-release.py', import.meta.url),
);
assert(
  process.env.GURU_ROLLBACK_ROOT,
  'Set GURU_ROLLBACK_ROOT to the temporary deployment store',
);
const root = realpathSync(process.env.GURU_ROLLBACK_ROOT);
const rootInTemp = relative(realpathSync(tmpdir()), root);
assert(
  rootInTemp && !isAbsolute(rootInTemp) && rootInTemp.split(sep)[0] !== '..',
  'Use a temporary deployment store',
);
const rollback = (...args) =>
  execFileSync('python3', [release, '--root', root, 'rollback', ...args], {
    encoding: 'utf8',
  });
const browser = await chromium.launch();
try {
  const context = await browser.newContext({ locale: 'ru-RU' });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  const build = async (server = origin) => {
    const response = await context.request.get(`${server}/version.json`);
    assert(response.ok(), await response.text());
    return (await response.json()).build;
  };
  const active = await build();
  const legacy = await build(react);
  assert.notEqual(active, legacy);
  const api = async (path, method, data) => {
    const response = await context.request.fetch(`${origin}/api${path}`, {
      method,
      data,
    });
    assert(response.ok(), `${method} ${path}: ${await response.text()}`);
    return response.status() === 204 ? undefined : response.json();
  };
  const account = {
    email: `rust-stage-${randomUUID()}@example.test`,
    password: randomUUID(),
    name: 'Проверка релиза',
  };
  await api('/auth/register', 'POST', account);
  await api('/auth/logout', 'POST');
  await page.goto(`${origin}/login`);
  await page.getByLabel('Email', { exact: true }).fill(account.email);
  await page.getByLabel('Пароль', { exact: true }).fill(account.password);
  await page.getByRole('button', { name: 'Войти', exact: true }).click();
  await page.waitForURL(`${origin}/`);
  await page.locator('[data-route="projects"]').waitFor();
  const project = await api('/projects', 'POST', { name: 'Ателье Релиз' });
  const path = `/projects/${project.id}`;
  const category = await api(`${path}/categories`, 'POST', { name: 'Рюкзаки' });
  const product = await api(`${path}/products`, 'POST', {
    name: 'Рюкзак А',
    primary_category_id: category.id,
    continuum: 'pure_product',
  });
  await api(`${path}/product-selection`, 'PUT', {
    category_id: category.id,
    product_id: product.id,
    uncategorized: false,
  });
  const target = `${path}/gates/analytics?source=rollback#unit-economics-block`;
  const block = page.locator('#unit-economics-block');
  const assertProject = async () => {
    await block.waitFor({ timeout: 60000 });
    await block
      .getByText('Рюкзак А', { exact: true })
      .first()
      .waitFor({ timeout: 60000 });
  };
  const wasmResponse = page.waitForResponse((response) =>
    response.url().endsWith('.wasm'),
  );
  await page.goto(`${origin}${target}`);
  await assertProject();
  const wasm = await wasmResponse;
  const wasmPath = new URL(wasm.url()).pathname;
  assert.equal(wasm.headers()['content-type'], 'application/wasm');
  assert.match(wasm.headers()['cache-control'], /immutable/);

  rollback('react');
  try {
    assert.equal(await build(), legacy);
    const redirect = await context.request.get(`${origin}${target}`, {
      maxRedirects: 0,
    });
    assert.equal(redirect.status(), 302);
    assert.equal(
      redirect.headers().location,
      `${react}${target.split('#')[0]}`,
    );
    assert.equal(
      (await context.request.get(`${origin}${wasmPath}`)).status(),
      200,
    );
    await page.reload();
    await page.waitForURL(`${react}${target}`);
    await assertProject();
  } finally {
    rollback();
  }

  assert.equal(await build(), active);
  await page.goto(`${origin}${target}`);
  await assertProject();
  assert.equal(
    (await api(`${path}/product-selection`, 'GET')).product_id,
    product.id,
  );
  assert.deepEqual(errors, []);
  console.log(
    `Login, project navigation and session-preserving React rollback passed (${active} ↔ ${legacy}).`,
  );
} finally {
  await browser.close();
}
