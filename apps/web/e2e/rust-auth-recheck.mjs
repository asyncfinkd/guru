import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join } from 'node:path';
import { capturePair } from './visual-browser.mjs';
import { authVisualScenarios, withWasmEvidence } from './auth-scenarios.mjs';
assert(
  process.env.GURU_REFERENCE_FIXTURE && process.env.GURU_F05_OUTPUT,
  'Set disposable GURU_REFERENCE_FIXTURE and GURU_F05_OUTPUT.',
);
const base = process.env.GURU_F05_OUTPUT;
const fixture = JSON.parse(
  await readFile(process.env.GURU_REFERENCE_FIXTURE, 'utf8'),
);
const original = JSON.parse(
  await readFile(join(base, 'manifest.json'), 'utf8'),
).results;
const dir = base + '-rechecks';
await mkdir(dir, { recursive: true });
const results = [];
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');
for (const r of original.filter((r) => r.status === 'different')) {
  const [theme, width, ...parts] = r.name.split('-');
  const scenario = authVisualScenarios(fixture).find(
    (s) => s.name === parts.join('-'),
  );
  const viewport = {
    width: Number(width),
    height: Number(width) === 1440 ? 900 : 844,
  };
  const attempts = [];
  const action = async (opened) => {
    const cleanup = await scenario.action(opened);
    return typeof cleanup === 'function' ? { cleanup } : {};
  };
  for (let attempt = 1; attempt <= 4; attempt++) {
    const wasmAssets = new Set();
    const browser = await chromium.launch();
    try {
      const pair = await capturePair(browser, {
        theme,
        viewport,
        reference: {
          origin: scenario.requiresSignupDisabled
            ? (process.env.GURU_REFERENCE_SIGNUP_DISABLED_ORIGIN ??
              'http://127.0.0.1:5190')
            : (process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5189'),
          action,
        },
        candidate: {
          origin: scenario.requiresSignupDisabled
            ? (process.env.GURU_RUST_SIGNUP_DISABLED_ORIGIN ??
              'http://127.0.0.1:5192')
            : (process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5191'),
          action: withWasmEvidence(action, wasmAssets),
        },
        screenshotOptions: scenario.screenshotOptions,
      });
      const { diff, ...comparison } = pair.comparison;
      const name = `${r.name}-recheck-${attempt}`;
      await writeFile(join(dir, name + '-react.png'), pair.reference.bytes);
      await writeFile(join(dir, name + '-rust.png'), pair.candidate.bytes);
      if (diff) await writeFile(join(dir, name + '-diff.png'), diff);
      attempts.push({
        name,
        reference: {
          sha256: digest(pair.reference.bytes),
          state: pair.reference.state,
        },
        candidate: {
          sha256: digest(pair.candidate.bytes),
          state: pair.candidate.state,
          wasmAssets: [...wasmAssets],
        },
        comparison,
        stateDifferences: pair.stateDifferences,
      });
      if (
        comparison.differingPixels === 0 &&
        pair.stateDifferences.length === 0
      )
        break;
    } finally {
      await browser.close();
    }
  }
  const exact = attempts.some(
    (r) =>
      r.comparison.differingPixels === 0 && r.stateDifferences.length === 0,
  );
  results.push({ name: r.name, exact, attempts });
  console.log(
    r.name,
    exact ? 'exact recheck' : 'still different',
    attempts.length,
  );
  await writeFile(
    join(dir, 'manifest.json'),
    JSON.stringify({ results }, null, 2) + '\n',
  );
}

if (
  original.some((result) => result.status === 'failed') ||
  results.some((result) => !result.exact)
)
  process.exitCode = 1;
