import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, readFile, realpath, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, isAbsolute, join, relative, resolve } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { chromium } from 'playwright';
import { comparePng, visualStateDifferences } from './visual-browser.mjs';
import {
  VISUAL_SLICES,
  includesVisualCase,
  requiredVisualCases,
} from './visual-cases.mjs';

const require = createRequire(import.meta.url);
const { version: playwrightVersion } = require('playwright/package.json');
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const captureKey = ({ theme, viewport, name }) =>
  `${theme}-${viewport.width}x${viewport.height}/${name}`;
const journeyKey = ({ theme, viewport }) =>
  `${theme}-${viewport.width}x${viewport.height}`;
const fixtureFields = [
  'projectId',
  'categoryId',
  'productId',
  'controlProductId',
];
const optionalFixtureFields = [
  'emptyProjectId',
  'serviceId',
  'hasEmptyAccount',
];
const environmentFields = [
  'reference',
  'browser',
  'playwright',
  'os',
  'arch',
  'fixedTime',
  'locale',
  'timezone',
  'deviceScaleFactor',
  'themes',
  'viewports',
];

function within(root, path) {
  const child = relative(root, path);
  return (
    child !== '' &&
    !isAbsolute(child) &&
    child !== '..' &&
    !child.startsWith('../')
  );
}

function checkViewport(viewport) {
  assert(Number.isInteger(viewport?.width) && viewport.width > 0);
  assert(Number.isInteger(viewport?.height) && viewport.height > 0);
}

async function checkImage(root, image) {
  assert(typeof image.file === 'string' && !isAbsolute(image.file));
  const path = resolve(root, image.file);
  assert(within(root, path), `Image path escapes evidence: ${image.file}`);
  const actual = await realpath(path);
  assert(within(root, actual), `Image symlink escapes evidence: ${image.file}`);
  const bytes = await readFile(actual);
  assert(
    bytes.length >= 24 &&
      bytes.subarray(0, 8).equals(Buffer.from('89504e470d0a1a0a', 'hex')) &&
      bytes.subarray(12, 16).toString('ascii') === 'IHDR',
    `Invalid PNG: ${image.file}`,
  );
  assert.equal(bytes.length, image.bytes, `Image size changed: ${image.file}`);
  assert.equal(
    sha256(bytes),
    image.sha256,
    `Image hash changed: ${image.file}`,
  );
  assert.deepEqual(
    { width: bytes.readUInt32BE(16), height: bytes.readUInt32BE(20) },
    image.dimensions,
    `Image dimensions changed: ${image.file}`,
  );
  return bytes;
}

/** Validate every recorded PNG and completed journey before using it as evidence.
 * Version 1 is the immutable S0.3 React capture; v2 identifies actual frontend builds. */
export async function loadVisualEvidence(manifestPath) {
  const file = await realpath(manifestPath);
  const root = dirname(file);
  const contents = await readFile(file);
  const data = JSON.parse(contents);
  assert([1, 2].includes(data.version), 'Unsupported visual evidence manifest');
  const implementation = data.version === 1 ? 'react' : data.implementation;
  const revision = data.version === 1 ? data.reference : data.revision;
  const slice = data.version === 1 ? 'all' : data.slice;
  assert(['react', 'rust'].includes(implementation));
  assert(VISUAL_SLICES.includes(slice), `Unknown capture slice: ${slice}`);
  assert(
    /^[a-f0-9]{40}$/.test(data.reference) && /^[a-f0-9]{40}$/.test(revision),
  );
  if (data.version === 2) {
    assert.equal(
      data.buildVerified,
      true,
      'Capture build was not re-verified after the journey',
    );
    assert(
      typeof data.buildId === 'string' &&
        data.buildId.startsWith(revision.slice(0, 12)),
      'Capture build does not match revision',
    );
  }
  for (const field of environmentFields)
    assert(data[field] !== undefined, `Missing environment field: ${field}`);
  for (const field of fixtureFields)
    assert(
      typeof data.fixture?.[field] === 'string' && data.fixture[field],
      `Missing fixture field: ${field}`,
    );
  assert.deepEqual([...data.themes].sort(), ['dark', 'light']);
  assert.deepEqual(data.viewports, [
    { width: 1440, height: 900 },
    { width: 390, height: 844 },
  ]);
  const combinations = new Set(
    data.themes.flatMap((theme) =>
      data.viewports.map((viewport) => journeyKey({ theme, viewport })),
    ),
  );
  const journeys = new Set();
  for (const journey of data.journeys) {
    checkViewport(journey.viewport);
    const key = journeyKey(journey);
    assert(
      combinations.has(key) && !journeys.has(key),
      `Unexpected or duplicate journey: ${key}`,
    );
    assert.equal(journey.status, 'passed', `Incomplete journey: ${key}`);
    assert.deepEqual(journey.pageErrors, [], `Browser errors in ${key}`);
    journeys.add(key);
  }
  assert.deepEqual(
    journeys,
    combinations,
    'Missing theme/viewport combinations',
  );
  const images = new Map();
  for (const image of data.images) {
    assert(
      /^[a-z0-9-]+$/.test(image.name),
      `Invalid capture name: ${image.name}`,
    );
    assert(
      includesVisualCase(slice, image.name),
      `Capture outside declared slice: ${image.name}`,
    );
    checkViewport(image.viewport);
    checkViewport(image.dimensions);
    assert(
      combinations.has(journeyKey(image)),
      `Unexpected capture configuration: ${image.file}`,
    );
    assert(
      typeof image.fullPage === 'boolean' &&
        typeof image.path === 'string' &&
        image.path.startsWith('/'),
    );
    if (image.fullPage) {
      assert(
        image.dimensions.width >= image.viewport.width &&
          image.dimensions.height >= image.viewport.height,
        `Full-page image is smaller than the viewport: ${image.file}`,
      );
    } else
      assert.deepEqual(
        image.dimensions,
        image.viewport,
        `Viewport screenshot has different dimensions: ${image.file}`,
      );
    for (const field of ['scroll', 'document', 'font', 'selected', 'open'])
      assert(
        image[field] !== undefined,
        `Missing capture state ${field}: ${image.file}`,
      );
    if (implementation === 'rust') {
      assert(
        Array.isArray(image.wasmAssets) &&
          image.wasmAssets.length > 0 &&
          image.wasmAssets.every(
            (asset) =>
              typeof asset === 'string' &&
              asset.startsWith('/') &&
              asset.endsWith('.wasm'),
          ),
        `No Rust WASM resource evidence: ${image.file}`,
      );
    }
    const key = captureKey(image);
    assert(!images.has(key), `Duplicate capture: ${key}`);
    await checkImage(root, image);
    images.set(key, image);
  }
  for (const combination of combinations)
    for (const name of requiredVisualCases(slice, data.fixture))
      assert(
        images.has(`${combination}/${name}`),
        `Missing required capture: ${combination}/${name}`,
      );
  assert(images.size > 0, 'No screenshots found');
  return {
    file,
    root,
    data,
    implementation,
    revision,
    slice,
    images,
    manifestSha256: sha256(contents),
  };
}

function describe(evidence) {
  const { file, data, implementation, revision, slice, manifestSha256 } =
    evidence;
  return {
    file,
    implementation,
    revision,
    buildId: data.buildId ?? null,
    slice,
    manifestSha256,
    captures: evidence.images.size,
  };
}

/** Comparisons fail for unmatched fixture, environment, state, dimensions or
 * even a single differing RGBA channel. Old full React captures can establish
 * expected states for an explicitly identified Rust feature slice. */
export async function compareVisualEvidence(reference, candidate, output) {
  assert.equal(
    reference.implementation,
    'react',
    'Reference must be a React capture',
  );
  assert.equal(
    candidate.implementation,
    'rust',
    'Candidate must be an identified Rust capture',
  );
  assert.notEqual(
    reference.file,
    candidate.file,
    'Supply separate reference and candidate manifests',
  );
  assert(
    reference.slice === 'all' || reference.slice === candidate.slice,
    'Reference does not cover the candidate slice',
  );
  for (const field of environmentFields)
    assert.deepEqual(
      candidate.data[field],
      reference.data[field],
      `Capture environment differs: ${field}`,
    );
  for (const field of fixtureFields)
    assert.equal(
      candidate.data.fixture[field],
      reference.data.fixture[field],
      `Fixture differs: ${field}`,
    );
  for (const field of optionalFixtureFields)
    if (reference.data.version === 2)
      assert.equal(
        candidate.data.fixture[field],
        reference.data.fixture[field],
        `Fixture differs: ${field}`,
      );
  assert.equal(
    playwrightVersion,
    reference.data.playwright,
    'Comparator Playwright version differs from captures',
  );
  const expected = new Map(
    [...reference.images].filter(([, image]) =>
      includesVisualCase(candidate.slice, image.name),
    ),
  );
  const missing = [...expected.keys()].filter(
    (key) => !candidate.images.has(key),
  );
  const extra = [...candidate.images.keys()].filter(
    (key) => !expected.has(key),
  );
  const report = {
    status: 'differences',
    reference: describe(reference),
    candidate: describe(candidate),
    slice: candidate.slice,
    expected: expected.size,
    compared: 0,
    missing,
    extra,
    pairs: [],
  };
  const browser = await chromium.launch();
  try {
    assert.equal(
      browser.version(),
      reference.data.browser,
      'Comparator Chromium version differs from captures',
    );
    const page = await browser.newPage();
    for (const [key, left] of expected) {
      const right = candidate.images.get(key);
      if (!right) continue;
      const stateDifferences = visualStateDifferences(left, right);
      let comparison = {
        reference: left.dimensions,
        candidate: right.dimensions,
        differingPixels: 0,
        maxChannelDelta: 0,
        bounds: null,
        points: [],
        diff: null,
      };
      // Recheck the retained files; byte equality is an exact shortcut.
      const leftBytes = await checkImage(reference.root, left);
      const rightBytes = await checkImage(candidate.root, right);
      if (!leftBytes.equals(rightBytes)) {
        comparison = await comparePng(page, leftBytes, rightBytes);
      }
      const { diff, ...metrics } = comparison;
      let diffFile = null;
      if (diff) {
        diffFile = `${key}-diff.png`;
        await mkdir(dirname(join(output, diffFile)), { recursive: true });
        await writeFile(join(output, diffFile), diff);
      }
      report.pairs.push({
        key,
        referenceFile: left.file,
        candidateFile: right.file,
        stateDifferences,
        ...metrics,
        diffFile,
      });
      report.compared++;
    }
  } finally {
    await browser.close();
  }
  if (
    !missing.length &&
    !extra.length &&
    report.pairs.every(
      (pair) => !pair.differingPixels && !pair.stateDifferences.length,
    )
  )
    report.status =
      candidate.slice === 'all' ? 'matched-full-journey' : 'matched-slice';
  return report;
}
