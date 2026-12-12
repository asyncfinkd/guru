/**
 * New-version detection (docs/DEPLOY.md «Новая версия»): the app knows the build it was loaded from
 * (`__BUILD_ID__`); `/version.json` names the deployed build. A different id means a deploy happened.
 */

export type VersionCheck = 'same' | 'new' | 'unknown';

/** Seconds between checks while the tab is visible; a check also runs on focus, on return to the tab and online. */
export const CHECK_INTERVAL_MS = 30_000;

/** The deployed build id from a `version.json` body, or null when the body is not one (e.g. the SPA fallback). */
export function deployedBuild(body: unknown): string | null {
  if (typeof body !== 'object' || body === null) return null;
  const build = (body as { build?: unknown }).build;
  return typeof build === 'string' && build.trim() !== '' ? build : null;
}

/** «new» only on a readable, different id; a network error, an HTTP error or a foreign body is «unknown». */
export function compareBuild(
  current: string,
  deployed: string | null,
): VersionCheck {
  if (deployed === null) return 'unknown';
  return deployed === current ? 'same' : 'new';
}

/** Reads `/version.json` past every cache (browser, nginx, Cloudflare) and compares it with `current`. */
export async function checkVersion(
  current: string,
  fetcher: typeof fetch = fetch,
  now: () => number = Date.now,
): Promise<VersionCheck> {
  try {
    const res = await fetcher(`/version.json?t=${now()}`, {
      cache: 'no-store',
      headers: { Accept: 'application/json' },
    });
    if (!res.ok) return 'unknown';
    return compareBuild(current, deployedBuild(await res.json()));
  } catch {
    return 'unknown';
  }
}
