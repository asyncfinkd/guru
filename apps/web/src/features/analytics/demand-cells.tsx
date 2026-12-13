import { useClipboard } from '../../lib/clipboard';
import type { DemandMetric } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { METRICS, pk } from './demand-cells-model';
export type Rating = 'high' | 'medium' | 'low';

export function CopyButton({ phrase }: { phrase: string }) {
  const { t } = useTranslation();
  const { copy, status } = useClipboard(1200);
  return (
    <button
      type='button'
      aria-label={t(`${pk}.copyKeyword`, { phrase })}
      title={t(`${pk}.copyTitle`)}
      className='rounded border border-line px-1 py-1'
      onClick={() => void copy(phrase)}
    >
      {status === 'copied' ? '✓' : '⧉'}
      {status === 'error' && (
        <span role='status' className='sr-only'>
          {t('errors.clipboard')}
        </span>
      )}
    </button>
  );
}

/** «Релевантность» with «Не релевантна» as its last value. */
export function RelevanceSelect({
  phrase,
  relevance,
  notRelevant,
  onRelevance,
}: {
  phrase: string;
  relevance: Rating | null | undefined;
  notRelevant: boolean;
  onRelevance: (value: Rating | null, notRelevant: boolean) => void;
}) {
  const { t } = useTranslation();
  return (
    <select
      aria-label={t(`${pk}.relevanceOf`, { phrase })}
      className='rounded-lg border border-line bg-surface px-1 py-1 text-xs'
      value={notRelevant ? 'not_relevant' : (relevance ?? '')}
      onChange={(e) => {
        const v = e.target.value;
        if (v === 'not_relevant') onRelevance(relevance ?? null, true);
        else onRelevance((v || null) as Rating | null, false);
      }}
    >
      {(['', 'high', 'medium', 'low', 'not_relevant'] as const).map((v) => (
        <option key={v} value={v}>
          {t(`${pk}.relevanceValues.${v || 'none'}`)}
        </option>
      ))}
    </select>
  );
}

export function MetricInputs({
  values,
  anomaly,
  onMetric,
}: {
  values: string[];
  anomaly: boolean;
  onMetric: (metric: DemandMetric, value: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      {METRICS.map((m, i) => (
        <input
          key={`${m}:${values[i]}`}
          aria-label={t(`analytics.demand.metrics.${m}`)}
          title={anomaly && i === 0 ? t(`${pk}.anomaly`) : undefined}
          className={`min-w-0 rounded-lg border bg-surface px-2 py-1 ${
            anomaly && i === 0 ? 'border-status-problem' : 'border-line'
          }`}
          placeholder='–'
          defaultValue={values[i]}
          onBlur={(e) => {
            if (e.target.value.trim() !== (values[i] ?? '').trim())
              onMetric(m, e.target.value);
          }}
        />
      ))}
    </>
  );
}
