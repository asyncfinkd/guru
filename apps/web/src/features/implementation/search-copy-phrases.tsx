import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { smallBtn } from './blog-parts';
import { kt } from './paid-tools-query';

const k = `${kt}.editor`;
const copiedDurationMs = 2_000;

export function CopySearchPhrases({ phrases }: { phrases: readonly string[] }) {
  const { t } = useTranslation();
  const [status, setStatus] = useState<
    'idle' | 'copying' | 'copied' | 'failed'
  >('idle');

  const attempt = useRef(0);
  const resetTimer = useRef<number | undefined>(undefined);

  useEffect(
    () => () => {
      attempt.current += 1;
      window.clearTimeout(resetTimer.current);
    },
    [],
  );

  async function copy() {
    const currentAttempt = ++attempt.current;
    window.clearTimeout(resetTimer.current);
    setStatus('copying');
    try {
      const clipboard = navigator.clipboard;
      if (!clipboard?.writeText) {
        setStatus('failed');
        return;
      }
      await clipboard.writeText(phrases.join('\n'));
      if (attempt.current !== currentAttempt) return;
      setStatus('copied');
      resetTimer.current = window.setTimeout(() => {
        if (attempt.current === currentAttempt) setStatus('idle');
      }, copiedDurationMs);
    } catch {
      if (attempt.current === currentAttempt) setStatus('failed');
    }
  }

  return (
    <>
      <button
        type='button'
        className={`${smallBtn} self-start`}
        disabled={phrases.length === 0 || status === 'copying'}
        onClick={() => void copy()}
      >
        {status === 'copied'
          ? t(`${k}.copied`)
          : t(`${k}.copyPhrases`, { count: phrases.length })}
      </button>
      <p
        role='status'
        aria-live='polite'
        className={
          status === 'failed' ? 'text-xs text-status-problem' : 'sr-only'
        }
      >
        {status === 'failed' ? t(`${k}.copyPhrasesFailed`) : null}
      </p>
    </>
  );
}
