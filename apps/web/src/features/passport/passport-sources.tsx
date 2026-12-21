import {
  ApiError,
  type YandexSource,
  type YandexSourceView,
  unwrap,
} from '@guru/api-client';
import { queryOptions, useQuery, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Card } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { evaluationKey } from '../evaluation/import-api';
import {
  directImportCoverage,
  directImportLine,
  directImportQuery,
  importBusy,
} from './passport-direct-import';
import { passportMetricsQuery } from './passport-metrics-model';
import { DirectAuxiliaryStatus } from './passport-direct-auxiliary';
import {
  Details,
  Guide,
  type Panel,
  type Pending,
} from './passport-source-panels';
import { k } from './passport-source-panels-model';
import { WebmasterSummary } from './passport-webmaster-summary';
import {
  cardLine,
  actionText,
  needsMetrikaAccountChoice,
  type Feedback,
} from './passport-sources-model';

const yandexSourcesQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'yandex'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/yandex', {
          params: { path: { id: projectId } },
        }),
      ),
  });
type Busy = {
  source: YandexSource;
  label: 'preparing' | 'checking' | 'updating';
} | null;

const codeOf = (e: unknown) =>
  e instanceof ApiError && e.code ? e.code : 'api_unavailable';
const isOAuth = (s: YandexSource) => s !== 'wordstat';

function usePassportSourceActions(projectId: string) {
  const qc = useQueryClient();
  const navigate = useNavigate();
  const sources = useQuery(yandexSourcesQuery(projectId));
  const directImport = useQuery(directImportQuery(projectId));
  const [requested, setRequested] = useState(false);
  const [open, setOpen] = useState<Partial<Record<YandexSource, Panel>>>({});
  const [busy, setBusy] = useState<Busy>(null);
  const [feedback, setFeedback] = useState<
    Partial<Record<YandexSource, Feedback>>
  >({});
  const [pending, setPending] = useState<
    Partial<Record<YandexSource, Pending>>
  >({});
  const returned = useRef(false);

  const path = (source: YandexSource) => ({
    params: { path: { id: projectId, source } },
  });
  const refresh = () =>
    qc.invalidateQueries({ queryKey: ['project', projectId, 'yandex'] });
  const say = (s: YandexSource, f?: Feedback) =>
    setFeedback((v) => ({ ...v, [s]: f }));

  const run = async (
    source: YandexSource,
    label: NonNullable<Busy>['label'],
    task: () => Promise<void>,
  ) => {
    setBusy({ source, label });
    say(source);
    try {
      await task();
    } catch (e) {
      say(source, { code: codeOf(e) });
    } finally {
      setBusy(null);
      await refresh();
    }
  };

  const connect = (source: YandexSource) =>
    run(source, 'preparing', async () => {
      const { url } = await unwrap(
        api.POST('/api/projects/{id}/yandex/{source}/connect', path(source)),
      );
      window.location.assign(url);
    });

  const discover = (source: YandexSource) =>
    run(source, 'checking', async () => {
      const d = await unwrap(
        api.POST('/api/projects/{id}/yandex/{source}/discover', path(source)),
      );
      if (d.options.length > 1) {
        setPending((p) => ({
          ...p,
          [source]: { options: d.options, selected: '' },
        }));
        setOpen((o) => ({ ...o, [source]: 'details' }));
        say(source, { key: 'feedback.choose' });
      } else if (d.error) {
        say(source, { code: d.error });
        // Direct: the campaigns may belong to another advertiser; «Логин рекламодателя» is in «Подробности».
        if (source === 'direct') setOpen((o) => ({ ...o, direct: 'details' }));
      } else
        say(source, {
          key:
            d.view.state === 'connected'
              ? 'feedback.confirmed'
              : 'feedback.unconfirmed',
        });
    });

  const bind = (source: YandexSource, resourceId: string) =>
    run(source, 'checking', async () => {
      const v = await unwrap(
        api.PUT('/api/projects/{id}/yandex/{source}/resource', {
          ...path(source),
          body: { resource_id: resourceId },
        }),
      );
      setPending((p) => ({ ...p, [source]: undefined }));
      say(source, {
        key:
          v.state === 'connected'
            ? 'feedback.confirmed'
            : 'feedback.unconfirmed',
      });
    });

  const check = (source: YandexSource) =>
    run(source, 'checking', async () => {
      const v = await unwrap(
        api.POST('/api/projects/{id}/yandex/{source}/check', path(source)),
      );
      if (v.state !== 'connected' && v.error) say(source, { code: v.error });
    });

  /** The passport fetch of «Показатели проекта» (docs/integrations/yandex.md «Passport fetch»): its state shows in
   * the metric rows, so a refusal here is not repeated under the card. */
  const fetchMetrics = async (source: 'metrika' | 'direct' | 'webmaster') => {
    try {
      const next = await unwrap(
        api.POST('/api/projects/{id}/passport-metrics/fetch', {
          params: { path: { id: projectId } },
          body: { source },
        }),
      );
      qc.setQueryData(passportMetricsQuery(projectId).queryKey, next);
      if (source === 'webmaster') {
        await Promise.all([
          qc.invalidateQueries({
            queryKey: ['project', projectId, 'product'],
            predicate: ({ queryKey }) => queryKey[4] === 'traffic-readiness',
          }),
          qc.invalidateQueries({ queryKey: evaluationKey(projectId) }),
        ]);
      }
    } catch {
      await qc.invalidateQueries({
        queryKey: passportMetricsQuery(projectId).queryKey,
      });
    }
  };

  /** «Обновить» of a connected Direct card: queues the report import job and the passport fetch; their progress
   * comes from the polls. */
  const startImport = () =>
    run('direct', 'updating', async () => {
      try {
        const status = await unwrap(
          api.POST('/api/projects/{id}/yandex/direct/import', path('direct')),
        );
        qc.setQueryData(directImportQuery(projectId).queryKey, status);
        setRequested(true);
      } catch (e) {
        say(
          'direct',
          e instanceof ApiError && e.code
            ? { code: e.code }
            : { key: 'directImport.notStarted' },
        );
      }
      await fetchMetrics('direct');
    });

  /** «Обновить» of a connected Metrika or Webmaster card: the access check, then the passport fetch (legacy
   * passport sync). */
  const updateWithFetch = (source: 'metrika' | 'webmaster') =>
    run(source, 'updating', async () => {
      const v = await unwrap(
        api.POST('/api/projects/{id}/yandex/{source}/check', path(source)),
      );
      if (v.state !== 'connected') {
        if (v.error) say(source, { code: v.error });
        return;
      }
      await fetchMetrics(source);
    });

  const advertiser = (login: string) =>
    run('direct', 'checking', async () => {
      const d = await unwrap(
        api.PUT('/api/projects/{id}/yandex/direct/advertiser', {
          params: { path: { id: projectId } },
          body: { login },
        }),
      );
      if (d.error) say('direct', { code: d.error });
      else
        say('direct', {
          key:
            d.view.state === 'connected'
              ? 'feedback.confirmed'
              : 'feedback.unconfirmed',
        });
    });

  const disconnect = (source: YandexSource) =>
    run(source, 'checking', async () => {
      await unwrap(
        api.DELETE('/api/projects/{id}/yandex/{source}', path(source)),
      );
      setPending((p) => ({ ...p, [source]: undefined }));
      say(source, { key: 'feedback.disconnected' });
    });

  // Back from Yandex: `?yandex=<source>&result=authorized|<code>`; a new grant goes on to find the resource.
  useEffect(() => {
    if (returned.current) return;
    returned.current = true;
    const q = new URLSearchParams(window.location.search);
    const source = q.get('yandex') as YandexSource | null;
    const result = q.get('result');
    if (
      !source ||
      !result ||
      !['webmaster', 'metrika', 'direct'].includes(source)
    )
      return;
    void navigate({ to: '.', search: {}, replace: true });
    if (result === 'authorized') void discover(source);
    else say(source, { code: result });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return {
    sources,
    directImport,
    requested,
    open,
    setOpen,
    busy,
    feedback,
    pending,
    setPending,
    say,
    connect,
    discover,
    bind,
    check,
    startImport,
    updateWithFetch,
    advertiser,
    disconnect,
  };
}

/** Passport «Подключение источников данных» (docs/integrations/yandex.md): Yandex OAuth per source, the project
 * resource found and bound through the API, «Проверить права», «Авторизовать заново», «Отключить». Wordstat uses the
 * server Cloud key and runs no request from here. */
export function PassportSourcesSection({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const {
    sources,
    directImport,
    requested,
    open,
    setOpen,
    busy,
    feedback,
    pending,
    setPending,
    say,
    connect,
    discover,
    bind,
    check,
    startImport,
    updateWithFetch,
    advertiser,
    disconnect,
  } = usePassportSourceActions(projectId);
  if (sources.error)
    return <Alert>{errorMessage(sources.error, t('errors.generic'))}</Alert>;
  if (!sources.data) return null;
  const data = sources.data;
  const target = data.target;

  /** Legacy `guruPassportSourceNext`. */
  const primary = (v: YandexSourceView) => {
    const s = v.source;
    if (s === 'wordstat') {
      say(s, {
        code:
          v.state === 'not_configured'
            ? 'cloud_setup_required'
            : 'budget_required',
      });
      setOpen((o) => ({ ...o, [s]: 'guide' }));
      return;
    }
    if (v.state === 'connected')
      return void (s === 'direct'
        ? startImport()
        : s === 'metrika' || s === 'webmaster'
          ? updateWithFetch(s)
          : check(s));
    if (
      v.state === 'not_connected' ||
      v.state === 'reauthorize' ||
      needsMetrikaAccountChoice(v)
    )
      return void connect(s);
    const p = pending[s];
    if (p?.options.length) {
      if (open[s] !== 'details') setOpen((o) => ({ ...o, [s]: 'details' }));
      else if (p.selected) void bind(s, p.selected);
      else document.getElementById(`passport-${s}-choice`)?.focus();
      return;
    }
    void discover(s);
  };

  return (
    <Card className='p-6'>
      <h2 className='mb-2 text-lg font-semibold'>{t(`${k}.title`)}</h2>
      {!target && (
        <p className='mb-2 text-sm text-ink-muted'>{t(`${k}.noSite`)}</p>
      )}
      <div className='flex flex-col gap-2'>
        {data.sources.map((v) => {
          const s = v.source;
          const connected = v.state === 'connected';
          const mine = busy?.source === s;
          const importing =
            s === 'direct' && connected && importBusy(directImport.data);
          const disabled =
            !!busy ||
            importing ||
            !target ||
            (isOAuth(s) && v.state === 'not_configured');
          const line = cardLine(v, feedback[s], pending[s]);
          const importLine =
            s === 'direct' && connected && !feedback[s]
              ? directImportLine(directImport.data, requested)
              : null;
          const coverage =
            s === 'direct' && connected
              ? directImportCoverage(directImport.data)
              : null;
          return (
            <article
              key={s}
              data-source={s}
              id={`passport-source-${s}`}
              className='rounded-lg border border-line px-4 py-3'
            >
              <div className='flex flex-wrap items-center justify-between gap-3'>
                <div>
                  <h3 className='text-sm font-semibold'>
                    {t(`${k}.name.${s}`)}
                  </h3>
                  <span
                    className={`text-xs ${connected ? 'text-status-ready' : 'text-ink-muted'}`}
                  >
                    <span aria-hidden='true'>● </span>
                    {t(connected ? `${k}.connected` : `${k}.notConnected`)}
                  </span>
                </div>
                <button
                  type='button'
                  disabled={disabled}
                  onClick={() => primary(v)}
                  className={`rounded-lg border px-3 py-1 text-sm disabled:opacity-50 ${
                    connected
                      ? 'border-line bg-surface'
                      : 'border-brand bg-brand text-on-brand'
                  }`}
                >
                  {mine
                    ? t(`${k}.${busy.label}`)
                    : importing
                      ? t(`${k}.updating`)
                      : t(
                          connected
                            ? `${k}.update`
                            : needsMetrikaAccountChoice(v)
                              ? `${k}.reauthorize`
                              : `${k}.connect`,
                        )}
                </button>
              </div>
              <div className='mt-2 flex gap-4 text-sm'>
                {(['guide', 'details'] as const).map((p) => (
                  <button
                    key={p}
                    type='button'
                    aria-expanded={open[s] === p}
                    aria-controls={`passport-${s}-${p}`}
                    className='text-brand hover:underline'
                    onClick={() =>
                      setOpen((o) => ({
                        ...o,
                        [s]: o[s] === p ? undefined : p,
                      }))
                    }
                  >
                    <span aria-hidden='true'>›</span>
                    {t(`${k}.${p}`)}
                  </button>
                ))}
              </div>
              {s === 'webmaster' && connected && (
                <WebmasterSummary projectId={projectId} />
              )}
              {open[s] === 'guide' && <Guide view={v} sources={data} />}
              {open[s] === 'details' && (
                <Details
                  view={v}
                  target={target}
                  counter={data.counter}
                  updated={s === 'direct' ? directImport.data : undefined}
                  pending={pending[s]}
                  busy={!!busy || !target}
                  checking={mine && busy.label === 'checking'}
                  onChoose={(selected) =>
                    setPending((p) => ({
                      ...p,
                      [s]: p[s] ? { ...p[s], selected } : undefined,
                    }))
                  }
                  onCheck={() => void check(s)}
                  onReauthorize={() => void connect(s)}
                  onDisconnect={() => void disconnect(s)}
                  onAdvertiser={(login) => void advertiser(login)}
                />
              )}
              {importLine && (
                <p
                  role='status'
                  className={`mt-2 text-sm ${importLine.error ? 'text-status-problem' : 'text-ink-muted'}`}
                >
                  {t(`${k}.${importLine.key}`, {
                    text: importLine.code
                      ? actionText(t, importLine.code, s)
                      : t(
                          `${k}.directImport.${importLine.key.endsWith('exhausted') ? 'pressUpdate' : 'notReceived'}`,
                        ),
                  })}
                </p>
              )}
              {importLine?.error &&
                directImport.data?.data_through &&
                !(
                  directImport.data.job?.note === 'partial_auxiliary' &&
                  directImport.data.job.auxiliary?.length
                ) && (
                  <p className='mt-2 text-sm text-ink-muted'>
                    {t(`${k}.directImport.lastStored`, {
                      date: directImport.data.data_through,
                    })}
                  </p>
                )}
              {s === 'direct' && connected && (
                <DirectAuxiliaryStatus status={directImport.data} />
              )}
              {coverage && (
                <p className='mt-2 text-sm text-ink-muted'>
                  {t(
                    `${k}.directImport.${coverage.partial ? 'partialPeriod' : 'fullPeriod'}`,
                    coverage,
                  )}
                </p>
              )}
              {!importLine && line && (
                <p
                  role='status'
                  className={`mt-2 text-sm ${line.error ? 'text-status-problem' : 'text-ink-muted'}`}
                >
                  {'key' in line.f
                    ? t(`${k}.${line.f.key}`)
                    : actionText(t, line.f.code, s, v.metrika_read_scope)}
                </p>
              )}
            </article>
          );
        })}
      </div>
    </Card>
  );
}
