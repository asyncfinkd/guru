import { useEffect, useRef, useState } from 'react';

type CopyStatus = 'idle' | 'copied' | 'error';

export function useClipboard(resetAfter?: number) {
  const [status, setStatus] = useState<CopyStatus>('idle');
  const timeout = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const generation = useRef(0);
  useEffect(
    () => () => {
      generation.current += 1;
      clearTimeout(timeout.current);
    },
    [],
  );

  const copy = async (text: string) => {
    clearTimeout(timeout.current);
    const request = ++generation.current;
    let next: CopyStatus;
    try {
      await navigator.clipboard.writeText(text);
      next = 'copied';
    } catch {
      next = 'error';
    }
    if (request !== generation.current) return;
    setStatus(next);
    if (resetAfter !== undefined) {
      timeout.current = setTimeout(() => setStatus('idle'), resetAfter);
    }
  };

  return { copy, status };
}
