/// <reference types="vitest/config" />
import { execSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { type Plugin, defineConfig } from 'vite';

const apiTarget = process.env.GURU_API_URL ?? 'http://127.0.0.1:8080';

/** The commit the build comes from, or `nogit` outside a checkout. */
function commit(): string {
  try {
    return execSync('git rev-parse --short=12 HEAD', {
      stdio: ['ignore', 'pipe', 'ignore'],
    })
      .toString()
      .trim();
  } catch {
    return 'nogit';
  }
}

/**
 * One id per build, never reused: two builds of the same commit still differ, so every deploy is announced
 * (docs/DEPLOY.md «Новая версия»). `GURU_BUILD_ID` overrides it.
 */
const buildId =
  process.env.GURU_BUILD_ID?.trim() || `${commit()}-${Date.now().toString(36)}`;

/** Emits `version.json` with the build id; the running app compares it with the id it was built with. */
function versionFile(): Plugin {
  return {
    name: 'guru-version-file',
    apply: 'build',
    generateBundle() {
      this.emitFile({
        type: 'asset',
        fileName: 'version.json',
        source: `${JSON.stringify({ build: buildId })}\n`,
      });
    },
  };
}

/** Partition the single Russian source into entry and lazy gate dictionaries. */
function localeChunks(): Plugin {
  const prefix = 'virtual:guru-locale/';
  const source = fileURLToPath(
    new URL('../../packages/content/locales/ru.json', import.meta.url),
  );
  const gateKeys = new Set(['forecasting', 'market']);
  return {
    name: 'guru-locale-chunks',
    resolveId(id) {
      if (id === `${prefix}base` || id === `${prefix}gate`) return `\0${id}`;
    },
    load(id) {
      if (!id.startsWith(`\0${prefix}`)) return;
      this.addWatchFile(source);
      const entries = Object.entries(JSON.parse(readFileSync(source, 'utf8')));
      const gate = id.endsWith('/gate');
      const dictionary = Object.fromEntries(
        entries.filter(([key]) => gateKeys.has(key) === gate),
      );
      return `export default ${JSON.stringify(dictionary)}`;
    },
  };
}

export default defineConfig({
  plugins: [react(), tailwindcss(), versionFile(), localeChunks()],
  define: {
    __BUILD_ID__: JSON.stringify(buildId),
  },
  server: {
    port: 5173,
    // Same-origin proxy keeps the session cookie first-party (TECH.md: deployment).
    proxy: {
      '/api': { target: apiTarget, changeOrigin: false },
      '/healthz': { target: apiTarget },
    },
  },
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['./src/test-setup.ts'],
    css: false,
  },
});
