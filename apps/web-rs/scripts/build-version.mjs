import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';

function commit() {
  try {
    return execFileSync('git', ['rev-parse', '--short=12', 'HEAD'], {
      stdio: ['ignore', 'pipe', 'ignore'],
      encoding: 'utf8',
    }).trim();
  } catch {
    return 'nogit';
  }
}

const apiOrigin = process.env.GURU_WEB_API_ORIGIN?.trim();
if (apiOrigin) {
  const api = new URL(apiOrigin);
  if (
    !['http:', 'https:'].includes(api.protocol) ||
    api.username ||
    api.password ||
    api.pathname !== '/' ||
    api.search ||
    api.hash
  ) {
    throw new Error('GURU_WEB_API_ORIGIN must be an HTTP(S) origin');
  }
}

const build =
  process.env.GURU_BUILD_ID?.trim() ||
  `${commit()}-${Date.now().toString(36)}-${randomUUID().slice(0, 8)}`;
if (!/^[\w.-]+$/.test(build)) throw new Error('Invalid GURU_BUILD_ID');
mkdirSync('.generated', { recursive: true });
writeFileSync('.generated/build-id', `${build}\n`);
writeFileSync('.generated/version.json', `${JSON.stringify({ build })}\n`);
