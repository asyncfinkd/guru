import { OrderLimitPlan } from './order-limit-plan';
import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import { ApprovedCampaignLink } from '../evaluation/approved-comparison';
import type {
  ProductPaidTools,
  Schemas,
  SearchField,
  SearchGroupView,
  SearchLaunchGroup,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { smallBtn } from './blog-parts';
import { DirectAdLinks } from './direct-ad-links';
import type { DirectAdScope } from './direct-ad-links-model';
import { DirectGalleryPlacements } from './direct-product-gallery';
import { DirectStrategySummary } from './direct-strategy-summary';
import {
  type SearchMutations,
  type ToolsScope,
  ddmmyyyy,
  kt,
  num,
  rub,
} from './paid-tools-query';

const kl = `${kt}.launch`;
const kp = `${kt}.plan`;
const AD_NUMBERS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14];
const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';

/** One checklist item: a checkbox, the title, its lines and any extra content. */
function Item({
  number,
  checkKey,
  lines,
  checked,
  disabled,
  onCheck,
  after,
}: {
  after?: ReactNode;
  number: number;
  checkKey: string;
  lines: string[];
  checked: boolean;
  disabled?: boolean;
  onCheck: (key: string, checked: boolean) => void;
}) {
  const [title, ...rest] = lines;
  return (
    <li className='flex gap-2'>
      <input
        type='checkbox'
        aria-label={title}
        checked={checked}
        disabled={disabled}
        onChange={(e) => onCheck(checkKey, e.target.checked)}
        className='mt-0.5'
      />
      <div className='flex flex-col gap-0.5'>
        <span className='font-medium'>
          {number} {title}
        </span>
        {withListKeys(rest).map(({ item, key }) => (
          <span key={key} className='text-ink-muted'>
            {item}
          </span>
        ))}
        {after}
      </div>
    </li>
  );
}

function Copy({ value, label }: { value: string; label: string }) {
  const { t } = useTranslation();
  return (
    <span className='flex items-center gap-2'>
      <input readOnly value={value} aria-label={label} className={input} />
      <button
        type='button'
        className={smallBtn}
        onClick={() => void navigator.clipboard?.writeText(value)}
      >
        {t(`${kl}.copy`)}
      </button>
    </span>
  );
}

/** «2 Запуск»: the campaign, group and ad levels of the manual launch checklist. */
export function SearchLaunchStep({
  scope,
  data,
  mutations,
}: {
  scope: ToolsScope;
  data: ProductPaidTools;
  mutations: SearchMutations;
}) {
  const { t } = useTranslation();
  const s = data.search;
  const l = s.launch;
  const sum = s.summary;
  const checks = new Set(l.checks);
  const check = (key: string, checked: boolean) =>
    mutations.check.mutate({ key, checked });
  const campaign = t(`${kl}.campaignItems`, {
    returnObjects: true,
  }) as string[][];
  const groupItems = t(`${kl}.groupItems`, {
    returnObjects: true,
  }) as string[][];
  const adItems = t(`${kl}.adItems`, { returnObjects: true }) as string[][];
  const groups = new Map<string, SearchGroupView>(
    s.jtbd.flatMap((j) => j.groups.map((g) => [g.id, g] as const)),
  );
  const after: Record<number, ReactNode> = {
    1: (
      <span className='flex flex-col gap-1'>
        <span>{t(`${kl}.suggested`)}</span>
        <Copy value={l.campaign_name} label={campaign[0]?.[0] ?? ''} />
      </span>
    ),
    3: (
      <DirectGalleryPlacements
        scope={{ ...scope, placement: 'search' }}
        pageUrl={l.landing_url}
      />
    ),
    4: (
      <DirectStrategySummary
        scope={{ ...scope, placement: 'search' }}
        pageUrl={l.landing_url}
        recommended={
          <SearchStrategyRecommendation
            data={data}
            lines={campaign[3]?.slice(1) ?? []}
          />
        }
      />
    ),
    7: <UrlBlock data={data} mutations={mutations} />,
  };
  const dup =
    l.groups_total === 0
      ? t(`${kl}.dupNoGroups`)
      : l.groups_fixed === 0
        ? t(`${kl}.dupNoFixed`)
        : l.fixed_duplicates === 0
          ? t(`${kl}.dupNone`)
          : t(`${kl}.dupSome`);
  return (
    <div className='flex flex-col gap-4 text-xs'>
      <div className='flex flex-col gap-0.5'>
        <span>
          {t(`${kl}.budget`, {
            value:
              s.metrics.budget == null
                ? t(`${kl}.noData`)
                : rub(s.metrics.budget),
          })}
        </span>
        <span>
          {t(`${kl}.adsReady`, { ready: sum.ads_ready, total: sum.groups })}
        </span>
        <span>
          {t(`${kl}.calloutsReady`, {
            ready: sum.callouts_ready,
            total: sum.groups,
          })}
        </span>
      </div>
      <section className='flex flex-col gap-2'>
        <h6 className='text-sm font-semibold'>{t(`${kl}.campaignLevel`)}</h6>
        <ol className='flex flex-col gap-3'>
          {withListKeys(campaign).map(({ item: lines, key }, i) => (
            <Item
              key={key}
              number={i + 1}
              checkKey={`campaign:${i + 1}`}
              lines={i === 3 ? lines.slice(0, 1) : lines}
              checked={checks.has(`campaign:${i + 1}`)}
              onCheck={check}
              after={after[i + 1]}
            />
          ))}
        </ol>
      </section>
      <section className='flex flex-col gap-2'>
        <h6 className='text-sm font-semibold'>{t(`${kl}.groupLevel`)}</h6>
        <p>
          {t(`${kl}.groupCounts`, {
            total: l.groups_total,
            fixed: l.groups_fixed,
            editing: l.groups_editing,
          })}
        </p>
        <p>
          {t(`${kl}.duplicates`, { count: l.fixed_duplicates })}{' '}
          <small className='text-ink-muted'>{dup}</small>
        </p>
        {l.groups.length === 0 && (
          <p className='text-ink-muted'>{t(`${kl}.noGroups`)}</p>
        )}
        {l.groups.map((lg) => (
          <LaunchGroup
            key={lg.id}
            launch={lg}
            group={groups.get(lg.id)}
            groupItems={groupItems}
            adItems={adItems}
            checks={checks}
            onCheck={check}
            adScope={{ ...scope, placement: 'search', group: lg.id }}
            landing={l.final_url || l.landing_url}
          />
        ))}
      </section>
    </div>
  );
}

function SearchStrategyRecommendation({
  data,
  lines,
}: {
  data: ProductPaidTools;
  lines: string[];
}) {
  const { t } = useTranslation();
  const s = data.search;
  const l = s.launch;
  const base = s.metrics.scenarios.find((x) => x.scenario === 'base');
  const weekly = l.count.weekly_ready;
  const weeklyValue =
    base?.weekly == null ? t(`${kl}.noData`) : num(base.weekly, 1);
  const strategyLine = (line: string) => {
    if (line === '@weeklyBudget')
      return t(`${kl}.weeklyBudget`, {
        value:
          l.weekly_budget == null ? t(`${kl}.noData`) : rub(l.weekly_budget, 2),
      });
    if (line === '@targetCpa')
      return (
        <span className='flex flex-col gap-1'>
          {t(`${kl}.suggested`)}
          <input
            aria-label={t(`${kl}.suggested`)}
            readOnly
            className={input}
            value={
              l.target_cpa.target_cpa == null
                ? t(`${kl}.targetCpaMissing`)
                : rub(l.target_cpa.target_cpa, 2)
            }
          />
        </span>
      );
    return line;
  };
  return (
    <>
      {withListKeys(lines).map(({ item, key }) => (
        <div key={key} className='text-ink-muted'>
          {strategyLine(item)}
        </div>
      ))}
      <p className='rounded-lg bg-canvas px-2 py-1'>
        {t(`${kl}.weeklyLeads`, { value: weeklyValue })}{' '}
        <small className='text-ink-muted'>
          {base?.weekly == null
            ? t(`${kl}.noData`)
            : t(`${kl}.${weekly ? 'weeklyReached' : 'weeklyMissed'}`, {
                value: weeklyValue,
              })}
        </small>
      </p>
    </>
  );
}

function UrlBlock({
  data,
  mutations,
}: {
  data: ProductPaidTools;
  mutations: SearchMutations;
}) {
  const { t } = useTranslation();
  const l = data.search.launch;
  const [utm, setUtm] = useState(l.utm_template);
  return (
    <div className='flex flex-col gap-1 rounded-lg border border-line px-3 py-2'>
      <span className='text-ink-muted'>{t(`${kl}.landing`)}</span>
      <input
        readOnly
        value={l.landing_url}
        placeholder={t(`${kl}.landingEmpty`)}
        className={input}
      />
      <label className='flex flex-col gap-0.5'>
        <span className='text-ink-muted'>{t(`${kl}.utm`)}</span>
        <textarea
          rows={2}
          value={utm}
          placeholder={l.recommended_utm}
          className={input}
          onChange={(e) => setUtm(e.target.value)}
          onBlur={() => {
            if (utm !== l.utm_template)
              mutations.field.mutate({ field: 'utm_template', value: utm });
          }}
        />
      </label>
      <span className='text-ink-muted'>{t(`${kl}.finalUrl`)}</span>
      {l.utm_template.trim() === '' ? (
        <span className='flex flex-col gap-1'>
          <span>{t(`${kl}.utmEmpty`)}</span>
          <Copy value={l.recommended_utm} label={t(`${kl}.utm`)} />
        </span>
      ) : (
        <Copy value={l.final_url} label={t(`${kl}.finalUrl`)} />
      )}
    </div>
  );
}

function LaunchGroup({
  launch: lg,
  group: g,
  groupItems,
  adItems,
  checks,
  onCheck,
  adScope,
  landing,
}: {
  launch: SearchLaunchGroup;
  group: SearchGroupView | undefined;
  groupItems: string[][];
  adItems: string[][];
  checks: Set<string>;
  onCheck: (key: string, checked: boolean) => void;
  adScope: DirectAdScope;
  landing: string;
}) {
  const { t } = useTranslation();
  const notes = t(`${kl}.groupNotes`, { returnObjects: true }) as string[];
  const title = t(`${kl}.${lg.fixed ? 'groupTitle' : 'groupEditingTitle'}`, {
    number: lg.number,
    label: lg.label,
  });
  const adLinks = (
    <DirectAdLinks
      scope={adScope}
      context={JSON.stringify([landing, g?.ads])}
    />
  );
  if (!lg.fixed)
    return (
      <RememberedDetails
        preference={`search-launch-group:${lg.id}`}
        className='rounded-lg border border-line'
      >
        <summary className='cursor-pointer px-3 py-2 font-medium'>
          {title}
        </summary>
        <div className='flex flex-col gap-2 border-t border-line px-3 py-2'>
          <p className='text-ink-muted'>{t(`${kl}.editingNote`)}</p>
          {adLinks}
        </div>
      </RememberedDetails>
    );
  const ps = lg.phrase_state;
  const phraseLine =
    t(`${kl}.phraseState`, { overpay: ps.overpay, under: ps.under }) +
    (ps.zero > 0 ? t(`${kl}.phraseZero`, { count: ps.zero }) : '') +
    (ps.missing > 0 ? t(`${kl}.phraseMissing`, { count: ps.missing }) : '');
  const own = g?.phrases.filter((p) => p.slot === 'own') ?? [];
  const calloutState = lg.callouts_ready
    ? t(`${kl}.calloutsOk`)
    : lg.filled_callouts < 4
      ? t(`${kl}.calloutsFew`)
      : t(`${kl}.calloutsOver`);
  const extra = (n: number): ReactNode => {
    if (!g) return null;
    if (n === 5)
      return (
        <div className='flex flex-col gap-1'>
          <span>{phraseLine}</span>
          <span className='font-medium'>{t(`${kl}.phrases`)}</span>
          <span className='whitespace-pre-wrap'>
            {own.map((p) => p.text).join('\n')}
          </span>
          <span className='font-medium'>{t(`${kl}.minus`)}</span>
          <span className='whitespace-pre-wrap'>{g.minus}</span>
        </div>
      );
    if (n === 7)
      return (
        <div className='flex flex-col gap-1'>
          <span>
            {t(`${kl}.calloutLength`, { length: lg.callout_length })}{' '}
            <small>{calloutState}</small>
          </span>
          <span className='font-medium'>{t(`${kl}.ads`)}</span>
          {g.ads.map((a, i) => (
            <span key={i}>
              {a.title} {a.extra_title && `· ${a.extra_title}`} — {a.text}
            </span>
          ))}
          <span className='font-medium'>{t(`${kl}.callouts`)}</span>
          <span>{g.callouts.filter((c) => c.trim()).join(' · ')}</span>
          <span className='font-medium'>{t(`${kl}.sitelinks`)}</span>
          {g.sitelinks
            .filter((s) => s.title.trim() || s.url.trim())
            .map((s, i) => (
              <span key={i}>
                {s.title} — {s.description} — {s.url}
              </span>
            ))}
        </div>
      );
    return null;
  };
  return (
    <RememberedDetails
      preference={`search-launch-ads:${lg.id}`}
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {title}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-2'>
        <div className='text-ink-muted'>
          {notes.map((n) => (
            <p key={n}>{n}</p>
          ))}
        </div>
        <ol className='flex flex-col gap-3'>
          {groupItems.map((lines, i) => {
            const key = `group:${lg.id}:${i + 1}`;
            return (
              <li key={key} className='flex flex-col gap-1'>
                <ul>
                  <Item
                    number={i + 1}
                    checkKey={key}
                    lines={lines}
                    checked={checks.has(key)}
                    onCheck={onCheck}
                  />
                </ul>
                {extra(i + 1)}
              </li>
            );
          })}
        </ol>
        <h6 className='font-semibold'>{t(`${kl}.adLevel`)}</h6>
        <ol className='flex flex-col gap-3'>
          {adItems.map((lines, i) => {
            const n = AD_NUMBERS[i] ?? i + 1;
            const key = `group:${lg.id}:ad:${n}`;
            return (
              <Item
                key={key}
                number={n}
                checkKey={key}
                lines={lines}
                checked={checks.has(key)}
                onCheck={onCheck}
              />
            );
          })}
        </ol>
        <p className='text-ink-muted'>{t(`${kl}.adFinal`)}</p>
        {adLinks}
      </div>
    </RememberedDetails>
  );
}

const CONTEXT: [SearchField, string][] = [
  ['currency', 'currency'],
  ['conversion_definition', 'conversion'],
  ['attribution_model', 'attribution'],
  ['vat_mode', 'vat'],
  ['coverage', 'coverage'],
];

const planRows = (p: Schemas['SearchPlanProposal'], currency: string) => ({
  period: `${ddmmyyyy(p.period_start)} — ${ddmmyyyy(p.period_end)}`,
  impressions: num(p.impressions),
  clicks: num(p.clicks, 1),
  spend:
    p.spend == null
      ? '—'
      : [num(p.spend, 2), currency].filter(Boolean).join(' '),
  conversions: num(p.conversions, 2),
});

/** «3 Утверждённый план → Gate 4»: the proposal, what approval lacks and the plan context. */
export function SearchPlanStep({
  data,
  mutations,
  projectId,
}: {
  data: ProductPaidTools;
  mutations: SearchMutations;
  projectId?: string;
}) {
  const { t } = useTranslation();
  const plan = data.search.plan;
  const p = plan.proposal;
  const ctx = plan.context;
  const [start, setStart] = useState(plan.period.start ?? '');
  const [end, setEnd] = useState(plan.period.end ?? '');
  const dirty =
    start !== (plan.period.start ?? '') || end !== (plan.period.end ?? '');
  const invalidPeriod = !!start && !!end && start > end;
  const pending = Object.values(mutations).some(
    (mutation) => mutation.isPending,
  );
  const approved = plan.approved;
  const nowRows = planRows(p, ctx.currency);
  const approvedRows =
    approved &&
    planRows(approved.snapshot.forecast, approved.snapshot.context.currency);
  const reasons = [
    ...p.missing.map((reason) => t(`${kp}.missing.${reason}`)),
    ...plan.approval_missing.map((reason) =>
      t(`${kp}.approvalMissing.${reason}`),
    ),
  ];
  const save = (field: SearchField, value: string, current: string) => {
    if (value !== current) mutations.field.mutate({ field, value });
  };
  return (
    <div className='flex flex-col gap-3 text-xs'>
      <SearchPeriodFields
        start={start}
        pending={pending}
        setStart={setStart}
        end={end}
        setEnd={setEnd}
        dirty={dirty}
        invalidPeriod={invalidPeriod}
        mutations={mutations}
      />
      {invalidPeriod && (
        <p role='alert' className='text-status-problem'>
          {t(`${kp}.periodInvalid`)}
        </p>
      )}
      <table className='w-full'>
        <thead className='text-left uppercase text-ink-muted'>
          <tr>
            {(['metric', 'now', 'approved'] as const).map((c) => (
              <th key={c} className='font-normal'>
                {t(`${kp}.col.${c}`)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {(Object.keys(nowRows) as Array<keyof typeof nowRows>).map((k) => (
            <tr key={k} className='border-t border-line'>
              <td>{t(`${kp}.${k}`)}</td>
              <td>{nowRows[k]}</td>
              <td>{approvedRows?.[k] ?? '—'}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {reasons.length > 0 && (
        <p className='text-status-work'>
          {t(`${kp}.missingPrefix`)}
          {reasons.join(', ')}
        </p>
      )}
      <OrderLimitPlan
        source={plan.order_economics}
        approved={approved?.snapshot.order_economics}
        projectId={projectId}
        placement='yandex_search'
        start={plan.period.start}
        end={plan.period.end}
      />
      <SearchPlanContext ctx={ctx} pending={pending} save={save} plan={plan} />
      <PlanGoal goal={plan.goal} />
      <ApprovedSearchPlan
        approved={approved}
        pending={pending}
        dirty={dirty}
        plan={plan}
        mutations={mutations}
        projectId={projectId}
      />
    </div>
  );
}

function ApprovedSearchPlan({
  approved,
  pending,
  dirty,
  plan,
  mutations,
  projectId,
}: {
  approved: ProductPaidTools['search']['plan']['approved'];
  pending: boolean;
  dirty: boolean;
  plan: ProductPaidTools['search']['plan'];
  mutations: SearchMutations;
  projectId: string | undefined;
}) {
  const { t } = useTranslation();
  return (
    <>
      {approved && (
        <RememberedDetails
          preference='search-launch:ApprovedSearchPlan'
          className='rounded border border-line p-2'
        >
          <summary className='cursor-pointer'>
            {t(`${kp}.versionDate`, {
              date: new Date(approved.approved_at).toLocaleString('ru-RU'),
            })}
          </summary>
          <div className='mt-2 flex flex-col gap-2'>
            <p className='break-all'>{approved.snapshot.landing_url}</p>
            <PlanGoal goal={approved.snapshot.goal} />
            <dl className='grid gap-1 sm:grid-cols-2'>
              {CONTEXT.map(([field, label]) => (
                <div key={field}>
                  <dt className='text-ink-muted'>{t(`${kp}.${label}`)}</dt>
                  <dd>
                    {approved.snapshot.context[
                      field as keyof typeof approved.snapshot.context
                    ] || '—'}
                  </dd>
                </div>
              ))}
              <div>
                <dt className='text-ink-muted'>{t(`${kp}.timeZone`)}</dt>
                <dd>{approved.snapshot.context.time_zone}</dd>
              </div>
              <div>
                <dt className='text-ink-muted'>{t(`${kp}.fixedGroups`)}</dt>
                <dd>
                  {approved.snapshot.groups
                    .map(({ label }) => label)
                    .join(', ')}
                </dd>
              </div>
            </dl>
          </div>
        </RememberedDetails>
      )}
      <button
        type='button'
        className={`${smallBtn} self-start`}
        disabled={pending || dirty || !plan.revision || plan.up_to_date}
        onClick={() =>
          plan.revision &&
          mutations.approvePlan.mutate({
            revision: plan.revision,
            expected_latest: approved?.id ?? null,
          })
        }
      >
        {t(`${kp}.${plan.up_to_date ? 'currentApproved' : 'approve'}`)}
      </button>
      {approved && projectId && (
        <ApprovedCampaignLink
          projectId={projectId}
          productId={approved.snapshot.product_id}
          placement='yandex_search'
          versionId={approved.id}
        />
      )}
    </>
  );
}

function SearchPlanContext({
  ctx,
  pending,
  save,
  plan,
}: {
  ctx: ProductPaidTools['search']['plan']['context'];
  pending: boolean;
  save: (field: SearchField, value: string, current: string) => void;
  plan: ProductPaidTools['search']['plan'];
}) {
  const { t } = useTranslation();
  return (
    <div className='grid gap-2 sm:grid-cols-2'>
      {CONTEXT.map(([field, label]) => {
        const current = ctx[field as keyof typeof ctx] as string;
        return (
          <label key={field} className='flex flex-col gap-0.5'>
            <span className='text-ink-muted'>{t(`${kp}.${label}`)}</span>
            <input
              key={current}
              defaultValue={current}
              maxLength={field === 'currency' ? 3 : undefined}
              placeholder={field === 'currency' ? 'RUB' : undefined}
              className={input}
              disabled={pending}
              onBlur={(e) => save(field, e.target.value, current)}
            />
          </label>
        );
      })}
      <label className='flex flex-col gap-0.5'>
        <span className='text-ink-muted'>{t(`${kp}.timeZone`)}</span>
        <select
          className={input}
          value={ctx.time_zone}
          disabled={pending}
          onChange={(e) => save('time_zone', e.target.value, ctx.time_zone)}
        >
          {plan.time_zones.map((z) => (
            <option key={z} value={z}>
              {z}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}

function SearchPeriodFields({
  start,
  pending,
  setStart,
  end,
  setEnd,
  dirty,
  invalidPeriod,
  mutations,
}: {
  start: string;
  pending: boolean;
  setStart: import('react').Dispatch<import('react').SetStateAction<string>>;
  end: string;
  setEnd: import('react').Dispatch<import('react').SetStateAction<string>>;
  dirty: boolean;
  invalidPeriod: boolean;
  mutations: SearchMutations;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-end gap-2'>
      <label className='flex flex-col gap-0.5'>
        <span className='text-ink-muted'>{t(`${kp}.periodStart`)}</span>
        <input
          type='date'
          className={input}
          value={start}
          min='0001-01-01'
          max='9999-12-31'
          disabled={pending}
          onChange={(e) => setStart(e.target.value)}
        />
      </label>
      <label className='flex flex-col gap-0.5'>
        <span className='text-ink-muted'>{t(`${kp}.periodEnd`)}</span>
        <input
          type='date'
          className={input}
          value={end}
          min='0001-01-01'
          max='9999-12-31'
          disabled={pending}
          onChange={(e) => setEnd(e.target.value)}
        />
      </label>
      <button
        type='button'
        className={smallBtn}
        disabled={!dirty || invalidPeriod || pending}
        onClick={() =>
          mutations.planPeriod.mutate({
            start: start || null,
            end: end || null,
          })
        }
      >
        {t(`${kp}.savePeriod`)}
      </button>
    </div>
  );
}

function PlanGoal({ goal }: { goal?: Schemas['SearchPlanGoal'] | null }) {
  const { t } = useTranslation();
  if (!goal) return <p className='text-ink-muted'>{t(`${kp}.goalMissing`)}</p>;
  return (
    <div className='text-ink-muted'>
      <p>
        {t(`${kp}.goalSelected`, {
          name: goal.name,
          id: goal.id,
          counter: goal.counter_id,
        })}
      </p>
      <p>
        {t(
          `${kp}.${!goal.current_counter ? 'goalCounterMismatch' : goal.conversion_confirmed ? 'goalConfirmed' : 'goalPending'}`,
        )}
      </p>
    </div>
  );
}
