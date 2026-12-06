import {
  type ReportBaseline as Baseline,
  type ReportCheckpoint,
  type ReportGoal,
  type ReportReadiness,
  unwrap,
} from "@guru/api-client";
import type { TFunction } from "i18next";
import { queryOptions, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { reveal, stepAnchor, stepTitle } from "../gates/sidebar-anchors";
import { StatusPill } from "../starting-point/status-pill";

const k = "reports.baseline";
const linkCls = "text-sm font-medium text-brand underline-offset-2 hover:underline";

export const reportBaselineKey = (projectId: string) => ["project", projectId, "report", "baseline"] as const;

export const reportBaselineQuery = (projectId: string) =>
  queryOptions({
    queryKey: reportBaselineKey(projectId),
    queryFn: () => unwrap(api.GET("/api/projects/{id}/report/baseline", { params: { path: { id: projectId } } })),
  });

/** ru-RU, up to two decimals (legacy `g7ReportFormat`). */
const amount = (value: string) => new Intl.NumberFormat("ru-RU", { maximumFractionDigits: 2 }).format(Number(value));

/** `2026-12-06T10:00:00.123Z` → `2026-12-06 10:00:00 UTC` (legacy `g7ReportTime`). */
const stamp = (iso: string) => `${iso.slice(0, 10)} ${iso.slice(11, 19)} UTC`;

/**
 * «Точка отсчёта · Компания» of the report (docs/domain/03-calendar-reports-tools.md «Точка отсчёта (live
 * 2.3.526)»): the baseline checkpoint and its versions, «Текущая цель», «Показатели в Паспорте проекта →» and
 * «Зафиксировать точку отсчёта». Everything shown comes from the server.
 */
export function ReportBaseline({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(reportBaselineQuery(projectId));
  const queryClient = useQueryClient();
  const [message, setMessage] = useState("");
  const [failed, setFailed] = useState(false);
  const capture = useMutation({
    mutationFn: () =>
      unwrap(api.POST("/api/projects/{id}/report/baseline/checkpoints", { params: { path: { id: projectId } } })),
    onMutate: () => setMessage(""),
    onSuccess: (r) => {
      queryClient.setQueryData(reportBaselineKey(projectId), r.baseline);
      setFailed(false);
      setMessage(r.outcome === "unchanged" ? t(`${k}.unchanged`) : "");
    },
    onError: () => {
      setFailed(true);
      setMessage(t(`${k}.failed`));
    },
  });
  if (query.isPending) return <Skeleton className="h-40" />;
  if (query.isError) return <Alert>{errorMessage(query.error, t("errors.generic"))}</Alert>;
  const data: Baseline = query.data;
  const [first, ...later] = data.checkpoints;
  return (
    <details id="report-baseline" open className="rounded-xl border border-line bg-surface">
      <summary className="cursor-pointer px-5 py-4">
        <span className="inline-flex flex-col gap-0.5 align-top">
          <span className="flex flex-wrap items-center gap-2">
            <strong className="text-sm font-semibold">{t(`${k}.title`)}</strong>
            <StatusPill
              status={first ? "ready" : "not_started"}
              label={t(`${k}.status.${first ? "recorded" : "none"}`)}
            />
          </span>
          <span className="text-xs text-ink-muted">{t(`${k}.purpose`)}</span>
        </span>
      </summary>
      <div className="flex flex-col items-start gap-3 border-t border-line px-5 py-4 text-sm">
        {first ? (
          <Checkpoint projectId={projectId} item={first} />
        ) : (
          <p>
            <strong>{t(`${k}.empty.strong`)}</strong> {t(`${k}.empty.rest`)}
          </p>
        )}
        <div className="flex flex-col gap-1">
          <p>
            {t(`${k}.currentGoal`)} {goalLine(t, data.goal)}
          </p>
          <GoalSource projectId={projectId} goal={data.goal} mode={t(`${k}.mode.current`)} />
        </div>
        <Link
          to="/projects/$projectId/passport"
          params={{ projectId }}
          hash="passport-metrics-title"
          onClick={() => reveal({ id: "passport-metrics-title" })}
          className="rounded-lg border border-line px-3 py-1.5 text-sm hover:bg-canvas"
        >
          {t(`${k}.passport`)}
        </Link>
        {later.length > 0 && (
          <details className="w-full">
            <summary className="cursor-pointer font-medium">{t(`${k}.versions`, { count: later.length })}</summary>
            <div className="mt-2 flex flex-col gap-4">
              {[...later].reverse().map((item) => (
                <Checkpoint key={item.id} projectId={projectId} item={item} />
              ))}
            </div>
          </details>
        )}
        <Button variant="secondary" onClick={() => capture.mutate()} disabled={capture.isPending}>
          {t(`${k}.capture.${failed ? "retry" : first ? "version" : "first"}`)}
        </Button>
        <p role="status" className="text-ink-muted">
          {message}
        </p>
      </div>
    </details>
  );
}

/** «<описание> · <цель> <показатель>» (legacy «Текущая цель» / «Цель» line). */
function goalLine(t: TFunction, goal: ReportGoal) {
  const text = goal.description || t(`${k}.noData`);
  if (goal.target == null) return text;
  const metric = goal.metric ? t(`startingPoint.goal.metrics.${goal.metric}`) : t(`${k}.result`);
  return `${text} · ${amount(goal.target)} ${metric}`;
}

/** «Исторический снимок»: what was saved, and its sources as they are now. */
function Checkpoint({ projectId, item }: { projectId: string; item: ReportCheckpoint }) {
  const { t } = useTranslation();
  const { goal } = item;
  const sources = 1 + item.readiness.length;
  const mode = t(`${k}.mode.checkpoint`);
  const list = (
    <>
      <GoalSource projectId={projectId} goal={goal} mode={mode} />
      {item.readiness.map((r) => (
        <ReadinessSource key={r.key} projectId={projectId} row={r} mode={mode} />
      ))}
    </>
  );
  return (
    <div id={`report-checkpoint-${item.id}`} className="flex w-full flex-col gap-1">
      <p>
        <strong>{t(`${k}.checkpoint`)}</strong> · {stamp(item.taken_at)} · {item.name || t(`${k}.project`)}
      </p>
      <p>
        <strong>{t(`${k}.goal`)}</strong> {goalLine(t, goal)}
        {goal.deadline && ` · ${t(`${k}.until`, { date: goal.deadline })}`}
      </p>
      {goal.budget != null && <p>{t(`${k}.budget`, { budget: amount(goal.budget) })}</p>}
      <p>{t(`${k}.composition`)}</p>
      <details>
        <summary className="cursor-pointer font-medium">{t(`${k}.details`)}</summary>
        <div className="mt-2 flex flex-col gap-1">
          <p className="text-ink-muted">{t(`${k}.detailsLead`)}</p>
          {sources === 1 ? (
            list
          ) : (
            <details>
              <summary className="cursor-pointer">{t(`${k}.sources`, { count: sources })}</summary>
              <div className="mt-1 flex flex-col gap-1">{list}</div>
            </details>
          )}
          {item.readiness.map((r) => (
            <p key={r.key}>
              {t(`${k}.readinessLine`, {
                title: stepTitle(t, "traffic-readiness", { key: r.key }),
                status: t(`startingPoint.status.${r.status}`),
              })}
            </p>
          ))}
          <p>{t(`${k}.facts`)}</p>
        </div>
      </details>
    </div>
  );
}

/** «<Режим> · Gate 0 · Цель · …» with «Открыть источник →», or why there is no source. */
function GoalSource({ projectId, goal, mode }: { projectId: string; goal: ReportGoal; mode: string }) {
  const { t } = useTranslation();
  const { state, label } = goal.source;
  return (
    <div className="flex flex-wrap items-baseline gap-x-3 text-ink-muted">
      <span>
        {mode} · {state === "goal" ? t(`${k}.source.goal`, { label }) : t(`${k}.source.${state}`, { id: label })}
      </span>
      {state === "goal" && (
        <Link
          to="/projects/$projectId/gates/$gateSlug"
          params={{ projectId, gateSlug: "starting-point" }}
          hash="gate0-block-project-goal"
          onClick={() => reveal({ id: "gate0-block-project-goal" })}
          className={linkCls}
        >
          {t(`${k}.open`)}
        </Link>
      )}
    </div>
  );
}

/** «<Режим> · Gate 2 · Готовность · <блок>» with «Открыть источник →» to the block. */
function ReadinessSource({ projectId, row, mode }: { projectId: string; row: ReportReadiness; mode: string }) {
  const { t } = useTranslation();
  const anchor = stepAnchor("traffic-readiness", row.key);
  return (
    <div className="flex flex-wrap items-baseline gap-x-3 text-ink-muted">
      <span>
        {mode} · {t(`${k}.source.readiness`, { title: stepTitle(t, "traffic-readiness", { key: row.key }) })}
      </span>
      <Link
        to="/projects/$projectId/gates/$gateSlug"
        params={{ projectId, gateSlug: "traffic-readiness" }}
        onClick={() => anchor && reveal(anchor)}
        className={linkCls}
      >
        {t(`${k}.open`)}
      </Link>
    </div>
  );
}
