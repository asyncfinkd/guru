import { type ReactNode, useEffect, useRef, useState } from 'react';
import {
  Disclosure,
  useDisclosureStorageKey,
} from '../../components/disclosure';
import { hashOpens } from './lazy-details-model';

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
  const scoped = useDisclosureStorageKey(storageKey ?? id);
  const initiallyOpen = target !== null || (!scoped && readOpen(storageKey));
  const [opened, setOpened] = useState(initiallyOpen);
  const details = useRef<HTMLDetailsElement>(null);
  useEffect(() => {
    if (target && details.current) details.current.open = true;
    if (target === 'self' && anchor)
      document.getElementById(anchor)?.scrollIntoView({ block: 'start' });
  }, [target, anchor]);
  return (
    <Disclosure
      ref={details}
      id={id}
      preference={storageKey ?? id}
      className={className}
      open={initiallyOpen}
      onToggle={(e) => {
        const open = e.currentTarget.open;
        if (open) setOpened(true);
        if (!scoped && storageKey) writeOpen(storageKey, open);
      }}
    >
      {summary}
      <div className={bodyClassName}>{opened && children}</div>
    </Disclosure>
  );
}
