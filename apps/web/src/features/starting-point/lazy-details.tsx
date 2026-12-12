import { type ReactNode, useEffect, useState } from 'react';

const STORAGE_PREFIX = 'guru:open:';

function readOpen(storageKey: string | undefined): boolean {
  if (!storageKey) return false;
  try {
    return localStorage.getItem(STORAGE_PREFIX + storageKey) === '1';
  } catch {
    return false;
  }
}

function writeOpen(storageKey: string, open: boolean) {
  try {
    if (open) localStorage.setItem(STORAGE_PREFIX + storageKey, '1');
    else localStorage.removeItem(STORAGE_PREFIX + storageKey);
  } catch {
    // Storage may be unavailable (private mode, quota); the block still works, it just isn't remembered.
  }
}

/** Whether the address hash points at `anchor` itself (`#anchor`) or into it (`#anchor-…`). */
export function hashOpens(
  hash: string,
  anchor: string | undefined,
): 'self' | 'inside' | null {
  if (!anchor) return null;
  if (hash === `#${anchor}`) return 'self';
  return hash.startsWith(`#${anchor}-`) ? 'inside' : null;
}

/**
 * A collapsible block whose body mounts on the first open, so its requests go out only when the user opens it.
 * It stays mounted after that, so collapsing does not drop what the user typed.
 * With `storageKey`, whether it is open is remembered in this browser across reloads and visits.
 * With `anchor`, a link to `#anchor` (or `#anchor-…` inside it) opens it; `#anchor` also scrolls to the element with
 * that id once mounted.
 */
export function LazyDetails({
  id,
  className,
  summary,
  bodyClassName,
  storageKey,
  anchor,
  children,
}: {
  id?: string;
  anchor?: string;
  className: string;
  summary: ReactNode;
  bodyClassName: string;
  storageKey?: string;
  children: ReactNode;
}) {
  const [target] = useState(() =>
    typeof window === 'undefined'
      ? null
      : hashOpens(window.location.hash, anchor),
  );
  const [initiallyOpen] = useState(
    () => target !== null || readOpen(storageKey),
  );
  const [opened, setOpened] = useState(initiallyOpen);
  useEffect(() => {
    if (target === 'self' && anchor)
      document.getElementById(anchor)?.scrollIntoView({ block: 'start' });
  }, [target, anchor]);
  return (
    <details
      id={id}
      className={className}
      open={initiallyOpen}
      onToggle={(e) => {
        const open = e.currentTarget.open;
        if (open) setOpened(true);
        if (storageKey) writeOpen(storageKey, open);
      }}
    >
      {summary}
      <div className={bodyClassName}>{opened && children}</div>
    </details>
  );
}
