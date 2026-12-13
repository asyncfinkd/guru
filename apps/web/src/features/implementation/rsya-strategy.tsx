import type {
  BlockStatus,
  ProductPaidTools,
  RsyaBudgetStatus,
  RsyaField,
  RsyaSearchMissing,
  RsyaVolumeMessage,
  RsyaVolumeTone,
} from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import type { TFunction } from 'i18next';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { StatusPill } from '../starting-point/status-pill';
import { RSYA_GOAL_STEP_HASH } from '../traffic/rsya-goal-step';
import { smallBtn } from './blog-parts';
import { num, rub } from './paid-tools-query';
import { type RsyaMutations, rk } from './rsya-query';

const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';

/** A text value of the campaign saved on blur. */
export function FieldInput({
  field,
  value,
  mutations,
  placeholder,
  type = 'text',
}: {
  field: RsyaField;
  value: string;
  mutations: RsyaMutations;
  placeholder?: string;
  type?: 'text' | 'date';
}) {
  return (
    <input
      key={value}
      type={type}
      className={input}
      defaultValue={value}
      placeholder={placeholder}
      onBlur={(e) =>
        e.target.value !== value &&
        mutations.field.mutate({ field, value: e.target.value })
      }
    />
  );
}

const BUDGET_PILL: Record<RsyaBudgetStatus, BlockStatus> = {
  missing: 'not_started',
  below_minimum: 'problem',
  enough: 'ready',
};

const VOLUME_PILL: Record<RsyaVolumeTone, BlockStatus> = {
  unconfirmed: 'not_started',
  low: 'problem',
  medium: 'in_progress',
  high: 'ready',
};

const missingText = (t: TFunction, m: RsyaSearchMissing) =>
  t(`${rk}.panel.missing.${m.kind}`, { ...m });

const volumeText = (t: TFunction, m: RsyaVolumeMessage) =>
  t(`${rk}.volume.message.${m.kind}`, { ...m });

/** «5. Стратегия»: «Что вставить в Директ», «Как посчитано», the volume check and the checks before launch. */
export function RsyaStrategy({
  data,
  mutations,
  projectId,
}: {
  data: ProductPaidTools;
  mutations: RsyaMutations;
  projectId?: string;
}) {
  const { t } = useTranslation();
  const k = `${rk}.panel`;
  const l = data.rsya.launch;
  const p = l.panel;
  const v = l.volume_check;
  const start = l.launch_date || l.suggested_start;
  const day = start
    ? new Date(`${start}T00:00:00`).toLocaleDateString('ru-RU', {
        weekday: 'long',
      })
    : '—';
  return (
    <div className='flex flex-col gap-3'>
      <div className='flex flex-col gap-1 rounded-lg border border-line px-3 py-2'>
        <div className='flex flex-wrap items-center gap-2'>
          <span className='font-medium'>{t(`${k}.title`)}</span>
          <span className='ml-auto'>
            <StatusPill
              status={BUDGET_PILL[p.budget_status]}
              label={t(`${k}.budgetStatus.${p.budget_status}`)}
            />
          </span>
        </div>
        <span>
          {t(`${k}.strategyType`)}: {t(`${k}.strategyTypeValue`)}
        </span>
        <span>
          {t(`${k}.strategy`)}: {t(`${k}.strategies.${p.strategy}`)}
        </span>
        <span>
          {t(`${k}.payment`)}: {t(`${k}.paymentValue`)}
        </span>
        <span>
          {t(`${k}.budget`)}: {t(`${k}.budgetValue`, { value: rub(p.budget) })}
        </span>
        <span>
          {t(`${k}.limit`)}: {t(`${k}.limitValue`, { value: rub(p.price, 2) })}
        </span>
        <span>
          {t(`${k}.counters`)}:{' '}
          {l.counter
            ? `${l.domain || '—'} · ${l.counter}`
            : t(`${k}.counterNone`)}
        </span>
        <span>
          {t(`${k}.goals`)}:{' '}
          {l.goal ? (
            [data.rsya.plan.source.goal?.name, l.goal]
              .filter(Boolean)
              .join(' · ')
          ) : (
            <>
              {t(
                `${k}.${l.goal_counter_mismatch ? 'goalCounterMismatch' : 'goalNone'}`,
              )}{' '}
              {projectId && (
                <Link
                  to='/projects/$projectId/gates/$gateSlug'
                  params={{ projectId, gateSlug: 'traffic-readiness' }}
                  hash={RSYA_GOAL_STEP_HASH}
                  hashScrollIntoView={false}
                  className='underline'
                >
                  {t(`${k}.goalStep`)}
                </Link>
              )}
            </>
          )}
        </span>
      </div>
      <RememberedDetails
        preference='rsya-strategy:RsyaStrategy'
        className='rounded-lg border border-line'
      >
        <summary className='cursor-pointer px-3 py-2 font-medium'>
          {t(`${k}.how`)}
        </summary>
        <div className='flex flex-col gap-1 border-t border-line px-3 py-2'>
          <span>{t(`${k}.searchBudget`, { value: rub(p.search_budget) })}</span>
          <span>
            {t(`${k}.monthlyLeads`, { value: num(p.monthly_base_leads, 1) })}
          </span>
          <span>{t(`${k}.expected`, { value: rub(p.expected, 2) })}</span>
          <span>{t(`${k}.price`, { value: rub(p.price, 2) })}</span>
          <span>{t(`${k}.weekly`, { value: rub(p.budget) })}</span>
          <span>{t(`${k}.expectedTen`, { value: rub(p.expected_ten) })}</span>
          {p.missing.length > 0 && (
            <>
              <span className='text-ink-muted'>{t(`${k}.missingTitle`)}</span>
              <ul className='list-disc pl-5 text-ink-muted'>
                {p.missing.map((m) => (
                  <li key={JSON.stringify(m)}>{missingText(t, m)}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      </RememberedDetails>
      {!p.has_search && (
        <label className='flex flex-col gap-1'>
          <span className='text-ink-muted'>{t(`${k}.manual`)}</span>
          <FieldInput
            field='expected_cpa'
            value={l.expected_cpa}
            mutations={mutations}
          />
          <span className='text-ink-muted'>{t(`${k}.manualHint`)}</span>
        </label>
      )}
      <RememberedDetails
        preference='rsya-strategy:RsyaStrategy:2'
        className='rounded-lg border border-line'
      >
        <summary className='flex cursor-pointer flex-wrap items-center gap-2 px-3 py-2'>
          <span className='font-medium'>
            {t(`${rk}.volume.title`, {
              tone: t(`${rk}.volume.tone.${l.volume.tone}`),
            })}
          </span>
          <span className='ml-auto'>
            <StatusPill
              status={VOLUME_PILL[l.volume.tone]}
              label={t(`${rk}.volume.tone.${l.volume.tone}`)}
            />
          </span>
        </summary>
        <div className='grid gap-2 border-t border-line px-3 py-2 sm:grid-cols-2'>
          {(
            [
              ['volume_from', v.from, 'from', 'date'],
              ['volume_to', v.to, 'to', 'date'],
              ['volume_count', v.count, 'count', 'text'],
              ['volume_evidence', v.evidence_url, 'evidence', 'text'],
            ] as const
          ).map(([field, value, label, type]) => (
            <label key={field} className='flex flex-col gap-1'>
              <span className='text-ink-muted'>
                {t(`${rk}.volume.${label}`)}
              </span>
              <FieldInput
                field={field}
                value={value}
                type={type}
                mutations={mutations}
              />
            </label>
          ))}
          <span className='sm:col-span-2'>
            {volumeText(t, l.volume.message)}
          </span>
        </div>
      </RememberedDetails>
      <div className='flex flex-col gap-1'>
        <span className='font-medium'>{t(`${rk}.checks.title`)}</span>
        <Check
          checked={l.checks.includes('goal_green')}
          onChange={(c) =>
            mutations.check.mutate({ key: 'goal_green', checked: c })
          }
        >
          {t(`${rk}.checks.goal_green`)}
        </Check>
        <Check checked={l.monday} disabled>
          {t(`${rk}.checks.monday`, { day })}
        </Check>
        <Check
          checked={l.checks.includes('balance_ready')}
          onChange={(c) =>
            mutations.check.mutate({ key: 'balance_ready', checked: c })
          }
        >
          {t(`${rk}.checks.balance_ready`)}
        </Check>
      </div>
    </div>
  );
}

function Check({
  checked,
  disabled,
  onChange,
  children,
}: {
  checked: boolean;
  disabled?: boolean;
  onChange?: (checked: boolean) => void;
  children: string;
}) {
  return (
    <label className='flex items-center gap-2'>
      <input
        type='checkbox'
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange?.(e.target.checked)}
      />
      <span>{children}</span>
    </label>
  );
}

/** «12г. Запрет показов»: the 54 starter placements and the project's own (up to 1000). */
export function RsyaExclusions({
  data,
  mutations,
}: {
  data: ProductPaidTools;
  mutations: RsyaMutations;
}) {
  const { t } = useTranslation();
  const k = `${rk}.exclusions`;
  const l = data.rsya.launch;
  const [copied, setCopied] = useState(false);
  const [showStarter, setShowStarter] = useState(false);
  return (
    <div className='flex flex-col gap-2'>
      <div className='flex flex-wrap items-center gap-2'>
        <span>
          {t(`${k}.starter`, {
            count: l.starter_placements.length,
            own: l.placements.length,
          })}
        </span>
        <button
          type='button'
          className={smallBtn}
          onClick={() =>
            void navigator.clipboard
              .writeText(l.exclusions_copy)
              .then(() => setCopied(true))
              .catch(() => setCopied(false))
          }
        >
          {t(`${k}.${copied ? 'copied' : 'copy'}`)}
        </button>
        <button
          type='button'
          className='text-accent underline'
          onClick={() => setShowStarter(!showStarter)}
        >
          {t(`${k}.showStarter`)}
        </button>
      </div>
      {showStarter && (
        <p className='break-all text-ink-muted'>
          {l.starter_placements.join(', ')}
        </p>
      )}
      <span className='font-medium'>
        {t(`${k}.own`, { count: l.placements.length })}
      </span>
      {l.placements.length === 0 && (
        <span className='text-ink-muted'>{t(`${k}.empty`)}</span>
      )}
      {l.placements.map(({ placement: p, duplicate }) => (
        <div key={p.id} className='flex flex-col gap-1'>
          <div className='grid items-center gap-2 sm:grid-cols-[1fr_1fr_auto]'>
            {(['placement', 'reason'] as const).map((field) => (
              <input
                key={`${field}-${p[field]}`}
                className={input}
                defaultValue={p[field]}
                placeholder={t(`${k}.${field}`)}
                onBlur={(e) =>
                  e.target.value !== p[field] &&
                  mutations.editPlacement.mutate({
                    id: p.id,
                    field,
                    value: e.target.value,
                  })
                }
              />
            ))}
            <button
              type='button'
              className={smallBtn}
              aria-label={t(`${k}.remove`)}
              onClick={() => mutations.removePlacement.mutate(p.id)}
            >
              ×
            </button>
          </div>
          {duplicate && (
            <span className='text-ink-muted'>
              {t(`${k}.duplicate.${duplicate}`)}
            </span>
          )}
        </div>
      ))}
      {l.placements.length < 1000 && (
        <button
          type='button'
          className={`${smallBtn} self-start`}
          onClick={() => mutations.addPlacement.mutate()}
        >
          {t(`${k}.add`)}
        </button>
      )}
    </div>
  );
}
