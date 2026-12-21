import { Disclosure as RememberedDetails } from '../../components/disclosure';
import type {
  ImplementationToolGroupView,
  PlanActivityView,
} from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { smallBtn } from './blog-parts';
import { ToolGroup } from './company-tools';
import { kp, type usePlanMutations } from './content-plan-query';

const field = 'rounded-lg border border-line bg-surface px-2 py-1 text-sm';

/**
 * A planned activity (legacy `g4CompanyPromotionCardHtml`): «Идея №N», its row and topic, «✓ topic → message»,
 * «Удалить активность», the status, «Дата планирования»; paid activities add the campaign note and «Связанный
 * органический материал». Below, «Открыть инструмент» docks the activity's tool group under it.
 */
export function PlanActivityCard({
  projectId,
  activity,
  creativeId,
  product,
  platforms,
  docked,
  group,
  mutations,
}: {
  projectId: string;
  activity: PlanActivityView;
  creativeId?: string | null;
  /** An activity of a product plan. */
  product: boolean;
  platforms: import('@guru/api-client').PlanRowView['platforms'];
  docked: boolean;
  group: ImplementationToolGroupView | undefined;
  mutations: ReturnType<typeof usePlanMutations>;
}) {
  const { t } = useTranslation();
  const r = `${kp}.rows.${activity.row}`;
  const topic = t(`${kp}.topics.${activity.topic}`);
  const paid = activity.kind === 'paid';
  const remove = () => {
    if (window.confirm(t(`${kp}.deleteConfirm`)))
      mutations.remove.mutate(activity.id);
  };
  return (
    <div
      hidden={!activity.visible}
      className='flex flex-col gap-2'
      data-plan-activity={activity.id}
    >
      <RememberedDetails
        preference={`activity:${activity.id}`}
        className='rounded-lg border border-line'
      >
        <summary className='flex cursor-pointer flex-wrap items-start gap-2 px-4 py-3'>
          <span className='flex min-w-0 flex-1 flex-col gap-0.5'>
            <strong>{t(`${kp}.ideaTitle`, { n: activity.number })}</strong>
            <span className='text-xs text-ink-muted'>
              {t(`${kp}.${product ? 'ideaMetaProduct' : 'ideaMeta'}`, {
                n: activity.number,
                label: t(`${r}.label`),
                topic,
              })}
            </span>
            <span className='text-xs'>
              ✓ <strong>{topic}</strong> → {activity.message}
            </span>
          </span>
          <button
            type='button'
            className={smallBtn}
            disabled={mutations.remove.isPending}
            onClick={(e) => {
              e.preventDefault();
              remove();
            }}
          >
            {t(`${kp}.deleteActivity`)}
          </button>
        </summary>
        <div className='flex flex-col gap-3 border-t border-line px-4 py-3'>
          <p>
            {t(`${r}.label`)} ·{' '}
            {activity.row === 'paid_reach'
              ? platforms
                  .map((platform) => t(`${kp}.platforms.${platform}`))
                  .join(' · ')
              : t(`${r}.platforms`)}{' '}
            ·{' '}
            <span>
              {t(`${kp}.status.${activity.planned ? 'planned' : 'draft'}`)}
            </span>
          </p>
          <label className='flex flex-col gap-1 self-start'>
            <span className='text-xs text-ink-muted'>{t(`${kp}.date`)}</span>
            <input
              key={activity.scheduled_date ?? ''}
              type='date'
              className={field}
              defaultValue={activity.scheduled_date ?? ''}
              onChange={(e) =>
                mutations.date.mutate({
                  activity: activity.id,
                  scheduled_date: e.target.value || null,
                })
              }
            />
          </label>
          {activity.creative_stale && (
            <p className='text-status-problem'>
              {t('implementation.message.creative.stale')}
            </p>
          )}
          {creativeId && activity.creative_id !== creativeId && (
            <button
              type='button'
              className={`${smallBtn} self-start`}
              disabled={mutations.bindCreative.isPending}
              onClick={() =>
                mutations.bindCreative.mutate({
                  activity: activity.id,
                  creative_id: creativeId,
                })
              }
            >
              {t('implementation.message.creative.bind')}
            </button>
          )}
          {paid && (
            <>
              <p className='text-ink-muted'>{t(`${kp}.paidNote`)}</p>
              <label className='flex flex-col gap-1 self-start'>
                <span className='text-xs text-ink-muted'>
                  {t(`${kp}.source`)}
                </span>
                <select className={field} value='' disabled>
                  <option value=''>{t(`${kp}.noSource`)}</option>
                </select>
              </label>
            </>
          )}
        </div>
      </RememberedDetails>
      {group && (
        <div className='flex flex-col gap-2'>
          <button
            type='button'
            className={`${smallBtn} self-start`}
            aria-expanded={docked}
            disabled={mutations.dock.isPending}
            onClick={() =>
              mutations.dock.mutate({
                group: group.group,
                activity: docked ? null : activity.id,
              })
            }
          >
            {t(`${kp}.openTool`)}
          </button>
          {docked && <ToolGroup projectId={projectId} group={group} open />}
        </div>
      )}
    </div>
  );
}
