import { useRememberedDisclosure } from '../../components/disclosure';
import type { Intent, ManualIntent, PageIntent } from '@guru/api-client';
import { useCallback, useId, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Popover } from '../../components/ui';

const INTENTS: Intent[] = [
  'informational',
  'commercial',
  'transactional',
  'navigational',
];

const tone: Record<Intent | 'review', string> = {
  informational: 'border-sky-500/40 text-sky-700 dark:text-sky-300',
  commercial: 'border-violet-500/40 text-violet-700 dark:text-violet-300',
  transactional: 'border-status-ready/40 text-status-ready',
  navigational: 'border-status-work/40 text-status-work',
  review: 'border-line text-ink-muted',
};

/** «Интент» badge of a platform page; opens the explanation and the manual choice. */
export function IntentCell(props: {
  name: string;
  intent: PageIntent | undefined;
  onChoose: (value: ManualIntent | null) => void;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useRememberedDisclosure('search-intent', false);
  const [edit, setEdit] = useState(false);
  const ref = useRef<HTMLButtonElement>(null);
  const id = useId();
  const { intent } = props;
  const close = useCallback(() => {
    setOpen(false);
    setEdit(false);
  }, [setOpen]);

  if (!intent)
    return (
      <span className='text-xs text-ink-muted'>
        {t('startingPoint.intent.review')}
      </span>
    );
  if (intent.label === '—')
    return <span className='text-xs text-ink-muted'>—</span>;
  const kind =
    intent.primary && intent.confidence >= 60 ? intent.primary : 'review';
  const k = 'startingPoint.intent';

  const section = (key: Intent, kicker: string) => {
    const queries = intent.examples[key] ?? [];
    return (
      <section
        key={key}
        className='flex flex-col gap-1 border-t border-line pt-2'
      >
        <span className='text-xs text-ink-muted'>● {kicker}</span>
        <strong className='text-sm'>{t(`${k}.names.${key}`)}</strong>
        <p className='text-xs text-ink-muted'>
          {t(`${k}.descriptions.${key}`)}
        </p>
        <span className='text-xs font-medium'>{t(`${k}.examples`)}</span>
        {queries.length ? (
          <ul className='list-disc pl-4 text-xs'>
            {queries.map((q) => (
              <li key={q}>{q}</li>
            ))}
          </ul>
        ) : (
          <span className='text-xs text-ink-faint'>{t(`${k}.noQueries`)}</span>
        )}
      </section>
    );
  };

  const choose = (primary: Intent | null | undefined, secondary: Intent[]) => {
    if (!primary) return;
    props.onChoose({
      primary,
      secondary: secondary.filter((s) => s !== primary).slice(0, 2),
    });
  };
  const primary = intent.primary;
  const secondary = intent.secondary;
  const secondaryIntents = new Set(secondary);

  return (
    <div className='inline-block'>
      <button
        ref={ref}
        type='button'
        aria-haspopup='dialog'
        aria-expanded={open}
        aria-controls={id}
        aria-label={t(`${k}.badgeLabel`, {
          name: props.name,
          label: intent.label,
        })}
        onClick={() => {
          setOpen(!open);
          setEdit(false);
        }}
        className={`rounded-full border px-2 py-0.5 text-xs font-medium whitespace-nowrap ${tone[kind]}`}
      >
        {intent.label}
      </button>
      <Popover
        anchor={ref}
        open={open}
        onClose={close}
        id={id}
        role='dialog'
        aria-label={props.name}
        className='flex w-[min(390px,calc(100vw-16px))] flex-col gap-2'
      >
        <div className='flex items-start justify-between gap-2'>
          <strong className='text-sm'>{props.name}</strong>
          <button
            type='button'
            aria-label={t(`${k}.close`)}
            className='text-ink-muted hover:text-ink'
            onClick={close}
          >
            ×
          </button>
        </div>
        {edit ? (
          <div className='flex flex-col gap-2'>
            <label className='flex flex-col gap-1 text-xs'>
              <span className='font-medium'>{t(`${k}.primary`)}</span>
              <select
                value={primary ?? ''}
                onChange={(e) => choose(e.target.value as Intent, secondary)}
                className='rounded-md border border-line bg-surface px-2 py-1 text-sm'
              >
                {!primary && (
                  <option value='' disabled>
                    {t(`${k}.choosePrimary`)}
                  </option>
                )}
                {INTENTS.map((i) => (
                  <option key={i} value={i}>
                    {t(`${k}.names.${i}`)}
                  </option>
                ))}
              </select>
              <span className='text-ink-muted'>
                {primary
                  ? t(`${k}.descriptions.${primary}`)
                  : t(`${k}.primaryHint`)}
              </span>
            </label>
            <fieldset className='flex flex-col gap-1'>
              <legend className='text-xs font-medium'>
                {t(`${k}.secondary`)}
              </legend>
              <p className='text-xs text-ink-muted'>
                {t(`${k}.secondaryHint`)}
              </p>
              {INTENTS.filter((i) => i !== primary).map((i) => {
                const checked = secondaryIntents.has(i);
                return (
                  <label key={i} className='flex items-start gap-2 text-xs'>
                    <input
                      type='checkbox'
                      checked={checked}
                      disabled={!primary || (!checked && secondary.length >= 2)}
                      onChange={() =>
                        choose(
                          primary,
                          checked
                            ? secondary.filter((s) => s !== i)
                            : [...secondary, i],
                        )
                      }
                    />
                    <span className='flex flex-col'>
                      <strong>{t(`${k}.names.${i}`)}</strong>
                      <span className='text-ink-muted'>
                        {t(`${k}.descriptions.${i}`)}
                      </span>
                    </span>
                  </label>
                );
              })}
              <span className='text-xs text-ink-muted'>
                {t(`${k}.selected`, { count: Math.min(secondary.length, 2) })}
              </span>
            </fieldset>
            <p className='text-xs text-ink-muted'>{t(`${k}.savedOnChoice`)}</p>
          </div>
        ) : (
          <>
            {primary ? (
              section(primary, t(`${k}.primary`))
            ) : (
              <p className='text-xs text-ink-muted'>{t(`${k}.noPrimary`)}</p>
            )}
            {secondary.map((s) => section(s, t(`${k}.secondaryOne`)))}
            <div className='flex flex-col gap-1 border-t border-line pt-2'>
              <strong className='text-xs'>{t(`${k}.why`)}</strong>
              <p className='text-xs text-ink-muted'>{intent.rationale}</p>
            </div>
            <span className='text-xs'>
              {t(`${k}.confidence`, { value: intent.confidence_label })}
            </span>
            <div className='flex gap-2'>
              <button
                type='button'
                className='rounded-md border border-line px-2 py-1 text-xs hover:bg-canvas'
                onClick={() => setEdit(true)}
              >
                {t(`${k}.edit`)}
              </button>
              {intent.manual && (
                <button
                  type='button'
                  className='rounded-md border border-line px-2 py-1 text-xs hover:bg-canvas'
                  onClick={() => props.onChoose(null)}
                >
                  {t(`${k}.reset`)}
                </button>
              )}
            </div>
          </>
        )}
      </Popover>
    </div>
  );
}
