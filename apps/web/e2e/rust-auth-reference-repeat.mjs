import { chromium } from 'playwright';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join } from 'node:path';
import {
  openVisualPage,
  captureVisualPage,
  comparePng,
} from './visual-browser.mjs';
import { authVisualScenarios } from './auth-scenarios.mjs';
if (!process.env.GURU_REFERENCE_FIXTURE || !process.env.GURU_F05_OUTPUT)
  throw Error('Set disposable GURU_REFERENCE_FIXTURE and GURU_F05_OUTPUT.');
const base = process.env.GURU_F05_OUTPUT;
const fixture = JSON.parse(
  await readFile(process.env.GURU_REFERENCE_FIXTURE, 'utf8'),
);
const original = JSON.parse(
  await readFile(join(base, 'manifest.json'), 'utf8'),
).results;
const dir = base + '-reference-repeats';
await mkdir(dir, { recursive: true });
const browser = await chromium.launch();
const results = [];
const eligible = (result) =>
  result.status === 'different' &&
  result.comparison.maxChannelDelta === 1 &&
  result.comparison.points.length === result.comparison.differingPixels &&
  result.stateDifferences.length === 0;
const unresolved = original
  .filter(
    (result) =>
      result.status === 'failed' ||
      (result.status === 'different' && !eligible(result)),
  )
  .map((result) => result.name);
const digest = (bytes) => createHash('sha256').update(bytes).digest('hex');
try {
  for (const r of original.filter(eligible)) {
    const [theme, width, ...parts] = r.name.split('-');
    const scenario = authVisualScenarios(fixture).find(
      (s) => s.name === parts.join('-'),
    );
    const viewport = {
      width: Number(width),
      height: Number(width) === 1440 ? 900 : 844,
    };
    const covered = new Map();
    const repeats = [];
    const originalPng = await readFile(join(base, r.name + '-react.png'));
    const comparisonPage = await browser.newPage();
    try {
      for (
        let attempt = 1;
        attempt <= 8 && covered.size < r.comparison.points.length;
        attempt++
      ) {
        const opened = await openVisualPage(browser, {
          origin: scenario.requiresSignupDisabled
            ? (process.env.GURU_REFERENCE_SIGNUP_DISABLED_ORIGIN ??
              'http://127.0.0.1:5190')
            : (process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5189'),
          theme,
          viewport,
        });
        let cleanup;
        try {
          cleanup = await scenario.action(opened);
          const repeat = await captureVisualPage(
            opened.page,
            scenario.screenshotOptions,
          );
          const file = `${r.name}-repeat-${attempt}.png`;
          await writeFile(join(dir, file), repeat.bytes);
          const { diff, ...comparison } = await comparePng(
            comparisonPage,
            originalPng,
            repeat.bytes,
          );
          if (diff)
            await writeFile(
              join(dir, `${r.name}-repeat-${attempt}-diff.png`),
              diff,
            );
          repeats.push({
            file,
            sha256: digest(repeat.bytes),
            comparison,
            state: repeat.state,
          });
          for (const point of r.comparison.points) {
            const key = `${point.x},${point.y}`;
            if (covered.has(key)) continue;
            if (
              comparison.points.some(
                (value) =>
                  value.x === point.x &&
                  value.y === point.y &&
                  JSON.stringify(value.reference) ===
                    JSON.stringify(point.reference) &&
                  JSON.stringify(value.candidate) ===
                    JSON.stringify(point.candidate),
              )
            )
              covered.set(key, { ...point, file });
          }
        } finally {
          if (typeof cleanup === 'function') await cleanup();
          await opened.context.close();
        }
      }
      results.push({
        name: r.name,
        total: r.comparison.points.length,
        covered: [...covered.values()],
        unexplained: r.comparison.points.filter(
          (p) => !covered.has(`${p.x},${p.y}`),
        ),
        repeats,
      });
      console.log(r.name, covered.size, r.comparison.points.length);
    } finally {
      await comparisonPage.close();
    }
    await writeFile(
      join(dir, 'manifest.json'),
      JSON.stringify({ results, unresolved }, null, 2) + '\n',
    );
  }
} finally {
  await browser.close();
}
if (unresolved.length || results.some((r) => r.unexplained.length))
  process.exitCode = 1;
