import type {
  EvaluationBlock,
  EvaluationBlockView,
  EvaluationDataView,
  EvaluationFinanceCheckView,
  EvaluationGate3Source,
} from "@guru/api-client";
import { Fragment, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { StatusPill } from "../starting-point/status-pill";
import { fmt, fmtDate, fmtDateTime } from "./import-api";
import { JournalBody } from "./journal";
import { RegistryLandings } from "./registry-landings";

const b = "evaluation.blocks";
const card = "flex flex-col gap-1 rounded-md border border-line px-3 py-2";
const note = "text-xs text-ink-muted";
const cell = "px-2 py-1.5";

/** What the active card's «Аналитические разделы» read from the API. */
export type AnalysisData = {
  blocks: EvaluationBlockView[];
  finance_checks: EvaluationFinanceCheckView[];
  gate3_sources: EvaluationGate3Source[];
};

type Cells = ReactNode[];

/** A table with its live header; without rows, the empty-state row live shows before any import. */
export function DataTable({ columns, empty, rows }: { columns: string; empty: string; rows?: Cells[] }) {
  const { t } = useTranslation();
  const heads = t(columns, { returnObjects: true }) as string[];
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-left text-xs">
        <thead>
          <tr className="border-b border-line text-ink-muted uppercase">
            {heads.map((h) => (
              <th key={h} scope="col" className={`${cell} font-medium`}>
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows && rows.length > 0 ? (
            rows.map((r, n) => (
              <tr key={n} className="border-b border-line last:border-0">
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

const period = (start: string | null | undefined, end: string | null | undefined) =>
  start || end ? `${fmtDate(start)} — ${fmtDate(end)}` : "—";

/**
 * «Аналитические разделы» (docs/domain/02-gates-3-5.md «Active tool», «Nine blocks»): «0. Реестр кампаний · …» …
 * «8. Финальное решение · …», each with its status and lead line, filled from the scope's imported data (else the
 * empty state live shows before any import).
 */
export function AnalysisBlocks({
  data,
  view,
  scope,
  projectId,
  productId,
}: {
  data: AnalysisData;
  view: EvaluationDataView | undefined;
  scope: "company" | "product";
  projectId: string;
  productId: string | null;
}) {
  const { t } = useTranslation();
  return (
    <div role="group" aria-label={t("evaluation.active.sections")} className="flex flex-col gap-2">
      {data.blocks.map((block, n) => (
        <details key={block.block} className="rounded-lg border border-line" data-evaluation-block={block.block}>
          <summary className="cursor-pointer px-4 py-3">
            <span className="flex flex-col gap-0.5">
              <span className="flex flex-wrap items-center gap-2">
                <strong className="text-sm font-medium">
                  {t("evaluation.active.blockTitle", {
                    n,
                    title: t(`${b}.${block.block}.title`),
                    scope: t(`evaluation.active.scope.${scope}`),
                  })}
                </strong>
                <StatusPill status={block.status} />
              </span>
              <span className={note}>{t(`${b}.${block.block}.lead`)}</span>
            </span>
          </summary>
          <div className="flex flex-col gap-3 border-t border-line px-4 py-3 text-sm">
            <BlockBody
              block={block.block}
              checks={data.finance_checks}
              view={view}
              projectId={projectId}
              productId={productId}
            />
          </div>
        </details>
      ))}
    </div>
  );
}

function BlockBody({
  block,
  checks,
  view,
  projectId,
  productId,
}: {
  block: EvaluationBlock;
  checks: EvaluationFinanceCheckView[];
  view: EvaluationDataView | undefined;
  projectId: string;
  productId: string | null;
}) {
  const { t } = useTranslation();
  const k = `${b}.${block}`;
  const table = (rows: Cells[] | undefined, columns = "columns", empty = "empty") => (
    <DataTable columns={`${k}.${columns}`} empty={`${k}.${empty}`} rows={rows} />
  );
  const titled = (title: string, lead: string | null, children?: ReactNode) => (
    <section className={card}>
      <h5 className="text-sm font-medium">{t(title)}</h5>
      {lead && <p className={note}>{t(lead)}</p>}
      {children}
    </section>
  );
  switch (block) {
    case "registry":
      return <RegistryBody view={view} projectId={projectId} />;
    case "setup": {
      const s = view?.setup;
      return (
        <>
          {titled(
            `${k}.recognized`,
            null,
            <>
              <p className="text-xs">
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
            <p className={note}>{t(`${k}.more`, { shown: s.rows.length, total: s.total_rows })}</p>
          )}
        </>
      );
    }
    case "input": {
      const loaded = new Set(view?.input.loaded ?? []);
      const pill = (on: boolean) => (
        <span>
          <StatusPill status={on ? "ready" : "not_started"} label={t(on ? `${k}.loaded` : `${k}.notLoaded`)} />
        </span>
      );
      return (
        <>
          {titled(`${k}.goals.title`, `${k}.goals.empty`)}
          <p className={note}>{t(`${k}.types`)}</p>
          <div className="grid gap-2 sm:grid-cols-3">
            {(["perf", "query", "placement"] as const).map((r) => (
              <Fragment key={r}>
                {titled(
                  `${k}.reports.${r}.title`,
                  `${k}.reports.${r}.lead`,
                  <>
                    {pill(
                      r === "placement" ? loaded.has("placement") || loaded.has("search_placement") : loaded.has(r),
                    )}
                    <p className={note}>{t(`${k}.useImport`)}</p>
                  </>,
                )}
              </Fragment>
            ))}
          </div>
          {titled(`${k}.structure.title`, `${k}.structure.lead`, pill(view?.input.structure_loaded ?? false))}
          {titled(`${k}.snapshots.title`, `${k}.snapshots.lead`)}
          {table(
            view?.input.snapshots.map((x) => [
              period(x.period_start, x.period_end),
              x.campaign,
              t(`${k}.snapshotStatus.${x.canonical ? "canonical" : "kept"}`),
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
    case "ad":
      return (
        <>
          {table(
            view?.ad_rows.map((r) => [
              r.campaign,
              period(r.period_start, r.period_end),
              r.spend == null ? t(`${k}.unconfirmed`) : fmt(r.spend),
              fmt(r.search_spend),
              fmt(r.network_spend),
              fmt(r.spend_difference),
              fmt(r.impressions),
              fmt(r.clicks),
              fmt(r.ctr),
              fmt(r.leads),
              fmt(r.cr),
              fmt(r.cpa),
              t(`${k}.statuses.${r.status}`),
            ]),
          )}
          <h5 className="text-sm font-medium">{t(`${k}.problems`)}</h5>
          <p className={note}>{t(`${k}.note`)}</p>
          {table(
            view?.problems.map((r) => [
              r.campaign,
              t(`evaluation.imports.reportTypes.${r.report_type}`),
              period(r.period_start, r.period_end),
              r.condition || "—",
              fmt(r.spend),
              fmt(r.impressions),
              fmt(r.clicks),
              fmt(r.ctr),
              fmt(r.conversions),
              fmt(r.cr),
              fmt(r.cpa),
              t(`${k}.verdicts.${r.verdict}`),
            ]),
            "problemColumns",
            "problemEmpty",
          )}
        </>
      );
    case "bridge":
      return (
        <>
          {(view?.bridge.length ?? 0) === 0 && <p className={note}>{t(`${k}.none`)}</p>}
          {table(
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
          )}
        </>
      );
    case "finance":
      return <FinanceBody key={productId ?? "company"} checks={checks} view={view} />;
    case "journal":
      return <JournalBody view={view} projectId={projectId} productId={productId} />;
    case "compare":
      return titled(
        `${k}.auto`,
        null,
        table(
          view?.compare.map((c) => [
            c.campaign,
            period(c.before_start, c.before_end),
            period(c.after_start, c.after_end),
            `${fmt(c.before_spend)} / ${fmt(c.before_leads)} / ${fmt(c.before_cpa)}`,
            `${fmt(c.after_spend)} / ${fmt(c.after_leads)} / ${fmt(c.after_cpa)}`,
            c.change ? `${fmt(String(Number(c.change) * 100), 1)}%` : "—",
            t(`${k}.conclusions.${c.conclusion}`),
          ]),
        ),
      );
    case "decision":
      return titled(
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
      );
  }
}

const FILTERS = ["campaign", "period", "type", "platform"] as const;
type Filter = (typeof FILTERS)[number];

/** «0. Реестр кампаний» with «Кампания / Период / Тип кампании / Платформа» filters over the registered campaigns. */
function RegistryBody({ view, projectId }: { view: EvaluationDataView | undefined; projectId: string }) {
  const { t } = useTranslation();
  const k = `${b}.registry`;
  const [filters, setFilters] = useState<Record<Filter, string>>({ campaign: "", period: "", type: "", platform: "" });
  const rows = view?.registry ?? [];
  const key = (f: Filter, r: (typeof rows)[number]): string =>
    f === "campaign"
      ? r.external_id
      : f === "period"
        ? period(r.period_start, r.period_end)
        : f === "type"
          ? r.campaign_type
          : (r.tool ?? "");
  const label = (f: Filter, v: string) =>
    f === "campaign"
      ? (rows.find((r) => r.external_id === v)?.name ?? v)
      : f === "platform"
        ? t(`evaluation.tools.${v}.label`)
        : v;
  const options = (f: Filter) => [...new Set(rows.map((r) => key(f, r)).filter((v) => v && v !== "—"))];
  const shown = rows.filter((r) => FILTERS.every((f) => !filters[f] || key(f, r) === filters[f]));
  return (
    <>
      <section className="flex flex-col gap-2 rounded-md border border-line px-3 py-2">
        <div className="grid gap-2 sm:grid-cols-4">
          {FILTERS.map((f) => (
            <label key={f} className="flex flex-col gap-1 text-xs font-medium">
              {t(`${k}.filters.${f}`)}
              <select
                className="rounded-md border border-line bg-surface px-2 py-1.5 text-sm"
                value={filters[f]}
                onChange={(e) => setFilters({ ...filters, [f]: e.target.value })}
              >
                <option value="">{t(`${k}.all.${f}`)}</option>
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
          type="button"
          disabled={FILTERS.every((f) => !filters[f])}
          onClick={() => setFilters({ campaign: "", period: "", type: "", platform: "" })}
          className="self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50"
        >
          {t(`${k}.reset`)}
        </button>
      </section>
      <p className={note}>{t(`${k}.note`)}</p>
      <DataTable
        columns={`${k}.columns`}
        empty={`${k}.empty`}
        rows={shown.map((r) => [
          <span key="n" className="flex flex-col">
            {r.name || "—"}
            <small className="text-ink-muted">{t(`${k}.ids`, { id: r.external_id })}</small>
            {r.account_id && <small className="text-ink-muted">{t(`${k}.landings.account`, { account: r.account_id })}</small>}
            <RegistryLandings key={r.id ?? r.external_id} projectId={projectId} campaign={r} />
          </span>,
          r.tool ? t(`evaluation.tools.${r.tool}.label`) : "—",
          r.campaign_type || "—",
          r.conversion_definition || "—",
          r.status ? t(`${k}.statuses.${r.status}`) : "—",
          t(`${k}.counts`, { groups: r.groups, ads: r.ads, phrases: r.phrases, landings: r.landings }),
          r.regions.join(", ") || "—",
          r.last_import_at ? fmtDateTime(r.last_import_at) : "—",
          "—",
          r.source || "—",
        ])}
      />
    </>
  );
}

const KPI = ["cpa", "cac", "roas", "drr"] as const;

/** «5. Финансовая оценка» of the automatic or manually selected exact period. */
export function FinanceBody({
  checks,
  view,
}: {
  checks: EvaluationFinanceCheckView[];
  view: Pick<EvaluationDataView, "finance"> | undefined;
}) {
  const { t } = useTranslation();
  const k = `${b}.finance`;
  const [selected, setSelected] = useState("");
  const periods = view?.finance.periods ?? [];
  const key = (p: (typeof periods)[number]) => `${p.start}/${p.end}`;
  const automatic = view?.finance.automatic;
  const current = selected ? periods.find((p) => key(p) === selected) : periods[automatic ?? 0];
  const latest = periods[0];
  const f = current?.total;
  const campaigns = current?.campaigns ?? [];
  const hasMissingAds = campaigns.some(({ value }) => value.gap === "missing_advertising");
  const hasAdData = campaigns.some(({ value }) => value.gap !== "missing_advertising");
  const summaryGap =
    f?.gap === "missing_advertising" && hasMissingAds && hasAdData ? "partial_advertising" : f?.gap;
  const renderCampaigns = (p: (typeof periods)[number]) => (
    <DataTable
      columns={`${k}.campaignColumns`}
      empty={`${k}.periodMissing`}
      rows={p.campaigns.map(({ campaign, value: v }) => [
        campaign, fmt(v.spend), fmt(v.orders), fmt(v.revenue), fmt(v.cac), fmt(v.roas), fmt(v.roi),
        v.gap ? t(`${k}.gaps.${v.gap}`) : "—",
      ])}
    />
  );
  return (
    <>
      {(periods.length > 0 || selected) && (
        <label className="flex flex-col gap-1">
          <span>{t(`${k}.period`)}</span>
          <select
            className="self-start rounded-md border border-line bg-surface px-2 py-1.5"
            value={selected}
            onChange={(e) => setSelected(e.target.value)}
          >
            <option value="">{t(`${k}.automatic`)}</option>
            {selected && !current && <option value={selected}>{selected.replace("/", " — ")}</option>}
            {periods.map((p) => <option key={key(p)} value={key(p)}>{period(p.start, p.end)}</option>)}
          </select>
        </label>
      )}
      {current && <p>{t(`${k}.periodValue`, { period: period(current.start, current.end) })}</p>}
      <div className="grid gap-2 sm:grid-cols-4">
        {KPI.map((m) => (
          <div key={m} className={card}>
            <span className="text-xs text-ink-muted">{t(`${k}.kpi.${m}.label`)}</span>
            <strong className="text-sm font-medium">{f?.[m] != null ? fmt(f[m]) : t(`${k}.unknown`)}</strong>
            <small className={note}>{t(`${k}.kpi.${m}.formula`)}</small>
          </div>
        ))}
      </div>
      <div className={card}>
        {f?.spend != null && <span>{t(`${k}.availableSpend`, { value: fmt(f.spend) })}</span>}
        <strong className="text-sm font-medium">
          {selected && !current
            ? t(`${k}.periodMissing`)
            : summaryGap
              ? t(`${k}.gaps.${summaryGap}`)
              : f ? t(`${k}.ready`) : t(`${k}.decision`)}
        </strong>
        <p className={note}>{f?.roi != null ? t(`${k}.roiValue`, { value: fmt(f.roi) }) : t(`${k}.roi`)}</p>
      </div>
      {current && renderCampaigns(current)}
      {!selected && latest && latest !== current && (
        <details className={card}>
          <summary className="cursor-pointer">{t(`${k}.latest`, { period: period(latest.start, latest.end) })}</summary>
          {renderCampaigns(latest)}
        </details>
      )}
      <ul className="flex flex-col gap-1">
        {checks.map((c) => (
          <li key={c.check} className="flex flex-wrap items-center gap-2 text-xs">
            <StatusPill status={c.status} />
            {t(`${k}.checks.${c.check}`)}
          </li>
        ))}
      </ul>
    </>
  );
}
