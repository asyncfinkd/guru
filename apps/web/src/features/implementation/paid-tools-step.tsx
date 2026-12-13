import {
  DisclosureScope,
  useDisclosurePreference,
} from '../../components/disclosure';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { kt } from './paid-tools-query';

/** A collapsible step: «N Title · meta · развернуть ▸ / свернуть ▾». */
export function Step({
  number,
  title,
  meta,
  defaultOpen = false,
  children,
}: {
  number: number;
  title: string;
  meta: string;
  defaultOpen?: boolean;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  const [saved, setOpen] = useDisclosurePreference<boolean>(
    `paid-step:${number}`,
  );
  const open = saved ?? defaultOpen;
  return (
    <DisclosureScope name={`paid-step:${number}`}>
      <section className='rounded-lg border border-line'>
        <button
          type='button'
          className='flex w-full items-center gap-3 px-3 py-2 text-left'
          aria-expanded={open}
          onClick={() => setOpen(!open)}
        >
          <span className='flex size-6 items-center justify-center rounded-full border border-line text-xs'>
            {number}
          </span>
          <span className='font-medium'>{title}</span>
          <span className='text-xs text-ink-muted'>{meta}</span>
          <span className='ml-auto text-xs text-ink-muted'>
            {t(`${kt}.${open ? 'collapse' : 'expand'}`)}
          </span>
        </button>
        {open && (
          <div className='flex flex-col gap-4 border-t border-line px-3 py-3'>
            {children}
          </div>
        )}
      </section>
    </DisclosureScope>
  );
}
