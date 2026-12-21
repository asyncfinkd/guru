import {
  Disclosure as RememberedDetails,
  useDisclosurePreference,
} from '../../components/disclosure';
import { useEditableListRows } from '../../lib/editable-list-keys';
import { withListKeys } from '../../lib/list-keys';
import type {
  ProductPaidTools,
  SearchAdField,
  SearchAssessment,
  SearchGroupView,
  SearchJtbdView,
  SearchMissing,
  SearchRowStatus,
  SearchScenarioKey,
  SearchSitelinkField,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { StatusPill } from '../starting-point/status-pill';
import {
  FrequencyReadout,
  WordstatFilters,
} from '../analytics/wordstat-frequency';
import {
  type FrequencyFilter,
  type IntentFilter,
  matchesFrequency,
} from '../analytics/wordstat-model';
import { smallBtn } from './blog-parts';
import { DirectSearchGroup } from './direct-search-group';
import {
  type SearchMutations,
  type ToolsScope,
  ddmmyyyy,
  kt,
  num,
  rub,
} from './paid-tools-query';
import { CopySearchPhrases } from './search-copy-phrases';

const ke = `${kt}.editor`;
const kg = `${kt}.groups`;
const ks = `${kt}.summary`;
const kc = `${kt}.control`;
const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';
const SCENARIOS: SearchScenarioKey[] = ['cautious', 'base', 'optimistic'];

/** «1 JTBD и группы»: the JTBD cards with their groups, the launch summary and the control plan. */
export function SearchGroupsStep({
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
  const [saved, setOpen] = useDisclosurePreference<string | null>(
    'search-open-group',
  );
  const open = saved ?? null;
  return (
    <>
      <p>{t(`${kg}.task`)}</p>
      <p className='text-xs text-ink-muted'>
        {t(`${kg}.duplicates`, { count: s.duplicate_count })}{' '}
        {t(`${kg}.duplicatesHint`)}
      </p>
      {s.jtbd.length === 0 && (
        <p className='text-ink-muted'>{t(`${kg}.noJtbd`)}</p>
      )}
      {s.jtbd.map((j) => (
        <JtbdCard
          key={j.key}
          scope={scope}
          jtbd={j}
          data={data}
          mutations={mutations}
          open={open}
          onOpen={setOpen}
        />
      ))}
      <LaunchSummary data={data} />
      <ControlPlan data={data} />
      {!s.has_semantics && (
        <p className='text-ink-muted'>{t(`${kg}.noSemantics`)}</p>
      )}
    </>
  );
}

function JtbdCard({
  scope,
  jtbd,
  data,
  mutations,
  open,
  onOpen,
}: {
  scope: ToolsScope;
  jtbd: SearchJtbdView;
  data: ProductPaidTools;
  mutations: SearchMutations;
  open: string | null;
  onOpen: (id: string | null) => void;
}) {
  const { t } = useTranslation();
  const fixed = jtbd.groups.filter((g) => g.fixed);
  const phrases = fixed.reduce((n, g) => n + g.phrase_count, 0);
  const line =
    jtbd.groups.length === 0
      ? t(`${kg}.noGroups`)
      : fixed.length === 0
        ? t(`${kg}.draftGroup`)
        : t(`${kg}.jtbdSummary`, { count: fixed.length, phrases });
  const ranked = jtbd.groups
    .filter((g) => g.launch_rank != null)
    .sort((a, b) => a.launch_rank! - b.launch_rank!);
  const create = () =>
    mutations.addGroup.mutate(jtbd.key, {
      onSuccess: (d) => {
        const groups =
          d.search.jtbd.find((x) => x.key === jtbd.key)?.groups ?? [];
        onOpen(groups[groups.length - 1]?.id ?? null);
      },
    });
  return (
    <RememberedDetails
      preference={`search-jtbd:${jtbd.key}`}
      className='rounded-lg border border-line'
      open={jtbd.groups.some((g) => g.id === open) || undefined}
    >
      <summary className='flex cursor-pointer items-start justify-between gap-3 px-3 py-2'>
        <span className='flex flex-col'>
          <span className='text-xs text-ink-muted'>
            {t(`${kg}.jtbd`, { number: jtbd.number })}
          </span>
          <span className='font-medium'>{jtbd.text}</span>
          <span className='text-xs text-ink-muted'>{line}</span>
        </span>
        <StatusPill status={jtbd.status} />
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        <h6 className='font-semibold'>
          {t(`${kg}.groupsTitle`, { count: jtbd.groups.length })}
        </h6>
        {jtbd.groups.length === 0 && (
          <p className='text-ink-muted'>{t(`${kg}.noGroupsYet`)}</p>
        )}
        {jtbd.groups.map((g) => (
          <GroupCard
            key={g.id}
            scope={scope}
            group={g}
            jtbd={jtbd}
            data={data}
            mutations={mutations}
            open={open === g.id}
            onOpen={(v) => onOpen(v ? g.id : null)}
          />
        ))}
        <button
          type='button'
          className={`${smallBtn} self-start`}
          disabled={mutations.addGroup.isPending}
          onClick={create}
        >
          {t(`${kg}.create`)}
        </button>
        {ranked.length > 0 && (
          <div className='rounded-lg bg-canvas px-3 py-2 text-xs'>
            <p className='font-medium'>{t(`${kg}.priorityTitle`)}</p>
            {ranked.map((g) => (
              <p key={g.id}>
                {t(`${kg}.priorityLine`, {
                  rank: g.launch_rank,
                  name: `${t(`${kg}.group`, { number: g.number })} · ${jtbd.text}`,
                })}
              </p>
            ))}
            <p className='text-ink-muted'>{t(`${kg}.priorityNote`)}</p>
          </div>
        )}
      </div>
    </RememberedDetails>
  );
}

function GroupCard({
  scope,
  group: g,
  jtbd,
  data,
  mutations,
  open,
  onOpen,
}: {
  scope: ToolsScope;
  group: SearchGroupView;
  jtbd: SearchJtbdView;
  data: ProductPaidTools;
  mutations: SearchMutations;
  open: boolean;
  onOpen: (open: boolean) => void;
}) {
  const { t } = useTranslation();
  return (
    <article
      id={`product-search-group-${g.id}`}
      className='rounded-lg border border-line'
    >
      <div className='flex flex-wrap items-center gap-2 px-3 py-2'>
        <span className='font-medium'>
          {t(`${kg}.group`, { number: g.number })}
        </span>
        <span className='text-ink-muted'>{jtbd.text}</span>
        <span className='text-xs text-ink-muted'>
          {t(`${kg}.groupMeta`, { phrases: g.phrase_count, ads: g.ad_count })}
        </span>
        {g.launch_rank != null && (
          <span className='text-xs'>
            {t(`${kg}.launchRank`, { rank: g.launch_rank })}
          </span>
        )}
        <span className='text-xs text-ink-muted'>
          {t(`${kg}.${g.fixed ? 'fixed' : 'editing'}`)}
        </span>
        <StatusPill
          status={g.status}
          label={t(`${kg}.groupStatus.${g.status}`)}
        />
        <span className='ml-auto flex flex-wrap gap-1'>
          <button
            type='button'
            className={smallBtn}
            onClick={() => onOpen(!open)}
          >
            {t(`${kg}.${open ? 'close' : 'edit'}`)}
          </button>
          {g.fixed ? (
            <button
              type='button'
              className={smallBtn}
              onClick={() =>
                mutations.fixed.mutate({ group: g.id, fixed: false })
              }
            >
              {t(`${kg}.unfix`)}
            </button>
          ) : (
            <button
              type='button'
              className={smallBtn}
              disabled={!g.can_fix}
              onClick={() =>
                mutations.fixed.mutate({ group: g.id, fixed: true })
              }
            >
              {t(`${kg}.fix`)}
            </button>
          )}
          <button
            type='button'
            className={smallBtn}
            onClick={() => mutations.duplicate.mutate(g.id)}
          >
            {t(`${kg}.duplicate`)}
          </button>
          {!g.fixed && (
            <button
              type='button'
              className={smallBtn}
              onClick={() => mutations.remove.mutate(g.id)}
            >
              {t(`${kg}.remove`)}
            </button>
          )}
        </span>
      </div>
      {open && (
        <GroupEditor
          scope={scope}
          group={g}
          jtbd={jtbd}
          data={data}
          mutations={mutations}
          onClose={() => onOpen(false)}
        />
      )}
    </article>
  );
}

function Section({
  title,
  lead,
  children,
}: {
  title: string;
  lead?: string;
  children: ReactNode;
}) {
  return (
    <section className='flex flex-col gap-2'>
      <h6 className='font-semibold'>{title}</h6>
      {lead && <p className='text-xs text-ink-muted'>{lead}</p>}
      {children}
    </section>
  );
}

/** A text input saved on blur. */
function Blur({
  value,
  label,
  placeholder,
  max,
  rows,
  disabled,
  onSave,
}: {
  value: string;
  label: string;
  placeholder?: string;
  max?: number;
  rows?: number;
  disabled?: boolean;
  onSave: (v: string) => void;
}) {
  const [draft, setDraft] = useState(value);
  const common = {
    'aria-label': label,
    placeholder: placeholder ?? label,
    value: draft,
    maxLength: max,
    disabled,
    className: input,
    onChange: (e: { target: { value: string } }) => setDraft(e.target.value),
    onBlur: () => {
      if (draft !== value) onSave(draft);
    },
  };
  return (
    <label className='flex flex-col gap-0.5'>
      <span className='flex justify-between text-xs text-ink-muted'>
        <span>{label}</span>
        {max != null && (
          <span>
            {draft.length}/{max}
          </span>
        )}
      </span>
      {rows ? <textarea rows={rows} {...common} /> : <input {...common} />}
    </label>
  );
}

function GroupEditor({
  scope,
  group: g,
  jtbd,
  data,
  mutations,
  onClose,
}: {
  scope: ToolsScope;
  group: SearchGroupView;
  jtbd: SearchJtbdView;
  data: ProductPaidTools;
  mutations: SearchMutations;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const adRows = useEditableListRows(g.ads);
  const sitelinkRows = useEditableListRows(g.sitelinks);
  const locked = g.fixed;
  const edit = (e: Parameters<SearchMutations['edit']['mutate']>[0]['edit']) =>
    mutations.edit.mutate({ group: g.id, edit: e });
  const own = g.phrases.filter((p) => p.slot === 'own');
  const overpaid = own.filter((p) => p.cost.status === 'overpay');
  const excluded = data.search.excluded;
  const r = g.readiness;
  const copyPhrases = own.map((phrase) => phrase.text);
  const missing = r.missing.map((m: SearchMissing) =>
    t(`${ke}.missing.${m.kind}`, m),
  );
  if (g.assessment.phrase_limit_exceeded) missing.push(t(`${ke}.phraseLimit`));
  return (
    <div className='flex flex-col gap-4 border-t border-line px-3 py-3'>
      <div>
        <h6 className='font-semibold'>
          {t(
            `${ke}.${g.phrase_count || g.ad_count ? 'titleEdit' : 'titleNew'}`,
          )}
        </h6>
        <p className='text-xs text-ink-muted'>{t(`${ke}.lead`)}</p>
        {locked && (
          <p className='text-xs text-status-work'>{t(`${ke}.fixedNote`)}</p>
        )}
      </div>
      <DirectSearchGroup
        scope={{ ...scope, placement: 'search', group: g.id }}
      />
      <Section title={t(`${ke}.foundation`)}>
        <dl className='grid gap-1 text-xs sm:grid-cols-[auto_1fr]'>
          <dt className='text-ink-muted'>
            {t(`${ke}.jtbd`)} · {t(`${ke}.jtbdFixed`)}
          </dt>
          <dd>{jtbd.text}</dd>
          <dt className='text-ink-muted'>
            {t(`${ke}.name`)} · {t(`${ke}.nameEqual`)}
          </dt>
          <dd>{jtbd.text}</dd>
        </dl>
      </Section>
      <SearchGroupPhrases
        jtbd={jtbd}
        g={g}
        locked={locked}
        mutations={mutations}
        overpaid={overpaid}
        excluded={excluded}
        copyPhrases={copyPhrases}
      />
      <p className='text-xs text-ink-muted'>
        {t('analytics.demand.wordstat.budget_note')}
      </p>
      <Forecast
        assessment={g.assessment}
        group={g}
        locked={locked}
        onEdit={edit}
      />
      <Section title={t(`${ke}.minusTitle`)}>
        <Blur
          key={`minus-${g.minus}`}
          rows={3}
          value={g.minus}
          label={t(`${ke}.minusLabel`)}
          placeholder={t(`${ke}.minusPlaceholder`)}
          disabled={locked}
          onSave={(value) => edit({ op: 'minus', value })}
        />
      </Section>
      <Section title={t(`${ke}.adsTitle`)}>
        {adRows.map(({ item: ad, id }, i) => (
          <div
            key={id}
            className='flex flex-col gap-1 rounded-lg border border-line px-3 py-2'
          >
            <span className='text-xs font-medium'>
              {t(`${ke}.ad`, { number: i + 1 })}
            </span>
            {(
              [
                ['title', ad.title, 56, 'adTitle'],
                ['extra_title', ad.extra_title, 30, 'adExtra'],
                ['text', ad.text, 81, 'adText'],
              ] as [SearchAdField, string, number, string][]
            ).map(([field, value, max, label]) => (
              <Blur
                key={`${field}-${value}`}
                value={value}
                max={max}
                label={t(`${ke}.${label}`)}
                disabled={locked}
                onSave={(v) => edit({ op: 'ad', index: i, field, value: v })}
              />
            ))}
          </div>
        ))}
        {g.ads.length < 3 && (
          <button
            type='button'
            className={`${smallBtn} self-start`}
            disabled={locked}
            onClick={() => edit({ op: 'ad_add' })}
          >
            {t(`${ke}.adAdd`)}
          </button>
        )}
      </Section>
      <Section title={t(`${ke}.calloutsTitle`)} lead={t(`${ke}.calloutsLead`)}>
        <p className='text-xs'>
          {t(`${ke}.calloutsCount`, { count: r.filled_callouts })} ·{' '}
          {t(`${ke}.calloutsLength`, { length: r.callout_length })}
        </p>
        {r.callout_length > 66 && (
          <p className='text-xs text-status-problem'>
            {t(`${ke}.calloutsOver`)}
          </p>
        )}
        <p className='text-xs text-ink-muted'>
          {t(`${ke}.calloutsIndependent`)}
        </p>
        <p className='text-xs text-ink-muted'>{t(`${ke}.calloutsRule`)}</p>
        {withListKeys(g.callouts).map(({ item: c, key }, i) => (
          <div key={key} className='flex items-end gap-2'>
            <div className='flex-1'>
              <Blur
                value={c}
                max={25}
                label={t(`${ke}.callout`, { number: i + 1 })}
                disabled={locked}
                onSave={(value) => edit({ op: 'callout', index: i, value })}
              />
            </div>
            {g.callouts.length > 1 && (
              <button
                type='button'
                className={smallBtn}
                disabled={locked}
                onClick={() => edit({ op: 'callout_remove', index: i })}
              >
                {t(`${kg}.remove`)}
              </button>
            )}
          </div>
        ))}
        {g.callouts.length < 50 && (
          <button
            type='button'
            className={`${smallBtn} self-start`}
            disabled={locked}
            onClick={() => edit({ op: 'callout_add' })}
          >
            {t(`${ke}.calloutAdd`)}
          </button>
        )}
        <p className='text-xs text-ink-muted'>{t(`${ke}.calloutsOrder`)}</p>
      </Section>
      <Section
        title={t(`${ke}.sitelinksTitle`)}
        lead={t(`${ke}.sitelinksLead`)}
      >
        {sitelinkRows.map(({ item: s, id }, i) => (
          <div
            key={id}
            className='flex flex-col gap-1 rounded-lg border border-line px-3 py-2'
          >
            <span className='text-xs font-medium'>
              {t(`${ke}.sitelink`, { number: i + 1 })}
            </span>
            {(
              [
                ['title', s.title, 30, 'sitelinkTitle'],
                ['description', s.description, 60, 'sitelinkDescription'],
                ['url', s.url, undefined, 'sitelinkUrl'],
              ] as [SearchSitelinkField, string, number | undefined, string][]
            ).map(([field, value, max, label]) => (
              <Blur
                key={`${field}-${value}`}
                value={value}
                max={max}
                label={t(`${ke}.${label}`)}
                disabled={locked}
                onSave={(v) =>
                  edit({ op: 'sitelink', index: i, field, value: v })
                }
              />
            ))}
          </div>
        ))}
        {g.sitelinks.length < 8 && (
          <button
            type='button'
            className={`${smallBtn} self-start`}
            disabled={locked}
            onClick={() => edit({ op: 'sitelink_add' })}
          >
            {t(`${ke}.sitelinkAdd`)}
          </button>
        )}
      </Section>
      <SearchGroupReadiness
        locked={locked}
        g={g}
        mutations={mutations}
        onClose={onClose}
        missing={missing}
      />
    </div>
  );
}

function SearchGroupReadiness({
  locked,
  g,
  mutations,
  onClose,
  missing,
}: {
  locked: boolean;
  g: SearchGroupView;
  mutations: SearchMutations;
  onClose: () => void;
  missing: string[];
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-center gap-2'>
      {!locked && (
        <button
          type='button'
          className={smallBtn}
          disabled={!g.can_fix}
          onClick={() =>
            mutations.fixed.mutate(
              { group: g.id, fixed: true },
              { onSuccess: onClose },
            )
          }
        >
          {t(`${kg}.fix`)}
        </button>
      )}
      {!locked && missing.length > 0 && (
        <span className='text-xs text-ink-muted'>
          {t(`${ke}.missingPrefix`)}
          {missing.join(', ')}
        </span>
      )}
      {!locked && missing.length === 0 && g.assessment.errors.length > 0 && (
        <span className='text-xs text-status-problem'>
          {t(`${ke}.checkPrefix`)}
          {g.assessment.errors.map((e) => t(`${ke}.errors.${e}`)).join(', ')}
        </span>
      )}
      {!locked && (
        <button
          type='button'
          className={`${smallBtn} ml-auto`}
          onClick={() => mutations.remove.mutate(g.id)}
        >
          {t(`${kg}.removeGroup`)}
        </button>
      )}
    </div>
  );
}

function SearchGroupPhrases({
  jtbd,
  g,
  locked,
  mutations,
  overpaid,
  excluded,
  copyPhrases,
}: {
  jtbd: SearchJtbdView;
  g: SearchGroupView;
  locked: boolean;
  mutations: SearchMutations;
  overpaid: SearchGroupView['phrases'];
  excluded: ProductPaidTools['search']['excluded'];
  copyPhrases: string[];
}) {
  const { t } = useTranslation();
  const [band, setBand] = useState<FrequencyFilter>('all');
  const [intent, setIntent] = useState<IntentFilter>('all');
  const visible = g.phrases.filter(
    (p) =>
      matchesFrequency(p.frequency, band) &&
      (intent === 'all' ||
        (intent === 'unknown' ? !p.intent : p.intent === intent)),
  );
  return (
    <Section
      title={t(`${ke}.phrasesTitle`)}
      lead={t(`${ke}.phrasesLead`, {
        gate1: jtbd.gate1_phrases,
        own: g.phrase_count,
      })}
    >
      <WordstatFilters
        band={band}
        onBand={setBand}
        intent={intent}
        onIntent={setIntent}
      />
      <p className='text-xs text-ink-muted'>
        {t('analytics.demand.wordstat.hold')}
      </p>
      <div className='overflow-x-auto'>
        <table className='w-full text-xs'>
          <thead className='text-left text-ink-muted'>
            <tr>
              {(
                [
                  'phrase',
                  'impressions',
                  'clicks',
                  'budget',
                  'cpc',
                  'index',
                  'status',
                  'action',
                ] as const
              ).map((c) => (
                <th key={c} className='px-1 py-1 font-normal'>
                  {t(`${ke}.col.${c}`)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {visible.map((p) => (
              <tr key={p.key} className='border-t border-line'>
                <td className='px-1 py-1'>
                  {p.text}
                  <FrequencyReadout
                    frequency={p.frequency}
                    intent={p.intent}
                    relevance={p.relevance}
                  />
                  <span className='block text-ink-faint'>
                    {t(`${ke}.slot.${p.slot}`, { number: p.other_group })}
                  </span>
                </td>
                <td className='px-1 py-1'>{num(p.impressions)}</td>
                <td className='px-1 py-1'>{num(p.clicks, 1)}</td>
                <td className='px-1 py-1'>{num(p.budget, 2)}</td>
                <td className='px-1 py-1'>{num(p.cost.cpc, 2)}</td>
                <td className='px-1 py-1'>{num(p.cost.index, 2)}</td>
                <td className='px-1 py-1'>
                  {p.slot === 'own' ? t(`${ke}.cost.${p.cost.status}`) : '—'}
                </td>
                <td className='px-1 py-1'>
                  <span className='flex gap-1'>
                    {p.slot === 'free' && (
                      <button
                        type='button'
                        className={smallBtn}
                        disabled={locked || mutations.phrase.isPending}
                        onClick={() =>
                          mutations.phrase.mutate({
                            group: g.id,
                            key: p.key,
                            included: true,
                          })
                        }
                      >
                        {t(`${ke}.add`)}
                      </button>
                    )}
                    <PhraseMovement
                      group={g}
                      jtbd={jtbd}
                      phrase={p}
                      locked={locked}
                      mutations={mutations}
                    />
                    {(p.slot === 'own' || p.slot === 'free') && (
                      <button
                        type='button'
                        className={smallBtn}
                        disabled={locked}
                        onClick={() =>
                          mutations.exclusion.mutate({
                            key: p.key,
                            excluded: true,
                          })
                        }
                      >
                        {t(`${ke}.exclude`)}
                      </button>
                    )}
                  </span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {mutations.phrase.isError && (
        <p className='text-xs text-status-problem'>{t('errors.generic')}</p>
      )}
      {overpaid.map((p) => (
        <p key={p.key} className='text-xs text-status-problem'>
          {t(`${ke}.overpayNote`, {
            phrase: p.text,
            index: num(p.cost.index, 2),
          })}{' '}
          · {t(`${ke}.overpayAction`)}
        </p>
      ))}
      <RememberedDetails
        preference={`search-phrases:${g.id}`}
        className='rounded-lg border border-line'
      >
        <summary className='cursor-pointer px-3 py-1 text-xs'>
          {t(`${ke}.excludedTitle`, { count: excluded.length })}
        </summary>
        <div className='flex flex-col gap-1 border-t border-line px-3 py-2 text-xs'>
          <p className='text-ink-muted'>{t(`${ke}.excludedLead`)}</p>
          {excluded.length === 0 && (
            <p className='text-ink-muted'>{t(`${ke}.excludedEmpty`)}</p>
          )}
          {excluded.map((p) => (
            <span key={p.key} className='flex items-center gap-2'>
              {p.text}
              <button
                type='button'
                className={smallBtn}
                onClick={() =>
                  mutations.exclusion.mutate({ key: p.key, excluded: false })
                }
              >
                {t(`${ke}.restore`)}
              </button>
            </span>
          ))}
        </div>
      </RememberedDetails>
      <CopySearchPhrases
        key={JSON.stringify(copyPhrases)}
        phrases={copyPhrases}
      />
    </Section>
  );
}

function PhraseMovement({
  group,
  jtbd,
  phrase,
  locked,
  mutations,
}: {
  group: SearchGroupView;
  jtbd: SearchJtbdView;
  phrase: SearchGroupView['phrases'][number];
  locked: boolean;
  mutations: SearchMutations;
}) {
  const { t } = useTranslation();
  const source = jtbd.groups.find(
    (item) =>
      item.id !== group.id &&
      item.phrases.some((p) => p.key === phrase.key && p.slot === 'own'),
  );
  const busy = locked || mutations.phrase.isPending;
  if (phrase.slot === 'own')
    return (
      <button
        type='button'
        className={smallBtn}
        disabled={busy}
        onClick={() =>
          mutations.phrase.mutate({
            group: group.id,
            key: phrase.key,
            included: false,
          })
        }
      >
        {t('analytics.demand.wordstat.unassign')}
      </button>
    );
  if (phrase.slot === 'other' && source && !source.fixed)
    return (
      <button
        type='button'
        className={smallBtn}
        disabled={busy}
        onClick={() =>
          mutations.phrase.mutate({
            group: group.id,
            key: phrase.key,
            included: true,
            moveFrom: source.id,
          })
        }
      >
        {t('analytics.demand.wordstat.move_here')}
      </button>
    );
  return null;
}

function Forecast({
  assessment: a,
  group: g,
  locked,
  onEdit,
}: {
  assessment: SearchAssessment;
  group: SearchGroupView;
  locked: boolean;
  onEdit: (e: Parameters<SearchMutations['edit']['mutate']>[0]['edit']) => void;
}) {
  const { t } = useTranslation();
  const f = a.forecast;
  const st = (s: SearchRowStatus) => t(`${ke}.rowStatus.${s}`);
  const scenario = (s: SearchScenarioKey) => t(`${ks}.scenario.${s}`);
  const detail = a.desired_detail;
  const desiredText =
    detail.kind === 'insufficient_demand'
      ? t(`${ke}.desiredDetail.insufficient_demand`, {
          clicks: num(detail.clicks),
          required: num(detail.required),
        })
      : detail.kind === 'enough'
        ? t(`${ke}.desiredDetail.enough`, {
            leads: num(detail.leads, 1),
            scenario: scenario(detail.scenario),
            budget: rub(detail.budget),
            clicks: num(detail.clicks),
            required: num(detail.required),
          })
        : t(`${ke}.desiredDetail.${detail.kind}`);
  const rows: [string, string, ReactNode, string][] = [
    [
      'impressions',
      t(`${ke}.official.impressions`),
      num(f.impressions),
      st(a.impressions_status),
    ],
    [
      'clicks',
      t(`${ke}.official.clicks`),
      <>
        {num(f.clicks, 1)}
        <span className='block text-ink-faint'>
          {t(`${ke}.clicksReference`)}
        </span>
      </>,
      st(a.clicks_status),
    ],
    [
      'budget',
      t(`${ke}.official.budget`),
      <>
        {rub(f.budget, 2)}
        <span className='block text-ink-faint'>
          {f.budget != null
            ? t(`${ke}.budgetAuto`, { count: f.coverage.budget })
            : t(`${ke}.budgetFill`)}
        </span>
      </>,
      st(a.budget_status),
    ],
    [
      'risk',
      t(`${ke}.official.risk`),
      a.risk
        ? t(`${ke}.riskValue`, {
            budget: rub(a.risk.budget, 2),
            share: num(a.risk.share, 1),
            count: a.risk.count,
          })
        : '—',
      st(a.risk_status),
    ],
    [
      'cpc',
      t(`${ke}.official.cpc`),
      rub(a.average_cpc, 2),
      st(a.average_cpc_status),
    ],
  ];
  return (
    <Section title={t(`${ke}.forecastTitle`)} lead={t(`${ke}.forecastLead`)}>
      <div className='flex flex-wrap items-center gap-2 text-xs'>
        <span className='text-ink-muted'>
          {t(`${ke}.coverage`, {
            impressions: f.coverage.impressions,
            clicks: f.coverage.clicks,
            budget: f.coverage.budget,
            count: f.count,
          })}
        </span>
        <span className='ml-auto rounded-full border border-line px-2 py-0.5'>
          {t(`${ke}.overall.${a.overall}`)}
        </span>
      </div>
      <div className='overflow-x-auto'>
        <table className='w-full text-xs'>
          <thead className='text-left text-ink-muted'>
            <tr>
              {(['metric', 'official', 'yours', 'status'] as const).map((c) => (
                <th key={c} className='px-1 py-1 font-normal'>
                  {t(`${ke}.fcol.${c}`)}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map(([key, official, value, status]) => (
              <tr key={key} className='border-t border-line align-top'>
                <td className='px-1 py-1'>{t(`${ke}.rows.${key}`)}</td>
                <td className='px-1 py-1 text-ink-muted'>{official}</td>
                <td className='px-1 py-1'>{value}</td>
                <td className='px-1 py-1'>{status}</td>
              </tr>
            ))}
            <tr className='border-t border-line align-top'>
              <td className='px-1 py-1'>{t(`${ke}.rows.scenarios`)}</td>
              <td className='px-1 py-1 text-ink-muted'>
                {t(`${ke}.official.scenarios`)}
              </td>
              <td className='px-1 py-1'>
                <table className='w-full'>
                  <thead className='text-ink-muted'>
                    <tr>
                      {(['scenario', 'rate', 'leads', 'cpa'] as const).map(
                        (c) => (
                          <th key={c} className='px-1 text-left font-normal'>
                            {t(`${ke}.scol.${c}`)}
                          </th>
                        ),
                      )}
                    </tr>
                  </thead>
                  <tbody>
                    {a.scenarios.map((sc) => (
                      <tr key={sc.scenario}>
                        <td className='px-1'>{scenario(sc.scenario)}</td>
                        <td className='px-1'>{sc.rate}%</td>
                        <td className='px-1'>{num(sc.conversions, 1)}</td>
                        <td className='px-1'>{rub(sc.cpa, 2)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                <span className='block text-ink-faint'>
                  {a.cpa_summary.kind === 'compared'
                    ? ''
                    : t(`${ke}.cpaSummary.${a.cpa_summary.kind}`)}
                </span>
              </td>
              <td className='px-1 py-1'>{st(a.cpa_status)}</td>
            </tr>
            <tr className='border-t border-line align-top'>
              <td className='px-1 py-1'>{t(`${ke}.rows.desired`)}</td>
              <td className='px-1 py-1 text-ink-muted'>
                {t(`${ke}.official.desired`)}
              </td>
              <td className='px-1 py-1'>
                <div className='flex flex-col gap-1'>
                  <Blur
                    key={`desired-${g.desired_leads}`}
                    value={g.desired_leads}
                    label={t(`${ke}.desiredLeads`)}
                    disabled={locked}
                    onSave={(value) => onEdit({ op: 'desired_leads', value })}
                  />
                  <label className='flex flex-col gap-0.5'>
                    <span className='text-xs text-ink-muted'>
                      {t(`${ke}.desiredScenario`)}
                    </span>
                    <select
                      className={input}
                      value={g.desired_scenario}
                      disabled={locked}
                      onChange={(e) =>
                        onEdit({
                          op: 'desired_scenario',
                          value: e.target.value as SearchScenarioKey,
                        })
                      }
                    >
                      {SCENARIOS.map((s) => (
                        <option key={s} value={s}>
                          {scenario(s)}
                        </option>
                      ))}
                    </select>
                  </label>
                  <span className='text-ink-faint'>{desiredText}</span>
                </div>
              </td>
              <td className='px-1 py-1'>{st(a.desired_status)}</td>
            </tr>
            <tr className='border-t border-line align-top'>
              <td className='px-1 py-1'>{t(`${ke}.rows.phrases`)}</td>
              <td className='px-1 py-1 text-ink-muted'>
                {t(`${ke}.official.phrases`)}
              </td>
              <td className='px-1 py-1'>
                {t(`${ke}.phrasesUsed`, { count: a.phrase_count })}
              </td>
              <td className='px-1 py-1'>{st(a.phrase_status)}</td>
            </tr>
          </tbody>
        </table>
      </div>
      {a.errors.map((e) => (
        <p key={e} className='text-xs text-status-problem'>
          {t(`${ke}.errors.${e}`)}
        </p>
      ))}
    </Section>
  );
}

/** «Итоговая сводка перед запуском». */
function LaunchSummary({ data }: { data: ProductPaidTools }) {
  const { t } = useTranslation();
  const s = data.search;
  const m = s.metrics;
  const sum = s.summary;
  const p = m.period;
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line px-3 py-3'>
      <h6 className='font-semibold'>{t(`${ks}.title`)}</h6>
      <p className='text-xs text-ink-muted'>
        {t(`${ks}.lead`, { count: sum.groups })}
      </p>
      <div className='grid gap-3 sm:grid-cols-2'>
        <Fact label={t(`${ks}.period`)}>
          {t(`${ks}.periodValue`, {
            start: ddmmyyyy(p.start),
            end: ddmmyyyy(p.end),
            days: p.days,
          })}
          <span className='block text-xs text-ink-muted'>
            {t(`${ks}.periodSource`, { source: t(`${ks}.source.${p.source}`) })}
          </span>
        </Fact>
        <Fact label={t(`${ks}.budget`)}>
          {t(`${ks}.budgetPeriod`, { value: rub(m.budget) })}
          <span className='block text-xs text-ink-muted'>
            {t(`${ks}.budgetSplit`, {
              daily: rub(m.daily),
              weekly: rub(m.weekly),
            })}
          </span>
        </Fact>
        <Fact label={t(`${ks}.leads`)}>
          {m.scenarios.map((sc) => (
            <span key={sc.scenario} className='block'>
              {t(`${ks}.scenario.${sc.scenario}`)}:{' '}
              {t(`${ks}.leadsValue`, {
                weekly: num(sc.weekly, 1),
                period: num(sc.period, 1),
                days: p.days,
              })}
              <span className='block text-xs text-ink-muted'>
                {sc.interval_days != null
                  ? t(`${ks}.interval`, { days: num(sc.interval_days, 1) })
                  : t(`${ks}.noData`)}
              </span>
            </span>
          ))}
        </Fact>
        <Fact label={t(`${ks}.goal`)}>
          {m.goal_reached == null
            ? t(`${ks}.goalNoData`)
            : t(`${ks}.${m.goal_reached ? 'goalReached' : 'goalMissed'}`)}
        </Fact>
      </div>
      <p className='text-xs text-ink-muted'>{t(`${ks}.disclaimer`)}</p>
      <div className='grid gap-3 text-xs sm:grid-cols-4'>
        <Fact label={t(`${ks}.risk`)}>
          {sum.has_complete_risk && sum.risk_share != null
            ? t(`${ks}.riskValue`, {
                budget: rub(sum.risk_budget, 2),
                share: num(sum.risk_share, 1),
              })
            : t(`${ks}.riskNoData`)}
        </Fact>
        <Fact label={t(`${ks}.adsReady`)}>
          {t(`${ks}.readyOf`, { ready: sum.ads_ready, total: sum.groups })}
        </Fact>
        <Fact label={t(`${ks}.calloutsReady`)}>
          {t(`${ks}.readyOf`, { ready: sum.callouts_ready, total: sum.groups })}
        </Fact>
        <Fact label={t(`${ks}.duplicates`)}>{sum.duplicate_count}</Fact>
      </div>
      {sum.recommendations.length > 0 && (
        <div className='text-xs'>
          <p className='font-medium'>{t(`${ks}.recommendations`)}</p>
          <ul className='list-disc pl-5'>
            {sum.recommendations.map((r) => (
              <li key={r.kind}>{t(`${ks}.recommendation.${r.kind}`, r)}</li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className='flex flex-col'>
      <span className='text-[11px] uppercase tracking-wide text-ink-muted'>
        {label}
      </span>
      <span>{children}</span>
    </div>
  );
}

/** «План контроля после запуска». */
function ControlPlan({ data }: { data: ProductPaidTools }) {
  const { t } = useTranslation();
  const c = data.search.control;
  const days = data.search.metrics.period.days;
  const expected = (v: string) => t(`${kc}.factExpected`, { value: v });
  const d7 = c.day7;
  const first: [string, string][] = [
    [
      'impressions',
      d7.impressions == null
        ? t(`${kc}.factOnly`)
        : expected(num(d7.impressions)),
    ],
    [
      'clicks',
      d7.clicks == null ? t(`${kc}.factOnly`) : expected(num(d7.clicks, 1)),
    ],
    [
      'ctr',
      d7.ctr == null ? t(`${kc}.factOnly`) : expected(`${num(d7.ctr, 2)}%`),
    ],
    ['cpc', d7.cpc == null ? t(`${kc}.factOnly`) : expected(rub(d7.cpc, 2))],
    ['spend', d7.spend == null ? t(`${kc}.factOnly`) : expected(rub(d7.spend))],
    ['queries', t(`${kc}.factOnly`)],
    [
      'leads',
      d7.leads == null ? t(`${kc}.factOnly`) : expected(num(d7.leads, 1)),
    ],
    ['cpa', d7.cpa == null ? t(`${kc}.factOnly`) : expected(rub(d7.cpa))],
  ];
  const risk = c.risk
    ? t(`${kc}.riskKnown`, {
        count: c.risk.count,
        budget: rub(c.risk.budget, 2),
        share: num(c.risk.share, 1),
      })
    : t(`${kc}.riskUnknown`);
  const pe = c.period;
  const final: [string, string][] = [
    ['expense', rub(pe.spend)],
    ['clicks', num(pe.clicks, 1)],
    ['ctr', pe.ctr == null ? '—' : `${num(pe.ctr, 2)}%`],
    ['cpc', rub(pe.cpc, 2)],
    ['cvr', pe.cvr == null ? '—' : `${num(pe.cvr, 1)}%`],
    ['leadsShort', num(pe.leads, 1)],
    ['cpa', rub(pe.cpa)],
  ];
  const label = (k: string) =>
    k === 'expense' || k === 'leadsShort'
      ? t(`${kc}.${k}`)
      : t(`${kc}.metric.${k}`);
  return (
    <section className='flex flex-col gap-2 rounded-lg border border-line px-3 py-3 text-xs'>
      <h6 className='text-sm font-semibold'>{t(`${kc}.title`)}</h6>
      <p className='text-ink-muted'>{t(`${kc}.lead`)}</p>
      <div className='flex justify-between text-ink-faint'>
        {[0, 3, 7, 14, 21, 30].map((d) => (
          <span key={d}>{d}</span>
        ))}
      </div>
      <Checkpoint when={t(`${kc}.tech.when`)} title={t(`${kc}.tech.title`)}>
        <p>{t(`${kc}.tech.text`)}</p>
      </Checkpoint>
      <Checkpoint when={t(`${kc}.first.when`)} title={t(`${kc}.first.title`)}>
        <ul>
          {first.map(([k, v]) => (
            <li key={k}>
              {t(`${kc}.metric.${k}`)}: {v}
            </li>
          ))}
        </ul>
        <p className='font-medium'>{t(`${kc}.actions`)}</p>
        <ul className='list-disc pl-5'>
          <li>{t(`${kc}.actionOverpay`, { risk })}</li>
          <li>{t(`${kc}.actionTech`)}</li>
          <li>{t(`${kc}.actionTraffic`)}</li>
        </ul>
      </Checkpoint>
      <Checkpoint when={t(`${kc}.full.when`)} title={t(`${kc}.full.title`)}>
        <p>{t(`${kc}.full.text`)}</p>
      </Checkpoint>
      <Checkpoint when={t(`${kc}.adjust.when`)} title={t(`${kc}.adjust.title`)}>
        <p>{t(`${kc}.adjust.text`)}</p>
      </Checkpoint>
      <Checkpoint when={t(`${kc}.final.when`)} title={t(`${kc}.final.title`)}>
        <p>{t(`${kc}.final.text`, { days })}</p>
        <table className='w-full'>
          <thead className='text-left text-ink-muted'>
            <tr>
              {(['metric', 'forecast', 'fact', 'deviation'] as const).map(
                (x) => (
                  <th key={x} className='font-normal'>
                    {t(`${kc}.tcol.${x}`)}
                  </th>
                ),
              )}
            </tr>
          </thead>
          <tbody>
            {final.map(([k, v]) => (
              <tr key={k} className='border-t border-line'>
                <td>{label(k)}</td>
                <td>{v}</td>
                <td>—</td>
                <td>—</td>
              </tr>
            ))}
          </tbody>
        </table>
      </Checkpoint>
      <p className='text-ink-muted'>{t(`${kc}.bounds`)}</p>
    </section>
  );
}

function Checkpoint({
  when,
  title,
  children,
}: {
  when: string;
  title: string;
  children: ReactNode;
}) {
  return (
    <div className='flex flex-col gap-1 rounded-lg border border-line px-3 py-2'>
      <span className='text-ink-muted'>{when}</span>
      <span className='font-medium'>{title}</span>
      {children}
    </div>
  );
}
