import type {
  EvalHistoryItem,
  EvalObservationView,
  EvaluationDataView,
} from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { Disclosure } from '../../components/disclosure';
import { fmt, fmtDate, fmtDateTime } from './import-api';

const k = 'evaluation.directGoal';

export function SearchDirectGoals({
  data,
  campaign,
}: {
  data?: EvaluationDataView;
  campaign: string;
}) {
  const { t } = useTranslation();
  const search = data?.tools?.find((item) => item.tool === 'yandex_search');
  const facts = (search?.observations ?? []).filter(
    (item) => item.direct_api && (!campaign || item.campaign_id === campaign),
  );
  const history = (data?.history ?? []).filter(
    (item) =>
      item.tool === 'yandex_search' &&
      item.direct_goals?.some(
        (entry) => !campaign || entry.selection.registry_campaign === campaign,
      ),
  );
  return (
    <>
      {facts.map((item) => (
        <DirectGoalFacts
          key={`${item.campaign_id}:${item.period_start}:${item.period_end}:${item.conversion_definition}`}
          observation={item}
          showCampaign
        />
      ))}
      {history.length > 0 && (
        <Disclosure
          preference='evaluation-search:direct-goals'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-3 py-2 text-sm font-medium'>
            {t(`${k}.historyTitle`)}
          </summary>
          <div className='flex flex-col gap-2 border-t border-line p-3'>
            {history.slice(0, 12).map((item) => (
              <DirectGoalHistory
                key={item.id}
                item={item}
                campaign={campaign}
              />
            ))}
          </div>
        </Disclosure>
      )}
    </>
  );
}

export function DirectGoalFacts({
  observation,
  showCampaign = false,
}: {
  observation: EvalObservationView;
  showCampaign?: boolean;
}) {
  const { t } = useTranslation();
  const goal = observation.selected_goal;
  return (
    <section className='flex flex-col gap-1 rounded-md border border-line p-2 text-xs'>
      {showCampaign && (
        <h5 className='font-medium'>
          {observation.campaign} · {fmtDate(observation.period_start)} —{' '}
          {fmtDate(observation.period_end)}
        </h5>
      )}
      <p className='font-medium'>{t(`${k}.title`)}</p>
      {goal ? (
        <p>
          {t(`${k}.source`, {
            counter: goal.result.selection.counter_id,
            goal: goal.result.selection.goal_id,
            model: goal.result.attribution,
          })}
        </p>
      ) : (
        <p>{t(`${k}.noSelection`)}</p>
      )}
      <dl className='grid grid-cols-2 gap-2 sm:grid-cols-3'>
        <div>
          <dt>{t(`${k}.all`)}</dt>
          <dd className='font-medium tabular-nums'>
            {fmt(observation.metrics.conversions)}
          </dd>
        </div>
        <div>
          <dt>{t(`${k}.conversions`)}</dt>
          <dd className='font-medium tabular-nums'>
            {fmt(goal?.result.conversions)}
          </dd>
        </div>
        <div>
          <dt>{t(`${k}.cpa`)}</dt>
          <dd className='font-medium tabular-nums'>
            {fmt(goal?.cpa)}
            {goal?.cpa != null && ` ${observation.currency}`}
          </dd>
        </div>
      </dl>
    </section>
  );
}

export function DirectGoalHistory({
  item,
  campaign,
}: {
  item: EvalHistoryItem;
  campaign?: string;
}) {
  const { t } = useTranslation();
  const goals = (item.direct_goals ?? []).filter(
    (entry) => !campaign || entry.selection.registry_campaign === campaign,
  );
  if (goals.length === 0) return null;
  return (
    <ul className='flex flex-col gap-1 text-xs text-ink-muted'>
      {goals.map((entry) => (
        <li key={entry.selection.campaign}>
          {t(`${k}.history`, {
            date: fmtDateTime(item.created_at),
            start: fmtDate(item.period_start),
            end: fmtDate(item.period_end),
            campaign: entry.selection.campaign,
            goal: entry.selection.goal_id,
            model: entry.attribution,
            conversions: fmt(entry.conversions),
          })}
        </li>
      ))}
    </ul>
  );
}
