import { type DirectImportStatus, unwrap } from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';

import { api } from '../../lib/api';

/** «Обновить» of a connected Direct card (docs/integrations/yandex.md «Direct report import»): the import job and
 * «Последнее обновление». Polled every 2 s while the job is queued or running. */
export const directImportQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'yandex', 'direct-import'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/yandex/direct/import', {
          params: { path: { id: projectId } },
        }),
      ),
    refetchInterval: (q) =>
      importBusy(q.state.data) || importWaiting(q.state.data) ? 2000 : false,
  });

/** The job is being worked on right now: the button reads «Обновляем…». */
export function importBusy(s: DirectImportStatus | undefined) {
  const j = s?.job;
  return (
    !!j &&
    (j.status === 'running' || (j.status === 'queued' && !j.note && !j.error))
  );
}

/** Queued again for later (a report Direct is building, a limit, a retry). */
function importWaiting(s: DirectImportStatus | undefined) {
  const j = s?.job;
  return !!j && j.status === 'queued' && !importBusy(s);
}

/** The line under the Direct card (legacy passport texts): an i18n key under `passportSources`, with the failure
 * code whose `actions.<code>` text fills `{{text}}`. */
export type ImportLine = { key: string; code?: string; error: boolean };

export function directImportLine(
  s: DirectImportStatus | undefined,
  requestedHere: boolean,
): ImportLine | null {
  const j = s?.job;
  if (!j || importBusy(s)) return null;
  if (j.status === 'queued') {
    if (j.error === 'rate_limit')
      return { key: 'directImport.rateLimit', error: false };
    if (j.error)
      return { key: 'directImport.retry', code: j.error, error: true };
    if (j.note === 'report_pending')
      return { key: 'directImport.pending', error: false };
    return { key: 'directImport.retry', error: true };
  }
  if (j.status === 'failed')
    return {
      key: j.exhausted ? 'directImport.exhausted' : 'directImport.failed',
      code: j.error ?? '',
      error: true,
    };
  if (j.imports.length && j.imports.every((i) => i.failed))
    return { key: 'directImport.failed', code: '', error: true };
  if (j.imports.some((i) => i.failed) || j.note === 'partial_auxiliary')
    return { key: 'directImport.partial', error: true };
  if (j.note === 'no_statistics')
    return { key: 'actions.no_statistics', error: false };
  if (j.note === 'awaiting_period')
    return { key: 'directImport.awaitingPeriod', error: false };
  if (j.note === 'reused') return { key: 'directImport.reused', error: false };
  if (j.note === 'legacy_account_overlap')
    return { key: 'directImport.legacyAccountOverlap', error: false };
  return requestedHere ? { key: 'directImport.updated', error: false } : null;
}

export function directImportCoverage(status: DirectImportStatus | undefined) {
  const job = status?.job;
  const window = job?.window;
  if (
    job?.status !== 'done' ||
    !window?.requested_to ||
    window.to < window.from ||
    (job.imports.length > 0 && job.imports.every((item) => item.failed))
  )
    return null;
  return {
    from: window.from,
    through: window.to,
    end: window.requested_to,
    partial: window.to < window.requested_to,
  };
}
