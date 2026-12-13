import { Disclosure as RememberedDetails } from '../../components/disclosure';
import type { ReactNode } from 'react';
import type {
  VkAdsCreativeView,
  VkAdsFieldView,
  VkAdsOverride,
  VkAdsStageView,
  VkAdsWorkspace,
} from '@guru/api-client';
import type { TFunction } from 'i18next';
import { useTranslation } from 'react-i18next';

import { type VkMutations, vk } from './vk-query';
import { optionLabel } from './vk-stage-model';

export const vkInput =
  'w-full rounded-lg border border-line bg-surface px-2 py-1';
const OVERRIDES: VkAdsOverride[] = [
  'auto',
  'needs_attention',
  'problem',
  'not_required',
];

/** A creative card in a select: its heading, text, format or «Креатив». */
const creativeLabel = (t: TFunction, c: VkAdsCreativeView) =>
  c.headline ||
  c.text ||
  (c.format ? t(`${vk}.formats.${c.format}`) : t(`${vk}.creatives.fallback`));

/**
 * One stage of «VK Реклама» (docs/domain/02-gates-3-5.md «Таргет · VK Реклама · Продукт/Услуга» · «Этапы»): its
 * number, status, fields, hints, «Статус этапа» and, for «Запуск», the two launch buttons.
 */
export function VkStage({
  stage,
  ws,
  m,
}: {
  stage: VkAdsStageView;
  ws: VkAdsWorkspace;
  m: VkMutations;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='vk-stage:VkStage'
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer items-center gap-3 px-3 py-2'>
        <span className='flex size-6 items-center justify-center rounded-full border border-line text-xs'>
          {stage.number}
        </span>
        <strong className='font-medium'>
          {t(`${vk}.stages.${stage.stage}`)}
        </strong>
        <span className='ml-auto text-xs text-ink-muted'>
          {t(`${vk}.status.${stage.status}`)}
        </span>
        <span aria-hidden>⌄</span>
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        {stage.stage === 'placements' && (
          <p className='text-xs text-ink-muted'>{t(`${vk}.placementsHint`)}</p>
        )}
        <div className='grid gap-2 sm:grid-cols-2'>
          {stage.fields.map((f) => (
            <VkField key={f.field} f={f} ws={ws} m={m} />
          ))}
        </div>
        {stage.stage === 'analytics' && (
          <p className='text-xs text-ink-muted'>
            {t(`${vk}.metrics`, {
              ctr: ws.ctr == null ? '—' : `${ws.ctr.toFixed(2)}%`,
              cpl: ws.cpl == null ? '—' : `${ws.cpl.toFixed(2)} ₽`,
            })}
          </p>
        )}
        {stage.stage === 'review' && (
          <p className='text-xs text-ink-muted'>{t(`${vk}.moderationHint`)}</p>
        )}
        {stage.stage_override && (
          <label className='flex max-w-xs flex-col gap-1'>
            <span className='text-xs text-ink-muted'>
              {t(`${vk}.override.label`)}
            </span>
            <select
              className={vkInput}
              value={stage.stage_override}
              onChange={(e) =>
                m.stageStatus.mutate({
                  stage: stage.stage,
                  value: e.target.value as VkAdsOverride,
                })
              }
            >
              {OVERRIDES.map((o) => (
                <option key={o} value={o}>
                  {t(`${vk}.override.${o}`)}
                </option>
              ))}
            </select>
          </label>
        )}
        {stage.stage === 'launch' && (
          <>
            <div className='flex flex-wrap gap-2'>
              <button
                type='button'
                className='rounded-lg border border-line px-3 py-1 disabled:opacity-50'
                disabled={!ws.can_ready}
                onClick={() => m.launch.mutate(false)}
              >
                {t(`${vk}.launch.ready`)}
              </button>
              <button
                type='button'
                className='rounded-lg border border-line px-3 py-1 disabled:opacity-50'
                disabled={!ws.can_launch}
                onClick={() => m.launch.mutate(true)}
              >
                {t(`${vk}.launch.launched`)}
              </button>
            </div>
            <p className='text-xs text-ink-muted'>{t(`${vk}.launch.hint`)}</p>
            {!ws.can_ready && (
              <p className='text-xs text-ink-muted'>
                {t(`${vk}.launch.notReady`)}
              </p>
            )}
          </>
        )}
      </div>
    </RememberedDetails>
  );
}

function vkSelectControl(
  f: VkAdsFieldView,
  ws: VkAdsWorkspace,
  t: ReturnType<typeof useTranslation>['t'],
  select: (options: [string, string][], empty: string) => ReactNode,
) {
  switch (f.kind) {
    case 'source':
      return select(
        [
          ...(f.missing
            ? ([[f.value, t(`${vk}.missing`)]] as [string, string][])
            : []),
          ...f.options.map((o): [string, string] => [o.id, optionLabel(t, o)]),
        ],
        t(`${vk}.empty.source`),
      );
    case 'creative':
      return select(
        ws.creatives.map((c): [string, string] => [c.id, creativeLabel(t, c)]),
        t(`${vk}.empty.creative`),
      );
    case 'format':
      return select(
        ws.formats.map((r): [string, string] => [
          r.format,
          t(`${vk}.formats.${r.format}`),
        ]),
        t(`${vk}.empty.format`),
      );
    case 'select':
      return select(
        f.choices.map((c): [string, string] => [
          c,
          t(`${vk}.choices.${f.field}.${c}`),
        ]),
        t(`${vk}.empty.select`),
      );
    case 'launch':
      return select(
        (['ready', 'launched', 'paused'] as const).map(
          (c): [string, string] => [c, t(`${vk}.choices.launch_status.${c}`)],
        ),
        t(`${vk}.empty.launch`),
      );
    default:
      return null;
  }
}

/** A stage field: its label («*» when required), control and «↳ …» note. */
function VkField({
  f,
  ws,
  m,
}: {
  f: VkAdsFieldView;
  ws: VkAdsWorkspace;
  m: VkMutations;
}) {
  const { t } = useTranslation();
  const save = (value: string) => m.field.mutate({ field: f.field, value });
  const label = (
    <span className='text-xs text-ink-muted'>
      {t(`${vk}.fields.${f.field}`)}
      {f.required && <em className='not-italic text-status-problem'> *</em>}
    </span>
  );
  const cls = `${vkInput}${f.invalid ? ' border-status-problem' : ''}`;
  const select = (options: [string, string][], empty: string) => (
    <select
      aria-label={t(`${vk}.fields.${f.field}`)}
      className={cls}
      value={f.value}
      aria-invalid={f.invalid}
      onChange={(e) => save(e.target.value)}
    >
      <option value=''>{empty}</option>
      {options.map(([value, text]) => (
        <option key={value} value={value}>
          {text}
        </option>
      ))}
    </select>
  );
  const selection = vkSelectControl(f, ws, t, select);
  let control;
  switch (f.kind) {
    case 'checkbox':
      control = (
        <input
          aria-label={t(`${vk}.fields.${f.field}`)}
          type='checkbox'
          className='size-4'
          checked={f.value === 'true'}
          onChange={(e) => save(e.target.checked ? 'true' : '')}
        />
      );
      break;
    case 'textarea':
      control = (
        <textarea
          aria-label={t(`${vk}.fields.${f.field}`)}
          key={f.value}
          rows={2}
          className={cls}
          defaultValue={f.value}
          onBlur={(e) => e.target.value !== f.value && save(e.target.value)}
        />
      );
      break;
    default:
      control = selection ?? (
        <input
          aria-label={t(`${vk}.fields.${f.field}`)}
          key={f.value}
          type={f.kind === 'url' ? 'url' : f.kind}
          min={f.kind === 'number' ? 0 : undefined}
          step={f.kind === 'number' ? 'any' : undefined}
          className={cls}
          aria-invalid={f.invalid}
          defaultValue={f.value}
          onBlur={(e) => e.target.value !== f.value && save(e.target.value)}
        />
      );
  }
  return (
    <label
      className={`flex gap-1 ${f.kind === 'checkbox' ? 'flex-row-reverse items-center justify-end' : 'flex-col'}`}
    >
      {label}
      {control}
      {f.origin && (
        <small className='text-xs text-ink-faint'>
          ↳ {t(`${vk}.origins.${f.origin}`)}
        </small>
      )}
    </label>
  );
}
