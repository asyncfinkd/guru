import type {
  EvaluationBlock,
  EvaluationBlockView,
  EvaluationFinanceCheckView,
  EvaluationGate3Source,
} from "@guru/api-client";
import { Fragment, type ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { StatusPill } from "../starting-point/status-pill";

const b = "evaluation.blocks";
const card = "flex flex-col gap-1 rounded-md border border-line px-3 py-2";
const note = "text-xs text-ink-muted";

/** What the active card's «Аналитические разделы» read from the API. */
export type AnalysisData = {
  blocks: EvaluationBlockView[];
  finance_checks: EvaluationFinanceCheckView[];
  gate3_sources: EvaluationGate3Source[];
};

/** A table with its live header and the empty-state row (nothing is imported yet). */
export function EmptyTable({ columns, empty }: { columns: string; empty: string }) {
  const { t } = useTranslation();
  const heads = t(columns, { returnObjects: true }) as string[];
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-left text-xs">
        <thead>
          <tr className="border-b border-line text-ink-muted uppercase">
            {heads.map((h) => (
              <th key={h} scope="col" className="px-2 py-1.5 font-medium">
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          <tr>
            <td colSpan={heads.length} className="px-2 py-2 text-ink-muted">
              {t(empty)}
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  );
}

/**
 * «Аналитические разделы» (docs/domain/02-gates-3-5.md «Active tool», «Nine blocks»): «0. Реестр кампаний · …» …
 * «8. Финальное решение · …», each with its status and lead line and the empty state live shows before any import.
 */
export function AnalysisBlocks({ data, scope }: { data: AnalysisData; scope: "company" | "product" }) {
  const { t } = useTranslation();
  return (
    <div role="group" aria-label={t("evaluation.active.sections")} className="flex flex-col gap-2">
      {data.blocks.map((view, n) => (
        <details key={view.block} className="rounded-lg border border-line" data-evaluation-block={view.block}>
          <summary className="cursor-pointer px-4 py-3">
            <span className="flex flex-col gap-0.5">
              <span className="flex flex-wrap items-center gap-2">
                <strong className="text-sm font-medium">
                  {t("evaluation.active.blockTitle", {
                    n,
                    title: t(`${b}.${view.block}.title`),
                    scope: t(`evaluation.active.scope.${scope}`),
                  })}
                </strong>
                <StatusPill status={view.status} />
              </span>
              <span className={note}>{t(`${b}.${view.block}.lead`)}</span>
            </span>
          </summary>
          <div className="flex flex-col gap-3 border-t border-line px-4 py-3 text-sm">
            <BlockBody block={view.block} checks={data.finance_checks} />
          </div>
        </details>
      ))}
    </div>
  );
}

function BlockBody({ block, checks }: { block: EvaluationBlock; checks: EvaluationFinanceCheckView[] }) {
  const { t } = useTranslation();
  const k = `${b}.${block}`;
  const table = (columns = "columns", empty = "empty") => (
    <EmptyTable columns={`${k}.${columns}`} empty={`${k}.${empty}`} />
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
      return (
        <>
          <RegistryFilters />
          <p className={note}>{t(`${k}.note`)}</p>
          {table()}
        </>
      );
    case "setup":
      return (
        <>
          {titled(
            `${k}.recognized`,
            null,
            <>
              <p className="text-xs">{t(`${k}.counts`, { campaigns: 0, groups: 0, ads: 0, phrases: 0 })}</p>
              <p className={note}>{t(`${k}.key`)}</p>
            </>,
          )}
          {table()}
        </>
      );
    case "input":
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
                    <span>
                      <StatusPill status="not_started" label={t(`${k}.notLoaded`)} />
                    </span>
                    <p className={note}>{t(`${k}.useImport`)}</p>
                  </>,
                )}
              </Fragment>
            ))}
          </div>
          {titled(
            `${k}.structure.title`,
            `${k}.structure.lead`,
            <span>
              <StatusPill status="not_started" label={t(`${k}.notLoaded`)} />
            </span>,
          )}
          {titled(`${k}.snapshots.title`, `${k}.snapshots.lead`)}
          {table()}
        </>
      );
    case "ad":
      return (
        <>
          {table()}
          <h5 className="text-sm font-medium">{t(`${k}.problems`)}</h5>
          <p className={note}>{t(`${k}.note`)}</p>
          {table("problemColumns", "problemEmpty")}
        </>
      );
    case "bridge":
      return (
        <>
          <p className={note}>{t(`${k}.none`)}</p>
          {table()}
        </>
      );
    case "finance":
      return <FinanceBody checks={checks} />;
    case "journal":
      return (
        <>
          <p className={note}>{t(`${k}.note`)}</p>
          {table()}
        </>
      );
    case "compare":
      return titled(`${k}.auto`, null, table());
    case "decision":
      return titled(`${k}.perCampaign`, null, table());
  }
}

const FILTERS = ["campaign", "period", "type", "platform"] as const;

/** «Кампания / Период / Тип кампании / Платформа»: no campaign is registered yet, so each lists only «Все …». */
function RegistryFilters() {
  const { t } = useTranslation();
  const k = `${b}.registry`;
  return (
    <section className="flex flex-col gap-2 rounded-md border border-line px-3 py-2">
      <div className="grid gap-2 sm:grid-cols-4">
        {FILTERS.map((f) => (
          <label key={f} className="flex flex-col gap-1 text-xs font-medium">
            {t(`${k}.filters.${f}`)}
            <select className="rounded-md border border-line bg-surface px-2 py-1.5 text-sm" defaultValue="">
              <option value="">{t(`${k}.all.${f}`)}</option>
            </select>
          </label>
        ))}
      </div>
      <button
        type="button"
        disabled
        className="self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50"
      >
        {t(`${k}.reset`)}
      </button>
    </section>
  );
}

const KPI = ["cpa", "cac", "roas", "drr"] as const;

/** «5. Финансовая оценка»: the four ratios and ROI need imported spend, orders and revenue — none yet. */
function FinanceBody({ checks }: { checks: EvaluationFinanceCheckView[] }) {
  const { t } = useTranslation();
  const k = `${b}.finance`;
  return (
    <>
      <div className="grid gap-2 sm:grid-cols-4">
        {KPI.map((m) => (
          <div key={m} className={card}>
            <span className="text-xs text-ink-muted">{t(`${k}.kpi.${m}.label`)}</span>
            <strong className="text-sm font-medium">{t(`${k}.unknown`)}</strong>
            <small className={note}>{t(`${k}.kpi.${m}.formula`)}</small>
          </div>
        ))}
      </div>
      <div className={card}>
        <strong className="text-sm font-medium">{t(`${k}.decision`)}</strong>
        <p className={note}>{t(`${k}.roi`)}</p>
      </div>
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
