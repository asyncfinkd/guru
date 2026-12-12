import { ApprovedComparisons } from "./approved-comparison";
import type {
  EvalImportPreview,
  EvalImportSearchKind,
  EvalImportSheetInput,
  EvalSearchCurrent,
  EvalSearchMetric,
  EvalSearchPanel,
} from "@guru/api-client";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { errorMessage } from "../../lib/api";
import {
  commitImport,
  evaluationDataQuery,
  evaluationKey,
  failureMessages,
  fmt,
  fmtDate,
  fmtDateTime,
  previewImport,
  readImportFile,
} from "./import-api";
import { Notice } from "./import-dialog";
import { searchReportQuery } from "./plan-api";

const s = "evaluation.search";
const btn = "self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
const primary = "rounded-lg bg-ink px-3 py-1.5 text-xs text-surface disabled:opacity-50";
const note = "text-xs text-ink-muted";
const disclosure = "rounded-lg border border-line";
const disclosureSummary = "cursor-pointer px-3 py-2 text-sm font-medium";
const cell = "px-2 py-1";
const PANELS = ["queries", "search"] as const;
const KV: EvalSearchMetric[] = ["spend", "impressions", "clicks", "ctr", "cpc", "conversions", "cpa"];
const ALL: EvalSearchMetric[] = [
  "impressions",
  "clicks",
  "spend",
  "ctr",
  "cpc",
  "conversions",
  "cr",
  "cpa",
  "bounce_rate",
  "direct_revenue",
  "direct_orders",
  "direct_profit",
  "direct_roi",
  "direct_drr",
];
const PAGE = 50;
const WIZARD = "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard";
const SAVE = "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/save-report";
const link = "text-xs font-medium underline underline-offset-2";

/**
 * «Яндекс Директ → Поиск» as the active tool (docs/domain/02-gates-3-5.md «Yandex Direct «Search» workspace»): the
 * «Поисковые запросы» and «Эффективность» panels, each with «Загрузить XLSX», the check before saving, the loaded
 * report with «Уровень анализа», «История загрузок» (any saved revision opens with «Открыть»), «Все показатели» and
 * «Динамика». «Результаты анализа» shows live's texts with the AI call disabled (no AI features, docs/TECH.md).
 */
export function SearchWorkspace({ projectId, productId }: { projectId: string; productId: string | null }) {
  const view = useQuery(evaluationDataQuery(projectId, productId));
  return (
    <div className="flex flex-col gap-3" data-evaluation-search-workspace>
      {PANELS.map((panel) => (
        <Panel
          key={panel}
          projectId={projectId}
          productId={productId}
          kind={panel}
          data={view.data?.search.find((p) => p.kind === panel)}
        />
      ))}
    </div>
  );
}

type Pending = { fileName: string; sheets: EvalImportSheetInput[]; preview: EvalImportPreview };

function Panel({
  projectId,
  productId,
  kind,
  data,
}: {
  projectId: string;
  productId: string | null;
  kind: EvalImportSearchKind;
  data: EvalSearchPanel | undefined;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const fileRef = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [lines, setLines] = useState<{ tone: "ok" | "error"; text: string[] } | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [placement, setPlacement] = useState(false);
  const [revision, setRevision] = useState(false);
  const newest = data?.current ?? null;
  const [opened, setOpened] = useState<string | null>(null);
  const older = opened !== null && newest !== null && opened !== newest.import.id ? opened : null;
  const report = useQuery({ ...searchReportQuery(projectId, productId, older ?? ""), enabled: older !== null });
  const current = older && report.data ? report.data : newest;

  const fail = (file: string, messages: string[]) =>
    setLines({ tone: "error", text: [...messages.map((m) => `${file} — ${m}`), t(`${s}.checkParams`)] });

  const onFile = async (file: File) => {
    setLines(null);
    setPending(null);
    if (!/\.xlsx$/i.test(file.name)) return fail(file.name, [t("evaluation.imports.search.not_xlsx")]);
    setBusy(t(`${s}.checking`));
    try {
      const sheets = await readImportFile(file);
      const preview = await previewImport(projectId, { file_name: file.name, sheets, search_kind: kind });
      if (preview.failure) return fail(file.name, failureMessages(t, preview.failure));
      setPlacement(false);
      setRevision(false);
      setPending({ fileName: file.name, sheets, preview });
    } catch (e) {
      fail(file.name, [errorMessage(e, t("errors.generic"))]);
    } finally {
      setBusy(null);
    }
  };

  const save = async (p: Pending) => {
    setBusy(t(`${s}.saving`));
    try {
      const r = await commitImport(projectId, {
        file_name: p.fileName,
        sheets: p.sheets,
        search_kind: kind,
        placement_confirmed: placement,
        revision_confirmed: revision,
      });
      if (r.failure) {
        fail(p.fileName, failureMessages(t, r.failure));
      } else {
        const duplicate = r.outcome?.kind === "unchanged" || r.outcome?.kind === "skipped";
        setLines({ tone: "ok", text: [t(duplicate ? `${s}.duplicate` : `${s}.saved`)] });
      }
      setPending(null);
      await qc.invalidateQueries({ queryKey: evaluationKey(projectId) });
    } catch (e) {
      fail(p.fileName, [errorMessage(e, t("errors.generic"))]);
    } finally {
      setBusy(null);
    }
  };

  const checked = pending?.preview.report;
  const needsPlacement = checked?.search_proof === "confirmation";
  const needsRevision = (checked?.duplicates ?? 0) > 0;
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-line px-4 py-3" data-search-panel={kind}>
      <header className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <h4 className="text-sm font-semibold">{t(`${s}.panels.${kind}.title`)}</h4>
          <p className={note}>{t(`${s}.panels.${kind}.lead`)}</p>
        </div>
        <span role="status" className={note}>
          {current ? t(`${s}.loaded`) : t(`${s}.notLoaded`)}
        </span>
      </header>
      <input
        ref={fileRef}
        type="file"
        hidden
        accept=".xlsx"
        onChange={(e) => {
          const file = e.target.files?.[0];
          e.target.value = "";
          if (file) void onFile(file);
        }}
      />
      <button type="button" className={btn} disabled={busy !== null} onClick={() => fileRef.current?.click()}>
        {t(`${s}.upload`)}
      </button>
      {busy && (
        <p role="status" className={note}>
          {busy}
        </p>
      )}
      {lines && <Notice tone={lines.tone} lines={lines.text} />}
      {pending && checked && (
        <section className="flex flex-col gap-2 rounded-md border border-line px-3 py-2" data-search-preview>
          <h5 className="text-sm font-medium">{t(`${s}.previewTitle`)}</h5>
          <p className="text-xs">
            {t(`${s}.previewLine`, {
              file: pending.fileName,
              id: checked.entity_ids[0] ?? "",
              from: fmtDate(checked.meta.period_start),
              to: fmtDate(checked.meta.period_end),
              count: checked.rows,
            })}
          </p>
          {needsPlacement && (
            <label className="flex items-start gap-2 text-xs">
              <input type="checkbox" checked={placement} onChange={(e) => setPlacement(e.target.checked)} />
              {t(`${s}.placementConfirm`)}
            </label>
          )}
          {needsRevision && (
            <label className="flex items-start gap-2 text-xs">
              <input type="checkbox" checked={revision} onChange={(e) => setRevision(e.target.checked)} />
              {t(`${s}.revisionConfirm`)}
            </label>
          )}
          <span className="flex gap-2">
            <button
              type="button"
              className={primary}
              disabled={busy !== null || (needsPlacement && !placement)}
              onClick={() => void save(pending)}
            >
              {t(`${s}.importReport`)}
            </button>
            <button type="button" className={btn} onClick={() => setPending(null)}>
              {t(`${s}.cancel`)}
            </button>
          </span>
        </section>
      )}
      {current ? (
        <Loaded
          key={current.import.id}
          panel={data as EvalSearchPanel}
          projectId={projectId}
          productId={productId}
          current={current}
          opening={older !== null && report.isFetching}
          onOpen={setOpened}
        />
      ) : (
        (["history", "metrics", "trend", "analysis"] as const).map((section) => (
          <details key={section} className={disclosure}>
            <summary className={disclosureSummary}>{t(`${s}.sections.${section}`)}</summary>
            <p className={`border-t border-line px-3 py-2 ${note}`}>{t(`${s}.empty`)}</p>
          </details>
        ))
      )}
      <SearchGuide panel={kind} />
    </section>
  );
}

/** The loaded report: its source, «Уровень анализа», the key metrics and the disclosures. */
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
  onOpen: (importId: string) => void;
}) {
  const { t } = useTranslation();
  const [level, setLevel] = useState(0);
  const [page, setPage] = useState(0);
  const lv = current.levels[level] ?? current.levels[0];
  const imp = current.import;
  const section = (key: string, children: ReactNode) => (
    <details className={disclosure}>
      <summary className={disclosureSummary}>{t(`${s}.sections.${key}`)}</summary>
      <div className="flex flex-col gap-2 border-t border-line px-3 py-2 text-xs">{children}</div>
    </details>
  );
  const rows = current.rows.slice(page * PAGE, page * PAGE + PAGE);
  return (
    <div className="flex flex-col gap-2" data-search-loaded>
      <div className="flex flex-col gap-0.5 text-xs">
        <span>{t(`${s}.sourceName`, { name: imp.campaign_name, id: imp.campaign_id })}</span>
        <span className="text-ink-muted">
          {t(`${s}.sourcePeriod`, {
            from: fmtDate(imp.period_start),
            to: fmtDate(imp.period_end),
            account: imp.account_id,
          })}
        </span>
        <span className="text-ink-muted">
          {t(`${s}.sourceFile`, { file: imp.file_name, at: fmtDateTime(imp.created_at) })}
          {imp.superseded && t(`${s}.historical`)}
        </span>
      </div>
      <label className="flex flex-col gap-1 text-xs font-medium">
        {t(`${s}.level`)}
        <select
          className="rounded-md border border-line bg-surface px-2 py-1.5 text-sm"
          value={level}
          onChange={(e) => setLevel(Number(e.target.value))}
        >
          {current.levels.map((l, n) => (
            <option key={n} value={n}>
              {l.group ? t(`${s}.levelGroup`, { id: l.group }) : t(`${s}.levelAll`)}
            </option>
          ))}
        </select>
      </label>
      {lv && (
        <dl className="grid grid-cols-2 gap-2 sm:grid-cols-4" data-search-kv>
          {KV.map((m) => (
            <div key={m} className="rounded-md border border-line px-2 py-1">
              <dt className="text-xs text-ink-muted">{t(`${s}.metricNames.${m}`)}</dt>
              <dd className="text-sm font-medium">{fmt(lv.metrics[m])}</dd>
            </div>
          ))}
        </dl>
      )}
      {section(
        "history",
        <>
          {opening && (
            <p role="status" className={note}>
              {t(`${s}.opening`)}
            </p>
          )}
          <ul className="flex flex-col gap-2">
            {panel.imports.map((i) => (
              <li key={i.id} className="flex flex-wrap items-start justify-between gap-2" data-search-history={i.id}>
                <span className="flex flex-col gap-0.5">
                  <strong className="font-medium">{i.file_name}</strong>
                  <span className="text-ink-muted">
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
                <button type="button" className={btn} disabled={i.id === imp.id} onClick={() => onOpen(i.id)}>
                  {i.id === imp.id ? t(`${s}.opened`) : t(`${s}.open`)}
                </button>
              </li>
            ))}
          </ul>
          <p className={note}>{t(`${s}.noOriginal`)}</p>
        </>,
      )}
      {lv &&
        section(
          "metrics",
          <>
            <dl className="grid grid-cols-2 gap-1 sm:grid-cols-3">
              {ALL.filter((m) => lv.metrics[m] !== undefined).map((m) => (
                <div key={m} className="flex gap-1">
                  <dt className="text-ink-muted">{t(`${s}.metricNames.${m}`)}:</dt>
                  <dd>{fmt(lv.metrics[m])}</dd>
                </div>
              ))}
            </dl>
            {lv.total_used && <p className={note}>{t(`${s}.totalUsed`)}</p>}
            {Object.entries(lv.delta)
              .filter(([, v]) => v !== undefined && Number(v) !== 0)
              .map(([m, v]) => (
                <p key={m} className={note}>
                  {t(`${s}.totalDelta`, { metric: t(`${s}.metricNames.${m}`), value: fmt(v) })}
                </p>
              ))}
            {current.rows_without_query > 0 && (
              <p className={note}>{t(`${s}.rowsWithoutQuery`, { count: current.rows_without_query })}</p>
            )}
            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs">
                <thead>
                  <tr className="border-b border-line text-ink-muted">
                    {current.columns.map((c, n) => (
                      <th key={n} scope="col" className={`${cell} font-medium`}>
                        {c}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {rows.map((r, n) => (
                    <tr key={n} className="border-b border-line">
                      {r.map((c, m) => (
                        <td key={m} className={cell}>
                          {c}
                        </td>
                      ))}
                    </tr>
                  ))}
                  {current.total && (
                    <tr className="font-medium">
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
              <span className="flex items-center gap-2">
                <button type="button" className={btn} disabled={page === 0} onClick={() => setPage(page - 1)}>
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
                  type="button"
                  className={btn}
                  disabled={(page + 1) * PAGE >= current.rows.length}
                  onClick={() => setPage(page + 1)}
                >
                  {t(`${s}.next`)}
                </button>
              </span>
            )}
          </>,
        )}
      {lv &&
        section(
          "trend",
          lv.trend_reason ? (
            <p className={note}>{t(`${s}.trendReasons.${lv.trend_reason}`)}</p>
          ) : (
            <Trend trend={lv.trend} />
          ),
        )}
      {section(
        "analysis",
        <>
          {panel.kind === "search" && <ApprovedComparisons
            projectId={projectId} productId={productId} placement="yandex_search" reportId={imp.id}
          />}
          <button type="button" className={btn} disabled title={t(`${s}.analysisUnavailable`)}>
            {t(`${s}.analyze`)}
          </button>
          <p className={note}>{t(`${s}.analysisPrompt`)}</p>
          <p className={note}>{t(`${s}.analysisUnavailable`)}</p>
        </>,
      )}
    </div>
  );
}

function Trend({ trend }: { trend: EvalSearchCurrent["levels"][number]["trend"] }) {
  const { t } = useTranslation();
  const heads = t(`${s}.trendColumns`, { returnObjects: true }) as string[];
  return (
    <table className="w-full text-left text-xs">
      <thead>
        <tr className="border-b border-line text-ink-muted">
          {heads.map((h) => (
            <th key={h} scope="col" className={`${cell} font-medium`}>
              {h}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {trend.map((d) => (
          <tr key={d.metric} className="border-b border-line last:border-0">
            <td className={cell}>{t(`${s}.metricNames.${d.metric}`)}</td>
            <td className={cell}>{fmt(d.before)}</td>
            <td className={cell}>{fmt(d.after)}</td>
            <td className={cell}>{fmt(d.absolute)}</td>
            <td className={cell}>{d.relative ? fmt(String(Number(d.relative) * 100), 1) : "—"}</td>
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
    <details className="rounded-md border border-line">
      <summary className="cursor-pointer px-3 py-2 text-xs font-medium">{t(title)}</summary>
      <div className="flex flex-col gap-2 border-t border-line px-3 py-2 text-xs">{children}</div>
    </details>
  );
  return (
    <details className={disclosure}>
      <summary className={disclosureSummary}>{t(`${g}.title`)}</summary>
      <div className="flex flex-col gap-2 border-t border-line px-3 py-2">
        {part(
          `${g}.what`,
          <>
            <p>{t(`${g}.open`, { template: t(`${s}.panels.${panel}.template`) })}</p>
            <p>{t(`${g}.period`)}</p>
          </>,
        )}
        {part(
          `${g}.where`,
          <>
            <p>{t(`${g}.filter`)}</p>
            <p>{t(`${s}.panels.${panel}.slice`)}</p>
            <p className="flex flex-wrap gap-x-1">
              <a href={WIZARD} target="_blank" rel="noopener noreferrer" className={link}>
                {t(`${g}.wizard`)}
              </a>
              <span aria-hidden="true">·</span>
              <a href={SAVE} target="_blank" rel="noopener noreferrer" className={link}>
                {t(`${g}.save`)}
              </a>
            </p>
          </>,
        )}
        {part(`${g}.check`, <p>{t(`${g}.reconcile`)}</p>)}
      </div>
    </details>
  );
}
