import type {
  BlockStatus,
  CompanyFoundation,
  OfferVersion,
  OfferWording,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { companyFoundationQuery, errorMessage } from '../../lib/api';
import { history } from '../analytics/audience-view';
import { HistoryIcon, OfferHistory } from './offer-history';
import { StatusPill } from './status-pill';

/** DOM id of a Gate 0 block, for «→ Gate 0 · …» links. */
export const blockAnchor = (key: string) => `gate0-block-${key}`;

let fallback: ((key: string) => void) | null = null;

/** Set by a page other than Gate 0 (the panel on Gate 1): how to reach a block that is not on it. Returns the unset. */
export function setJumpFallback(fn: (key: string) => void) {
  fallback = fn;
  return () => {
    if (fallback === fn) fallback = null;
  };
}

/** Open a Gate 0 block (a section, or a disclosure it opens) and bring it into view. */
export function jump(key: string) {
  const el = document.getElementById(blockAnchor(key));
  if (!el) {
    fallback?.(key);
    return;
  }
  if (el instanceof HTMLDetailsElement) el.open = true;
  el.scrollIntoView({ behavior: 'smooth', block: 'start' });
}

export type Extra = { label: string; value: string; wording?: OfferWording };

export function Row(props: {
  label: string;
  value: string;
  status: BlockStatus;
  statusLabel?: string;
  segmentLabel?: string;
  extras?: Extra[];
  /** «Другие характеристики»: collapsed extras. */
  more?: { title: string; items: Extra[] };
  ctas?: Extra[];
  /** A company offer row: its versions; the wording toggles «История оффера», each CTA gets «История: <CTA>». */
  history?: OfferVersion[];
  emptyText?: string;
  target: string;
  source: string;
}) {
  const { t } = useTranslation();
  const k = 'startingPoint.foundation';
  const [offerOpen, setOfferOpen] = useState(false);
  const [ctaOpen, setCtaOpen] = useState<OfferWording | null>(null);
  const versions = props.history;
  const offerHistory = versions && history(versions, 'unified').length > 0;
  const shown = props.value || props.emptyText || t(`${k}.empty`);
  return (
    <article className='flex flex-wrap items-start justify-between gap-3 rounded-lg border border-line px-3 py-2'>
      <div className='flex min-w-0 flex-1 flex-col gap-1'>
        {props.segmentLabel && (
          <span className='text-xs text-ink-muted'>{props.segmentLabel}</span>
        )}
        <strong className='text-sm'>{props.label}</strong>
        {versions ? (
          <div className='flex items-start gap-1'>
            <button
              type='button'
              aria-label={t(`${k}.showOfferHistory`)}
              aria-expanded={offerHistory ? offerOpen : undefined}
              className={`text-left text-sm font-semibold hover:underline ${props.value ? '' : 'text-ink-faint'}`}
              onClick={() => setOfferOpen((o) => !o)}
            >
              {shown}
            </button>
            {offerHistory && (
              <button
                type='button'
                aria-label={t('analytics.audience.history.offer')}
                title={t('analytics.audience.history.offer')}
                aria-expanded={offerOpen}
                className='ml-auto flex size-7 shrink-0 items-center justify-center rounded text-ink-muted hover:bg-canvas hover:text-ink'
                onClick={() => setOfferOpen((o) => !o)}
              >
                <HistoryIcon />
              </button>
            )}
          </div>
        ) : (
          <span className={`text-sm ${props.value ? '' : 'text-ink-faint'}`}>
            {shown}
          </span>
        )}
        {props.extras && (
          <div className='flex flex-wrap gap-x-4 gap-y-1'>
            {props.extras.map((x) => (
              <span key={x.label} className='flex flex-col text-xs'>
                <small className='text-ink-muted'>{x.label}</small>
                <span className={x.value ? '' : 'text-ink-faint'}>
                  {x.value || t(`${k}.notFilled`)}
                </span>
              </span>
            ))}
          </div>
        )}
        {props.more && props.more.items.length > 0 && (
          <details className='text-xs'>
            <summary className='cursor-pointer text-ink-muted'>
              {props.more.title}
            </summary>
            <div className='mt-1 flex flex-wrap gap-x-4 gap-y-1'>
              {props.more.items.map((x) => (
                <span key={x.label} className='flex flex-col'>
                  <small className='text-ink-muted'>{x.label}</small>
                  <span>{x.value}</span>
                </span>
              ))}
            </div>
          </details>
        )}
        {props.ctas?.map((x) => {
          const ctaHistory =
            versions && x.wording && history(versions, x.wording).length > 0;
          const label = t('analytics.audience.history.cta', { label: x.label });
          return (
            <div
              key={x.label}
              className='flex flex-wrap items-center gap-x-2 text-xs'
            >
              <small className='text-ink-muted'>{x.label}</small>
              <span
                className={`min-w-0 flex-1 ${x.value ? '' : 'text-ink-faint'}`}
              >
                {x.value || t(`${k}.notFilled`)}
              </span>
              {ctaHistory && (
                <button
                  type='button'
                  aria-label={label}
                  title={label}
                  aria-expanded={ctaOpen === x.wording}
                  className='flex size-7 shrink-0 items-center justify-center rounded text-ink-muted hover:bg-canvas hover:text-ink'
                  onClick={() =>
                    setCtaOpen((o) =>
                      o === x.wording ? null : (x.wording ?? null),
                    )
                  }
                >
                  <HistoryIcon />
                </button>
              )}
              {ctaHistory && ctaOpen === x.wording && x.wording && (
                <div className='basis-full'>
                  <OfferHistory
                    versions={versions}
                    wording={x.wording}
                    label={x.label}
                  />
                </div>
              )}
            </div>
          );
        })}
        {versions && offerOpen && (
          <OfferHistory
            versions={versions}
            wording='unified'
            label={props.label}
          />
        )}
      </div>
      <div className='flex flex-col items-end gap-1'>
        {props.statusLabel ? (
          <span className='shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-faint'>
            {props.statusLabel}
          </span>
        ) : (
          <StatusPill status={props.status} />
        )}
        <button
          type='button'
          className='text-xs font-medium text-brand hover:underline'
          onClick={() => jump(props.target)}
        >
          → {props.source}
        </button>
      </div>
    </article>
  );
}

export function Step({
  n,
  title,
  children,
}: {
  n: number;
  title?: string;
  children: ReactNode;
}) {
  return (
    <section className='flex gap-3' aria-label={title}>
      <span
        aria-hidden='true'
        className='flex size-6 shrink-0 items-center justify-center rounded-full border border-line text-xs text-ink-muted'
      >
        {n}
      </span>
      <div className='flex min-w-0 flex-1 flex-col gap-2'>
        {title && <h3 className='text-sm font-semibold'>{title}</h3>}
        {children}
      </div>
    </section>
  );
}

/** «Стратегическая основа · Компания»: a read-only summary of the company strategy blocks with links to them. */
export function CompanyFoundationPanel({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(companyFoundationQuery(projectId));
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  if (!query.data) return <Skeleton className='h-24 w-full rounded-xl' />;
  return <Panel data={query.data} />;
}

function Panel({ data }: { data: CompanyFoundation }) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const k = 'startingPoint.foundation';
  const goal = data.goals.find((g) => g.primary) ?? data.goals[0];
  const segment = data.segments.find((s) => s.primary) ?? data.segments[0];
  const preview = [
    [t(`${k}.preview.goal`), goal?.value],
    [t(`${k}.preview.segment`), segment?.value],
    [t(`${k}.preview.positioning`), data.positioning.value],
    [t(`${k}.preview.usp`), data.usp.value],
  ].filter((r): r is [string, string] => !!r[1]);
  const goalExtras = (g?: CompanyFoundation['goals'][number]): Extra[] => [
    {
      label: t('startingPoint.goal.fields.metric'),
      value: g?.metric ? t(`startingPoint.goal.metrics.${g.metric}`) : '',
    },
    {
      label: t('startingPoint.goal.fields.target_value'),
      value: g?.target_value ?? '',
    },
    {
      label: t('startingPoint.goal.fields.deadline'),
      value: g?.deadline ?? '',
    },
    { label: t('startingPoint.goal.fields.budget'), value: g?.budget ?? '' },
    {
      label: t('startingPoint.goal.fields.allowed_cost'),
      value: g?.allowed_cost ?? '',
    },
  ];
  const source = (block: string) =>
    t(`${k}.source`, { block: t(`startingPoint.blocks.${block}`) });

  return (
    <section className='flex flex-col gap-3 rounded-xl border border-line bg-surface px-5 py-4'>
      <div className='flex items-center justify-between gap-4'>
        <strong className='text-sm'>{t(`${k}.title`)}</strong>
        <StatusPill status={data.status} />
      </div>
      {preview.length > 0 && (
        <dl className='grid gap-2 sm:grid-cols-2'>
          {preview.map(([label, value]) => (
            <div key={label}>
              <dt className='text-xs text-ink-muted'>{label}</dt>
              <dd className='text-sm'>{value}</dd>
            </div>
          ))}
        </dl>
      )}
      <button
        type='button'
        aria-expanded={open}
        className='self-start text-xs font-medium text-brand hover:underline'
        onClick={() => setOpen(!open)}
      >
        {open ? t(`${k}.hide`) : t(`${k}.show`)}
      </button>
      {open && (
        <div className='flex flex-col gap-4'>
          <Step n={1} title={t('startingPoint.blocks.brand-purpose')}>
            <Row
              label={t(`${k}.brand`)}
              value={data.brand_purpose.value}
              status={data.brand_purpose.status}
              target='brand-purpose'
              source={t(`${k}.brandSource`)}
            />
          </Step>
          <Step n={2} title={t(`${k}.goals`)}>
            {(data.goals.length ? data.goals : [undefined]).map((g, i) => (
              <Row
                key={g?.id ?? 'empty'}
                label={
                  !g || g.primary
                    ? t('startingPoint.goal.primary')
                    : t('startingPoint.goal.additional', { n: i })
                }
                value={g?.value ?? ''}
                status={g?.status ?? 'not_started'}
                extras={goalExtras(g)}
                target='project-goal'
                source={t(`${k}.goalSource`)}
              />
            ))}
          </Step>
          <Step n={3} title={t('startingPoint.segments.title')}>
            {data.segments.length ? (
              data.segments.map((s, i) => (
                <Row
                  key={s.id}
                  label={
                    s.primary
                      ? t('startingPoint.segments.primary')
                      : t('startingPoint.segments.additional', { n: i })
                  }
                  value={s.value}
                  status={s.status}
                  target='segmentation'
                  source={t(`${k}.segmentSource`)}
                />
              ))
            ) : (
              <Row
                label={t('startingPoint.segments.primary')}
                value=''
                status='not_started'
                target='segmentation'
                source={source('segmentation')}
              />
            )}
          </Step>
          <Step n={4} title={t('startingPoint.blocks.positioning')}>
            <Row
              label={t(`${k}.positioning`)}
              value={data.positioning.value}
              status={data.positioning.status}
              target='positioning'
              source={source('positioning')}
            />
          </Step>
          <Step n={5}>
            <Row
              label={t('startingPoint.blocks.usp')}
              value={data.usp.value}
              status={data.usp.status}
              statusLabel={
                data.usp.status === 'not_required'
                  ? t(`${k}.optional`)
                  : undefined
              }
              target='usp'
              source={source('usp')}
            />
          </Step>
          <Step n={6} title={t('startingPoint.blocks.offer')}>
            {data.offers.length ? (
              data.offers.map((o) => (
                <Row
                  key={o.id}
                  segmentLabel={o.segment_label}
                  label={t(`${k}.offer`)}
                  value={o.value}
                  emptyText={t(`${k}.offerEmpty`)}
                  status={o.status}
                  ctas={[
                    {
                      label: t(`${k}.cta.primary`),
                      value: o.cta_primary,
                      wording: 'cta_primary',
                    },
                    {
                      label: t(`${k}.cta.secondary`),
                      value: o.cta_secondary,
                      wording: 'cta_secondary',
                    },
                    {
                      label: t(`${k}.cta.alternative`),
                      value: o.cta_alternative,
                      wording: 'cta_alternative',
                    },
                  ]}
                  history={o.history}
                  target='offer'
                  source={t(`${k}.offerSource`)}
                />
              ))
            ) : (
              <Row
                label={t(`${k}.offerN`, { n: 1 })}
                value=''
                status='not_started'
                target='offer'
                source={source('offer')}
              />
            )}
          </Step>
          <Step n={7} title={t('startingPoint.blocks.keyword-foundation')}>
            <details className='rounded-lg border border-line px-3 py-2'>
              <summary className='flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1'>
                <span className='text-xs uppercase tracking-wide text-ink-muted'>
                  {t(`${k}.keywords`)}
                </span>
                <strong className='text-sm'>
                  {data.keywords.length
                    ? t(`${k}.confirmed`)
                    : t(`${k}.noConfirmed`)}
                </strong>
                <span className='text-xs text-ink-muted'>
                  {data.keyword_count}
                </span>
              </summary>
              {data.keywords.length ? (
                <div className='mt-2 flex flex-col gap-1'>
                  <strong className='text-xs'>{t(`${k}.confirmed`)}</strong>
                  <div className='flex flex-wrap gap-1'>
                    {data.keywords.map((w) => (
                      <span
                        key={w}
                        className='rounded-full border border-line px-2 py-0.5 text-xs'
                      >
                        {w}
                      </span>
                    ))}
                  </div>
                </div>
              ) : (
                <p className='mt-2 text-xs text-ink-muted'>
                  {t(`${k}.noConfirmedLong`)}
                </p>
              )}
            </details>
            <button
              type='button'
              className='self-start text-xs font-medium text-brand hover:underline'
              onClick={() => jump('keyword-foundation')}
            >
              → {source('keyword-foundation')}
            </button>
          </Step>
        </div>
      )}
    </section>
  );
}
