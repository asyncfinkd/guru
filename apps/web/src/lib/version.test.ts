import { describe, expect, it, vi } from 'vitest';

import { checkVersion, compareBuild, deployedBuild } from './version';

/** docs/DEPLOY.md «Новая версия». */
describe('Новая версия: build id comparison', () => {
  it('reads the build id of version.json and rejects anything else', () => {
    expect(deployedBuild({ build: 'abc-1' })).toBe('abc-1');
    expect(deployedBuild({ build: '' })).toBeNull();
    expect(deployedBuild({ build: 5 })).toBeNull();
    expect(deployedBuild(null)).toBeNull();
    expect(deployedBuild('<!doctype html>')).toBeNull();
  });

  it('is new only on a readable, different id', () => {
    expect(compareBuild('a', 'a')).toBe('same');
    expect(compareBuild('a', 'b')).toBe('new');
    expect(compareBuild('a', null)).toBe('unknown');
  });

  const json = (body: unknown, ok = true) =>
    vi.fn(
      async () => ({ ok, json: async () => body }) as Response,
    ) as unknown as typeof fetch;

  it('fetches past every cache', async () => {
    const f = json({ build: 'a' });
    expect(await checkVersion('a', f, () => 42)).toBe('same');
    expect(f).toHaveBeenCalledWith(
      '/version.json?t=42',
      expect.objectContaining({ cache: 'no-store' }),
    );
  });

  it('reports a deploy', async () => {
    expect(await checkVersion('a', json({ build: 'b' }))).toBe('new');
  });

  it('never reports a deploy on an error or the SPA fallback', async () => {
    expect(await checkVersion('a', json({ build: 'b' }, false))).toBe(
      'unknown',
    );
    const html = vi.fn(
      async () =>
        ({ ok: true, json: async () => JSON.parse('<html>') }) as Response,
    );
    expect(await checkVersion('a', html as unknown as typeof fetch)).toBe(
      'unknown',
    );
    const offline = vi.fn(async () => {
      throw new TypeError('Failed to fetch');
    });
    expect(await checkVersion('a', offline as unknown as typeof fetch)).toBe(
      'unknown',
    );
  });
});
