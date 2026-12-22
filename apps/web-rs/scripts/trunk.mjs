import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';

// Run from the app directory. The explicit local proxy target and the WASM
// production API origin are intentionally independent configuration values.
const [command, ...args] = process.argv.slice(2);
let trunkArgs;
if (command === 'serve') {
  const api = new URL(process.env.GURU_API_URL || 'http://127.0.0.1:8080');
  if (
    !['http:', 'https:'].includes(api.protocol) ||
    api.username ||
    api.password ||
    api.pathname !== '/' ||
    api.search ||
    api.hash
  ) {
    throw new Error('GURU_API_URL must be an HTTP(S) origin');
  }
  const config = readFileSync('Trunk.toml', 'utf8').replaceAll(
    'http://127.0.0.1:8080',
    api.origin,
  );
  writeFileSync('.trunk.local.toml', config);
  trunkArgs = ['serve', '--config', '.trunk.local.toml', ...args];
} else if (command === 'build') {
  trunkArgs = ['build', '--release', '--cargo-profile', 'web-release', ...args];
} else {
  throw new Error('Usage: node scripts/trunk.mjs serve|build [trunk options]');
}
const child = spawnSync('trunk', trunkArgs, { stdio: 'inherit' });
if (child.error) throw child.error;
process.exitCode = child.status ?? 1;
