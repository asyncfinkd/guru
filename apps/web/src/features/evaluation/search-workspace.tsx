import { businessFactTarget, reportFactHash } from './active-tool';
import { ApprovedComparisons } from './approved-comparison';
import type {
  EvalImportPreview,
  EvalImportSearchKind,
  EvalImportSheetInput,
  EvalSearchCurrent,
  EvalSearchImport,
  EvalSearchMetric,
  EvalSearchPanel,
  EvaluationDataView,
  Schemas,
} from '@guru/api-client';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { type ReactNode, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { errorMessage } from '../../lib/api';
import {
  ConfirmedBusiness,
  ConfirmedBusinessFinance,
  ScopedEconomicDiagnostics,
} from './confirmed-business';
import { useBusinessSelection } from './business-selection';
import { SearchDirectGoals } from './direct-goal-facts';
import {
  commitImport,
  evaluationDataQuery,
  failureMessages,
  fmt,
  fmtDate,
  fmtDateTime,
  previewImport,
  readImportFile,
} from './import-api';
import { Notice } from './import-dialog';
import { searchReportQuery } from './plan-api';

const s = 'evaluation.search';
const btn =
  'self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';
const primary =
  'rounded-lg bg-ink px-3 py-1.5 text-xs text-surface disabled:opacity-50';
const note = 'text-xs text-ink-muted';
const disclosure = 'rounded-lg border border-line';
const disclosureSummary = 'cursor-pointer px-3 py-2 text-sm font-medium';
const cell = 'px-2 py-1';
const PANELS = ['queries', 'search'] as const;
const KV: EvalSearchMetric[] = [
  'spend',
  'impressions',
  'clicks',
  'ctr',
  'cpc',
  'conversions',
  'cpa',
];
const ALL: EvalSearchMetric[] = [
  'impressions',
  'clicks',
  'spend',
  'ctr',
  'cpc',
  'conversions',
  'cr',
  'cpa',
  'bounce_rate',
  'direct_revenue',
  'direct_orders',
  'direct_profit',
  'direct_roi',
  'direct_drr',
];
const PAGE = 50;
const WIZARD =
  'https://yandex.ru/support/direct/ru/statistics/new-reports-wizard';
const SAVE =
  'https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/save-report';
const link = 'text-xs font-medium underline underline-offset-2';

function searchCampaignChoices(panels: EvalSearchPanel[]) {
  const campaigns = new Map<string, EvalSearchImport>();
  for (const panel of panels) {
    for (const item of panel.imports) {
      if (
        item.from_api &&
        !item.superseded &&
        item.registry_campaign_id &&
        !campaigns.has(item.registry_campaign_id)
      ) {
        campaigns.set(item.registry_campaign_id, item);
      }
    }
  }
  const both = [...campaigns.keys()].find((id) =>
    PANELS.every((kind) =>
      panels.some(
        (p) =>
          p.kind === kind &&
          p.imports.some(
            (item) => item.registry_campaign_id === id && !item.superseded,
          ),
      ),
    ),
  );
  const defaultCampaign = panels.every(
    (panel) => !panel.current || panel.current.import.from_api,
  )
    ? (both ?? '')
    : '';
  return { campaigns, defaultCampaign };
}

/**
 * «Яндекс Директ → Поиск» as the active tool (docs/domain/02-gates-3-5.md «Yandex Direct «Search» workspace»): the
 * «Поисковые запросы» and «Эффективность» panels, each with «Загрузить XLSX», the check before saving, the loaded
 * report with «Уровень анализа», «История загрузок» (any saved revision opens with «Открыть»), «Все показатели» and
 * «Динамика». «Результаты анализа» shows live's texts with the AI call disabled (no AI features, docs/TECH.md).
 */
export function SearchWorkspace({
  projectId,
  productId,
  exactReport,
}: {
  projectId: string;
  productId: string | null;
  exactReport?: Schemas['EvalExactDirectReport'];
}) {
  const { t } = useTranslation();
  const view = useQuery(evaluationDataQuery(projectId, productId));
  const [selected, setSelected] = useState('');
  const panels = view.data?.search ?? [];
  const { campaigns, defaultCampaign } = searchCampaignChoices(panels);
  const linked = businessFactTarget(window.location.hash.slice(1));
  const linkedCampaign =
    linked?.tool === 'yandex_search' && linked.productId === (productId ?? '')
      ? linked.campaignId
      : '';
  const campaignId =
    exactReport?.campaign_id ?? (selected || linkedCampaign || defaultCampaign);
  const activeCampaign = campaignId === 'latest' ? '' : campaignId;
  const selection = useBusinessSelection({
    projectId,
    productId,
    placement: 'yandex_search',
    campaignId: activeCampaign || null,
    exactReport,
  });
  return (
    <div className='flex flex-col gap-3' data-evaluation-search-workspace>
      {!exactReport && (
        <SearchCampaignPicker
          campaigns={campaigns}
          campaignId={campaignId}
          onSelect={(id) => {
            if (selection.confirmChange()) setSelected(id);
          }}
        />
      )}
      {!exactReport && (
        <>
          <SearchDirectGoals data={view.data} campaign={activeCampaign} />
          <SearchGalleryFacts data={view.data} campaign={activeCampaign} />
          {PANELS.map((panel) => (
            <Panel
              key={`${panel}:${campaignId}`}
              projectId={projectId}
              productId={productId}
              kind={panel}
              campaignId={activeCampaign || null}
              data={panels.find((p) => p.kind === panel)}
            />
          ))}
        </>
      )}
      <RememberedDetails
        preference='evaluation-search:business'
        className={disclosure}
      >
        <summary className={disclosureSummary}>
          {t('evaluation.business.title')}
        </summary>
        <div className='border-t border-line p-3'>
          <ConfirmedBusiness
            projectId={projectId}
            productId={productId}
            placement='yandex_search'
            selection={selection}
            editable
          />
        </div>
      </RememberedDetails>
      <RememberedDetails
        id={reportFactHash('yandex_search', productId, 'finance')}
        preference='evaluation-search:finance'
        className={disclosure}
      >
        <summary className={disclosureSummary}>
          {t('evaluation.blocks.finance.title')}
        </summary>
        <div className='border-t border-line p-3'>
          <ConfirmedBusinessFinance
            projectId={projectId}
            productId={productId}
            selection={selection}
          />
        </div>
      </RememberedDetails>
    </div>
  );
}

function SearchCampaignPicker({
  campaigns,
  campaignId,
  onSelect,
}: {
  campaigns: Map<string, EvalSearchImport>;
  campaignId: string;
  onSelect: (id: string) => void;
}) {
  const { t } = useTranslation();
  const unavailable =
    campaignId && campaignId !== 'latest' && !campaigns.has(campaignId);
  if (campaigns.size <= 1 && !unavailable) return null;
  return (
    <label className='flex flex-col gap-1 text-xs font-medium'>
      {t(`${s}.apiCampaign`)}
      <select
        className='rounded border border-line bg-surface px-2 py-1'
        value={campaignId || 'latest'}
        onChange={(e) => onSelect(e.target.value)}
      >
        <option value='latest'>{t(`${s}.latestReports`)}</option>
        {unavailable && <option value={campaignId}>{campaignId}</option>}
        {[...campaigns].map(([id, item]) => (
          <option key={id} value={id}>
            {item.campaign_name || item.campaign_id} · {item.account_id} · №{' '}
            {item.campaign_id}
          </option>
        ))}
      </select>
    </label>
  );
}

function SearchGalleryFacts({
  data,
  campaign,
}: {
  data: EvaluationDataView | undefined;
  campaign: string;
}) {
  const { t } = useTranslation();
  const k = 'evaluation.directGallery';
  const search = data?.tools?.find((item) => item.tool === 'yandex_search');
  const observations = (search?.observations ?? []).filter(
    (row) => !campaign || row.campaign_id === campaign,
  );
  if (!search) return null;
  return (
    <RememberedDetails
      preference='evaluation-search:gallery'
      className={disclosure}
    >
      <summary className={disclosureSummary}>{t(`${k}.title`)}</summary>
      {observations.length === 0 && (
        <p className='border-t border-line p-3 text-xs text-ink-muted'>
          {t(`${k}.unavailable`)}
        </p>
      )}
      <ul className='flex flex-col gap-2 border-t border-line p-3 text-xs'>
        {observations.map((row) => {
          const fact = row.direct_gallery;
          return (
            <li
              key={JSON.stringify([
                row.campaign_id,
                row.period_start,
                row.period_end,
                row.conversion_definition,
              ])}
            >
              <p className='font-medium'>
                {row.campaign} · {row.external_id}
              </p>
              <p className='text-ink-muted'>
                {fmtDate(row.period_start)} — {fmtDate(row.period_end)}
              </p>
              <p>
                {fact
                  ? t(`${k}.metrics`, {
                      impressions: fmt(String(fact.impressions), 0),
                      clicks: fmt(String(fact.clicks), 0),
                      spend: fmt(fact.spend),
                      currency: row.currency,
                    })
                  : t(`${k}.unavailable`)}
              </p>
            </li>
          );
        })}
      </ul>
    </RememberedDetails>
  );
}

type Pending = {
  fileName: string;
  sheets: EvalImportSheetInput[];
  preview: EvalImportPreview;
};

function SearchReportImport({
  projectId,
  kind,
}: {
  projectId: string;
  kind: EvalImportSearchKind;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const fileRef = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [lines, setLines] = useState<{
    tone: 'ok' | 'error';
    text: string[];
  } | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [placement, setPlacement] = useState(false);
  const [revision, setRevision] = useState(false);
  const fail = (file: string, messages: string[]) =>
    setLines({
      tone: 'error',
      text: [...messages.map((m) => `${file} — ${m}`), t(`${s}.checkParams`)],
    });

  const onFile = async (file: File) => {
    setLines(null);
    setPending(null);
    if (!/\.xlsx$/i.test(file.name))
      return fail(file.name, [t('evaluation.imports.search.not_xlsx')]);
    setBusy(t(`${s}.checking`));
    try {
      const sheets = await readImportFile(file);
      const preview = await previewImport(projectId, {
        file_name: file.name,
        sheets,
        search_kind: kind,
      });
      if (preview.failure)
        return fail(file.name, failureMessages(t, preview.failure));
      setPlacement(false);
      setRevision(false);
      setPending({ fileName: file.name, sheets, preview });
    } catch (e) {
      fail(file.name, [errorMessage(e, t('errors.generic'))]);
    } finally {
      setBusy(null);
    }
  };

  const save = async (p: Pending) => {
    setBusy(t(`${s}.saving`));
    try {
      const r = await commitImport(qc, projectId, {
        file_name: p.fileName,
        sheets: p.sheets,
        search_kind: kind,
        placement_confirmed: placement,
        revision_confirmed: revision,
      });
      if (r.failure) {
        fail(p.fileName, failureMessages(t, r.failure));
      } else {
        const duplicate =
          r.outcome?.kind === 'unchanged' || r.outcome?.kind === 'skipped';
        setLines({
          tone: 'ok',
          text: [t(duplicate ? `${s}.duplicate` : `${s}.saved`)],
        });
      }
      setPending(null);
    } catch (e) {
      fail(p.fileName, [errorMessage(e, t('errors.generic'))]);
    } finally {
      setBusy(null);
    }
  };

  const checked = pending?.preview.report;
  const needsPlacement = checked?.search_proof === 'confirmation';
  const needsRevision = (checked?.duplicates ?? 0) > 0;
  return (
    <>
      <input
        ref={fileRef}
        type='file'
        hidden
        accept='.xlsx'
        onChange={(e) => {
          const file = e.target.files?.[0];
          e.target.value = '';
          if (file) void onFile(file);
        }}
      />
      <button
        type='button'
        className={btn}
        disabled={busy !== null}
        onClick={() => fileRef.current?.click()}
      >
        {t(`${s}.upload`)}
      </button>
      {busy && (
        <p role='status' className={note}>
          {busy}
        </p>
      )}
      {lines && <Notice tone={lines.tone} lines={lines.text} />}
      {pending && checked && (
        <section
          className='flex flex-col gap-2 rounded-md border border-line px-3 py-2'
          data-search-preview
        >
          <h5 className='text-sm font-medium'>{t(`${s}.previewTitle`)}</h5>
          <p className='text-xs'>
            {t(`${s}.previewLine`, {
              file: pending.fileName,
              id: checked.entity_ids[0] ?? '',
              from: fmtDate(checked.meta.period_start),
              to: fmtDate(checked.meta.period_end),
              count: checked.rows,
            })}
          </p>
          {needsPlacement && (
            <label className='flex items-start gap-2 text-xs'>
              <input
                type='checkbox'
                checked={placement}
                onChange={(e) => setPlacement(e.target.checked)}
              />
              {t(`${s}.placementConfirm`)}
            </label>
          )}
          {needsRevision && (
            <label className='flex items-start gap-2 text-xs'>
              <input
                type='checkbox'
                checked={revision}
                onChange={(e) => setRevision(e.target.checked)}
              />
              {t(`${s}.revisionConfirm`)}
            </label>
          )}
          <span className='flex gap-2'>
            <button
              type='button'
              className={primary}
              disabled={busy !== null || (needsPlacement && !placement)}
              onClick={() => void save(pending)}
            >
              {t(`${s}.importReport`)}
            </button>
            <button
              type='button'
              className={btn}
              onClick={() => setPending(null)}
            >
              {t(`${s}.cancel`)}
            </button>
          </span>
        </section>
      )}
    </>
  );
}

function sameSearchImport(
  left: EvalSearchImport | null | undefined,
  right: EvalSearchImport | null | undefined,
) {
  return (
    !!left &&
    !!right &&
    left.id === right.id &&
    left.registry_campaign_id === right.registry_campaign_id
  );
}

function previousSearchReport(
  campaignId: string | null,
  opened: EvalSearchImport | null,
  newest: EvalSearchCurrent | null,
) {
  if (!opened) return null;
  if (campaignId && newest?.import.registry_campaign_id !== campaignId)
    return null;
  return newest;
}

function useSelectedSearchReport(
  projectId: string,
  productId: string | null,
  data: EvalSearchPanel | undefined,
  campaignId: string | null,
) {
  const newest = data?.current ?? null;
  const [opened, setOpened] = useState<EvalSearchImport | null>(null);
  const preferred = campaignId
    ? data?.imports.find(
        (i) => i.registry_campaign_id === campaignId && !i.superseded,
      )
    : newest?.import;
  const target = opened ?? preferred;
  const matchesNewest = sameSearchImport(target, newest?.import);
  const needsReport = !!target && !matchesNewest;
  const report = useQuery({
    ...searchReportQuery(
      projectId,
      productId,
      target?.id ?? '',
      target?.registry_campaign_id ?? null,
    ),
    enabled: needsReport,
  });
  const opening = needsReport && report.isFetching;
  const historyFallback = previousSearchReport(campaignId, opened, newest);
  const current = matchesNewest
    ? newest
    : target
      ? (report.data ?? historyFallback)
      : null;

  return {
    current,
    opening,
    hasTarget: !!target,
    report: {
      error: report.error,
      isError: needsReport && report.isError,
    },
    setOpened,
  };
}

function Panel({
  projectId,
  productId,
  kind,
  data,
  campaignId,
}: {
  projectId: string;
  productId: string | null;
  kind: EvalImportSearchKind;
  data: EvalSearchPanel | undefined;
  campaignId: string | null;
}) {
  const { t } = useTranslation();
  const { current, opening, hasTarget, report, setOpened } =
    useSelectedSearchReport(projectId, productId, data, campaignId);
  return (
    <section
      className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'
      data-search-panel={kind}
    >
      <header className='flex flex-wrap items-start justify-between gap-2'>
        <div>
          <h4 className='text-sm font-semibold'>
            {t(`${s}.panels.${kind}.title`)}
          </h4>
          <p className={note}>{t(`${s}.panels.${kind}.lead`)}</p>
        </div>
        <span role='status' className={note}>
          {t(`${s}.${opening ? 'opening' : current ? 'loaded' : 'notLoaded'}`)}
        </span>
      </header>
      <SearchReportImport projectId={projectId} kind={kind} />
      {report.isError && (
        <p role='alert' className='text-xs text-danger'>
          {errorMessage(report.error, t('errors.generic'))}
        </p>
      )}
      {current ? (
        <Loaded
          key={`${current.import.id}:${current.import.registry_campaign_id ?? ''}`}
          panel={{
            ...(data as EvalSearchPanel),
            imports: (data?.imports ?? []).filter(
              (item) => !campaignId || item.registry_campaign_id === campaignId,
            ),
          }}
          projectId={projectId}
          productId={productId}
          current={current}
          opening={opening}
          onOpen={setOpened}
        />
      ) : (
        !report.isError &&
        (['history', 'metrics', 'trend', 'analysis'] as const).map(
          (section) => (
            <RememberedDetails
              id={
                kind === 'search' && section === 'history'
                  ? reportFactHash('yandex_search', productId, 'history')
                  : undefined
              }
              preference={`search-section:${section}`}
              key={section}
              className={disclosure}
            >
              <summary className={disclosureSummary}>
                {t(`${s}.sections.${section}`)}
              </summary>
              <p className={`border-t border-line px-3 py-2 ${note}`}>
                {t(`${s}.${hasTarget ? 'opening' : 'empty'}`)}
              </p>
            </RememberedDetails>
          ),
        )
      )}
      <SearchGuide panel={kind} />
    </section>
  );
}

/** The loaded report: its source, «Уровень анализа», the key metrics and the disclosures. */
function SearchReportSource({ report: imp }: { report: EvalSearchImport }) {
  const { t } = useTranslation();
  const partial = imp.requested_period_end && imp.period_end;
  return (
    <div className='flex flex-col gap-0.5 text-xs'>
      <span>
        {t(`${s}.sourceName`, {
          name: imp.campaign_name,
          id: imp.campaign_id,
        })}
      </span>
      <span className='text-ink-muted'>
        {t(`${s}.sourcePeriod`, {
          from: fmtDate(imp.period_start),
          to: fmtDate(imp.period_end),
          account: imp.account_id,
        })}
      </span>
      {partial && (
        <span className='text-status-work'>
          {t(`${s}.partialApiPeriod`, {
            from: fmtDate(imp.period_start),
            through: fmtDate(imp.period_end),
            end: fmtDate(imp.requested_period_end),
          })}
        </span>
      )}
      <span className='text-ink-muted'>
        {t(`${s}.sourceFile`, {
          file: imp.file_name,
          at: fmtDateTime(imp.created_at),
        })}
        {imp.superseded && t(`${s}.historical`)}
      </span>
    </div>
  );
}

function Loaded({
  panel,
  projectId,
  productId,
  current,
  opening,
  onOpen,
}: {
  panel: EvalSearchPanel;
  projectId: string;
  productId: string | null;
  current: EvalSearchCurrent;
  opening: boolean;
  onOpen: (item: EvalSearchImport) => void;
}) {
  const { t } = useTranslation();
  const [level, setLevel] = useState(0);
  const [page, setPage] = useState(0);
  const lv = current.levels[level] ?? current.levels[0];
  const imp = current.import;
  const partial = imp.requested_period_end && imp.period_end;
  const sameEntry = (item: EvalSearchImport) =>
    item.id === imp.id &&
    item.registry_campaign_id === imp.registry_campaign_id;

  const section = (key: string, children: ReactNode) => (
    <RememberedDetails
      id={
        panel.kind === 'search' && key === 'history'
          ? reportFactHash('yandex_search', productId, 'history')
          : undefined
      }
      preference='search-workspace:Loaded'
      className={disclosure}
    >
      <summary className={disclosureSummary}>
        {t(`${s}.sections.${key}`)}
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-2 text-xs'>
        {children}
      </div>
    </RememberedDetails>
  );
  const rows = current.rows.slice(page * PAGE, page * PAGE + PAGE);
  return (
    <div className='flex flex-col gap-2' data-search-loaded>
      <SearchReportSource report={imp} />
      <label className='flex flex-col gap-1 text-xs font-medium'>
        {t(`${s}.level`)}
        <select
          className='rounded-md border border-line bg-surface px-2 py-1.5 text-sm'
          value={level}
          onChange={(e) => setLevel(Number(e.target.value))}
        >
          {current.levels.map((l, n) => (
            <option key={n} value={n}>
              {l.group
                ? t(`${s}.levelGroup`, { id: l.group })
                : t(`${s}.levelAll`)}
            </option>
          ))}
        </select>
      </label>
      {lv && (
        <dl className='grid grid-cols-2 gap-2 sm:grid-cols-4' data-search-kv>
          {KV.map((m) => (
            <div key={m} className='rounded-md border border-line px-2 py-1'>
              <dt className='text-xs text-ink-muted'>
                {t(`${s}.metricNames.${m}`)}
              </dt>
              <dd className='text-sm font-medium'>{fmt(lv.metrics[m])}</dd>
            </div>
          ))}
        </dl>
      )}
      {section(
        'history',
        <>
          {opening && (
            <p role='status' className={note}>
              {t(`${s}.opening`)}
            </p>
          )}
          <ul className='flex flex-col gap-2'>
            {panel.imports.map((i) => (
              <li
                key={`${i.id}:${i.registry_campaign_id ?? ''}`}
                className='flex flex-wrap items-start justify-between gap-2'
                data-search-history={i.id}
              >
                <span className='flex flex-col gap-0.5'>
                  <strong className='font-medium'>{i.file_name}</strong>
                  <span className='text-ink-muted'>
                    {t(`${s}.historyMeta`, {
                      account: i.account_id,
                      id: i.campaign_id,
                      from: fmtDate(i.period_start),
                      to: fmtDate(i.period_end),
                      at: fmtDateTime(i.created_at),
                    })}
                    {i.superseded && t(`${s}.archive`)}
                  </span>
                </span>
                <button
                  type='button'
                  className={btn}
                  disabled={sameEntry(i)}
                  onClick={() => onOpen(i)}
                >
                  {sameEntry(i) ? t(`${s}.opened`) : t(`${s}.open`)}
                </button>
              </li>
            ))}
          </ul>
          <p className={note}>{t(`${s}.noOriginal`)}</p>
        </>,
      )}
      {lv &&
        section(
          'metrics',
          <SearchReportMetrics
            lv={lv}
            current={current}
            rows={rows}
            page={page}
            setPage={setPage}
          />,
        )}
      {lv &&
        section(
          'trend',
          lv.trend_reason ? (
            <p className={note}>{t(`${s}.trendReasons.${lv.trend_reason}`)}</p>
          ) : (
            <Trend trend={lv.trend} />
          ),
        )}
      {section(
        'analysis',
        <>
          {imp.from_api && lv && (
            <dl className='grid grid-cols-2 gap-2 sm:grid-cols-4'>
              {(['impressions', 'clicks', 'spend', 'conversions'] as const).map(
                (metric) => (
                  <div key={metric}>
                    <dt className={note}>{t(`${s}.metricNames.${metric}`)}</dt>
                    <dd>{fmt(lv.metrics[metric])}</dd>
                  </div>
                ),
              )}
            </dl>
          )}
          {partial && (
            <p className='text-status-work'>
              {t(`${s}.partialApiPeriod`, {
                from: fmtDate(imp.period_start),
                through: fmtDate(imp.period_end),
                end: fmtDate(imp.requested_period_end),
              })}
            </p>
          )}
          <SearchReportComparison
            kind={panel.kind}
            partial={!!partial}
            projectId={projectId}
            productId={productId}
            report={imp}
          />
          <button
            type='button'
            className={btn}
            disabled
            title={t(`${s}.analysisUnavailable`)}
          >
            {t(`${s}.analyze`)}
          </button>
          <p className={note}>{t(`${s}.analysisPrompt`)}</p>
          <p className={note}>{t(`${s}.analysisUnavailable`)}</p>
        </>,
      )}
    </div>
  );
}

function SearchReportComparison({
  kind,
  partial,
  projectId,
  productId,
  report,
}: {
  kind: EvalImportSearchKind;
  partial: boolean;
  projectId: string;
  productId: string | null;
  report: EvalSearchImport;
}) {
  if (kind !== 'search' || partial) return null;
  return (
    <>
      {(!report.from_api || productId === null) && (
        <ApprovedComparisons
          projectId={projectId}
          productId={productId}
          placement='yandex_search'
          reportId={report.id}
        />
      )}
      <ScopedEconomicDiagnostics
        projectId={projectId}
        productId={productId}
        placement='yandex_search'
        reportId={report.id}
      />
    </>
  );
}

function SearchReportMetrics({
  lv,
  current,
  rows,
  page,
  setPage,
}: {
  lv: EvalSearchCurrent['levels'][number];
  current: EvalSearchCurrent;
  rows: string[][];
  page: number;
  setPage: import('react').Dispatch<import('react').SetStateAction<number>>;
}) {
  const { t } = useTranslation();
  return (
    <>
      <dl className='grid grid-cols-2 gap-1 sm:grid-cols-3'>
        {ALL.filter((m) => lv.metrics[m] !== undefined).map((m) => (
          <div key={m} className='flex gap-1'>
            <dt className='text-ink-muted'>{t(`${s}.metricNames.${m}`)}:</dt>
            <dd>{fmt(lv.metrics[m])}</dd>
          </div>
        ))}
      </dl>
      {lv.total_used && <p className={note}>{t(`${s}.totalUsed`)}</p>}
      {Object.entries(lv.delta)
        .filter(([, v]) => v !== undefined && Number(v) !== 0)
        .map(([m, v]) => (
          <p key={m} className={note}>
            {t(`${s}.totalDelta`, {
              metric: t(`${s}.metricNames.${m}`),
              value: fmt(v),
            })}
          </p>
        ))}
      {current.rows_without_query > 0 && (
        <p className={note}>
          {t(`${s}.rowsWithoutQuery`, {
            count: current.rows_without_query,
          })}
        </p>
      )}
      <div className='overflow-x-auto'>
        <table className='w-full text-left text-xs'>
          <thead>
            <tr className='border-b border-line text-ink-muted'>
              {current.columns.map((c, n) => (
                <th key={n} scope='col' className={`${cell} font-medium`}>
                  {c}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.map((r, n) => (
              <tr key={n} className='border-b border-line'>
                {r.map((c, m) => (
                  <td key={m} className={cell}>
                    {c}
                  </td>
                ))}
              </tr>
            ))}
            {current.total && (
              <tr className='font-medium'>
                {current.total.map((c, m) => (
                  <td key={m} className={cell}>
                    {c}
                  </td>
                ))}
              </tr>
            )}
          </tbody>
        </table>
      </div>
      {current.rows.length > PAGE && (
        <span className='flex items-center gap-2'>
          <button
            type='button'
            className={btn}
            disabled={page === 0}
            onClick={() => setPage(page - 1)}
          >
            {t(`${s}.prev`)}
          </button>
          <span className={note}>
            {t(`${s}.page`, {
              from: page * PAGE + 1,
              to: Math.min(current.rows.length, (page + 1) * PAGE),
              total: current.rows.length,
            })}
          </span>
          <button
            type='button'
            className={btn}
            disabled={(page + 1) * PAGE >= current.rows.length}
            onClick={() => setPage(page + 1)}
          >
            {t(`${s}.next`)}
          </button>
        </span>
      )}
    </>
  );
}

function Trend({
  trend,
}: {
  trend: EvalSearchCurrent['levels'][number]['trend'];
}) {
  const { t } = useTranslation();
  const heads = t(`${s}.trendColumns`, { returnObjects: true }) as string[];
  return (
    <table className='w-full text-left text-xs'>
      <thead>
        <tr className='border-b border-line text-ink-muted'>
          {heads.map((h) => (
            <th key={h} scope='col' className={`${cell} font-medium`}>
              {h}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {trend.map((d) => (
          <tr key={d.metric} className='border-b border-line last:border-0'>
            <td className={cell}>{t(`${s}.metricNames.${d.metric}`)}</td>
            <td className={cell}>{fmt(d.before)}</td>
            <td className={cell}>{fmt(d.after)}</td>
            <td className={cell}>{fmt(d.absolute)}</td>
            <td className={cell}>
              {d.relative ? fmt(String(Number(d.relative) * 100), 1) : '—'}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** «Как получить отчёт» of a Search panel: the saved Direct template, where to export it, what to reconcile. */
function SearchGuide({ panel }: { panel: EvalImportSearchKind }) {
  const { t } = useTranslation();
  const g = `${s}.guide`;
  const part = (title: string, children: ReactNode) => (
    <RememberedDetails
      preference='search-workspace:SearchGuide'
      className='rounded-md border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 text-xs font-medium'>
        {t(title)}
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-2 text-xs'>
        {children}
      </div>
    </RememberedDetails>
  );
  return (
    <RememberedDetails
      preference='search-workspace:SearchGuide:2'
      className={disclosure}
    >
      <summary className={disclosureSummary}>{t(`${g}.title`)}</summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-2'>
        {part(
          `${g}.what`,
          <>
            <p>
              {t(`${g}.open`, { template: t(`${s}.panels.${panel}.template`) })}
            </p>
            <p>{t(`${g}.period`)}</p>
          </>,
        )}
        {part(
          `${g}.where`,
          <>
            <p>{t(`${g}.filter`)}</p>
            <p>{t(`${s}.panels.${panel}.slice`)}</p>
            <p className='flex flex-wrap gap-x-1'>
              <a
                href={WIZARD}
                target='_blank'
                rel='noopener noreferrer'
                className={link}
              >
                {t(`${g}.wizard`)}
              </a>
              <span aria-hidden='true'>·</span>
              <a
                href={SAVE}
                target='_blank'
                rel='noopener noreferrer'
                className={link}
              >
                {t(`${g}.save`)}
              </a>
            </p>
          </>,
        )}
        {part(`${g}.check`, <p>{t(`${g}.reconcile`)}</p>)}
      </div>
    </RememberedDetails>
  );
}
