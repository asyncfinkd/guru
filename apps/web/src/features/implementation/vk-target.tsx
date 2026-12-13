import type { VkAdsTarget, VkAdsTargetField } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { AUDIENCE_ANCHOR } from '../analytics/target-audience';
import { StatusPill } from '../starting-point/status-pill';
import { type ToolsScope, kt } from './paid-tools-query';
import { type VkMutations, vk } from './vk-query';
import { vkInput } from './vk-stage';

const k = `${vk}.target`;
/** The Мастер кампаний card shares these labels. */
const mk = `${kt}.master`;
const DECISIONS = ['prepare', 'hold', 'launched'] as const;
const LAUNCH_STATUSES = ['draft', 'ready', 'launched', 'paused'] as const;

/**
 * «Таргет · VK Реклама · Продукт/Услуга» (docs/domain/02-gates-3-5.md «Таргет · VK Реклама · Продукт/Услуга» ·
 * «Карточка кампании»): the campaign card of the Gate 0 channel «VK Ads · Таргет» with its audience panel.
 */
export function VkTargetCard({
  scope,
  c,
  m,
}: {
  scope: ToolsScope;
  c: VkAdsTarget;
  m: VkMutations;
}) {
  const { t } = useTranslation();
  const save = (field: VkAdsTargetField, value: string) =>
    m.targetField.mutate({ field, value });
  const label = c.label === 'status' ? undefined : t(`${mk}.label.${c.label}`);
  const field = (
    f: VkAdsTargetField,
    value: string,
    title: string,
    placeholder: string | undefined,
    area = false,
  ) => (
    <label className='flex flex-col gap-1'>
      <span className='text-xs text-ink-muted'>{title}</span>
      {area ? (
        <textarea
          key={value}
          rows={1}
          className={vkInput}
          defaultValue={value}
          placeholder={placeholder}
          onBlur={(e) => e.target.value !== value && save(f, e.target.value)}
        />
      ) : (
        <input
          key={value}
          className={vkInput}
          defaultValue={value}
          placeholder={placeholder}
          onBlur={(e) => e.target.value !== value && save(f, e.target.value)}
        />
      )}
    </label>
  );
  const cell = (key: 'who' | 'need' | 'jtbd' | 'value') => (
    <div key={key} className='contents'>
      <dt className='text-ink-muted'>{t(`${mk}.summary.${key}`)}</dt>
      <dd>
        {c.summary?.[key] ||
          t(`${k}.summaryEmpty.${key === 'jtbd' ? 'jtbd' : 'segment'}`)}
      </dd>
    </div>
  );
  return (
    <RememberedDetails
      id='g4-product-vk-target'
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer items-center justify-between gap-3 px-3 py-2'>
        <span className='flex flex-col'>
          <span className='font-medium'>{t(`${kt}.cards.vkTarget.title`)}</span>
          <span className='text-xs text-ink-muted'>
            {t(`${kt}.cards.vkTarget.subtitle`)}
          </span>
        </span>
        <StatusPill status={c.status} label={label} />
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3 text-sm'>
        <span className='text-xs font-medium uppercase tracking-wide text-ink-muted'>
          {t(`${k}.role`)}
        </span>
        <div className='grid gap-2 sm:grid-cols-2'>
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>
              {t(`${mk}.decision`)}
            </span>
            <select
              className={vkInput}
              value={c.decision ?? ''}
              onChange={(e) => save('decision', e.target.value)}
            >
              <option value=''>{t(`${k}.unset`)}</option>
              {DECISIONS.map((d) => (
                <option key={d} value={d}>
                  {t(`${mk}.decisions.${d}`)}
                </option>
              ))}
            </select>
          </label>
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>
              {t(`${mk}.launchStatus`)}
            </span>
            <select
              className={vkInput}
              value={c.launch_status ?? ''}
              onChange={(e) => save('launch_status', e.target.value)}
            >
              <option value=''>{t(`${k}.unset`)}</option>
              {LAUNCH_STATUSES.map((s) => (
                <option key={s} value={s}>
                  {t(`${mk}.launchStatuses.${s}`)}
                </option>
              ))}
            </select>
          </label>
          {field(
            'campaign_name',
            c.campaign_name,
            t(`${mk}.name`),
            c.default_name || undefined,
          )}
          {field(
            'objective',
            c.objective,
            t(`${mk}.objective`),
            c.default_objective ?? t(`${k}.objectiveDefault`),
            true,
          )}
          <div className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>{t(`${mk}.landing`)}</span>
            <span className='flex flex-wrap gap-2'>
              <span>{c.landing_url || t(`${mk}.landingNone`)}</span>
              <span className='text-xs text-ink-faint'>
                {t(`${k}.landingSource`)}
              </span>
            </span>
          </div>
          {field(
            'budget',
            c.budget,
            t(`${mk}.budget`),
            t(`${k}.budgetPlaceholder`),
          )}
          {field('utm', c.utm, t(`${mk}.utm`), t(`${mk}.utmPlaceholder`))}
          {field(
            'creative',
            c.creative,
            t(`${k}.creative`),
            t(`${k}.creativePlaceholder`),
            true,
          )}
          {field(
            'notes',
            c.notes,
            t(`${k}.notes`),
            t(`${k}.notesPlaceholder`),
            true,
          )}
        </div>
        <section className='flex flex-col gap-2 rounded-lg border border-line px-3 py-2'>
          <div className='flex flex-col'>
            <strong className='font-medium'>{t(`${mk}.audienceTitle`)}</strong>
            <small className='text-xs text-ink-muted'>
              {t(`${kt}.search.audienceLead`)}
            </small>
          </div>
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>{t(`${mk}.segment`)}</span>
            <select
              className={vkInput}
              value={c.segment_id ?? ''}
              onChange={(e) => m.targetSegment.mutate(e.target.value || null)}
            >
              <option value=''>{t(`${k}.unset_segment`)}</option>
              {c.segments.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name || t(`${kt}.search.segmentUnnamed`)}
                </option>
              ))}
            </select>
          </label>
          {c.segment_id ? (
            <>
              <label className='flex flex-col gap-1'>
                <span className='text-xs text-ink-muted'>
                  {t(`${mk}.jtbd`)}
                </span>
                <select
                  className={vkInput}
                  value={c.jtbd_key}
                  onChange={(e) => save('jtbd', e.target.value)}
                >
                  <option value=''>{t(`${k}.unset_segment`)}</option>
                  {c.jtbd_options.map((j) => (
                    <option key={j.key} value={j.key}>
                      {j.text}
                    </option>
                  ))}
                </select>
              </label>
              <dl className='grid gap-1 text-xs sm:grid-cols-[10rem_1fr]'>
                {(['who', 'need', 'jtbd', 'value'] as const).map(cell)}
              </dl>
            </>
          ) : (
            <Link
              to='/projects/$projectId/gates/$gateSlug'
              params={{ projectId: scope.projectId, gateSlug: 'analytics' }}
              hash={AUDIENCE_ANCHOR}
              className='text-xs text-accent underline'
            >
              {t(`${kt}.search.segmentEmpty`)}
            </Link>
          )}
          <RememberedDetails
            preference='vk-target:VkTargetCard:2'
            className='rounded-lg border border-line'
          >
            <summary className='cursor-pointer px-3 py-2 text-xs font-medium'>
              {t(`${kt}.search.targetingTitle`)}
            </summary>
            <div className='grid gap-2 border-t border-line px-3 py-2 sm:grid-cols-2'>
              {c.targeting.map((f) => (
                <label key={f.field} className='flex flex-col gap-1'>
                  <span className='text-xs text-ink-muted'>
                    {t(`${kt}.search.targeting.${f.field}.label`)}
                  </span>
                  <textarea
                    key={f.value}
                    rows={1}
                    defaultValue={f.value}
                    placeholder={t(
                      `${kt}.search.targeting.${f.field}.placeholder`,
                    )}
                    className={vkInput}
                    onBlur={(e) =>
                      e.target.value !== f.value &&
                      save(f.field, e.target.value)
                    }
                  />
                </label>
              ))}
            </div>
          </RememberedDetails>
        </section>
        <p className='text-xs italic text-ink-muted'>{t(`${mk}.note`)}</p>
      </div>
    </RememberedDetails>
  );
}
