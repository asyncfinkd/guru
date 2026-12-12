import type { DemandMetric } from '@guru/api-client';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { METRIC_FIELDS } from './product-demand-view';

/**
 * Cells shared by the «Спрос, ценность, позиционирование» table and «Кандидаты из карточки» (one structure, docs
 * «Спрос, ценность, позиционирование · Продукт/Услуга»): the six metrics, ⧉ and «Релевантность».
 */
const pk = 'analytics.productDemand';
export const METRICS = METRIC_FIELDS as DemandMetric[];
export type Rating = 'high' | 'medium' | 'low';

/** Keyword, six metrics, ⧉, «Релевантность», «Источник», the last action. */
export const DEMAND_GRID =
  'grid grid-cols-[minmax(14rem,2.5fr)_repeat(6,minmax(6rem,1fr))_2rem_minmax(8rem,1fr)_minmax(11rem,1.4fr)_1.75rem] items-start gap-2';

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
  return METRICS.map((m, i) => (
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
  ));
}

export function CopyButton({ phrase }: { phrase: string }) {
  const { t } = useTranslation();
  const [copied, setCopied] = useState(false);
  return (
    <button
      type='button'
      aria-label={t(`${pk}.copyKeyword`, { phrase })}
      title={t(`${pk}.copyTitle`)}
      className='rounded border border-line px-1 py-1'
      onClick={() =>
        void navigator.clipboard.writeText(phrase).then(() => {
          setCopied(true);
          setTimeout(() => setCopied(false), 1200);
        })
      }
    >
      {copied ? '✓' : '⧉'}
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
