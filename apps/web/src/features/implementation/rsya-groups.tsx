import { useRememberedDisclosure } from '../../components/disclosure';
import type {
  ProductPaidTools,
  RsyaGroupView,
  Schemas,
} from '@guru/api-client';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { errorMessage } from '../../lib/api';
import { StatusPill } from '../starting-point/status-pill';
import { smallBtn } from './blog-parts';
import type { ToolsScope } from './paid-tools-query';
import { RsyaAd } from './rsya-ads';
import { RsyaAudienceFields } from './rsya-audience';
import { RsyaCompetitorSites } from './rsya-competitor-sites';
import { type RsyaMutations, rk } from './rsya-query';

const input = 'rounded-lg border border-line bg-surface px-2 py-1';

/** «1 JTBD и группы»: prepare separate groups for a selected JTBD. */
export function RsyaGroupsStep({
  scope,
  data,
  mutations,
}: {
  scope: ToolsScope;
  data: ProductPaidTools;
  mutations: RsyaMutations;
}) {
  const { t } = useTranslation();
  const k = `${rk}.groups`;
  const r = data.rsya;
  const [jtbd, setJtbd] = useState('');
  const options = r.available_jtbd;
  return (
    <div className='flex flex-col gap-4'>
      <h4 className='font-medium'>{t(`${k}.editingTitle`)}</h4>
      {r.groups.map((g) => (
        <RsyaGroup
          key={g.id}
          scope={scope}
          data={data}
          group={g}
          mutations={mutations}
          canDuplicate={options.length > 0}
          single={r.groups.length <= 1}
        />
      ))}
      <div className='flex flex-col gap-1'>
        <div className='flex flex-wrap items-center gap-2'>
          <select
            aria-label={t(`${k}.choose`)}
            className={input}
            value={jtbd}
            disabled={options.length === 0}
            onChange={(e) => setJtbd(e.target.value)}
          >
            <option value=''>{t(`${k}.choose`)}</option>
            {options.map((j) => (
              <option key={j.key} value={j.key}>
                {j.text}
              </option>
            ))}
          </select>
          <button
            type='button'
            className={smallBtn}
            disabled={!jtbd || mutations.addGroup.isPending}
            onClick={() =>
              mutations.addGroup.mutate(jtbd, { onSuccess: () => setJtbd('') })
            }
          >
            {t(`${k}.add`)}
          </button>
        </div>
        <span className='text-xs text-ink-muted'>
          {t(options.length ? `${k}.hint` : `${k}.noJtbd`)}
        </span>
      </div>
    </div>
  );
}

function RsyaGroup({
  scope,
  data,
  group: g,
  mutations,
  canDuplicate,
  single,
}: {
  scope: ToolsScope;
  data: ProductPaidTools;
  group: RsyaGroupView;
  mutations: RsyaMutations;
  canDuplicate: boolean;
  single: boolean;
}) {
  const { t } = useTranslation();
  const k = `${rk}.groups`;
  const [open, setOpen] = useRememberedDisclosure(`rsya-group:${g.id}`, false);
  const edit = (value: string, op: 'name' | 'interests') =>
    mutations.edit.mutate({ group: g.id, edit: { op, value } });
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line px-3 py-3'>
      <div className='flex flex-wrap items-center gap-2'>
        <button
          type='button'
          className='flex flex-col text-left'
          aria-expanded={open}
          aria-label={t(`${k}.${open ? 'toggleClose' : 'toggleOpen'}`, {
            number: g.number,
          })}
          onClick={() => setOpen(!open)}
        >
          <h5 className='text-xs font-semibold uppercase tracking-wide'>
            {t(`${k}.title`, { number: g.number })}
          </h5>
          <span className='text-xs uppercase text-ink-muted'>
            {t(`${k}.meta`, {
              phrases: t(`${rk}.phraseCount`, { count: g.phrase_count }),
              ads: t(`${rk}.adCount`, { count: g.ads.length }),
            })}{' '}
            · {t(`${k}.${open ? 'close' : 'open'}`)}
          </span>
        </button>
        <StatusPill
          status={g.fixed ? 'ready' : 'in_progress'}
          label={t(`${k}.${g.fixed ? 'fixed' : 'editing'}`)}
        />
        <StatusPill
          status={g.status}
          label={t(`${k}.${g.readiness.ready ? 'ready' : 'inProgress'}`)}
        />
        <span className='ml-auto flex flex-wrap gap-2'>
          <span className='flex' role='group'>
            <button
              type='button'
              className={smallBtn}
              aria-pressed={!g.fixed}
              disabled={g.fixed || !g.readiness.ready}
              onClick={() =>
                mutations.fixed.mutate({ group: g.id, fixed: true })
              }
            >
              {t(`${k}.fix`)}
            </button>
            <button
              type='button'
              className={smallBtn}
              aria-pressed={g.fixed}
              disabled={!g.fixed}
              onClick={() =>
                mutations.fixed.mutate({ group: g.id, fixed: false })
              }
            >
              {t(`${k}.unfix`)}
            </button>
          </span>
          <button
            className={smallBtn}
            type='button'
            disabled={!canDuplicate}
            title={t(
              `${k}.${canDuplicate ? 'duplicateTitle' : 'duplicateTaken'}`,
            )}
            onClick={() => mutations.duplicate.mutate(g.id)}
          >
            {t(`${k}.duplicate`)}
          </button>
          <button
            type='button'
            className={smallBtn}
            aria-label={t(`${k}.remove`)}
            title={t(
              `${k}.${g.fixed ? 'removeFixed' : single ? 'removeOnly' : 'remove'}`,
            )}
            disabled={!g.can_delete}
            onClick={() => mutations.remove.mutate(g.id)}
          >
            ×
          </button>
        </span>
      </div>
      {open && (
        <RsyaGroupEditor
          g={g}
          k={k}
          data={data}
          edit={edit}
          scope={scope}
          mutations={mutations}
        />
      )}
    </section>
  );
}

function RsyaGroupEditor({
  g,
  k,
  data,
  edit,
  scope,
  mutations,
}: {
  g: RsyaGroupView;
  k: string;
  data: ProductPaidTools;
  edit: (value: string, op: 'name' | 'keywords' | 'interests') => void;
  scope: ToolsScope;
  mutations: RsyaMutations;
}) {
  const { t } = useTranslation();
  const r = data.rsya;
  return (
    <>
      {!g.readiness.ready && (
        <p className='text-xs text-ink-muted'>{t(`${k}.readiness`)}</p>
      )}
      {g.issues.length > 0 && (
        <ul className='list-disc pl-5 text-xs text-ink-muted'>
          {g.issues.map((i) => (
            <li key={i}>{t(`${k}.issues.${i}`)}</li>
          ))}
        </ul>
      )}
      <div className='flex flex-col gap-1 rounded-lg border border-dashed border-line px-3 py-2 text-xs'>
        <span className='font-medium'>{t(`${k}.foundation`)}</span>
        <span>
          {t(`${k}.jtbd`)}: {g.jtbd || '—'} ·{' '}
          <span className='text-ink-muted'>{t(`${k}.jtbdFixed`)}</span>
        </span>
        <span>
          {t(`${k}.category`)}: {data.product_name}
        </span>
        <span>
          {t(`${k}.segment`)}: {r.segment || '—'}
        </span>
        <span>
          {t(`${k}.offer`)}: {r.offer || '—'}
        </span>
      </div>
      <fieldset disabled={g.fixed} className='flex flex-col gap-2'>
        <h6 className='text-sm font-medium'>{t(`${k}.audience`)}</h6>
        <label className='flex flex-col gap-1'>
          <span className='flex items-center gap-2 text-xs text-ink-muted'>
            {t(`${k}.name`)}
            {!g.name && (
              <span className='rounded border border-line px-1'>
                {t(`${k}.nameBadge`)}
              </span>
            )}
          </span>
          <input
            key={g.name}
            className={input}
            defaultValue={g.name}
            placeholder={g.jtbd}
            onBlur={(e) =>
              e.target.value !== g.name && edit(e.target.value, 'name')
            }
          />
        </label>
        <ProductAudienceEditor
          key={JSON.stringify(g.audience)}
          group={g}
          mutations={mutations}
        />
        <label className='flex flex-col gap-1'>
          <span className='text-xs text-ink-muted'>{t(`${k}.interests`)}</span>
          <textarea
            key={g.interests}
            rows={2}
            className={input}
            defaultValue={g.interests}
            placeholder={t(`${k}.interestsPlaceholder`)}
            onBlur={(e) =>
              e.target.value !== g.interests &&
              edit(e.target.value, 'interests')
            }
          />
        </label>
        <RsyaCompetitorSites
          scope={scope}
          domains={r.launch.competitor_domains}
        />
        <h6 className='text-sm font-medium'>{t(`${k}.ads`)}</h6>
        {g.ads.map((a, i) => (
          <RsyaAd
            key={a.ad.id}
            scope={scope}
            data={data}
            group={g}
            view={a}
            number={i + 1}
            mutations={mutations}
          />
        ))}
        {g.ads.length < 3 && (
          <button
            className={smallBtn}
            type='button'
            onClick={() =>
              mutations.edit.mutate({ group: g.id, edit: { op: 'ad_add' } })
            }
          >
            {t(`${rk}.ads.add`)}
          </button>
        )}
      </fieldset>
    </>
  );
}

function ProductAudienceEditor({
  group,
  mutations,
}: {
  group: RsyaGroupView;
  mutations: RsyaMutations;
}) {
  const { t } = useTranslation();
  const [draft, setDraft] = useState<Schemas['RsyaAudience'] | null>(null);
  const audience = draft ?? group.audience;
  const unchanged = JSON.stringify(audience) === JSON.stringify(group.audience);
  const failure =
    mutations.edit.variables?.group === group.id &&
    mutations.edit.variables.edit.op === 'audience' &&
    mutations.edit.error;
  return (
    <div className='flex flex-col gap-2'>
      <RsyaAudienceFields
        value={audience}
        suggestions={group.default_keywords}
        onChange={setDraft}
      />
      <button
        type='button'
        className={`${smallBtn} self-start`}
        disabled={unchanged || mutations.edit.isPending}
        onClick={() =>
          mutations.edit.mutate({
            group: group.id,
            edit: { op: 'audience', value: audience },
          })
        }
      >
        {t('implementation.rsyaAudience.save')}
      </button>
      {failure && (
        <p role='alert' className='text-xs text-status-problem'>
          {errorMessage(failure, t('errors.generic'))}
        </p>
      )}
    </div>
  );
}
