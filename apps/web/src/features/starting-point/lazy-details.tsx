import { type ReactNode, useState } from "react";

const STORAGE_PREFIX = "guru:open:";

function readOpen(storageKey: string | undefined): boolean {
  if (!storageKey) return false;
  try {
    return localStorage.getItem(STORAGE_PREFIX + storageKey) === "1";
  } catch {
    return false;
  }
}

function writeOpen(storageKey: string, open: boolean) {
  try {
    if (open) localStorage.setItem(STORAGE_PREFIX + storageKey, "1");
    else localStorage.removeItem(STORAGE_PREFIX + storageKey);
  } catch {
    // Storage may be unavailable (private mode, quota); the block still works, it just isn't remembered.
  }
}

/**
 * A collapsible block whose body mounts on the first open, so its requests go out only when the user opens it.
 * It stays mounted after that, so collapsing does not drop what the user typed.
 * With `storageKey`, whether it is open is remembered in this browser across reloads and visits.
 */
export function LazyDetails({
  id,
  className,
  summary,
  bodyClassName,
  storageKey,
  children,
}: {
  id?: string;
  className: string;
  summary: ReactNode;
  bodyClassName: string;
  storageKey?: string;
  children: ReactNode;
}) {
  const [initiallyOpen] = useState(() => readOpen(storageKey));
  const [opened, setOpened] = useState(initiallyOpen);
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
