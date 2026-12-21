import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import {
  type DomainService,
  type SiteCheckObservation,
  type TrafficRelatedRow,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import {
  certificateFact,
  daysLeft,
  domainResult,
  type Fact,
  fact,
  issueMessages,
} from './domain-view';
import { PublishedContent } from './published-content';
import { RelatedSettings } from './related-settings';
import { trafficReadinessQuery } from './traffic-query';

const k = 'traffic.domain';
const pre = 'whitespace-pre-wrap break-all rounded-lg bg-canvas p-3 text-xs';
const at = (iso: string) => new Date(iso).toLocaleString('ru-RU');

/**
 * «Домен и HTTPS · Компания» (docs/domain/01-gates-0-2.md «Домен и HTTPS»): the automatic check of the
 * passport website — address, «Проверить сайт», «Общий результат», «Детали проверки» and the history.
 */
export function DomainBlock({
  projectId,
  domain,
  title,
  pill,
  related,
}: {
  projectId: string;
  domain: DomainService;
  title: string;
  pill: ReactNode;
  /** «Связанные настройки». */
  related?: TrafficRelatedRow[];
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const run = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST('/api/projects/{id}/traffic-readiness/site-check', {
          params: { path: { id: projectId } },
        }),
      ),
    onSuccess: (next) =>
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });
  const o = domain.latest;
  const result = domainResult(domain);
  const factText = (value: Fact, yes: string) =>
    value === 'yes'
      ? t(`${k}.${yes}`)
      : value === 'no'
        ? t(`${k}.problem`)
        : t(`${k}.notChecked`);
  const days = daysLeft(o?.certificate, Date.now());

  return (
    <RememberedDetails
      id='g2-company-domain'
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='flex cursor-pointer flex-wrap items-center gap-2 px-5 py-4'>
        <span className='text-sm font-medium'>{title}</span>
        {pill}
      </summary>
      <section className='flex flex-col gap-3 border-t border-line px-5 py-4 text-sm'>
        <p>
          {t(`${k}.address`)}{' '}
          <strong>{domain.address || t(`${k}.addressMissing`)}</strong>
        </p>
        <div>
          <Button
            variant='secondary'
            disabled={!domain.address || run.isPending}
            onClick={() => run.mutate()}
          >
            {run.isPending ? t(`${k}.checking`) : t(`${k}.check`)}
          </Button>
        </div>
        {run.isError && (
          <Alert>{errorMessage(run.error, t('errors.generic'))}</Alert>
        )}
        <div aria-live='polite' className='flex flex-col gap-2'>
          <p>
            <strong>
              {t(`${k}.result`)} {t(`${k}.results.${result}`)}
            </strong>
          </p>
          {o && (
            <>
              <ul className='list-disc pl-5'>
                <li>
                  {t(`${k}.https`)} {factText(fact(o.https), 'httpsYes')}
                </li>
                <li>
                  {t(`${k}.certificate`)}{' '}
                  {factText(certificateFact(o.certificate), 'certificateYes')}
                </li>
                <li>
                  {t(`${k}.domain`)}{' '}
                  {factText(fact(o.certificate?.match), 'domainYes')}
                </li>
                <li>
                  {t(`${k}.expiry`)}{' '}
                  {days === null
                    ? t(`${k}.notChecked`)
                    : t(`${k}.days`, { n: days })}
                </li>
                <li>
                  {t(`${k}.redirects`)}{' '}
                  {factText(fact(o.redirects), 'redirectsYes')}
                </li>
              </ul>
              <p className='text-xs text-ink-muted'>
                {t(`${k}.snapshot`, { at: at(o.checked_at) })}
              </p>
              {issueMessages(o).map((m) => (
                <p key={m} className='text-status-problem'>
                  {m}
                </p>
              ))}
            </>
          )}
        </div>
        <RememberedDetails preference='domain-block:DomainBlock:2'>
          <summary className='cursor-pointer font-medium'>
            {t(`${k}.details`)}
          </summary>
          <div className='mt-3 flex flex-col gap-3'>
            {o ? <Details o={o} /> : <p>{t(`${k}.notRun`)}</p>}
            <p className='font-medium'>
              {t(`${k}.history`, { n: domain.history_count })}
            </p>
            {domain.history.map((h) => (
              <RememberedDetails preference={`domain-check:${h.id}`} key={h.id}>
                <summary className='cursor-pointer text-xs'>
                  {at(h.observation.checked_at)} ·{' '}
                  {t(
                    `${k}.results.${h.observation.result === 'passed' ? 'ready' : h.observation.result === 'failed' ? 'attention' : 'unknown'}`,
                  )}
                </summary>
                <pre className={pre}>
                  {JSON.stringify(h.observation, null, 2)}
                </pre>
              </RememberedDetails>
            ))}
            <a
              href='https://www.ssllabs.com/ssltest/'
              target='_blank'
              rel='noopener noreferrer'
              className='font-medium underline-offset-2 hover:underline'
            >
              {t(`${k}.ssl`)}
            </a>
            <p className='text-xs text-ink-muted'>{t(`${k}.sslNote`)}</p>
          </div>
        </RememberedDetails>
        <PublishedContent projectId={projectId} />
        <RelatedSettings projectId={projectId} rows={related} />
      </section>
    </RememberedDetails>
  );
}

/** Every chain hop by hop, the totals, the note and the certificates as checked. */
function Details({ o }: { o: SiteCheckObservation }) {
  const { t } = useTranslation();
  const text = (v: string | number | null | undefined) =>
    v === null || v === undefined ? t(`${k}.notChecked`) : v;
  return (
    <>
      {o.chains.map((c) => (
        <p key={c.start} className='break-all'>
          <strong>{c.start}</strong>
          {withListKeys(c.hops).map(({ item: h, key }) => (
            <span key={key}>
              <br />
              {h.url} → {text(h.code ?? h.error)}
              {h.location && ` → ${h.location}`}
            </span>
          ))}
          {c.error && (
            <>
              <br />
              {c.error.message}
            </>
          )}
        </p>
      ))}
      <p>
        {t(`${k}.summary`, {
          code: text(o.http_code),
          requests: o.requests,
          ms: o.duration_ms,
        })}
      </p>
      <p className='text-xs text-ink-muted'>{o.note}</p>
      <pre className={pre}>{JSON.stringify(o.certificates, null, 2)}</pre>
    </>
  );
}
