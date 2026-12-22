import {
  type PassportMetrics,
  type PassportPeriodKey,
  type PassportPeriodLength,
  type PassportRange,
  type PassportScope,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Card } from '../../components/ui';
import { api, catalogQuery, errorMessage } from '../../lib/api';
import { catalogGroups } from './catalog-groups';
import { Rows } from './passport-metric-rows';
import { day, time } from './passport-metric-rows-model';
import { passportMetricsQuery } from './passport-metrics-model';

const k = 'passportMetrics';
const LENGTHS: PassportPeriodLength[] = ['7', '14', '28', 'custom'];

function useRange() {
  const { t } = useTranslation();
  return (r: PassportRange | null | undefined) =>
    r
      ? `${day(r.start, t(`${k}.noDate`))} - ${day(r.end, t(`${k}.noDate`))}`
      : t(`${k}.undefined`);
}

const scopeAnchor = (scope: string) =>
  `passport-metrics-${scope.replace(':', '-')}`;

function openScope(scope: string) {
  const el = document.getElementById(scopeAnchor(scope));
  if (!(el instanceof HTMLDetailsElement)) return;
  el.open = true;
  let parent = el.parentElement?.closest('details');
  while (parent) {
    parent.open = true;
    parent = parent.parentElement?.closest('details') ?? null;
  }
  el.scrollIntoView({ behavior: 'smooth', block: 'center' });
}

/** Passport «Показатели проекта» (docs/domain/01-gates-0-2.md «Project passport · Показатели проекта»). */
export function PassportMetricsSection({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const metrics = useQuery(passportMetricsQuery(projectId));
  const catalog = useQuery(catalogQuery(projectId));
  const error = metrics.error ?? catalog.error;
  if (error) return <Alert>{errorMessage(error, t('errors.generic'))}</Alert>;
  if (!metrics.data || !catalog.data) return null;
  const byScope = new Map(metrics.data.scopes.map((s) => [s.scope, s]));
  const groups = catalogGroups(catalog.data.categories, catalog.data.products);
  return (
    <Card className='p-6'>
      <h2 id='passport-metrics-title' className='mb-4 text-lg font-semibold'>
        {t(`${k}.title`)}
      </h2>
      <ScopeBody projectId={projectId} scope={metrics.data.company} />
      <h3 className='mt-6 mb-2 text-base font-semibold'>
        {t(`${k}.products`)}
      </h3>
      <div className='flex flex-col gap-2'>
        {groups.map((g) => {
          const category =
            g.category && byScope.get(`category:${g.category.id}`);
          return (
            <RememberedDetails
              preference={`metrics-category:${g.category?.id ?? 'uncategorized'}`}
              key={g.category?.id ?? ''}
              className='rounded-lg border border-line'
            >
              <summary className='flex cursor-pointer items-baseline gap-3 px-4 py-3'>
                <strong className='text-sm'>
                  {g.category?.name ?? t('startingPoint.catalog.noCategory')}
                </strong>
                <span className='text-xs text-ink-muted'>
                  {t('startingPoint.catalog.positions', {
                    count: g.rows.length,
                  })}
                </span>
              </summary>
              <div className='flex flex-col gap-2 border-t border-line px-4 py-3'>
                {category && (
                  <ScopeDetails
                    projectId={projectId}
                    scope={category}
                    title={t(`${k}.categoryPage`)}
                  />
                )}
                {g.rows.map(({ product, primary }) => {
                  const scope = byScope.get(product.id);
                  if (!scope) return null;
                  return primary ? (
                    <ScopeDetails
                      key={product.id}
                      projectId={projectId}
                      scope={scope}
                      title={product.name}
                    />
                  ) : (
                    <button
                      key={product.id}
                      type='button'
                      className='self-start text-sm text-brand hover:underline'
                      onClick={() => openScope(product.id)}
                    >
                      {product.name} ↗
                    </button>
                  );
                })}
              </div>
            </RememberedDetails>
          );
        })}
      </div>
    </Card>
  );
}

function ScopeDetails({
  projectId,
  scope,
  title,
}: {
  projectId: string;
  scope: PassportScope;
  title: string;
}) {
  return (
    <RememberedDetails
      id={scopeAnchor(scope.scope)}
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-4 py-2 text-sm font-medium'>
        {title}
      </summary>
      <div className='border-t border-line px-4 py-3'>
        <ScopeBody projectId={projectId} scope={scope} />
      </div>
    </RememberedDetails>
  );
}

function ScopeBody({
  projectId,
  scope,
}: {
  projectId: string;
  scope: PassportScope;
}) {
  const { t } = useTranslation();
  const category = scope.scope.startsWith('category:');
  return (
    <div className='flex flex-col gap-4'>
      {scope.landing && (
        <div className='rounded-lg bg-canvas px-3 py-2 text-sm'>
          <strong>
            {t(`${k}.${category ? 'landingCategory' : 'landingProduct'}`)}
          </strong>
          <p>{scope.landing.canonical || t(`${k}.landingUnconfirmed`)}</p>
          <p className='text-xs text-ink-muted'>
            {t(`${k}.${category ? 'categoryNote' : 'productNote'}`)}
          </p>
        </div>
      )}
      <Period projectId={projectId} scope={scope} />
      {!scope.landing && (
        <h3 className='text-base font-semibold'>{t(`${k}.company`)}</h3>
      )}
      <Rows scope={scope} />
    </div>
  );
}

function useSetPeriod(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (body: {
      scope: string;
      key: PassportPeriodKey;
      value: string;
    }) =>
      unwrap(
        api.PUT('/api/projects/{id}/passport-metrics/period', {
          params: { path: { id: projectId } },
          body,
        }),
      ),
    onSuccess: (next: PassportMetrics) =>
      qc.setQueryData(passportMetricsQuery(projectId).queryKey, next),
  });
}

/** «Период оценки» (legacy `guruPassportV7Controls`). */
function Period({
  projectId,
  scope,
}: {
  projectId: string;
  scope: PassportScope;
}) {
  const { t } = useTranslation();
  const range = useRange();
  const save = useSetPeriod(projectId);
  const { settings, timing } = scope;
  const set = (key: PassportPeriodKey, value: string) =>
    save.mutate({ scope: scope.scope, key, value });
  const date = (label: string, key: 'change' | 'from' | 'after') => (
    <label className='flex flex-col gap-1 text-xs'>
      <span className='text-ink-muted'>{label}</span>
      {/* Saved on blur: a date field reports valid partial years (0002…) while the year is being typed. */}
      <input
        key={settings[key]}
        type='date'
        className='w-44 rounded-lg border border-line bg-surface px-2 py-1 text-sm'
        defaultValue={settings[key]}
        onBlur={(e) =>
          e.target.value !== settings[key] && set(key, e.target.value)
        }
      />
    </label>
  );
  return (
    <div className='flex flex-col gap-3 rounded-lg border border-line px-4 py-3'>
      <h3 className='text-base font-semibold'>{t(`${k}.period`)}</h3>
      <div className='flex flex-wrap gap-6'>
        {date(t(`${k}.change`), 'change')}
        <div className='flex flex-col gap-1 text-xs'>
          <span className='text-ink-muted'>{t(`${k}.durationLabel`)}</span>
          <div
            role='group'
            aria-label={t(`${k}.durationGroup`)}
            className='flex gap-1'
          >
            {LENGTHS.map((length) => (
              <button
                key={length}
                type='button'
                aria-pressed={settings.duration === length}
                title={t(`${k}.purpose.${length}`)}
                disabled={save.isPending}
                onClick={() => set('duration', length)}
                className={`rounded-lg border px-3 py-1 text-sm ${
                  settings.duration === length
                    ? 'border-brand bg-brand-soft font-medium'
                    : 'border-line bg-surface'
                }`}
              >
                {length === 'custom'
                  ? t(`${k}.custom`)
                  : t(`${k}.days`, { n: length })}
              </button>
            ))}
          </div>
          {settings.duration === 'custom' && (
            <label className='flex items-center gap-2'>
              {t(`${k}.customDays`)}
              <input
                key={settings.custom}
                type='number'
                min={1}
                max={550}
                step={1}
                defaultValue={settings.custom}
                className='w-24 rounded-lg border border-line bg-surface px-2 py-1 text-sm'
                onBlur={(e) =>
                  e.target.value !== settings.custom &&
                  set('custom', e.target.value)
                }
              />
            </label>
          )}
          <span className='text-ink-muted'>
            {t(`${k}.purpose.${settings.duration}`)}
          </span>
        </div>
      </div>
      <div className='flex flex-wrap gap-8 text-sm'>
        <div>
          <strong>{t(`${k}.baselinePeriod`)}</strong>
          <div>{range(timing.before)}</div>
        </div>
        <div>
          <strong>{t(`${k}.evaluationPeriod`)}</strong>
          <div>
            {timing.after ? (
              <>
                {day(timing.after.start, t(`${k}.noDate`))} -{' '}
                <span title={t(`${k}.endTitle`)}>
                  {day(timing.after.end, t(`${k}.noDate`))}
                </span>
              </>
            ) : (
              t(`${k}.undefined`)
            )}
          </div>
        </div>
      </div>
      <Progress scope={scope} />
      <RememberedDetails
        preference='passport-metrics:Period'
        open={scope.shifted || undefined}
        className='text-sm'
      >
        <summary className='cursor-pointer'>{t(`${k}.advanced`)}</summary>
        <div className='mt-2 flex flex-col gap-2'>
          <div className='flex flex-wrap gap-4'>
            {date(t(`${k}.from`), 'from')}
            {date(t(`${k}.after`), 'after')}
          </div>
          <div className='flex flex-wrap items-center gap-3'>
            <button
              type='button'
              className='rounded-lg border border-line bg-surface px-3 py-1 text-sm'
              disabled={save.isPending}
              onClick={() => set('auto', '')}
            >
              {t(`${k}.auto`)}
            </button>
            <span className='text-xs text-ink-muted'>{t(`${k}.autoNote`)}</span>
          </div>
          <p className='text-xs text-ink-muted'>{t(`${k}.method1`)}</p>
          <p className='text-xs text-ink-muted'>{t(`${k}.method2`)}</p>
        </div>
      </RememberedDetails>
      {save.isError && (
        <span className='text-xs text-status-problem'>
          {errorMessage(save.error, t('errors.generic'))}
        </span>
      )}
    </div>
  );
}

/** The period message or progress (legacy `guruPassportV7Progress`). */
function Progress({ scope }: { scope: PassportScope }) {
  const { t } = useTranslation();
  const { timing, status } = scope;
  if (timing.why) {
    return (
      <div role='status' className='text-sm text-ink-muted'>
        {t(`${k}.why.${timing.why}`)}
      </div>
    );
  }
  const covered = scope.covered;
  return (
    <div className='flex flex-col gap-1 text-sm'>
      <div className='flex flex-wrap items-baseline justify-between gap-2'>
        <div className='flex gap-3'>
          <strong>
            {t(`${k}.elapsed`, { elapsed: timing.elapsed, n: timing.n })}
          </strong>
          <span className='text-ink-muted'>
            {t(`${k}.remaining`, { n: timing.remaining })}
          </span>
        </div>
        <span
          className={`rounded-full px-2 py-0.5 text-xs ${status === 'final' ? 'bg-canvas text-status-ready' : 'bg-canvas'}`}
        >
          {t(`${k}.status.${status}`)}
        </span>
      </div>
      <div
        role='progressbar'
        aria-label={t(`${k}.progress`)}
        aria-valuenow={timing.elapsed}
        aria-valuemin={0}
        aria-valuemax={timing.n}
        className='h-1.5 overflow-hidden rounded-full bg-canvas'
      >
        <span
          className='block h-full bg-brand'
          style={{ width: `${(100 * timing.elapsed) / timing.n}%` }}
        />
      </div>
      <div className='text-xs text-ink-muted'>
        {covered < timing.elapsed
          ? t(`${k}.covered`, { covered, elapsed: timing.elapsed })
          : ''}
        {t(`${k}.coverage`)}
      </div>
      {scope.goal_evidence && (
        <p className='text-xs text-ink-muted'>{scope.goal_evidence}</p>
      )}
      {!!scope.source_coverage?.length && (
        <ul className='space-y-1 text-xs text-ink-muted'>
          {scope.source_coverage.map((source) => (
            <li key={source.provider}>
              <span className='font-medium'>
                {t(`${k}.provider.${source.provider}`)}
              </span>
              {' · '}
              {t(`${k}.sourceCoverage`, {
                baseline: source.baseline_days,
                current: source.current_days,
                baselineExpected: timing.n,
                currentExpected: timing.elapsed,
              })}
              {' · '}
              {source.last_success_at
                ? t(`${k}.sourceUpdated`, { at: time(source.last_success_at) })
                : t(`${k}.sourceNeverUpdated`)}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
