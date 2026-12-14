import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { smallBtn } from './blog-parts';

type Audience = Schemas['RsyaAudience'];

const k = 'implementation.rsyaAudience';
const input = 'rounded-lg border border-line bg-surface px-2 py-1';

export function RsyaAudienceFields({
  value,
  suggestions = [],
  onChange,
}: {
  value: Audience;
  suggestions?: string[];
  onChange: (value: Audience) => void;
}) {
  const { t } = useTranslation();
  const off = value.keywords === '';
  const auto = value.autotargeting == null ? '' : String(value.autotargeting);
  return (
    <div className='flex flex-col gap-3'>
      <label className='flex flex-col gap-1'>
        <span>{t(`${k}.keywords`)}</span>
        <textarea
          className={input}
          rows={3}
          maxLength={10_000}
          value={value.keywords ?? ''}
          disabled={off}
          onChange={(event) =>
            onChange({ ...value, keywords: event.target.value || null })
          }
        />
      </label>
      <div className='flex flex-wrap items-center gap-2'>
        <p className='text-xs text-ink-muted'>
          {t(
            `${k}.${off ? 'phrasesOff' : value.keywords ? 'phrasesChosen' : 'phrasesUnknown'}`,
          )}
        </p>
        <button
          type='button'
          className={smallBtn}
          onClick={() => onChange({ ...value, keywords: off ? null : '' })}
        >
          {t(`${k}.${off ? 'enablePhrases' : 'disablePhrases'}`)}
        </button>
      </div>
      {suggestions.length > 0 && (
        <details className='rounded border border-line p-2 text-xs'>
          <summary className='cursor-pointer'>{t(`${k}.suggestions`)}</summary>
          <p className='my-2 whitespace-pre-line'>{suggestions.join('\n')}</p>
          <button
            type='button'
            className={smallBtn}
            onClick={() =>
              onChange({ ...value, keywords: suggestions.join('\n') })
            }
          >
            {t(`${k}.useSuggestions`)}
          </button>
        </details>
      )}
      <div className='grid gap-3 sm:grid-cols-2'>
        {(['segment', 'include', 'exclude', 'domains'] as const).map(
          (field) => (
            <label key={field} className='flex flex-col gap-1'>
              <span>{t(`${k}.${field}`)}</span>
              <textarea
                className={input}
                rows={2}
                maxLength={10_000}
                value={value[field] ?? ''}
                onChange={(event) =>
                  onChange({ ...value, [field]: event.target.value })
                }
              />
            </label>
          ),
        )}
      </div>
      <label className='flex flex-col gap-1'>
        <span>{t(`${k}.autotargeting`)}</span>
        <select
          className={input}
          value={auto}
          onChange={(event) => {
            const next = event.target.value;
            onChange({
              ...value,
              autotargeting: next === '' ? null : next === 'true',
            });
          }}
        >
          <option value=''>{t(`${k}.unknown`)}</option>
          <option value='true'>{t(`${k}.on`)}</option>
          <option value='false'>{t(`${k}.off`)}</option>
        </select>
      </label>
    </div>
  );
}

export function RsyaAudienceConditions({
  value,
  fallbackSegment,
}: {
  value?: Audience | null;
  fallbackSegment?: string | null;
}) {
  const { t } = useTranslation();
  const fields = {
    segment: value?.segment?.trim() || fallbackSegment?.trim(),
    include: value?.include,
    exclude: value?.exclude,
    domains: value?.domains,
  };
  return (
    <dl className='grid gap-2'>
      {Object.entries(fields).map(([field, text]) => (
        <div key={field}>
          <dt className='font-medium'>{t(`${k}.${field}`)}</dt>
          <dd className='whitespace-pre-line break-words'>
            {text?.trim() || t(`${k}.unknown`)}
          </dd>
        </div>
      ))}
    </dl>
  );
}

export function RsyaAutotargeting({ value }: { value?: boolean | null }) {
  const { t } = useTranslation();
  return <>{t(`${k}.${value == null ? 'unknown' : value ? 'on' : 'off'}`)}</>;
}

export function RsyaAudienceSummary({
  value,
  segment,
}: {
  value?: Audience | null;
  segment?: string | null;
}) {
  const { t } = useTranslation();
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <h6 className='font-semibold'>{t(`${k}.prepared`)}</h6>
      <p className='whitespace-pre-line break-words'>
        {t(`${k}.keywords`)} ·{' '}
        {value?.keywords?.trim() ||
          t(`${k}.${value?.keywords === '' ? 'phrasesOff' : 'phrasesUnknown'}`)}
      </p>
      <p>
        {t(`${k}.autotargeting`)} ·{' '}
        <RsyaAutotargeting value={value?.autotargeting} />
      </p>
      <RsyaAudienceConditions value={value} fallbackSegment={segment} />
    </section>
  );
}
