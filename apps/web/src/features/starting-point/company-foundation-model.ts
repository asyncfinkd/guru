/** DOM id of a Gate 0 block, for «→ Gate 0 · …» links. */
export const blockAnchor = (key: string) => `gate0-block-${key}`;

let fallback: ((key: string) => void) | null = null;

/** Set by a page other than Gate 0 (the panel on Gate 1): how to reach a block that is not on it. Returns the unset. */
export function setJumpFallback(fn: (key: string) => void) {
  fallback = fn;
  return () => {
    if (fallback === fn) fallback = null;
  };
}

/** Open a Gate 0 block (a section, or a disclosure it opens) and bring it into view. */
export function jump(key: string) {
  const el = document.getElementById(blockAnchor(key));
  if (!el) {
    fallback?.(key);
    return;
  }
  if (el instanceof HTMLDetailsElement) el.open = true;
  el.scrollIntoView({ behavior: 'smooth', block: 'start' });
}
