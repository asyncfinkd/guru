import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import {
  compareVisualEvidence,
  loadVisualEvidence,
} from './visual-evidence.mjs';

const { values } = parseArgs({
  options: {
    react: { type: 'string' },
    rust: { type: 'string' },
    output: { type: 'string' },
    'validate-reference': { type: 'string' },
  },
});
if (values['validate-reference']) {
  assert(
    !values.react && !values.rust && !values.output,
    'Reference validation is a separate command',
  );
  const evidence = await loadVisualEvidence(values['validate-reference']);
  assert.equal(evidence.implementation, 'react');
  console.log(
    `Reference verified: ${evidence.images.size} screenshots, ${evidence.manifestSha256}`,
  );
} else {
  assert(
    values.react && values.rust && values.output,
    'Supply --react manifest.json --rust manifest.json --output directory',
  );
  const output = resolve(values.output);
  await mkdir(output, { recursive: true });
  let report;
  try {
    const reference = await loadVisualEvidence(values.react);
    const candidate = await loadVisualEvidence(values.rust);
    report = await compareVisualEvidence(reference, candidate, output);
  } catch (error) {
    report = { status: 'invalid-evidence', error: error.message };
  }
  await writeFile(
    join(output, 'comparison.json'),
    `${JSON.stringify(report, null, 2)}\n`,
  );
  console.log(`${report.status}: ${join(output, 'comparison.json')}`);
  if (!report.status.startsWith('matched-')) process.exitCode = 1;
}
