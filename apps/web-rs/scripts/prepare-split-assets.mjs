import { createHash } from 'node:crypto';
import { readFile, readdir, rename, writeFile } from 'node:fs/promises';
import { extname, join } from 'node:path';

const [dist, template] = process.argv.slice(2);
if (!dist || !template)
  throw new Error('Provide the split build directory and HTML template.');

const { build } = JSON.parse(
  await readFile(join(dist, 'version.json'), 'utf8'),
);
const suffix = createHash('sha256').update(build).digest('hex').slice(0, 16);
const names = new Map(
  (await readdir(dist))
    .filter((name) => /\.(css|js|wasm)$/.test(name))
    .map((name) => {
      const extension = extname(name);
      return [
        name,
        `${name.slice(0, -extension.length)}-${suffix}${extension}`,
      ];
    }),
);

// Change only browser URLs. The bindgen import-object module specifiers
// must still match those recorded inside the compiled WebAssembly.
for (const [name, versioned] of names) {
  const source = join(dist, name);
  if (name.endsWith('.js')) {
    const references = /(\bfrom\s+|\bnew URL\(\s*)(['"])(\.\/)?([\w.-]+)\2/g;
    const script = (await readFile(source, 'utf8')).replace(
      references,
      (match, operator, quote, local, target) =>
        names.has(target)
          ? `${operator}${quote}${local ?? ''}${names.get(target)}${quote}`
          : match,
    );
    await writeFile(source, script);
  }
  await rename(source, join(dist, versioned));
}

async function link(original) {
  const name = names.get(original);
  if (!name) throw new Error(`Missing split asset ${original}`);
  const data = await readFile(join(dist, name));
  const integrity = createHash('sha384').update(data).digest('base64');
  return `href="/${name}" integrity="sha384-${integrity}"`;
}

const index = await readFile(template, 'utf8');
await writeFile(
  join(dist, 'index.html'),
  index
    .replace(
      '<link data-trunk rel="tailwind-css" href="src/styles.css" />',
      `<link rel="stylesheet" ${await link('styles.css')} />`,
    )
    .replace(
      '<link data-trunk rel="copy-file" href=".generated/version.json" />',
      '',
    )
    .replace(
      '<link data-trunk rel="rust" data-bin="guru-web" data-wasm-opt="z" />',
      [
        `<link rel="modulepreload" ${await link('guru_web.js')} crossorigin />`,
        `<link rel="preload" as="fetch" type="application/wasm" ${await link('guru_web_bg.wasm')} crossorigin />`,
        `<script type="module">import init from "/${names.get('guru_web.js')}"; await init();</script>`,
      ].join('\n    '),
    ),
);
