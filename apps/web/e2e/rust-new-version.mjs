import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';
import {
  capturePair,
  localVisualOrigin,
  openVisualPage,
} from './visual-browser.mjs';

const reference = localVisualOrigin(process.env.GURU_REFERENCE_ORIGIN).origin;
const candidate = localVisualOrigin(process.env.GURU_RUST_ORIGIN).origin;
const output = process.env.GURU_VERSION_OUTPUT;
assert(output, 'Set GURU_VERSION_OUTPUT');
await mkdir(output, { recursive: true });

const title = 'Доступна новая версия GURU';
const dialog = (page) => page.getByRole('alertdialog', { name: title });
const refresh = (page) => dialog(page).getByRole('button');
const manifestRequest = /\/version\.json\?t=\d+$/;

async function openLogin({ page, origin }) {
  const current = await page.request.get(new URL('/version.json', origin).href);
  assert(current.ok());
  const { build } = await current.json();
  let manifest = { build };
  await page.route(manifestRequest, (route) =>
    route.fulfill({ json: manifest }),
  );
  const checked = page.waitForResponse(manifestRequest);
  await page.goto(new URL('/login', origin).href);
  await page.getByRole('button', { name: 'Войти', exact: true }).waitFor();
  await checked;
  return async (next = `${build}-new`, event = 'online') => {
    manifest = { build: next };
    await page.evaluate(
      (event) =>
        (event === 'visibilitychange' ? document : window).dispatchEvent(
          new Event(event),
        ),
      event,
    );
  };
}

function holdLogin(page) {
  const { promise: held, resolve: release } = Promise.withResolvers();
  const { promise: started, resolve: start } = Promise.withResolvers();
  const route = page.route('**/api/auth/login', async (request) => {
    start();
    const send = await held;
    await (send ? request.continue() : request.abort());
  });
  return { route, started, release };
}

async function login(page, { email, password }) {
  await page.getByLabel('Email', { exact: true }).fill(email);
  await page.getByLabel('Пароль', { exact: true }).fill(password);
  await page.getByRole('button', { name: 'Войти', exact: true }).click();
}

async function verifyDialog(page) {
  await dialog(page).waitFor();
  await page.waitForFunction(
    () => document.activeElement?.closest('[role=alertdialog]') != null,
  );
  const state = await page
    .locator('#root')
    .evaluate((root) => [
      root.inert,
      root.getAttribute('aria-hidden'),
      document.body.style.overflow,
    ]);
  assert.deepEqual(state, [true, 'true', 'hidden']);
  for (const key of ['Escape', 'Tab', 'Shift+Tab']) {
    await page.keyboard.press(key);
    assert(await dialog(page).isVisible());
    assert(
      await refresh(page).evaluate(
        (button) => button === document.activeElement,
      ),
    );
  }
}

async function journey(browser, origin) {
  const opened = await openVisualPage(browser, {
    origin,
    theme: 'light',
    viewport: { width: 1440, height: 900 },
  });
  const { page } = opened;
  try {
    const account = {
      email: `${randomUUID()}@example.test`,
      password: randomUUID(),
      name: 'Проверка обновления',
    };
    const call = (path, data) =>
      page.request.post(`${origin}/api/auth/${path}`, { data });
    assert((await call('register', account)).ok());
    assert((await call('logout')).ok());
    const current = await page.request.get(`${origin}/version.json`);
    const { build } = await current.json();
    const switchBuild = await openLogin(opened);
    const malformed = page.waitForResponse(manifestRequest);
    await switchBuild(null, 'focus');
    await malformed;
    assert.equal(await dialog(page).count(), 0);
    const pending = holdLogin(page);
    await pending.route;
    try {
      await login(page, account);
      await pending.started;
      await switchBuild(undefined, 'visibilitychange');
      await verifyDialog(page);
      await refresh(page).click();
      await dialog(page)
        .getByRole('button', { name: /Сохраняем изменения/ })
        .waitFor();
      await page.waitForTimeout(800);
      assert(
        await dialog(page).isVisible(),
        'The app must wait for the in-flight write',
      );
      await switchBuild(build);
      const reloaded = page.waitForEvent('request', (request) =>
        request.isNavigationRequest(),
      );
      pending.release(true);
      await reloaded;
      await page.waitForURL(`${origin}/`);
      assert((await page.request.get(`${origin}/api/auth/me`)).ok());
      assert.deepEqual(opened.errors, []);
    } finally {
      pending.release(false);
    }
  } finally {
    await opened.context.close();
  }
}

const browser = await chromium.launch({ args: ['--disable-partial-raster'] });
try {
  for (const origin of [reference, candidate]) await journey(browser, origin);
  console.log('Both release journeys passed');
  if (!process.env.GURU_VERSION_BEHAVIOR_ONLY) {
    for (const theme of ['light', 'dark']) {
      for (const viewport of [
        { width: 1440, height: 900 },
        { width: 390, height: 844 },
      ]) {
        for (const saving of [false, true]) {
          const name = `${theme}-${viewport.width}-${saving ? 'saving' : 'notice'}`;
          const action = async (opened) => {
            const { page } = opened;
            const switchBuild = await openLogin(opened);
            let pending;
            if (saving) {
              pending = holdLogin(page);
              await pending.route;
              await login(page, {
                email: 'release@example.test',
                password: 'synthetic-password',
              });
              await pending.started;
            }
            await switchBuild();
            await verifyDialog(page);
            if (saving) {
              await refresh(page).click();
              await dialog(page)
                .getByRole('button', { name: /Сохраняем изменения/ })
                .waitFor();
            }
            return {
              cleanup: () => pending?.release(false),
              waitForNetworkIdle: !saving,
            };
          };
          const pair = await capturePair(browser, {
            theme,
            viewport,
            reference: { origin: reference, action },
            candidate: { origin: candidate, action },
          });
          for (const [label, capture] of [
            ['react', pair.reference],
            ['rust', pair.candidate],
          ]) {
            await writeFile(
              join(output, `${name}-${label}.png`),
              capture.bytes,
            );
          }
          if (pair.comparison.diff)
            await writeFile(
              join(output, `${name}-diff.png`),
              pair.comparison.diff,
            );
          assert.equal(pair.comparison.differingPixels, 0, name);
          assert.deepEqual(pair.stateDifferences, [], name);
          assert(
            pair.candidate.wasmAssets.length,
            `${name}: missing WASM evidence`,
          );
          console.log(`${name}: exact`);
        }
      }
    }
  }
} finally {
  await browser.close();
}
