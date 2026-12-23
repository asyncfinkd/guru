import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join } from 'node:path';
import { capturePair, openVisualPage } from './visual-browser.mjs';
import { withWasmEvidence } from './auth-scenarios.mjs';
import {
  projectVisualScenarios,
  verifyProjectMutations,
  verifyAdminProjectAccess,
} from './project-scenarios.mjs';
assert(
  process.env.GURU_PROJECT_FIXTURE && process.env.GURU_F05_PROJECT_OUTPUT,
  'Set disposable GURU_PROJECT_FIXTURE and GURU_F05_PROJECT_OUTPUT.',
);
const fixture = JSON.parse(
  await readFile(process.env.GURU_PROJECT_FIXTURE, 'utf8'),
);
const dir = process.env.GURU_F05_PROJECT_OUTPUT;
await mkdir(dir, { recursive: true });
const browser = await chromium.launch();
const results = [];
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');
try {
  for (const theme of process.env.GURU_F05_BEHAVIOR_ONLY
    ? []
    : ['light', 'dark'])
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ]) {
      const combo = `${theme}-${viewport.width}`;
      if (
        process.env.GURU_F05_COMBINATION &&
        process.env.GURU_F05_COMBINATION !== combo
      )
        continue;
      for (const scenario of projectVisualScenarios(
        fixture,
        fixture.activeName,
        fixture.archivedName,
      )) {
        const name = `${combo}-${scenario.name}`;
        if (
          process.env.GURU_F05_SCENARIO &&
          scenario.name !== process.env.GURU_F05_SCENARIO
        )
          continue;
        try {
          const wasmAssets = new Set();
          const pair = await capturePair(browser, {
            theme,
            viewport,
            reference: {
              origin:
                process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5189',
              action: scenario.action,
            },
            candidate: {
              origin: process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5193',
              action: withWasmEvidence(scenario.action, wasmAssets),
            },
            screenshotOptions: { fullPage: true, top: true },
          });
          const { diff, ...comparison } = pair.comparison;
          await writeFile(join(dir, name + '-react.png'), pair.reference.bytes);
          await writeFile(join(dir, name + '-rust.png'), pair.candidate.bytes);
          if (diff) await writeFile(join(dir, name + '-diff.png'), diff);
          const status =
            comparison.differingPixels === 0 &&
            pair.stateDifferences.length === 0
              ? 'exact'
              : 'different';
          results.push({
            name,
            status,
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
          });
          console.log(
            status,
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
    const opened = await openVisualPage(browser, {
      origin: process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5193',
      theme: 'light',
      viewport: { width: 1440, height: 900 },
    });
    try {
      await verifyProjectMutations(opened, fixture);
      assert.deepEqual(opened.errors, []);
      results.push({ name: 'project-mutations', status: 'passed' });
      console.log('PASS project-mutations');
    } catch (error) {
      results.push({
        name: 'project-mutations',
        status: 'failed',
        error: error.message,
      });
      console.log('FAIL project-mutations', error.message);
    } finally {
      await opened.context.close();
    }
    if (process.env.GURU_PROJECT_ADMIN_FIXTURE) {
      const admin = JSON.parse(
        await readFile(process.env.GURU_PROJECT_ADMIN_FIXTURE, 'utf8'),
      );
      for (const [frontend, origin] of [
        ['react', process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5189'],
        ['rust', process.env.GURU_RUST_ORIGIN ?? 'http://127.0.0.1:5193'],
      ]) {
        const opened = await openVisualPage(browser, {
          origin,
          theme: 'light',
          viewport: { width: 1440, height: 900 },
        });
        const name = `${frontend}-admin-project-access`;
        try {
          await verifyAdminProjectAccess(opened, admin);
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
  }
} finally {
  await writeFile(
    join(dir, 'manifest.json'),
    JSON.stringify({ results }, null, 2) + '\n',
  );
  await browser.close();
}
if (results.some((r) => r.status === 'failed' || r.status === 'different'))
  process.exitCode = 1;
