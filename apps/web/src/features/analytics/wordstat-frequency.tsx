import { type Schemas } from '@guru/api-client';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { errorMessage } from '../../lib/api';

type Frequency = Schemas['FrequencyClassification'];
type Observation = Schemas['FrequencyObservation'];
const k = 'analytics.demand.wordstat';

export function FrequencyReadout({
  frequency,
  intent,
  relevance,
}: {
  frequency?: Frequency | null;
  intent?: Schemas['Intent'] | null;
  relevance?: Schemas['Relevance'] | null;
}) {
  const { t } = useTranslation();
  const o = frequency?.observation;
  return (
    <div className='space-y-0.5 text-xs text-ink-muted'>
      <p>
        {o
          ? t(`${k}.readout`, {
              count: o.count.toLocaleString('ru-RU'),
              band: t(`${k}.bands.${frequency?.band}`),
              region: o.region,
              start: o.period_start,
              end: o.period_end,
            })
          : t(`${k}.unknown`)}
      </p>
      {frequency && (
        <p
          title={t(`${k}.thresholds`, {
            low: frequency.low_threshold,
            high: frequency.high_threshold,
            count: frequency.comparable_phrases,
          })}
        >
          {o?.query_type} · {o?.received_on} ·{' '}
          {t(`${k}.thresholds`, {
            low: frequency.low_threshold,
            high: frequency.high_threshold,
            count: frequency.comparable_phrases,
          })}
        </p>
      )}
      <p>
        {t(`${k}.intent`, {
          value: intent
            ? t(`startingPoint.intent.names.${intent}`)
            : t(`${k}.unknown_intent`),
        })}
      </p>
      <p>
        {t(`${k}.relevance`, {
          value: relevance
            ? t(`${k}.ratings.${relevance}`)
            : t('analytics.demand.unrated'),
        })}
      </p>
    </div>
  );
}

export function WordstatEditor({
  phraseKey,
  frequency,
  save,
}: {
  phraseKey: string;
  frequency?: Frequency | null;
  save: (observation: Observation | null) => Promise<unknown> | void;
}) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const o = frequency?.observation;
  const fields = [
    ['count', String(o?.count ?? ''), 'number'],
    ['region', o?.region ?? '', 'text'],
    ['period_start', o?.period_start ?? '', 'date'],
    ['period_end', o?.period_end ?? '', 'date'],
    ['query_type', o?.query_type ?? '', 'text'],
    ['received_on', o?.received_on ?? '', 'date'],
  ] as const;
  return (
    <div className='space-y-1 text-xs'>
      <button
        type='button'
        className='text-brand underline-offset-2 hover:underline'
        onClick={() => setEditing(!editing)}
      >
        {t(`${k}.${editing ? 'close' : 'edit'}`)}
      </button>
      {editing && (
        <form
          className='space-y-1 rounded border border-line bg-surface p-2'
          onSubmit={async (event) => {
            event.preventDefault();
            const form = new FormData(event.currentTarget);
            const value = (name: string) => String(form.get(name) ?? '').trim();
            setSaving(true);
            setError(null);
            try {
              await save({
                source: 'wordstat',
                phrase_key: phraseKey,
                count: Number(value('count')),
                region: value('region'),
                period_start: value('period_start'),
                period_end: value('period_end'),
                query_type: value('query_type'),
                received_on: value('received_on'),
              });
            } catch (error) {
              setError(error);
            } finally {
              setSaving(false);
            }
          }}
        >
          <p>{t(`${k}.source`)}</p>
          {error != null && (
            <p className='text-status-problem'>
              {errorMessage(error, t('errors.generic'))}
            </p>
          )}
          {fields.map(([name, value, type]) => (
            <label key={name} className='flex flex-col gap-1'>
              <span>{t(`${k}.${name}`)}</span>
              <input
                name={name}
                className='min-w-0 rounded border border-line bg-canvas p-1'
                type={type}
                required
                defaultValue={value}
                min={type === 'number' ? 0 : undefined}
                max={type === 'number' ? 1_000_000_000_000 : undefined}
                step={type === 'number' ? 1 : undefined}
                maxLength={type === 'text' ? 200 : undefined}
              />
            </label>
          ))}
          <div className='flex gap-2'>
            <button
              type='submit'
              disabled={saving}
              className='rounded border border-line px-2 py-1'
            >
              {t(`${k}.save`)}
            </button>
            {o && (
              <button
                type='button'
                disabled={saving}
                className='rounded border border-line px-2 py-1'
                onClick={async () => {
                  setSaving(true);
                  try {
                    setError(null);
                    await save(null);
                  } catch (error) {
                    setError(error);
                  } finally {
                    setSaving(false);
                  }
                }}
              >
                {t(`${k}.clear`)}
              </button>
            )}
          </div>
        </form>
      )}
    </div>
  );
}

export type FrequencyFilter = Schemas['FrequencyBand'] | 'unknown' | 'all';
export type IntentFilter = Schemas['Intent'] | 'unknown' | 'all';

export function matchesFrequency(
  frequency: Frequency | null | undefined,
  band: FrequencyFilter,
): boolean {
  return (
    band === 'all' ||
    (band === 'unknown' ? !frequency : frequency?.band === band)
  );
}

export function WordstatFilters({
  band,
  onBand,
  intent,
  onIntent,
}: {
  band: FrequencyFilter;
  onBand: (band: FrequencyFilter) => void;
  intent?: IntentFilter;
  onIntent?: (intent: IntentFilter) => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap gap-2 text-xs'>
      <label className='flex flex-col gap-1'>
        {t(`${k}.count`)}
        <select
          className='rounded-md border border-line bg-surface px-2 py-1'
          value={band}
          onChange={(e) => onBand(e.target.value as FrequencyFilter)}
        >
          <option value='all'>{t(`${k}.all_bands`)}</option>
          <option value='unknown'>{t(`${k}.unknown_band`)}</option>
          {(['low', 'medium', 'high'] as const).map((value) => (
            <option key={value} value={value}>
              {t(`${k}.bands.${value}`)}
            </option>
          ))}
        </select>
      </label>
      {onIntent && (
        <label className='flex flex-col gap-1'>
          {t(`${k}.all_intents`)}
          <select
            className='rounded-md border border-line bg-surface px-2 py-1'
            value={intent}
            onChange={(e) => onIntent(e.target.value as IntentFilter)}
          >
            <option value='all'>{t(`${k}.all_intents`)}</option>
            <option value='unknown'>{t(`${k}.unknown_intent`)}</option>
            {(
              [
                'informational',
                'navigational',
                'commercial',
                'transactional',
              ] as const
            ).map((value) => (
              <option key={value} value={value}>
                {t(`startingPoint.intent.names.${value}`)}
              </option>
            ))}
          </select>
        </label>
      )}
    </div>
  );
}
