import {
  ApiError,
  type Schemas,
  type WebmasterService,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { trafficReadinessQuery } from './traffic-query';

type Action = Schemas['CompanyRecrawlAction'];
type Result = Schemas['CompanyRecrawlResult'];
type Page = Schemas['CompanyRecrawlPage'];
const k = 'traffic.webmaster.recrawl';
const errorKeys = 'traffic.productYandex.recrawl.error';
const button =
  'rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';

function errorCode(error: unknown) {
  if (error instanceof ApiError) {
    return error.code === 'validation_failed'
      ? error.message
      : (error.code ?? 'fallback');
  }
  return 'fallback';
}

export function CompanyWebmasterRecrawl({
  projectId,
  service,
  busy,
}: {
  projectId: string;
  service: WebmasterService;
  busy: boolean;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const { pages, batch_size: batchSize, unchecked } = service.recrawl;
  const [selected, setSelected] = useState(new Set<string>());
  const [results, setResults] = useState(new Map<string, Result>());
  const checked = pages.filter((page) => selected.has(page.url));
  const bound = Boolean(service.connection.resource);

  const run = useMutation({
    mutationFn: async ({
      action,
      urls,
    }: {
      action: Action;
      urls: string[];
    }) => {
      for (let offset = 0; offset < urls.length; offset += batchSize) {
        const batch = urls.slice(offset, offset + batchSize);
        let answers: Result[];
        try {
          // Each recrawl batch spends the same host quota. Keep these requests sequential.
          // react-doctor-disable-next-line react-doctor/async-await-in-loop
          const response = await unwrap(
            api.POST('/api/projects/{id}/traffic-readiness/webmaster/recrawl', {
              params: { path: { id: projectId } },
              body: { action, urls: batch },
            }),
          );
          answers = response.results;
        } catch (error) {
          answers = batch.map((url) => ({
            url,
            error: errorCode(error),
            reused: false,
          }));
        }
        setResults((previous) => {
          const next = new Map(previous);
          for (const answer of answers) next.set(answer.url, answer);
          return next;
        });
      }
    },
    onSettled: () =>
      qc.invalidateQueries({
        queryKey: trafficReadinessQuery(projectId).queryKey,
      }),
  });

  const task = (page: Page) => {
    const latest = results.get(page.url)?.task;
    return run.isPending ? (latest ?? page.task) : (page.task ?? latest);
  };
  const queued = pages.filter((page) => task(page)?.status === 'queued');
  const disabled = busy || run.isPending || !bound;
  const allSelected = pages.length > 0 && checked.length === pages.length;
  const missing = [...results.values()].filter(
    (r) => r.error && !pages.some((p) => p.url === r.url),
  );
  const errorText = (code: string) =>
    t(`${k}.error.${code}`, {
      defaultValue: t(`${errorKeys}.${code}`, {
        defaultValue: t(`${errorKeys}.fallback`),
      }),
    });
  const start = (action: Action, batch: Page[]) =>
    run.mutate({ action, urls: batch.map((p) => p.url) });

  return (
    <section
      className='flex flex-col gap-2 rounded-lg border border-line p-3'
      aria-busy={run.isPending}
    >
      <h5 className='text-sm font-medium'>{t(`${k}.title`)}</h5>
      {unchecked > 0 && (
        <p className='text-xs text-ink-muted'>
          {t(`${k}.unchecked`, { count: unchecked })}
        </p>
      )}
      {!bound && <p className='text-xs text-ink-muted'>{t(`${k}.connect`)}</p>}
      {pages.length === 0 && unchecked === 0 && (
        <p className='text-xs text-ink-muted'>{t(`${k}.empty`)}</p>
      )}
      {pages.length > 0 && (
        <>
          <label className='flex items-center gap-2 text-sm'>
            <input
              type='checkbox'
              checked={allSelected}
              disabled={disabled}
              onChange={(event) =>
                setSelected(
                  new Set(event.target.checked ? pages.map((p) => p.url) : []),
                )
              }
            />
            {t(`${k}.all`)}
          </label>
          <ul className='max-h-80 divide-y divide-line overflow-y-auto rounded-lg border border-line px-2'>
            {pages.map((page) => {
              const result = results.get(page.url);
              const saved = task(page);
              return (
                <li
                  key={page.url}
                  className='flex flex-wrap items-start justify-between gap-2 py-2 text-xs'
                >
                  <div className='min-w-0'>
                    <label className='flex items-start gap-2 text-sm'>
                      <input
                        type='checkbox'
                        checked={selected.has(page.url)}
                        disabled={disabled}
                        onChange={(event) => {
                          const checked = event.target.checked;
                          setSelected((previous) => {
                            const next = new Set(previous);
                            if (checked) next.add(page.url);
                            else next.delete(page.url);
                            return next;
                          });
                        }}
                      />
                      <span className='break-all'>{page.name || page.url}</span>
                    </label>
                    {page.name && (
                      <span className='ml-5 block break-all text-ink-muted'>
                        {page.url}
                      </span>
                    )}
                  </div>
                  <div className='flex max-w-full flex-col gap-0.5'>
                    {saved && (
                      <span>
                        {t(
                          `traffic.productYandex.recrawl.status.${saved.status}`,
                        )}
                      </span>
                    )}
                    {result?.reused &&
                      saved?.task_id === result.task?.task_id && (
                        <span className='text-ink-muted'>
                          {t(`${k}.reused`)}
                        </span>
                      )}
                    {result?.error && (
                      <span className='text-status-problem' role='status'>
                        {errorText(result.error)}
                      </span>
                    )}
                  </div>
                </li>
              );
            })}
          </ul>
          <div className='flex flex-wrap items-center gap-2'>
            <button
              type='button'
              className={button}
              disabled={disabled || checked.length === 0}
              onClick={() => start('send', checked)}
            >
              {t(`${k}.send`)}
            </button>
            {queued.length > 0 && (
              <button
                type='button'
                className={button}
                disabled={disabled}
                onClick={() => start('refresh', queued)}
              >
                {t(`${k}.refresh`)}
              </button>
            )}
            {run.isPending && (
              <span role='status' className='text-xs text-ink-muted'>
                {t(`${k}.pending`)}
              </span>
            )}
          </div>
        </>
      )}
      {missing.length > 0 && (
        <ul className='list-disc break-all pl-4 text-xs text-status-problem'>
          {missing.map(({ url, error }) => (
            <li key={url}>
              {url} · {errorText(error ?? 'fallback')}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
