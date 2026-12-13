import { Disclosure as RememberedDetails } from '../../components/disclosure';
import type { TrafficRelatedRow } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { Pill } from './traffic-ui';

const k = 'traffic.related';

/** «Связанные настройки» under a company block (docs/domain/01-gates-0-2.md «Gate 2 · Связанные настройки»): the
 * retired cards it replaced or relies on, read-only, closed by default. */
export function RelatedSettings({
  projectId,
  rows,
}: {
  projectId: string;
  rows: TrafficRelatedRow[] | undefined;
}) {
  const { t } = useTranslation();
  if (!rows?.length) return null;
  return (
    <RememberedDetails
      preference='related-settings:RelatedSettings'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-4 py-2 text-sm font-medium'>
        {t(`${k}.title`)}
      </summary>
      <ul className='flex flex-col divide-y divide-line border-t border-line'>
        {rows.map((row) => (
          <li key={row.title} className='flex flex-col gap-1 px-4 py-2'>
            <div className='flex flex-wrap items-center justify-between gap-2'>
              <span className='text-sm'>
                {t('traffic.companyTitle', { title: row.title })}
              </span>
              <Pill status={row.status} />
            </div>
            {row.replaced_by && (
              <p className='text-xs text-ink-muted'>
                {t(`${k}.replaced`, { block: row.replaced_by })}
              </p>
            )}
            {row.source_gate && (
              <Link
                to='/projects/$projectId/gates/$gateSlug'
                params={{ projectId, gateSlug: row.source_gate }}
                className='self-start text-xs font-medium underline underline-offset-2'
              >
                {t(`${k}.source`, {
                  n: row.source_gate_number,
                  label: row.source_label,
                })}
              </Link>
            )}
          </li>
        ))}
      </ul>
    </RememberedDetails>
  );
}
