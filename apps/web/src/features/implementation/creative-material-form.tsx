import type { Schemas } from '@guru/api-client';
import { useState } from 'react';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/ui';
import { kp, type PlanScope } from './content-plan-query';

const field = 'rounded border border-line bg-surface px-2 py-1.5';
const k = 'implementation.message.creative';
const optionKey = (option: Schemas['MaterialOption']) =>
  `${option.row}:${option.platform}`;
function draftFrom(
  creative: Schemas['ApprovedCreative'],
  option: Schemas['MaterialOption'],
): Schemas['MaterialContent'] {
  const {
    headline,
    description,
    call_to_action,
    media_kind,
    media_url,
    landing_url,
  } = creative.content;
  const video =
    ['short_video', 'long_video', 'stories'].includes(option.row) ||
    option.platform === 'yandex_rsya';
  const opening = description.split(/[.!?\n]/)[0]?.trim() || headline;
  return {
    row: option.row,
    platform: option.platform,
    headline: Array.from(video ? opening : headline)
      .slice(0, 200)
      .join(''),
    description: video
      ? [headline, description].filter(Boolean).join(' · ')
      : description,
    call_to_action,
    media_kind,
    media_url,
    landing_url,
  };
}

export function MaterialForm({
  scope,
  creative,
  options,
  contextOptions,
  material,
  historical,
  pending,
  save,
}: {
  scope: PlanScope;
  creative: Schemas['ApprovedCreative'];
  options: Schemas['MaterialOption'][];
  contextOptions: Schemas['MaterialContextOptions'];
  material?: Schemas['MaterialView'];
  historical: Schemas['HistoricalMaterial'][];
  pending: boolean;
  save: (input: Schemas['MaterialInput']) => void;
}) {
  const { t } = useTranslation();
  const [id] = useState(() => material?.id ?? crypto.randomUUID());
  const [existing, setExisting] = useState<string>('');
  const [draft, setDraft] = useState(
    () =>
      material?.content ??
      draftFrom(creative, options[0] ?? { row: 'short_video', platform: '' }),
  );
  const [date, setDate] = useState(material?.date ?? '');
  const historicalEvent = historical.find((item) => item.id === existing);
  const visibleOptions = historicalEvent?.options ?? options;
  const option = visibleOptions.find(
    (item) => optionKey(item) === `${draft.row}:${draft.platform}`,
  );
  const set = <K extends keyof Schemas['MaterialContent']>(
    key: K,
    value: Schemas['MaterialContent'][K],
  ) => {
    setDraft((current) => ({ ...current, [key]: value }));
  };
  const chooseHistorical = (value: string) => {
    setExisting(value);
    const event = historical.find((item) => item.id === value);
    if (event) {
      const match =
        event.options.find(
          (item) => optionKey(item) === `${draft.row}:${draft.platform}`,
        ) ?? event.options[0];
      if (!match) return;
      setDate(event.date);
      setDraft({
        ...draftFrom(creative, match),
        headline: event.title,
        description: event.details || creative.content.description,
      });
    } else {
      const first = options[0];
      if (first) setDraft(draftFrom(creative, first));
      setDate('');
    }
  };
  return (
    <form
      className='flex flex-col gap-2 rounded-lg border border-line p-3'
      onSubmit={(event) => {
        event.preventDefault();
        save({
          id: historicalEvent?.id ?? id,
          creative_id: creative.id,
          revision: material?.revision ?? historicalEvent?.revision,
          bind_existing: !!historicalEvent,
          date,
          content: draft,
        });
      }}
    >
      {!material && historical.length > 0 && (
        <label className='flex flex-col gap-1'>
          {t(`${k}.historical`)}
          <select
            className={field}
            value={existing}
            onChange={(event) => chooseHistorical(event.target.value)}
          >
            <option value=''>{t(`${k}.newMaterial`)}</option>
            {historical.map((item) => (
              <option
                key={item.id}
                value={item.id}
                disabled={item.options.length === 0}
              >
                {item.date} · {item.title} · {item.format}
                {item.options.length === 0 &&
                  ` · ${t(`${k}.historicalUnknown`)}`}
              </option>
            ))}
          </select>
        </label>
      )}
      <label className='flex flex-col gap-1'>
        {t(`${k}.format`)}
        <select
          required
          className={field}
          value={`${draft.row}:${draft.platform}`}
          onChange={(event) => {
            const selected = visibleOptions.find(
              (item) => optionKey(item) === event.target.value,
            );
            if (selected) {
              const preserve =
                !!material ||
                !!historicalEvent ||
                JSON.stringify(draft) !==
                  JSON.stringify(option && draftFrom(creative, option));
              setDraft((current) =>
                preserve
                  ? {
                      ...current,
                      row: selected.row,
                      platform: selected.platform,
                    }
                  : draftFrom(creative, selected),
              );
            }
          }}
        >
          {!option && (
            <option value={`${draft.row}:${draft.platform}`} disabled>
              {draft.platform}
            </option>
          )}
          {visibleOptions.map((item) => (
            <option key={optionKey(item)} value={optionKey(item)}>
              {t(`${kp}.rows.${item.row}.label`)} ·{' '}
              {t(`${kp}.platforms.${item.platform}`, {
                defaultValue: t(`calendar.tools.${item.platform}`, {
                  defaultValue: item.platform,
                }),
              })}
            </option>
          ))}
        </select>
      </label>
      <MaterialStageFields draft={draft} set={set} options={contextOptions} />
      <MaterialTextFields draft={draft} set={set} />
      <label className='flex flex-col gap-1'>
        {t(`${kp}.date`)}
        <input
          type='date'
          required
          className={field}
          value={date}
          disabled={!!historicalEvent}
          onChange={(event) => setDate(event.target.value)}
        />
      </label>
      {option && <MaterialInstructions scope={scope} option={option} />}
      <Button
        type='submit'
        disabled={pending || !option || material?.status === 'cancelled'}
        className='self-start'
      >
        {t(`${k}.${historicalEvent ? 'bind' : 'saveMaterial'}`)}
      </Button>
    </form>
  );
}

const audiences = [
  'new_audience',
  'viewed_without_order',
  'existing_customer',
  'mixed',
] as const;
const objectives = ['learn', 'compare', 'order', 'repeat_or_feedback'] as const;
const stages = ['discover', 'consider', 'return'] as const;

function MaterialStageFields({
  draft,
  set,
  options,
}: {
  draft: Schemas['MaterialContent'];
  set: <K extends keyof Schemas['MaterialContent']>(
    key: K,
    value: Schemas['MaterialContent'][K],
  ) => void;
  options: Schemas['MaterialContextOptions'];
}) {
  const { t } = useTranslation();
  const context = draft.context ?? {};
  const updateContext = <K extends keyof Schemas['MaterialContext']>(
    key: K,
    value: Schemas['MaterialContext'][K],
  ) => set('context', { ...context, [key]: value });
  const recommendation =
    options.goal &&
    options.segments.some((row) => row.id === context.segment_id) &&
    (!options.requires_job ||
      options.jobs.some((row) => row.id === context.jtbd_id))
      ? options.suggestions.find(
          (row) =>
            row.audience === context.audience &&
            row.objective === context.objective,
        )?.stage
      : undefined;
  const title = (stage: Schemas['MessageStage']) =>
    t(`implementation.message.stages.${stage}.title`);
  return (
    <div className='flex flex-col gap-2 rounded border border-line p-2'>
      <p className='text-xs text-ink-muted'>
        {options.goal
          ? t(`${k}.scopeGoal`, {
              metric: t(`startingPoint.goal.metrics.${options.goal.metric}`),
              target: options.goal.target,
            })
          : t(`${k}.missingScopeGoal`)}
      </p>
      <div className='grid gap-2 sm:grid-cols-2'>
        <ContextSourceSelect
          label={t(`${k}.segment`)}
          items={options.segments}
          value={context.segment_id}
          change={(value) => updateContext('segment_id', value)}
        />
        {options.requires_job && (
          <ContextSourceSelect
            label={t(`${k}.jtbd`)}
            items={options.jobs}
            value={context.jtbd_id}
            change={(value) => updateContext('jtbd_id', value)}
          />
        )}
        <label className='flex flex-col gap-1'>
          {t(`${k}.audience`)}
          <select
            className={field}
            value={context.audience ?? ''}
            onChange={(event) =>
              updateContext(
                'audience',
                (event.target.value || null) as
                  Schemas['MaterialAudience'] | null,
              )
            }
          >
            <option value=''>{t(`${k}.unknownContext`)}</option>
            {audiences.map((value) => (
              <option key={value} value={value}>
                {t(`${k}.audiences.${value}`)}
              </option>
            ))}
          </select>
        </label>
        <label className='flex flex-col gap-1'>
          {t(`${k}.objective`)}
          <select
            className={field}
            value={context.objective ?? ''}
            onChange={(event) =>
              updateContext(
                'objective',
                (event.target.value || null) as
                  Schemas['MaterialObjective'] | null,
              )
            }
          >
            <option value=''>{t(`${k}.unknownContext`)}</option>
            {objectives.map((value) => (
              <option key={value} value={value}>
                {t(`${k}.objectives.${value}`)}
              </option>
            ))}
          </select>
        </label>
      </div>
      <p className='text-xs text-ink-muted'>
        {recommendation
          ? t(`${k}.recommendation`, {
              stage: title(recommendation),
              reason: t(`${k}.stageReasons.${recommendation}`),
            })
          : t(`${k}.missingRecommendation`)}
      </p>
      <label className='flex flex-col gap-1'>
        {t(`${k}.stage`)}
        <select
          className={field}
          value={draft.stage ?? ''}
          onChange={(event) =>
            set(
              'stage',
              (event.target.value || null) as Schemas['MessageStage'] | null,
            )
          }
        >
          <option value=''>
            {recommendation
              ? t(`${k}.automaticStage`, { stage: title(recommendation) })
              : t(`${k}.unknownContext`)}
          </option>
          {stages.map((stage) => (
            <option key={stage} value={stage}>
              {title(stage)}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}

function ContextSourceSelect({
  label,
  items,
  value,
  change,
}: {
  label: string;
  items: Schemas['LifecycleChoice'][];
  value?: string | null;
  change: (value: string | null) => void;
}) {
  const { t } = useTranslation();
  return (
    <label className='flex flex-col gap-1'>
      {label}
      <select
        className={field}
        value={value ?? ''}
        onChange={(event) => change(event.target.value || null)}
      >
        <option value=''>{t(`${k}.unknownContext`)}</option>
        {value && !items.some((row) => row.id === value) && (
          <option value={value} disabled>
            {t(`${k}.unavailableContext`)}
          </option>
        )}
        {items.map((row) => (
          <option key={row.id} value={row.id}>
            {row.name}
          </option>
        ))}
      </select>
    </label>
  );
}

function MaterialTextFields({
  draft,
  set,
}: {
  draft: Schemas['MaterialContent'];
  set: <K extends keyof Schemas['MaterialContent']>(
    key: K,
    value: Schemas['MaterialContent'][K],
  ) => void;
}) {
  const { t } = useTranslation();
  return (
    <>
      <label className='flex flex-col gap-1'>
        {t(`${k}.headline`)}
        <input
          required
          maxLength={200}
          className={field}
          value={draft.headline}
          onChange={(event) => set('headline', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.description`)}
        <textarea
          required
          rows={3}
          className={field}
          value={draft.description}
          onChange={(event) => set('description', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.cta`)}
        <input
          required
          maxLength={240}
          className={field}
          value={draft.call_to_action}
          onChange={(event) => set('call_to_action', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.mediaKind`)}
        <select
          className={field}
          value={draft.media_kind}
          onChange={(event) =>
            set(
              'media_kind',
              event.target.value as Schemas['CreativeMediaKind'],
            )
          }
        >
          <option value='photo'>{t(`${k}.photo`)}</option>
          <option value='video'>{t(`${k}.video`)}</option>
        </select>
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.media`)}
        <input
          required
          type='url'
          className={field}
          value={draft.media_url}
          onChange={(event) => set('media_url', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.landing`)}
        <input
          required
          type='url'
          className={field}
          value={draft.landing_url}
          onChange={(event) => set('landing_url', event.target.value)}
        />
      </label>
    </>
  );
}

const platformSources: Record<string, [string, string]> = {
  yandex_search: [
    'direct',
    'https://yandex.ru/support/direct/ru/unified-performance-campaign/about',
  ],
  yandex_rsya: [
    'directVideo',
    'https://yandex.ru/support/direct/ru/efficiency/video',
  ],
  vk_ads: ['vkAds', 'https://ads.vk.com/help'],
  vk_clips: ['vkClips', 'https://vk.com/clips'],
  vk: ['vkPost', 'https://vk.com/faq'],
  vk_video: ['vkVideo', 'https://vk.com/faq'],
  rutube_shorts: ['rutube', 'https://rutube.ru/info/shorts/'],
  rutube: ['rutube', 'https://rutube.ru/info/upload/'],
  instagram_reels: [
    'reels',
    'https://srt.facebook.com/help/instagram/2720958398006062',
  ],
  instagram: ['instagram', 'https://help.instagram.com/'],
  tiktok: [
    'tiktok',
    'https://support.tiktok.com/ru/using-tiktok/creating-videos/editing-posting-and-deleting',
  ],
  youtube_shorts: [
    'youtube',
    'https://support.google.com/youtube/answer/12779649',
  ],
  youtube: ['youtube', 'https://support.google.com/youtube/answer/57407'],
  telegram: ['telegram', 'https://telegram.org/faq/'],
  dzen: ['dzen', 'https://dzen.ru/help/'],
  max: ['max', 'https://business.max.ru/static/docs/MAX_b2b_toolkit.pdf'],
  tilda_blog: ['tilda', 'https://help-ru.tilda.cc/feeds'],
};

const configuredChannelInstructions: Record<string, string> = {
  pr: 'pr',
  abandoned_cart: 'cart',
  email: 'email',
  loyalty: 'loyalty',
};

function MaterialInstructions({
  scope,
  option,
}: {
  scope: PlanScope;
  option: Schemas['MaterialOption'];
}) {
  const { t } = useTranslation();
  const source = platformSources[option.platform];
  const configured = configuredChannelInstructions[option.platform];
  return (
    <details className='text-xs rounded border border-line p-2'>
      <summary className='cursor-pointer'>{t(`${k}.instructions`)}</summary>
      <p>{t(`${k}.what`, { format: t(`${kp}.rows.${option.row}.label`) })}</p>
      <p>
        {source
          ? t(`${k}.paths.${source[0]}`)
          : configured
            ? t(`${k}.paths.${configured}`)
            : t(`${k}.where`, {
                platform: t(`${kp}.platforms.${option.platform}`, {
                  defaultValue: option.platform,
                }),
              })}
      </p>
      <p>{t(`${k}.check`)}</p>
      {configured && (
        <Link
          className='underline'
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId: scope.projectId, gateSlug: 'starting-point' }}
          hash='gate0-block-marketing-system'
        >
          {t(`${k}.channelSource`)}
        </Link>
      )}
      {source && (
        <a
          className='underline'
          href={source[1]}
          target='_blank'
          rel='noreferrer'
        >
          {t(`${k}.source`)}
        </a>
      )}
    </details>
  );
}
