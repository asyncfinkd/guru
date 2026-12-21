import type {
  ImplementationToolGroupView,
  PlanDirectionView,
  PlanDockView,
  PlanRow,
  PlanRowView,
  PlanTopic,
} from '@guru/api-client';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { smallBtn } from './blog-parts';
import { PlanActivityCard } from './content-plan-activity';
import { kp, type usePlanMutations } from './content-plan-query';
import { reveal } from './content-plan-reveal';

export const pressed = `${smallBtn} aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand`;
const cell = 'border-t border-line px-2 py-2 align-top';

type Mutations = ReturnType<typeof usePlanMutations>;

/**
 * One direction of the plan («Знакомство», «Выбор», «Удержание»): the table of formats and activities, then
 * «Сформированные идеи» with the planned activities and «Перейти к этапу ↗» while no final message is chosen.
 */
export function PlanDirection({
  projectId,
  anchor,
  product,
  direction,
  creativeId,
  docks,
  groups,
  mutations,
}: {
  projectId: string;
  /** The plan's DOM id prefix (the message stages are `<anchor>-message-<stage>`). */
  anchor: string;
  /** A product plan («№N · Продукт/Услуга · …»). */
  product: boolean;
  direction: PlanDirectionView;
  creativeId?: string | null;
  docks: PlanDockView[];
  groups: ImplementationToolGroupView[];
  mutations: Mutations;
}) {
  const { t } = useTranslation();
  // The topic picked per row is a view choice (legacy keeps it in memory, not in the workspace).
  const [picked, setPicked] = useState<Partial<Record<PlanRow, PlanTopic>>>({});
  const title = t(`${kp}.directions.${direction.direction}`);
  const anyCard = direction.activities.some((a) => a.visible);
  const plan = async (row: PlanRowView, topic: PlanTopic) => {
    const existing = row.topics.find((x) => x.topic === topic)?.activity;
    if (existing) return void reveal(existing);
    const created = await mutations.add.mutateAsync({ row: row.row, topic });
    requestAnimationFrame(() => reveal(created.id));
  };
  return (
    <section
      hidden={!direction.visible}
      className='flex flex-col gap-3'
      data-plan-direction={direction.direction}
    >
      <h4 className='font-semibold'>{title}</h4>
      <div className='overflow-x-auto'>
        <table className='w-full min-w-[60rem] text-left text-xs'>
          <thead>
            <tr className='text-ink-muted uppercase'>
              {(
                [
                  'task',
                  'format',
                  'topics',
                  'message',
                  'action',
                  'volume',
                  'ideas',
                  'platforms',
                ] as const
              ).map((c) => (
                <th key={c} className='px-2 py-2 font-medium'>
                  {t(`${kp}.columns.${c}`)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {direction.rows.map((row) => (
              <PlanTableRow
                key={row.row}
                row={row}
                message={direction.message}
                topic={picked[row.row]}
                onTopic={(topic) =>
                  setPicked((p) => ({
                    ...p,
                    [row.row]: p[row.row] === topic ? undefined : topic,
                  }))
                }
                onPlan={(topic) => void plan(row, topic)}
                busy={mutations.add.isPending}
                canCreate={!!creativeId}
                materialAnchor={`${anchor}-materials`}
              />
            ))}
          </tbody>
        </table>
      </div>
      <div
        className='flex flex-col gap-2'
        role='group'
        aria-label={t(`${kp}.ideasGroup`, { direction: title })}
      >
        <h5 className='font-medium'>{t(`${kp}.ideas`)}</h5>
        {direction.activities.map((a) => (
          <PlanActivityCard
            key={a.id}
            projectId={projectId}
            activity={a}
            creativeId={creativeId}
            product={product}
            platforms={
              direction.rows.find((row) => row.row === a.row)?.platforms ?? []
            }
            docked={docks.some((d) => d.activity === a.id)}
            group={groups.find((g) => g.group === a.tool)}
            mutations={mutations}
          />
        ))}
        {!anyCard && <p className='text-ink-muted'>{t(`${kp}.noIdeas`)}</p>}
      </div>
      {!direction.message && (
        <a
          href={`#${anchor}-message-${direction.direction}`}
          aria-label={t(`${kp}.stageLinkLabel`, { direction: title })}
          className='self-start text-brand underline'
        >
          {t(`${kp}.stageLink`)}
        </a>
      )}
    </section>
  );
}

function PlanTableRow({
  row,
  message,
  topic,
  onTopic,
  onPlan,
  busy,
  canCreate,
  materialAnchor,
}: {
  row: PlanRowView;
  message: string | null | undefined;
  topic: PlanTopic | undefined;
  onTopic: (topic: PlanTopic) => void;
  onPlan: (topic: PlanTopic) => void;
  busy: boolean;
  canCreate: boolean;
  materialAnchor: string;
}) {
  const { t } = useTranslation();
  const r = `${kp}.rows.${row.row}`;
  const format = !row.kind;
  const volume = (line: PlanRowView['volume']) =>
    t(`${kp}.volume.${line.text}`, { n: line.n });
  return (
    <tr hidden={!row.visible} data-plan-row={row.row}>
      <td className={cell}>{t(`${r}.task`)}</td>
      <td className={cell}>
        <span className='flex flex-col gap-0.5'>
          <span>{t(`${r}.label`)}</span>
          <small
            className={row.base ? 'font-medium text-brand' : 'text-ink-muted'}
          >
            {t(`${kp}.level.${row.base ? 'base' : 'extra'}`)}
          </small>
          {row.kind && (
            <small className='text-ink-muted'>
              {t(`${kp}.kinds.${row.kind}`)}
            </small>
          )}
        </span>
      </td>
      <td className={cell}>
        <span className='flex flex-wrap gap-1'>
          {row.topics.map((x) => (
            <button
              key={x.topic}
              type='button'
              className={pressed}
              aria-pressed={topic === x.topic}
              onClick={() => onTopic(x.topic)}
            >
              {t(`${kp}.topics.${x.topic}`)}
              {x.activity && <span aria-label={t(`${kp}.topicUsed`)}> ✓</span>}
            </button>
          ))}
        </span>
      </td>
      <td className={cell}>
        <span className={message ? '' : 'text-ink-muted'}>
          {message || t(`${kp}.noMessage`)}
        </span>
      </td>
      <td className={cell}>
        <PlanRowAction
          row={row}
          message={message}
          topic={topic}
          onPlan={onPlan}
          busy={busy}
          canCreate={canCreate}
          materialAnchor={materialAnchor}
        />
      </td>
      <td className={cell}>
        <span className='flex flex-col'>
          <b>{volume(row.volume)}</b>
          <small className='text-ink-muted'>{volume(row.note)}</small>
        </span>
      </td>
      <td className={cell}>{row.count}</td>
      <td className={cell}>
        {format || row.row === 'paid_reach'
          ? row.platforms.map((p) => t(`${kp}.platforms.${p}`)).join(' · ') ||
            '—'
          : t(`${r}.platforms`)}
      </td>
    </tr>
  );
}

function PlanRowAction({
  row,
  message,
  topic,
  onPlan,
  busy,
  canCreate,
  materialAnchor,
}: {
  row: PlanRowView;
  message?: string | null;
  topic?: PlanTopic;
  onPlan: (topic: PlanTopic) => void;
  busy: boolean;
  canCreate: boolean;
  materialAnchor: string;
}) {
  const { t } = useTranslation();
  const existing = row.topics.find((item) => item.topic === topic)?.activity;
  if (!row.kind)
    return (
      <button
        type='button'
        className={smallBtn}
        disabled={!canCreate}
        onClick={() =>
          document
            .getElementById(materialAnchor)
            ?.scrollIntoView({ block: 'center' })
        }
      >
        {t(`${kp}.makeIdea`)}
      </button>
    );
  return (
    <span className='flex flex-col items-start gap-1'>
      <button
        type='button'
        className={smallBtn}
        disabled={!topic || (!existing && (!canCreate || !message)) || busy}
        onClick={() => topic && onPlan(topic)}
      >
        {t(`${kp}.${existing ? 'openActivity' : 'planAction'}`)}
      </button>
      {row.kind === 'paid' && (
        <small className='text-ink-muted'>{t(`${kp}.paidDraft`)}</small>
      )}
    </span>
  );
}
