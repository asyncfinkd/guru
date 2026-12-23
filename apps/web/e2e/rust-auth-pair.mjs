import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join } from 'node:path';
import { capturePair, openVisualPage } from './visual-browser.mjs';
import {
  authVisualScenarios,
  verifyGuardRedirect,
  verifyLoginSession,
  verifyRegisterSession,
  verifyAuthLinks,
  verifyRegistrationErrorRecovery,
  withWasmEvidence,
} from './auth-scenarios.mjs';
assert(
  process.env.GURU_REFERENCE_FIXTURE && process.env.GURU_F05_OUTPUT,
  'Set disposable GURU_REFERENCE_FIXTURE and GURU_F05_OUTPUT.',
);
const fixture = JSON.parse(
  await readFile(process.env.GURU_REFERENCE_FIXTURE, 'utf8'),
);
const dir = process.env.GURU_F05_OUTPUT;
await mkdir(dir, { recursive: true });
// Partial raster varies anti-aliased edges between identical captures.
const browser = await chromium.launch({
  args: ['--disable-partial-raster'],
});
const results = [];
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');
const ref = {
  enabled: process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5189',
  disabled:
    process.env.GURU_REFERENCE_SIGNUP_DISABLED_ORIGIN ??
    'http://127.0.0.1:5190',
};
const rust = {
  enabled: process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5191',
  disabled:
    process.env.GURU_RUST_SIGNUP_DISABLED_ORIGIN ?? 'http://127.0.0.1:5192',
};
try {
  for (const theme of process.env.GURU_F05_BEHAVIOR_ONLY
    ? []
    : ['light', 'dark'])
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ]) {
      const combination = `${theme}-${viewport.width}`;
      if (
        process.env.GURU_F05_COMBINATION &&
        process.env.GURU_F05_COMBINATION !== combination
      )
        continue;
      for (const scenario of authVisualScenarios(fixture)) {
        if (
          process.env.GURU_F05_SCENARIO &&
          process.env.GURU_F05_SCENARIO !== scenario.name
        )
          continue;
        const name = `${combination}-${scenario.name}`;
        const key = scenario.requiresSignupDisabled ? 'disabled' : 'enabled';
        const action = async (opened) => {
          const cleanup = await scenario.action(opened);
          return typeof cleanup === 'function' ? { cleanup } : {};
        };
        try {
          const wasmAssets = new Set();
          const pair = await capturePair(browser, {
            theme,
            viewport,
            reference: { origin: ref[key], action },
            candidate: {
              origin: rust[key],
              action: withWasmEvidence(action, wasmAssets),
            },
            screenshotOptions: scenario.screenshotOptions,
          });
          const { diff, ...comparison } = pair.comparison;
          await writeFile(join(dir, name + '-react.png'), pair.reference.bytes);
          await writeFile(join(dir, name + '-rust.png'), pair.candidate.bytes);
          if (diff) await writeFile(join(dir, name + '-diff.png'), diff);
          const result = {
            name,
            reference: {
              sha256: digest(pair.reference.bytes),
              state: pair.reference.state,
              dimensions: pair.reference.dimensions,
            },
            candidate: {
              sha256: digest(pair.candidate.bytes),
              state: pair.candidate.state,
              dimensions: pair.candidate.dimensions,
              wasmAssets: [...wasmAssets],
            },
            comparison,
            stateDifferences: pair.stateDifferences,
            status:
              comparison.differingPixels === 0 &&
              pair.stateDifferences.length === 0
                ? 'exact'
                : 'different',
          };
          results.push(result);
          console.log(
            result.status,
            name,
            comparison.differingPixels,
            pair.stateDifferences.join(','),
          );
        } catch (error) {
          results.push({ name, status: 'failed', error: error.message });
          console.log('FAIL', name, error.message);
        }
        await writeFile(
          join(dir, 'manifest.json'),
          JSON.stringify({ results }, null, 2) + '\n',
        );
      }
    }
  if (!process.env.GURU_F05_SCENARIO && !process.env.GURU_F05_VISUAL_ONLY) {
    const target = `/projects/${fixture.projectId}/passport?source=direct#passport-source-direct`;
    for (const [name, action] of [
      ['links', verifyAuthLinks],
      ['error-recovery', verifyRegistrationErrorRecovery],
      [
        'guard',
        ({ page, origin }) => verifyGuardRedirect({ page, origin, target }),
      ],
      [
        'login-session',
        async (opened) => {
          await verifyGuardRedirect({ ...opened, target });
          await verifyLoginSession({ ...opened, fixture, redirect: target });
          await opened.page.locator('[data-route=passport]').waitFor();
        },
      ],
      [
        'registration-session',
        async (opened) => {
          await verifyRegisterSession({
            ...opened,
            fixture,
            values: {
              email: `f05-rust-${Date.now()}@example.test`,
              name: '  Тестовая   мастерская  ',
              password: 'fixture-password-2026',
            },
          });
          await opened.page.locator('[data-route=projects]').waitFor();
        },
      ],
    ]) {
      const opened = await openVisualPage(browser, {
        origin: rust.enabled,
        theme: 'light',
        viewport: { width: 1440, height: 900 },
      });
      try {
        await action(opened);
        assert.deepEqual(opened.errors, []);
        results.push({ name, status: 'passed' });
        console.log('PASS', name);
      } catch (error) {
        results.push({ name, status: 'failed', error: error.message });
        console.log('FAIL', name, error.message);
      } finally {
        await opened.context.close();
      }
    }
  }
} finally {
  await writeFile(
    join(dir, 'manifest.json'),
    JSON.stringify({ results }, null, 2) + '\n',
  );
  await browser.close();
}
if (
  results.some(
    (result) => result.status === 'failed' || result.status === 'different',
  )
)
  process.exitCode = 1;
