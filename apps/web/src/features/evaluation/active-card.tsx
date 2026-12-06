import type { EvalHistoryItem, EvaluationDataView, EvaluationTool } from "@guru/api-client";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { StatusPill } from "../starting-point/status-pill";
import { type AnalysisData, AnalysisBlocks } from "./analysis-blocks";
import type { GuidePlace, GuideScope } from "./export-guide";
import { GuidePanel } from "./guide-panel";
import { deleteImport, evaluationDataQuery, evaluationKey, fmt, fmtDate, fmtDateTime } from "./import-api";
import { ImportFlow } from "./import-dialog";

const a = "evaluation.active";
const im = "evaluation.imports";
const btn = "self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
const note = "text-xs text-ink-muted";
const disclosure = "rounded-lg border border-line";
const disclosureSummary = "cursor-pointer px-3 py-2 text-sm font-medium";
const cell = "px-2 py-1.5";

function Step({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-3">
      {title && <h4 className="text-sm font-semibold">{title}</h4>}
      {children}
    </section>
  );
}

/** «Тип» of a history row: the report type, «Структура кампании» or «—». */
export function historyType(t: (key: string) => string, h: EvalHistoryItem): string {
  if (h.kind === "structure") return t(`${im}.kinds.structure`);
  if (h.report_type) return t(`${im}.reportTypes.${h.report_type}`);
  return t(`${im}.kinds.failed`);
}

/**
 * The active tool's card (docs/domain/02-gates-3-5.md «Active tool»): the export guide, «Импортировать отчёт» with
 * its preview, «Последняя загрузка», «Дополнительный импорт и история», «История импортов · N», the Gate 3 sources,
 * «Аналитические разделы», «Фактические результаты», «План и прогноз», «План, факт и отклонение». «ИИ · Анализ и
 * оптимизация» is not ported (no AI features, docs/TECH.md).
 */
export function ActiveCard({
  projectId,
  tool,
  place,
  scope,
  data,
}: {
  projectId: string;
  tool: EvaluationTool;
  place: GuidePlace;
  scope: GuideScope;
  data: AnalysisData;
}) {
  const { t } = useTranslation();
  const productId = scope.kind === "product" ? scope.id : null;
  const view = useQuery(evaluationDataQuery(projectId, productId));
  const sources = data.gate3_sources.filter((s) => s.tool === tool);
  const state = view.data?.tools.find((x) => x.tool === tool);
  const mine = (view.data?.history ?? []).filter((h) => state?.imports.includes(h.id));
  return (
    <>
      <Step>
        <GuidePanel tool={tool} place={place} scope={scope} />
        <ImportFlow
          projectId={projectId}
          entry={{ tool, productId }}
          trigger={(pick, busy) => (
            <button type="button" className={btn} disabled={busy} onClick={pick} data-evaluation-import={tool}>
              {t("evaluation.import")}
            </button>
          )}
        />
        {state?.loaded && state.last_import_at && (
          <p className="flex flex-wrap items-center gap-2 text-xs" data-evaluation-loaded>
            <StatusPill status="ready" label={t(`${im}.loaded`)} />
            {t(`${im}.lastLoad`, { at: fmtDateTime(state.last_import_at) })}
          </p>
        )}
        <ExtraImport projectId={projectId} history={view.data?.history ?? []} />
        <details className={disclosure} open>
          <summary className={disclosureSummary}>{t(`${a}.history.title`, { count: mine.length })}</summary>
          <div className="border-t border-line px-3 py-2">
            {mine.length === 0 ? (
              <p className={note}>{t(`${a}.history.empty`)}</p>
            ) : (
              <ul className="flex flex-col gap-1 text-xs">
                {mine.map((h) => (
                  <li key={h.id}>
                    {t(`${im}.historyLine`, {
                      file: h.file_name,
                      at: fmtDateTime(h.created_at),
                      status: t(`${im}.status.${h.status}`),
                    })}
                    {h.period_start &&
                      h.period_end &&
                      t(`${im}.historyPeriod`, { start: fmtDate(h.period_start), end: fmtDate(h.period_end) })}
                  </li>
                ))}
              </ul>
            )}
          </div>
        </details>
        {sources.map((s) => (
          <p key={s.source} className="text-xs">
            {t(`${a}.gate3Source`, {
              title: t(`implementation.tools.items.${s.source}.title`),
              service: t(`implementation.tools.items.${s.source}.service`),
            })}
          </p>
        ))}
        <AnalysisBlocks data={data} view={view.data} scope={scope.kind} />
      </Step>
      <Step title={t(`${a}.facts.title`)}>
        <Facts view={view.data} tool={tool} />
      </Step>
      <Step title={t(`${a}.plan.title`)}>
        <Link
          to="/projects/$projectId/gates/$gateSlug"
          params={{ projectId, gateSlug: "implementation" }}
          className="self-start text-xs font-medium underline underline-offset-2"
        >
          {t(`${a}.plan.open`)}
        </Link>
      </Step>
      <Step title={t(`${a}.compare.title`)}>
        <p className={note}>{t(`${a}.compare.empty`)}</p>
      </Step>
    </>
  );
}

const FACT_METRICS = ["spend", "impressions", "clicks", "conversions", "visits", "orders", "actual_revenue"] as const;

/** «Фактические результаты»: the tool's observations (canonical snapshots, then business links). */
function Facts({ view, tool }: { view: EvaluationDataView | undefined; tool: EvaluationTool }) {
  const { t } = useTranslation();
  const obs = view?.tools.find((x) => x.tool === tool)?.observations ?? [];
  if (obs.length === 0) return <p className={note}>{t(`${a}.facts.empty`)}</p>;
  const metrics = FACT_METRICS.filter((m) => obs.some((o) => o.metrics[m] !== undefined));
  return (
    <div className="overflow-x-auto" data-evaluation-facts>
      <table className="w-full text-left text-xs">
        <tbody>
          {obs.map((o, n) => (
            <tr key={n} className="border-b border-line last:border-0">
              <td className={cell}>
                {t(`${im}.observation`, {
                  campaign: o.campaign,
                  start: fmtDate(o.period_start),
                  end: fmtDate(o.period_end),
                  source: o.source,
                })}
              </td>
              {metrics.map((m) => (
                <td key={m} className={cell}>
                  <span className="text-ink-muted">{t(`${im}.metrics.${m}`)}: </span>
                  {fmt(o.metrics[m])}
                  {m === "spend" || m === "actual_revenue" ? ` ${o.currency}` : ""}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** «Дополнительный импорт и история»: the shared import card and the last 12 imports of the scope. */
function ExtraImport({ projectId, history }: { projectId: string; history: EvalHistoryItem[] }) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const k = `${a}.extraImport`;
  const heads = t(`${k}.columns`, { returnObjects: true }) as string[];
  const remove = async (h: EvalHistoryItem) => {
    if (!window.confirm(t(`${im}.deleteConfirm`, { file: h.file_name }))) return;
    await deleteImport(projectId, h.id);
    await qc.invalidateQueries({ queryKey: evaluationKey(projectId) });
  };
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-line px-4 py-3" data-evaluation-extra-import>
      <h5 className="text-sm font-semibold">{t(`${k}.title`)}</h5>
      <p className={note}>{t(`${k}.lead`)}</p>
      <ImportFlow
        projectId={projectId}
        entry={null}
        trigger={(pick, busy, fileName) => (
          <div className="flex flex-wrap items-end gap-3">
            <span className="flex flex-col gap-1 text-xs font-medium uppercase">
              {t(`${k}.file`)}
              <button type="button" className={btn} disabled={busy} onClick={pick}>
                {t(`${k}.choose`)}
              </button>
            </span>
            <StatusPill status={fileName ? "ready" : "not_started"} label={fileName ?? t(`${k}.noFile`)} />
          </div>
        )}
      />
      <p className={note}>{t(`${k}.note`)}</p>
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
            {history.length === 0 ? (
              <tr>
                <td colSpan={heads.length} className={`${cell} text-ink-muted`}>
                  {t(`${k}.empty`)}
                </td>
              </tr>
            ) : (
              history.slice(0, 12).map((h) => (
                <tr key={h.id} className="border-b border-line last:border-0" data-evaluation-history={h.status}>
                  <td className={cell}>{fmtDateTime(h.created_at)}</td>
                  <td className={cell}>{h.file_name}</td>
                  <td className={cell}>{historyType(t, h)}</td>
                  <td className={cell}>{t(`${im}.status.${h.status}`)}</td>
                  <td className={cell}>{h.campaigns.join(", ") || "—"}</td>
                  <td className={cell}>{`${h.groups} / ${h.ads} / ${h.phrases}`}</td>
                  <td className={cell}>
                    <button type="button" className="text-xs underline" onClick={() => void remove(h)}>
                      {t(`${im}.delete`)}
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
}
