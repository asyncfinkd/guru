import { useIsMutating } from '@tanstack/react-query';
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useTranslation } from 'react-i18next';

import {
  CHECK_INTERVAL_MS,
  type VersionCheck,
  checkVersion,
} from '../lib/version';

/** Time for a debounced autosave (≤ 500 ms in the forms) to start its request before the page reloads. */
const SAVE_GRACE_MS = 700;

const checkDeployed = () => checkVersion(__BUILD_ID__);

/**
 * True once a deploy is detected (docs/DEPLOY.md «Новая версия»). Checks right away, every
 * `CHECK_INTERVAL_MS` while the tab is visible, on return to the tab, on focus and when the network is back;
 * a failed lazy chunk (`vite:preloadError`) also means the files changed. Once true it stays true.
 */
export function useNewVersion(
  enabled: boolean,
  check: () => Promise<VersionCheck> = checkDeployed,
): boolean {
  const [found, setFound] = useState(false);

  useEffect(() => {
    if (!enabled || found) return;
    let stopped = false;
    let running = false;
    const run = async () => {
      if (stopped || running || document.visibilityState === 'hidden') return;
      running = true;
      try {
        const status = await check();
        if (stopped) return;
        if (status === 'new') setFound(true);
      } finally {
        running = false;
      }
    };
    const onVisible = () => {
      if (document.visibilityState === 'visible') void run();
    };
    const onPreloadError = (e: Event) => {
      e.preventDefault();
      setFound(true);
    };
    void run();
    const timer = window.setInterval(() => void run(), CHECK_INTERVAL_MS);
    document.addEventListener('visibilitychange', onVisible);
    window.addEventListener('focus', onVisible);
    window.addEventListener('online', onVisible);
    window.addEventListener('vite:preloadError', onPreloadError);
    return () => {
      stopped = true;
      window.clearInterval(timer);
      document.removeEventListener('visibilitychange', onVisible);
      window.removeEventListener('focus', onVisible);
      window.removeEventListener('online', onVisible);
      window.removeEventListener('vite:preloadError', onPreloadError);
    };
  }, [enabled, found, check]);

  return found;
}

/** Blocks the app (`inert` on #root, no scroll) while mounted. */
function useBlockApp() {
  useEffect(() => {
    const root = document.getElementById('root');
    const overflow = document.body.style.overflow;
    root?.setAttribute('inert', '');
    root?.setAttribute('aria-hidden', 'true');
    document.body.style.overflow = 'hidden';
    return () => {
      root?.removeAttribute('inert');
      root?.removeAttribute('aria-hidden');
      document.body.style.overflow = overflow;
    };
  }, []);
}

const reloadPage = () => window.location.reload();

/**
 * «Доступна новая версия GURU»: a modal with no way out but «Обновить». The button waits for the saves in
 * flight, then reloads the page (index.html is served `no-cache`, so the reload gets the new build).
 */
export function NewVersionDialog({
  reload = reloadPage,
}: {
  reload?: () => void;
}) {
  const { t } = useTranslation();
  const saving = useIsMutating() > 0;
  const [requested, setRequested] = useState(false);
  const [graceOver, setGraceOver] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const reloaded = useRef(false);
  useBlockApp();

  useEffect(() => button.current?.focus(), []);

  useEffect(() => {
    if (!requested) return;
    const timer = window.setTimeout(() => setGraceOver(true), SAVE_GRACE_MS);
    return () => window.clearTimeout(timer);
  }, [requested]);

  useEffect(() => {
    if (requested && graceOver && !saving && !reloaded.current) {
      reloaded.current = true;
      reload();
    }
  }, [requested, graceOver, saving, reload]);

  const busy = requested;
  const label = !requested
    ? t('newVersion.reload')
    : saving
      ? t('newVersion.saving')
      : t('newVersion.reloading');

  return createPortal(
    <div
      className='fixed inset-0 z-[1000] flex items-center justify-center bg-ink/40 p-4 backdrop-blur-sm motion-safe:animate-[guru-fade_200ms_ease-out]'
      onKeyDown={(e) => {
        // Nothing to close: Escape does nothing, Tab stays on the only control.
        if (e.key === 'Escape' || e.key === 'Tab') {
          e.preventDefault();
          button.current?.focus();
        }
      }}
    >
      <div
        role='alertdialog'
        aria-modal='true'
        aria-labelledby='new-version-title'
        aria-describedby='new-version-text'
        className='w-full max-w-md overflow-hidden rounded-2xl border border-line bg-surface shadow-2xl motion-safe:animate-[guru-pop_260ms_cubic-bezier(0.2,0.9,0.3,1.2)]'
      >
        <div className='flex flex-col items-center gap-3 bg-brand-soft px-8 pt-8 pb-6 text-center'>
          <span className='flex h-14 w-14 items-center justify-center rounded-full bg-brand text-on-brand shadow-lg'>
            <svg
              viewBox='0 0 24 24'
              className='h-7 w-7'
              fill='none'
              stroke='currentColor'
              strokeWidth='2'
              aria-hidden='true'
            >
              <path
                strokeLinecap='round'
                strokeLinejoin='round'
                d='M12 3l1.9 4.6L18.5 9l-4.6 1.9L12 15.5l-1.9-4.6L5.5 9l4.6-1.4z'
              />
              <path
                strokeLinecap='round'
                strokeLinejoin='round'
                d='M18 15l.8 1.9 1.9.8-1.9.8L18 20.4l-.8-1.9-1.9-.8 1.9-.8z'
              />
            </svg>
          </span>
          <h2 id='new-version-title' className='text-xl font-semibold text-ink'>
            {t('newVersion.title')}
          </h2>
        </div>
        <div className='flex flex-col gap-5 px-8 pt-5 pb-8 text-center'>
          <p
            id='new-version-text'
            className='text-sm leading-relaxed text-ink-muted'
          >
            {t('newVersion.text')}
          </p>
          <button
            ref={button}
            type='button'
            disabled={busy}
            onClick={() => setRequested(true)}
            className='inline-flex h-11 w-full items-center justify-center gap-2 rounded-lg bg-brand px-4 text-sm font-semibold text-on-brand transition-colors hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand disabled:cursor-wait disabled:opacity-80'
          >
            <svg
              viewBox='0 0 24 24'
              className={`h-4 w-4 ${busy ? 'motion-safe:animate-spin' : ''}`}
              fill='none'
              stroke='currentColor'
              strokeWidth='2'
              aria-hidden='true'
            >
              <path
                strokeLinecap='round'
                strokeLinejoin='round'
                d='M20 12a8 8 0 1 1-2.34-5.66M20 4v5h-5'
              />
            </svg>
            {label}
          </button>
          <p className='text-xs text-ink-faint'>{t('newVersion.note')}</p>
        </div>
      </div>
    </div>,
    document.body,
  );
}

/** Mount once, inside QueryClientProvider: shows the dialog after a deploy (production builds only). */
export function NewVersionGate({
  enabled = import.meta.env.PROD,
}: {
  enabled?: boolean;
}) {
  const found = useNewVersion(enabled);
  return found ? <NewVersionDialog /> : null;
}
