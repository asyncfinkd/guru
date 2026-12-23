import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { writeFile } from 'node:fs/promises';
import { setTimeout as sleep } from 'node:timers/promises';
import { request } from 'playwright';

/**
 * A new synthetic account for fixtures that need provider grants. OAuth ends in a browser redirect, which is not
 * a typed operation, so the grants go through the real connect and callback routes here.
 */
export async function yandexSeeder(apiOrigin, name) {
  const context = await request.newContext({ baseURL: apiOrigin.origin });
  const api = async (method, path, data, version) => {
    const response = await context.fetch(`/api${path}`, {
      method,
      data,
      headers: version === undefined ? {} : { 'If-Match': String(version) },
    });
    assert(response.ok(), `${method} ${path}: ${response.status()}`);
    return response.json();
  };
  const until = async (path, ready) => {
    for (let attempt = 0; attempt < 60; attempt += 1) {
      const value = await api('GET', path);
      if (ready(value)) return value;
      await sleep(500);
    }
    throw new Error(`Timed out waiting for ${path}`);
  };
  const email = `f02-${name}-${randomUUID()}@example.test`;
  const password = randomUUID();
  await api('POST', '/auth/register', {
    email,
    password,
    name: `F02 synthetic ${name}`,
  });
  return {
    email,
    password,
    api,
    until,
    dispose: () => context.dispose(),
    async project(projectName, website) {
      const { id } = await api('POST', '/projects', { name: projectName });
      await api('PUT', `/projects/${id}/profile`, { website }, 0);
      return id;
    },
    async authorize(id, source) {
      const { url } = await api(
        'POST',
        `/projects/${id}/yandex/${source}/connect`,
      );
      const state = new URL(url).searchParams.get('state');
      const response = await context.get(
        `/api/integrations/yandex/callback?state=${state}&code=synthetic`,
        { maxRedirects: 0 },
      );
      assert.match(response.headers().location, /result=authorized$/);
    },
    async discover(id, source) {
      const { view } = await api(
        'POST',
        `/projects/${id}/yandex/${source}/discover`,
      );
      assert.equal(view.state, 'connected');
    },
    /** Lets the real worker finish one Direct import. */
    async importDirect(id) {
      const path = `/projects/${id}/yandex/direct/import`;
      await api('POST', path);
      const { job } = await until(path, ({ job }) =>
        ['done', 'failed'].includes(job.status),
      );
      assert.equal(job.status, 'done', JSON.stringify(job));
    },
  };
}

/** For the native test: saves the fixture and keeps the stub until interrupted. */
export async function holdFixture(output, fixture) {
  await writeFile(output, JSON.stringify(fixture), { mode: 0o600, flag: 'wx' });
  console.log('Seeded; the Yandex stub keeps running until interrupted');
  await new Promise((resolve) => {
    process.once('SIGINT', resolve);
    process.once('SIGTERM', resolve);
  });
}
