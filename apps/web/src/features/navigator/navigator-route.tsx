import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import type { GateSlug, Navigator, Product } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { gatesQuery } from '../../lib/api';
import { navTarget } from './navigator-anchors';
import { type NavigatorState, routeKey } from './navigator-store';
import { btn, field, ghostBtn, linkBtn } from './ui';
import { useOpenTarget } from './use-open-target';
import { viewedIndex, listLabel } from './navigator-route-model';

const k = 'navigator.route';
const SOURCE_GATES: GateSlug[] = [
  'starting-point',
  'analytics',
  'traffic-readiness',
  'implementation',
];

function resolveGoalRoute(
  data: Navigator | undefined,
  active: NonNullable<NavigatorState['active']>,
) {
  const direction = data?.directions.find((d) =>
    d.goals.some((g) => g.key === active.goal),
  );
  const goal = direction?.goals.find((g) => g.key === active.goal);
  const route = goal
    ? active.level === 'company'
      ? goal.company
      : goal.product
    : null;
  return { direction, goal, route };
}

/** An active catalog route («Направление · Цель · Уровень · позиция»). */
export function GoalRoute({
  projectId,
  state,
  data,
  products,
  set,
}: {
  projectId: string;
  state: NavigatorState;
  data: Navigator | undefined;
  products: Product[];
  set: (change: (s: NavigatorState) => NavigatorState) => void;
}) {
  const { t } = useTranslation();
  const gates = useQuery(gatesQuery);
  const open = useOpenTarget(projectId);
  const [sourceGate, setSourceGate] = useState<GateSlug | ''>('');
  const active = state.active;
  if (!active) return null;
  const { direction, goal, route } = resolveGoalRoute(data, active);
  const product = products.find((p) => p.id === active.productId);
  const change = () => set((s) => ({ ...s, view: 'form' }));
  if (!data || !goal) return <p className='text-xs text-ink-muted'>…</p>;
  if (!route)
    return (
      <div className='flex flex-col gap-2 text-xs'>
        <p className='text-ink-muted'>{t(`${k}.productMissing`)}</p>
        <button type='button' className={linkBtn} onClick={change}>
          {t(`${k}.change`)}
        </button>
      </div>
    );

  const key = routeKey(active);
  const index = viewedIndex(route, state.viewed[key]);
  const step = route.steps[index];
  if (!step) return null;
  const view = (i: number) =>
    set((s) => ({ ...s, viewed: { ...s.viewed, [key]: i } }));
  const gateNo = (g: GateSlug | null | undefined) =>
    g
      ? t(`${k}.gate`, {
          n: gates.data?.find((x) => x.slug === g)?.display_number ?? '',
        })
      : t(`${k}.gateAny`);
  const target =
    step.gate && step.open
      ? navTarget(step.gate, step.open, active.level, active.productId)
      : null;
  const percent = route.percent;
  const nextDisabled =
    index >= route.steps.length - 1 ||
    (route.current != null && index >= route.current);

  return (
    <div className='flex flex-col gap-2.5 text-xs'>
      <div className='flex flex-col gap-0.5'>
        <span className='text-ink-faint'>{direction?.title}</span>
        <strong className='text-sm'>{goal.title}</strong>
        <span className='text-ink-muted'>
          {t(`${k}.level`, { level: t(`navigator.levels.${active.level}`) })}
          {active.level === 'product' &&
            ` · ${product ? product.name : t(`${k}.productMissing`)}`}
        </span>
      </div>
      {route.complete ? (
        <div className='flex flex-col gap-1.5 rounded-md border border-status-ready px-2 py-1.5'>
          <strong role='status'>{t(`${k}.complete`)}</strong>
          <button type='button' className={linkBtn} onClick={change}>
            {t(`${k}.chooseNext`)}
          </button>
        </div>
      ) : null}
      <CurrentRouteStep
        index={index}
        route={route}
        step={step}
        gateNo={gateNo}
        target={target}
        open={open}
        sourceGate={sourceGate}
        setSourceGate={setSourceGate}
        gates={gates}
      />
      <div className='flex flex-col gap-1'>
        <span className='text-ink-muted'>
          {t(`${k}.progress`, { done: route.done, total: route.total })}
        </span>
        <div
          className='h-1 overflow-hidden rounded-full bg-line'
          role='progressbar'
          aria-valuenow={percent}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-label={t(`${k}.progressLabel`, {
            done: route.done,
            total: route.total,
          })}
        >
          <span
            className='block h-full bg-brand'
            style={{ width: `${percent}%` }}
          />
        </div>
      </div>
      <RouteControls
        index={index}
        view={view}
        nextDisabled={nextDisabled}
        route={route}
      />
      <RememberedDetails
        preference='route-steps'
        className='rounded-md border border-line bg-surface px-2 py-1.5'
      >
        <summary className='cursor-pointer font-medium'>
          {t(`${k}.steps`)}
        </summary>
        <ol className='mt-1.5 flex flex-col gap-1'>
          {withListKeys(route.steps).map(({ item: s, key }, i) => {
            const reachable = route.current == null || i <= route.current;
            const label = t(`${k}.list.${listLabel(s, i, route.current)}`);
            return (
              <li key={key}>
                <button
                  type='button'
                  className='w-full rounded px-1 py-0.5 text-left hover:bg-canvas disabled:cursor-not-allowed disabled:text-ink-faint aria-[current=step]:font-semibold'
                  disabled={!reachable}
                  aria-current={i === index ? 'step' : undefined}
                  onClick={() => view(i)}
                >
                  {label} · {gateNo(s.gate)} · {s.title}
                </button>
              </li>
            );
          })}
        </ol>
      </RememberedDetails>
      {route.gaps.length > 0 && (
        <RememberedDetails
          preference='route-gaps'
          className='rounded-md border border-line bg-surface px-2 py-1.5'
        >
          <summary className='cursor-pointer font-medium'>
            {t(`${k}.gaps`)}
          </summary>
          <ul className='mt-1.5 flex list-disc flex-col gap-1 pl-4 text-ink-muted'>
            {route.gaps.map((g) => (
              <li key={g}>{g}</li>
            ))}
          </ul>
        </RememberedDetails>
      )}
      <RememberedDetails
        preference='route-calculation'
        className='rounded-md border border-line bg-surface px-2 py-1.5'
      >
        <summary className='cursor-pointer font-medium'>
          {t(`${k}.howCounted`)}
        </summary>
        <p className='mt-1.5 text-ink-muted'>{t(`${k}.howCountedText`)}</p>
      </RememberedDetails>
      <button type='button' className={btn} onClick={change}>
        {t(`${k}.change`)}
      </button>
    </div>
  );
}

function RouteControls({
  index,
  view,
  nextDisabled,
  route,
}: {
  index: number;
  view: (i: number) => void;
  nextDisabled: boolean;
  route: import('@guru/api-client').NavigatorRoute;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex gap-1.5'>
      <button
        type='button'
        className={ghostBtn}
        disabled={index === 0}
        onClick={() => view(index - 1)}
      >
        {t(`${k}.prev`)}
      </button>
      <button
        type='button'
        className={ghostBtn}
        disabled={nextDisabled}
        title={
          nextDisabled && index < route.steps.length - 1
            ? t(`${k}.blocked`)
            : undefined
        }
        onClick={() => view(index + 1)}
      >
        {t(`${k}.next`)}
      </button>
      <button
        type='button'
        className={ghostBtn}
        onClick={() => view(route.current ?? 0)}
      >
        {t(`${k}.current`)}
      </button>
    </div>
  );
}

function CurrentRouteStep({
  index,
  route,
  step,
  gateNo,
  target,
  open,
  sourceGate,
  setSourceGate,
  gates,
}: {
  index: number;
  route: import('@guru/api-client').NavigatorRoute;
  step: import('@guru/api-client').NavigatorRouteStep;
  gateNo: (g: GateSlug | null | undefined) => string;
  target: ReturnType<typeof navTarget>;
  open: ReturnType<typeof useOpenTarget>;
  sourceGate: GateSlug | '';
  setSourceGate: (gate: GateSlug | '') => void;
  gates: { data: import('@guru/api-client').GateDefinition[] | undefined };
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-col gap-1'>
      <div className='flex items-center justify-between gap-2 text-ink-muted'>
        <span>
          {t(`${k}.step`, { n: index + 1, total: route.steps.length })}
        </span>
        <span className='font-medium'>
          {t(`${k}.list.${listLabel(step, index, route.current)}`)}
        </span>
      </div>
      <span className='text-ink-faint'>
        {gateNo(step.gate)}
        {step.status && ` · ${t(`navigator.status.${step.status}`)}`}
        {step.external && ` · ${t(`${k}.external`)}`}
      </span>
      {target ? (
        <button
          type='button'
          className={`${linkBtn} text-sm font-semibold`}
          onClick={() => void open(target)}
        >
          {step.title} →
        </button>
      ) : (
        <strong className='text-sm'>{step.title}</strong>
      )}
      <span className='text-ink-muted'>
        {t(`${k}.block`)}: {step.block}
      </span>
      {step.check && (
        <span className='text-ink-muted'>
          {t(`${k}.check`)}: {step.check}
        </span>
      )}
      {step.external && (
        <span className='text-ink-faint'>{t(`${k}.externalHint`)}</span>
      )}
      {step.state === 'unavailable' && (
        <p className='rounded-md border border-status-problem px-2 py-1'>
          <strong>{t(`${k}.unavailable`)}.</strong> {step.reason}
        </p>
      )}
      {step.state === 'no_source' && step.gate && (
        <p className='text-ink-faint'>
          {t(`${k}.noSource`)}
          {!target && ` ${t(`${k}.noTarget`)}`}
        </p>
      )}
      {!step.gate && (
        <div className='flex flex-col gap-1'>
          <label className='flex flex-col gap-1'>
            <span className='font-medium text-ink-muted'>
              {t(`${k}.sourceGate`)}
            </span>
            <select
              className={field}
              value={sourceGate}
              onChange={(e) => setSourceGate(e.target.value as GateSlug | '')}
            >
              <option value=''>{t(`${k}.sourceGateChoose`)}</option>
              {SOURCE_GATES.map((g) => {
                const def = gates.data?.find((x) => x.slug === g);
                return (
                  <option key={g} value={g}>
                    {def ? `${def.display_number}. ${def.title}` : g}
                  </option>
                );
              })}
            </select>
          </label>
          <span className='text-ink-faint'>{t(`${k}.sourceGateHint`)}</span>
          <button
            type='button'
            className={ghostBtn}
            disabled={!sourceGate}
            onClick={() =>
              sourceGate &&
              void open({ page: { gate: sourceGate }, selector: 'main h1' })
            }
          >
            {t(`${k}.openGate`)}
          </button>
        </div>
      )}
    </div>
  );
}
