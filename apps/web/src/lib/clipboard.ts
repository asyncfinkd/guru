import { useEffect, useRef, useState } from 'react';

type CopyStatus = 'idle' | 'copied' | 'error';

export function useClipboard(resetAfter?: number) {
  const [status, setStatus] = useState<CopyStatus>('idle');
  const timeout = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  useEffect(() => () => clearTimeout(timeout.current), []);

  const copy = async (text: string) => {
    clearTimeout(timeout.current);
    try {
      await navigator.clipboard.writeText(text);
      setStatus('copied');
    } catch {
      setStatus('error');
    }
    if (resetAfter !== undefined) {
      timeout.current = setTimeout(() => setStatus('idle'), resetAfter);
    }
  };

  return { copy, status };
}
