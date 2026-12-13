import type {
  VkAdsCreativeField,
  VkAdsCreativeView,
  VkAdsOption,
  VkAdsStatus,
  VkAdsWorkspace,
} from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { type VkMutations, vk } from './vk-query';
import { vkInput } from './vk-stage';
import { optionLabel } from './vk-stage-model';

const k = `${vk}.creatives`;
const STATUSES: VkAdsStatus[] = [
  'not_started',
  'in_progress',
  'ready',
  'needs_attention',
  'problem',
  'not_required',
  'on_moderation',
  'rejected',
  'launched',
];

/**
 * A creative card of «Карточки рекламных креативов» (docs/domain/02-gates-3-5.md «Таргет · VK Реклама ·
 * Продукт/Услуга» · «Карточка креатива»): goal, format, angle, Gate 0 offer and CTA, visual, text, heading, address,
 * budget, spend, result and status.
 */
export function VkCreative({
  card,
  ws,
  m,
  open,
}: {
  card: VkAdsCreativeView;
  ws: VkAdsWorkspace;
  m: VkMutations;
  open: boolean;
}) {
  const { t } = useTranslation();
  const save = (field: VkAdsCreativeField, value: string) =>
    m.editCreative.mutate({ id: card.id, field, value });
  const text = (
    field: VkAdsCreativeField,
    own: string,
    opts: {
      fallback?: string;
      origin?: string | null;
      area?: boolean;
      number?: boolean;
    } = {},
  ) => {
    const value = own || opts.fallback || '';
    const common = {
      className: vkInput,
      defaultValue: value,
      onBlur: (e: { target: { value: string } }) =>
        e.target.value !== value && save(field, e.target.value),
    };
    return (
      <label className='flex flex-col gap-1'>
        <span className='text-xs text-ink-muted'>
          {t(`${k}.fields.${field}`)}
        </span>
        {opts.area ? (
          <textarea key={value} rows={2} {...common} />
        ) : (
          <input
            key={value}
            type={opts.number ? 'number' : 'text'}
            min={opts.number ? 0 : undefined}
            step='any'
            {...common}
          />
        )}
        {!own && opts.fallback && opts.origin && (
          <small className='text-xs text-ink-faint'>
            ↳ {t(`${vk}.origins.${opts.origin}`)}
          </small>
        )}
      </label>
    );
  };
  const source = (
    field: VkAdsCreativeField,
    own: string,
    selected: string,
    missing: boolean,
    list: VkAdsOption[],
  ) => (
    <label className='flex flex-col gap-1'>
      <span className='text-xs text-ink-muted'>
        {t(`${k}.fields.${field}`)}
      </span>
      <select
        className={vkInput}
        value={selected}
        onChange={(e) => save(field, e.target.value)}
      >
        <option value=''>{t(`${vk}.empty.source`)}</option>
        {missing && <option value={selected}>{t(`${k}.missing`)}</option>}
        {list.map((o) => (
          <option key={o.id} value={o.id}>
            {optionLabel(t, o)}
          </option>
        ))}
      </select>
      {!own && selected && !missing && (
        <small className='text-xs text-ink-faint'>
          ↳ {t(`${vk}.origins.source_product`)}
        </small>
      )}
    </label>
  );
  return (
    <details className='rounded-lg border border-line' open={open || undefined}>
      <summary className='flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2'>
        <strong className='font-medium'>
          {card.headline || card.text || t(`${k}.new`)}
        </strong>
        <span className='text-xs text-ink-muted'>
          {card.format ? t(`${vk}.formats.${card.format}`) : t(`${k}.noFormat`)}
        </span>
        <em className='ml-auto text-xs not-italic text-ink-muted'>
          {t(`${vk}.status.${card.status}`)}
        </em>
        <span aria-hidden>⌄</span>
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        <div className='grid gap-2 sm:grid-cols-2'>
          {text('campaign_goal', card.campaign_goal, {
            fallback: card.goal_fallback,
            origin: card.goal_origin,
          })}
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>
              {t(`${k}.fields.format`)}
            </span>
            <select
              className={vkInput}
              value={card.format}
              onChange={(e) => save('format', e.target.value)}
            >
              <option value=''>{t(`${vk}.empty.format`)}</option>
              {ws.formats.map((r) => (
                <option key={r.format} value={r.format}>
                  {t(`${vk}.formats.${r.format}`)}
                </option>
              ))}
            </select>
          </label>
          {text('creative_angle', card.creative_angle)}
          {source(
            'offer_ref',
            card.offer_ref,
            card.offer_selected,
            card.offer_missing,
            ws.offers,
          )}
          {source(
            'cta_ref',
            card.cta_ref,
            card.cta_selected,
            card.cta_missing,
            ws.cta,
          )}
          {text('asset', card.asset)}
          {text('text', card.text, { area: true })}
          {text('headline', card.headline)}
          {text('destination', card.destination, {
            fallback: card.destination_fallback,
            origin: card.destination_origin,
          })}
          {text('budget', card.budget, { number: true })}
          {text('spend', card.spend, { number: true })}
          {text('result', card.result)}
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>
              {t(`${k}.fields.status`)}
            </span>
            <select
              className={vkInput}
              value={card.status}
              onChange={(e) => save('status', e.target.value)}
            >
              {STATUSES.map((s) => (
                <option key={s} value={s}>
                  {t(`${vk}.status.${s}`)}
                </option>
              ))}
            </select>
          </label>
        </div>
        <p className='text-xs text-ink-muted'>{t(`${k}.hint`)}</p>
        <button
          type='button'
          className='self-start rounded-lg border border-line px-3 py-1 text-status-problem'
          onClick={() =>
            window.confirm(t(`${k}.removeConfirm`)) &&
            m.removeCreative.mutate(card.id)
          }
        >
          {t(`${k}.remove`)}
        </button>
      </div>
    </details>
  );
}
