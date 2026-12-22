import type {
  EvaluationBlock,
  EvaluationBlockView,
  EvaluationDataView,
  EvaluationFinanceCheckView,
  EvaluationGate3Source,
} from '@guru/api-client';
import { Fragment, type ReactNode, useEffect, useId, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { StatusPill } from '../starting-point/status-pill';
import { directRegistryHash, reportFactHash } from './active-tool';
import {
  ConfirmedBusiness,
  ConfirmedBusinessFinance,
  ScopedEconomicDiagnostics,
} from './confirmed-business';
import {
  useBusinessSelection,
  type BusinessSelection,
  type ExactBusinessReport,
} from './business-selection';
import { fmt, fmtDate, fmtDateTime } from './import-api';
import { IterationComparisons } from './iteration-comparisons';
import { JournalBody } from './journal';
import { RegistryLandings } from './registry-landings';

const b = 'evaluation.blocks';
const card = 'flex flex-col gap-1 rounded-md border border-line px-3 py-2';
const note = 'text-xs text-ink-muted';
const cell = 'px-2 py-1.5';

/** What the active card's «Аналитические разделы» read from the API. */
export type AnalysisData = {
  blocks: EvaluationBlockView[];
  finance_checks: EvaluationFinanceCheckView[];
  gate3_sources: EvaluationGate3Source[];
};

type Cells = ReactNode[];

/** A table with its live header; without rows, the empty-state row live shows before any import. */
function DataTable({
  columns,
  empty,
  rows,
}: {
  columns: string;
  empty: string;
  rows?: Cells[];
}) {
  const { t } = useTranslation();
  const heads = t(columns, { returnObjects: true }) as string[];
  return (
    <div className='overflow-x-auto'>
      <table className='w-full text-left text-xs'>
        <thead>
          <tr className='border-b border-line text-ink-muted uppercase'>
            {heads.map((h) => (
              <th key={h} scope='col' className={`${cell} font-medium`}>
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows && rows.length > 0 ? (
            rows.map((r, n) => (
              <tr key={n} className='border-b border-line last:border-0'>
                {r.map((c, m) => (
                  <td key={m} className={cell}>
                    {c}
                  </td>
                ))}
              </tr>
            ))
          ) : (
            <tr>
              <td colSpan={heads.length} className={`${cell} text-ink-muted`}>
                {t(empty)}
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

const period = (
  start: string | null | undefined,
  end: string | null | undefined,
) => (start || end ? `${fmtDate(start)} — ${fmtDate(end)}` : '—');

/**
 * «Аналитические разделы» (docs/domain/02-gates-3-5.md «Active tool», «Nine blocks»): «0. Реестр кампаний · …» …
 * «8. Финальное решение · …», each with its status and lead line, filled from the scope's imported data (else the
 * empty state live shows before any import).
 */
export function AnalysisBlocks({
  data,
  direct,
  view,
  scope,
  showSharedHeading,
  projectId,
  productId,
  exactReport,
}: {
  data: AnalysisData;
  direct: boolean;
  view: EvaluationDataView | undefined;
  scope: 'company' | 'product';
  showSharedHeading: boolean;
  projectId: string;
  productId: string | null;
  exactReport?: ExactBusinessReport | null;
}) {
  const { t } = useTranslation();
  const selection = useBusinessSelection({
    projectId,
    productId,
    placement: 'yandex_rsya',
    enabled: direct,
    exactReport,
    campaignId: exactReport?.campaign_id,
  });
  const headingId = useId();
  const scopeLabel = t(`evaluation.active.scope.${scope}`);
  const registry = directRegistryHash(productId);
  useEffect(() => {
    if (![`#${registry}`, `#${registry}:search`].includes(window.location.hash))
      return;
    const target = document.getElementById(registry);
    if (!target) return;
    for (
      let detail = target.closest('details');
      detail;
      detail = detail.parentElement?.closest('details') ?? null
    ) {
      detail.open = true;
    }
    target.scrollIntoView({ block: 'start' });
  }, [registry]);
  return (
    <div
      role='group'
      aria-label={
        showSharedHeading ? undefined : t('evaluation.active.sections')
      }
      aria-labelledby={showSharedHeading ? headingId : undefined}
      className='flex flex-col gap-2'
    >
      {showSharedHeading && (
        <h4 id={headingId} className='text-sm font-semibold'>
          {t('evaluation.active.sharedCampaignSections', { scope: scopeLabel })}
        </h4>
      )}
      {data.blocks.map((block, n) =>
        exactReport && !['bridge', 'finance'].includes(block.block) ? null : (
          <RememberedDetails
            preference={`analysis:${block.block}`}
            key={block.block}
            id={
              block.block === 'registry'
                ? registry
                : direct && block.block === 'finance'
                  ? reportFactHash('yandex_rsya', productId, 'finance')
                  : undefined
            }
            className='rounded-lg border border-line'
            data-evaluation-block={block.block}
          >
            <summary className='cursor-pointer px-4 py-3'>
              <span className='flex flex-col gap-0.5'>
                <span className='flex flex-wrap items-center gap-2'>
                  <strong className='text-sm font-medium'>
                    {t('evaluation.active.blockTitle', {
                      n,
                      title: t(`${b}.${block.block}.title`),
                      scope: scopeLabel,
                    })}
                  </strong>
                  <StatusPill status={block.status} />
                </span>
                <span className={note}>{t(`${b}.${block.block}.lead`)}</span>
              </span>
            </summary>
            <div className='flex flex-col gap-3 border-t border-line px-4 py-3 text-sm'>
              <BlockBody
                block={block.block}
                direct={direct}
                checks={data.finance_checks}
                view={view}
                projectId={projectId}
                productId={productId}
                selection={selection}
              />
            </div>
          </RememberedDetails>
        ),
      )}
    </div>
  );
}

function useBlockLayout(k: string) {
  const { t } = useTranslation();
  const table = (
    rows: Cells[] | undefined,
    columns = 'columns',
    empty = 'empty',
  ) => (
    <DataTable
      columns={`${k}.${columns}`}
      empty={`${k}.${empty}`}
      rows={rows}
    />
  );
  const titled = (title: string, lead: string | null, children?: ReactNode) => (
    <section className={card}>
      <h5 className='text-sm font-medium'>{t(title)}</h5>
      {lead && <p className={note}>{t(lead)}</p>}
      {children}
    </section>
  );
  return { table, titled };
}

function SetupBody({
  setup,
}: {
  setup: EvaluationDataView['setup'] | undefined;
}) {
  const { t } = useTranslation();
  const k = `${b}.setup`;
  const { table, titled } = useBlockLayout(k);
  const s = setup;
  return (
    <>
      {titled(
        `${k}.recognized`,
        null,
        <>
          <p className='text-xs'>
            {t(`${k}.counts`, {
              campaigns: s?.campaigns ?? 0,
              groups: s?.groups ?? 0,
              ads: s?.ads ?? 0,
              phrases: s?.phrases ?? 0,
            })}
          </p>
          <p className={note}>{t(`${k}.key`)}</p>
        </>,
      )}
      {table(
        s?.rows.map((r) => [
          r.campaign_id,
          r.campaign_name,
          r.group_id,
          r.group_name,
          r.ad_id,
          r.title,
          `${r.phrase_id} / ${r.phrase}`,
        ]),
      )}
      {s && s.total_rows > s.rows.length && (
        <p className={note}>
          {t(`${k}.more`, { shown: s.rows.length, total: s.total_rows })}
        </p>
      )}
    </>
  );
}

function InputsBody({
  input,
}: {
  input: EvaluationDataView['input'] | undefined;
}) {
  const { t } = useTranslation();
  const k = `${b}.input`;
  const { table, titled } = useBlockLayout(k);
  const loaded = new Set(input?.loaded ?? []);
  const pill = (on: boolean) => (
    <span>
      <StatusPill
        status={on ? 'ready' : 'not_started'}
        label={t(on ? `${k}.loaded` : `${k}.notLoaded`)}
      />
    </span>
  );
  return (
    <>
      {titled(`${k}.goals.title`, `${k}.goals.empty`)}
      <p className={note}>{t(`${k}.types`)}</p>
      <div className='grid gap-2 sm:grid-cols-3'>
        {(['perf', 'query', 'placement'] as const).map((r) => (
          <Fragment key={r}>
            {titled(
              `${k}.reports.${r}.title`,
              `${k}.reports.${r}.lead`,
              <>
                {pill(
                  r === 'placement'
                    ? loaded.has('placement') || loaded.has('search_placement')
                    : loaded.has(r),
                )}
                <p className={note}>{t(`${k}.useImport`)}</p>
              </>,
            )}
          </Fragment>
        ))}
      </div>
      {titled(
        `${k}.structure.title`,
        `${k}.structure.lead`,
        pill(input?.structure_loaded ?? false),
      )}
      {titled(`${k}.snapshots.title`, `${k}.snapshots.lead`)}
      {table(
        input?.snapshots.map((x) => [
          period(x.period_start, x.period_end),
          x.campaign,
          t(`${k}.snapshotStatus.${x.canonical ? 'canonical' : 'kept'}`),
          fmt(x.spend),
          fmt(x.impressions),
          fmt(x.clicks),
          fmt(x.ctr),
          fmt(x.leads),
          fmt(x.cpa),
          x.source,
        ]),
      )}
    </>
  );
}

function BlockBody({
  block,
  direct,
  checks,
  view,
  projectId,
  productId,
  selection,
}: {
  block: EvaluationBlock;
  direct: boolean;
  checks: EvaluationFinanceCheckView[];
  view: EvaluationDataView | undefined;
  projectId: string;
  productId: string | null;
  selection: BusinessSelection;
}) {
  const { t } = useTranslation();
  const k = `${b}.${block}`;
  const { table, titled } = useBlockLayout(k);
  switch (block) {
    case 'registry':
      return <RegistryBody view={view} projectId={projectId} />;
    case 'setup':
      return <SetupBody setup={view?.setup} />;
    case 'input':
      return <InputsBody input={view?.input} />;
    case 'ad':
      return (
        <>
          {table(
            view?.ad_rows.map((r) => [
              r.campaign,
              fmt(r.spend),
              fmt(r.impressions),
              fmt(r.clicks),
              fmt(r.ctr),
              fmt(r.leads),
              fmt(r.cr),
              fmt(r.cpa),
              t(`${k}.statuses.${r.status}`),
            ]),
          )}
          <h5 className='text-sm font-medium'>{t(`${k}.problems`)}</h5>
          <p className={note}>{t(`${k}.note`)}</p>
          {table(
            view?.problems.map((r) => [
              r.campaign,
              t(`evaluation.imports.reportTypes.${r.report_type}`),
              period(r.period_start, r.period_end),
              r.condition || '—',
              fmt(r.spend),
              fmt(r.impressions),
              fmt(r.clicks),
              fmt(r.ctr),
              fmt(r.conversions),
              fmt(r.cr),
              fmt(r.cpa),
              t(`${k}.verdicts.${r.verdict}`),
            ]),
            'problemColumns',
            'problemEmpty',
          )}
        </>
      );
    case 'bridge': {
      const history = table(
        view?.bridge.map((r) => [
          fmtDateTime(r.created_at),
          fmt(r.leads),
          fmt(r.orders),
          fmt(r.lead_to_order),
          fmt(r.spend),
          fmt(r.cac),
          fmt(r.revenue),
          r.source,
        ]),
      );
      if (direct)
        return (
          <>
            <ConfirmedBusiness
              projectId={projectId}
              productId={productId}
              placement='yandex_rsya'
              editable
              selection={selection}
            />
            <details className='border-t border-line pt-3'>
              <summary className='cursor-pointer text-xs text-ink-muted'>
                {t('evaluation.business.fileImportHistory')}
              </summary>
              {history}
            </details>
          </>
        );
      return (
        <>
          {(view?.bridge.length ?? 0) === 0 && (
            <p className={note}>{t(`${k}.none`)}</p>
          )}
          {history}
        </>
      );
    }
    case 'finance':
      return direct ? (
        <ConfirmedBusinessFinance
          projectId={projectId}
          productId={productId}
          selection={selection}
        />
      ) : (
        <FinanceBody checks={checks} view={view} />
      );
    case 'journal':
      return (
        <JournalBody view={view} projectId={projectId} productId={productId} />
      );
    case 'compare':
      return <CompareBody view={view} direct={direct} />;
    case 'decision':
      return (
        <>
          {titled(
            `${k}.perCampaign`,
            null,
            table(
              view?.decisions.map((d) => [
                d.campaign,
                period(d.period_start, d.period_end),
                fmt(d.spend),
                fmt(d.cpa),
                t(`${k}.recommendations.${d.recommendation}`),
              ]),
            ),
          )}
          {direct &&
            view?.decisions
              .filter((d) => d.placement === 'yandex_rsya' && d.report_id)
              .map((d) => (
                <ScopedEconomicDiagnostics
                  key={`${d.campaign_id}:${d.period_start}:${d.period_end}`}
                  projectId={projectId}
                  productId={productId}
                  placement='yandex_rsya'
                  campaignId={d.campaign_id}
                  reportId={d.report_id ?? undefined}
                  start={d.period_start}
                  end={d.period_end}
                />
              ))}
        </>
      );
  }
}

function CompareBody({
  view,
  direct,
}: {
  view: EvaluationDataView | undefined;
  direct: boolean;
}) {
  const { t } = useTranslation();
  const k = `${b}.compare`;
  const { table, titled } = useBlockLayout(k);
  return (
    <>
      {direct && (
        <IterationComparisons rows={view?.iteration_comparisons ?? []} />
      )}
      {titled(
        `${k}.auto`,
        null,
        table(
          view?.compare.map((c) => [
            c.campaign,
            period(c.before_start, c.before_end),
            period(c.after_start, c.after_end),
            `${fmt(c.before_spend)} / ${fmt(c.before_leads)} / ${fmt(c.before_cpa)}`,
            `${fmt(c.after_spend)} / ${fmt(c.after_leads)} / ${fmt(c.after_cpa)}`,
            c.change ? `${fmt(String(Number(c.change) * 100), 1)}%` : '—',
            t(`${k}.conclusions.${c.conclusion}`),
          ]),
        ),
      )}
    </>
  );
}

const FILTERS = ['campaign', 'period', 'type', 'platform'] as const;
type Filter = (typeof FILTERS)[number];

/** «0. Реестр кампаний» with «Кампания / Период / Тип кампании / Платформа» filters over the registered campaigns. */
function RegistryBody({
  view,
  projectId,
}: {
  view: EvaluationDataView | undefined;
  projectId: string;
}) {
  const { t } = useTranslation();
  const k = `${b}.registry`;
  const [filters, setFilters] = useState<Record<Filter, string>>({
    campaign: '',
    period: '',
    type: '',
    platform: '',
  });
  const rows = view?.registry ?? [];
  const key = (f: Filter, r: (typeof rows)[number]): string =>
    f === 'campaign'
      ? r.external_id
      : f === 'period'
        ? period(r.period_start, r.period_end)
        : f === 'type'
          ? r.campaign_type
          : (r.tool ?? '');
  const label = (f: Filter, v: string) =>
    f === 'campaign'
      ? (rows.find((r) => r.external_id === v)?.name ?? v)
      : f === 'platform'
        ? t(`evaluation.tools.${v}.label`)
        : v;
  const options = (f: Filter) => [
    ...new Set(rows.map((r) => key(f, r)).filter((v) => v && v !== '—')),
  ];
  const shown = rows.filter((r) =>
    FILTERS.every((f) => !filters[f] || key(f, r) === filters[f]),
  );
  return (
    <>
      <section className='flex flex-col gap-2 rounded-md border border-line px-3 py-2'>
        <div className='grid gap-2 sm:grid-cols-4'>
          {FILTERS.map((f) => (
            <label key={f} className='flex flex-col gap-1 text-xs font-medium'>
              {t(`${k}.filters.${f}`)}
              <select
                className='rounded-md border border-line bg-surface px-2 py-1.5 text-sm'
                value={filters[f]}
                onChange={(e) =>
                  setFilters({ ...filters, [f]: e.target.value })
                }
              >
                <option value=''>{t(`${k}.all.${f}`)}</option>
                {options(f).map((v) => (
                  <option key={v} value={v}>
                    {label(f, v)}
                  </option>
                ))}
              </select>
            </label>
          ))}
        </div>
        <button
          type='button'
          disabled={FILTERS.every((f) => !filters[f])}
          onClick={() =>
            setFilters({ campaign: '', period: '', type: '', platform: '' })
          }
          className='self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50'
        >
          {t(`${k}.reset`)}
        </button>
      </section>
      <p className={note}>{t(`${k}.note`)}</p>
      <DataTable
        columns={`${k}.columns`}
        empty={`${k}.empty`}
        rows={shown.map((r) => [
          <span key='n' className='flex flex-col'>
            {r.name || '—'}
            <small className='text-ink-muted'>
              {t(`${k}.ids`, { id: r.external_id })}
            </small>
            {r.account_id && (
              <small className='text-ink-muted'>
                {t(`${k}.landings.account`, { account: r.account_id })}
              </small>
            )}
            <RegistryLandings
              key={r.id ?? r.external_id}
              projectId={projectId}
              campaign={r}
            />
          </span>,
          r.tool ? t(`evaluation.tools.${r.tool}.label`) : '—',
          r.campaign_type || '—',
          r.conversion_definition || '—',
          r.status ? t(`${k}.statuses.${r.status}`) : '—',
          t(`${k}.counts`, {
            groups: r.groups,
            ads: r.ads,
            phrases: r.phrases,
            landings: r.landings,
          }),
          r.regions.join(', ') || '—',
          r.last_import_at ? fmtDateTime(r.last_import_at) : '—',
          '—',
          r.source || '—',
        ])}
      />
    </>
  );
}

const KPI = ['cpa', 'cac', 'roas', 'drr'] as const;

/** «5. Финансовая оценка»: the four ratios and ROI from the scope's spend, leads and latest business link. */
function FinanceBody({
  checks,
  view,
}: {
  checks: EvaluationFinanceCheckView[];
  view: EvaluationDataView | undefined;
}) {
  const { t } = useTranslation();
  const k = `${b}.finance`;
  const f = view?.finance;
  return (
    <>
      <div className='grid gap-2 sm:grid-cols-4'>
        {KPI.map((m) => (
          <div key={m} className={card}>
            <span className='text-xs text-ink-muted'>
              {t(`${k}.kpi.${m}.label`)}
            </span>
            <strong className='text-sm font-medium'>
              {f?.[m] ? fmt(f[m]) : t(`${k}.unknown`)}
            </strong>
            <small className={note}>{t(`${k}.kpi.${m}.formula`)}</small>
          </div>
        ))}
      </div>
      <div className={card}>
        <strong className='text-sm font-medium'>
          {f?.ready ? t(`${k}.ready`) : t(`${k}.decision`)}
        </strong>
        <p className={note}>
          {f?.roi ? t(`${k}.roiValue`, { value: fmt(f.roi) }) : t(`${k}.roi`)}
        </p>
      </div>
      <ul className='flex flex-col gap-1'>
        {checks.map((c) => (
          <li
            key={c.check}
            className='flex flex-wrap items-center gap-2 text-xs'
          >
            <StatusPill status={c.status} />
            {t(`${k}.checks.${c.check}`)}
          </li>
        ))}
      </ul>
    </>
  );
}
