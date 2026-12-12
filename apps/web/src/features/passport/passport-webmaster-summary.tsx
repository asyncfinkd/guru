import { type YandexHostSummary, unwrap } from '@guru/api-client';
import { queryOptions, useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { k } from './passport-source-panels';

export const webmasterSummaryQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'yandex', 'webmaster', 'summary'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/yandex/webmaster/summary', {
          params: { path: { id: projectId } },
        }),
      ),
    retry: false,
  });

/** A count of `/summary`, «—» where the API gave none. */
export const count = (n: number | null | undefined) =>
  n == null ? '—' : String(n);

/** «Сводка Яндекса» under a connected Webmaster card: SQI, pages in search and excluded, site problems by severity
 * (Webmaster `/summary`, the wording of legacy Gate 2/4 «Сводка Яндекса: в поиске N, исключено M»). */
export function WebmasterSummary({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const q = useQuery(webmasterSummaryQuery(projectId));
  const w = `${k}.webmasterSummary`;
  if (q.isPending)
    return <p className='mt-2 text-sm text-ink-muted'>{t(`${w}.loading`)}</p>;
  if (q.isError)
    return (
      <p className='mt-2 text-sm text-status-problem'>{t(`${w}.error`)}</p>
    );
  const s: YandexHostSummary = q.data;
  return (
    <section aria-label={t(`${w}.title`)} className='mt-2 text-sm'>
      <h4 className='font-medium'>{t(`${w}.title`)}</h4>
      <p>
        {t(`${w}.line`, {
          searchable: count(s.searchable_pages),
          excluded: count(s.excluded_pages),
        })}
        {s.sqi != null && ` ${t(`${w}.sqi`, { value: s.sqi })}`}
      </p>
      <p className='text-ink-muted'>
        {t(`${w}.problems`, {
          fatal: count(s.fatal),
          critical: count(s.critical),
          possible: count(s.possible_problem),
          recommendation: count(s.recommendation),
        })}
      </p>
    </section>
  );
}
