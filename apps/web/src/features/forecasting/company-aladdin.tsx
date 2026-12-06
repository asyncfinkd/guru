import {
  type AladdinItem,
  type AladdinMissing,
  type AladdinRecommendationKind,
  type CompanyAladdin,
  type FunnelMetric,
  type FunnelStageKey,
  type GoalMetric,
  type PassportRange,
  unwrap,
} from "@guru/api-client";
import { queryOptions, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import type { TFunction } from "i18next";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { StatusPill } from "../starting-point/status-pill";

const k = "forecasting.aladdin";
const linkCls = "text-sm font-medium text-brand underline-offset-2 hover:underline";

export const companyAladdinQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "forecast", "company", "aladdin"],
    queryFn: () =>
      unwrap(api.GET("/api/projects/{id}/forecast/company/aladdin", { params: { path: { id: projectId } } })),
  });

/** `YYYY-MM-DD` → `DD.MM.YYYY` (legacy `gsfV14Date`). */
function day(value: string | null | undefined) {
  return value && /^\d{4}-\d{2}-\d{2}$/.test(value) ? value.split("-").reverse().join(".") : "";
}

const range = (r: PassportRange) => `${day(r.start)} – ${day(r.end)}`;

/** The texts of a recommendation (legacy `gsfV14Guidance` / `gsfV14ContentDecisions`). */
function texts(t: TFunction, kind: AladdinRecommendationKind) {
  const r = `${k}.rec.${kind.kind}`;
  const guidance = t(`${k}.guidanceEffect`);
  switch (kind.kind) {
    case "set_period":
      return { action: t(`${r}.action`), basis: t(`passportMetrics.why.${kind.why}`), effect: guidance };
    case "set_goal": {
      const fields = kind.missing.map((gap) => t(`forecasting.goal.gap.${gap}`, { date: day(kind.deadline) }));
      return {
        action: t(`${r}.action`, { deadline: kind.deadline ? ` ${day(kind.deadline)}` : "" }),
        basis: t(`${r}.basis`, { fields: fields.join(", ") || t("forecasting.goal.needDates") }),
        effect: guidance,
      };
    }
    case "load_measurements":
      return {
        action: t(`${r}.action`, { days: kind.days, change: day(kind.change) }),
        basis: t(`${r}.basis`, {
          before: range(kind.before),
          elapsed: kind.elapsed ? t(`${r}.elapsed`, { range: range(kind.elapsed) }) : "",
        }),
        effect: guidance,
      };
    case "measure_outcome":
      return {
        action: t(`${r}.action`, { fields: t(`${r}.${kind.leads ? "leads" : "sales"}`), before: range(kind.before) }),
        basis: t(`${r}.basis`, { label: t(`forecasting.goal.metric.${kind.metric}`) }),
        effect: guidance,
      };
    case "article_date":
      return { action: t(`${r}.action`), basis: t(`${r}.basis`, { title: kind.title }), effect: t(`${r}.effect`) };
  }
}

/** «Открыть источник» / the link of a recommendation: where it is fixed. */
function RecLink({ projectId, kind, label }: { projectId: string; kind: AladdinRecommendationKind; label: string }) {
  if (kind.kind === "load_measurements")
    return (
      <Link to="/projects/$projectId/passport" params={{ projectId }} className={linkCls}>
        {label}
      </Link>
    );
  const target = {
    set_period: { gateSlug: "forecasting", hash: "command-goal" },
    set_goal: { gateSlug: "starting-point", hash: "gate0-block-project-goal" },
    measure_outcome: { gateSlug: "evaluation", hash: undefined },
    article_date: { gateSlug: "implementation", hash: "g4-company-blog" },
  }[kind.kind];
  return (
    <Link
      to="/projects/$projectId/gates/$gateSlug"
      params={{ projectId, gateSlug: target.gateSlug }}
      hash={target.hash}
      className={linkCls}
    >
      {label}
    </Link>
  );
}

function missingText(t: TFunction, missing: AladdinMissing) {
  switch (missing.kind) {
    case "period":
      return t(`passportMetrics.why.${missing.why}`);
    case "product":
      return t(`${k}.missing.product`, { name: missing.name, gap: t(`${k}.missing.gap.${missing.gap}`) });
    case "measurement":
      return t(`${k}.missing.measurement`);
  }
}

/** The status, the KPI and the probability of a forecast (legacy `gsfV14Command` `total`). No measurement source is
 * ported, so the value is «Недостаточно данных» and the probability «Не определена». */
function ForecastBody({
  projectId,
  data,
  note,
  label,
}: {
  projectId: string;
  data: CompanyAladdin;
  note: string;
  label?: string;
}) {
  const { t } = useTranslation();
  const metric: GoalMetric | null | undefined = data.forecast.metric;
  const next = data.recommendations.find((r) => r.id === data.forecast.next);
  return (
    <div aria-live="polite" className="flex flex-col gap-3">
      {label && <span className="text-sm font-medium text-ink-muted">{label}</span>}
      <div>
        <StatusPill status="in_progress" label={t(`${k}.status`)} />
      </div>
      <div className="flex flex-wrap gap-8 text-sm">
        <div className="flex flex-col">
          <small className="text-ink-muted">{metric ? t(`forecasting.goal.metric.${metric}`) : t(`${k}.kpi`)}</small>
          <b>{t(`${k}.value`)}</b>
        </div>
        <div className="flex flex-col">
          <small className="text-ink-muted">{t(`${k}.probability`)}</small>
          <b>{t(`${k}.noProbability`)}</b>
          <small className="text-ink-muted">{t(`${k}.noSample`)}</small>
        </div>
      </div>
      <p className="text-sm text-ink-muted">
        {note} {next && <RecLink projectId={projectId} kind={next.kind} label={t(`${k}.rec.${next.kind.kind}.name`)} />}
      </p>
    </div>
  );
}

function useAladdinMutation(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (body: { id: string } | null) =>
      unwrap(
        body
          ? api.POST("/api/projects/{id}/forecast/company/aladdin/confirm", {
              params: { path: { id: projectId } },
              body,
            })
          : api.POST("/api/projects/{id}/forecast/company/aladdin/reset", { params: { path: { id: projectId } } }),
      ),
    onSuccess: (next: CompanyAladdin) => qc.setQueryData(companyAladdinQuery(projectId).queryKey, next),
  });
}

/** Gate 5 «Прогноз Aladdin» and «Рекомендации Aladdin» with «После корректировок · совместная модель»
 * (docs/domain/02-gates-3-5.md «Прогноз и рекомендации Aladdin · Компания»). */
export function CompanyAladdinParts({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(companyAladdinQuery(projectId));
  const reset = useAladdinMutation(projectId);
  if (query.isPending) return <Skeleton className="h-40" />;
  if (query.isError) return <Alert>{errorMessage(query.error, t("errors.generic"))}</Alert>;
  const data = query.data;
  const next = data.recommendations.find((r) => r.id === data.forecast.next);
  const note = [missingText(t, data.forecast.missing), next && texts(t, next.kind).basis].filter(Boolean).join(" ");
  const command = data.command.flatMap((id) => data.recommendations.filter((r) => r.id === id));
  return (
    <>
      <div id="summary" className="flex flex-col gap-3">
        <h2 className="text-lg font-semibold">{t(`${k}.forecastTitle`)}</h2>
        <ForecastBody projectId={projectId} data={data} note={note} />
      </div>
      <div id="command-recommendations" className="flex flex-col gap-3">
        <div className="flex flex-wrap items-center gap-3">
          <h2 className="text-lg font-semibold">{t(`${k}.recommendationsTitle`)}</h2>
          <button
            type="button"
            disabled={reset.isPending}
            onClick={() => reset.mutate(null)}
            className="rounded-lg border border-line bg-surface px-3 py-1 text-sm"
          >
            {t(`${k}.reset`)}
          </button>
        </div>
        {reset.isError && (
          <span className="text-xs text-status-problem">{errorMessage(reset.error, t("errors.generic"))}</span>
        )}
        {command.length > 0 && (
          <p className="text-sm">
            {command.map((r, i) => (
              <span key={r.id}>
                {i > 0 && " · "}
                <RecLink projectId={projectId} kind={r.kind} label={t(`${k}.rec.${r.kind.kind}.name`)} />
              </span>
            ))}
          </p>
        )}
        <div className="rounded-lg border border-line px-4 py-3">
          <ForecastBody projectId={projectId} data={data} note={t(`${k}.afterNote`)} label={t(`${k}.afterTitle`)} />
        </div>
      </div>
    </>
  );
}

function RecommendationLine({ projectId, item }: { projectId: string; item: AladdinItem }) {
  const { t } = useTranslation();
  const confirm = useAladdinMutation(projectId);
  const text = texts(t, item.kind);
  return (
    <li className="flex flex-col gap-1 rounded-lg border border-line p-3 text-sm">
      <span className="flex flex-wrap items-center gap-2">
        <b>{t(`${k}.rec.${item.kind.kind}.name`)}</b>
        <StatusPill status="in_progress" label={t(`${k}.check`)} />
      </span>
      <span>{text.action}</span>
      <span className="text-ink-muted">{text.basis}</span>
      <span className="text-ink-muted">{text.effect}</span>
      <span className="flex flex-wrap items-center gap-3">
        <RecLink projectId={projectId} kind={item.kind} label={t(`${k}.openSource`)} />
        <button
          type="button"
          aria-pressed={item.confirmed}
          disabled={!item.can_confirm || confirm.isPending}
          onClick={() => confirm.mutate({ id: item.id })}
          className="rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-60"
        >
          {t(`${k}.${item.confirmed ? "confirmed" : "confirm"}`)}
        </button>
      </span>
      {confirm.isError && (
        <span className="text-xs text-status-problem">{errorMessage(confirm.error, t("errors.generic"))}</span>
      )}
    </li>
  );
}

/** «Рекомендации Aladdin» and «После корректировок · Изменение» of one 5A stage (legacy `gsfV14Stages`). */
export function StageAladdin({
  projectId,
  stage,
  metrics,
  source,
}: {
  projectId: string;
  stage: FunnelStageKey;
  metrics: FunnelMetric[];
  source: ReactNode;
}) {
  const { t } = useTranslation();
  const query = useQuery(companyAladdinQuery(projectId));
  const items = query.data?.recommendations.filter((r) => r.stage === stage) ?? [];
  return (
    <div className="flex flex-col gap-2">
      <h4 className="text-sm font-semibold">{t(`${k}.recommendationsTitle`)}</h4>
      <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,18rem)]">
        {query.isPending ? (
          <Skeleton className="h-16" />
        ) : items.length === 0 ? (
          <p className="text-sm text-ink-muted">{t(`${k}.none`)}</p>
        ) : (
          <ul className="flex flex-col gap-2">
            {items.map((item) => (
              <RecommendationLine key={item.id} projectId={projectId} item={item} />
            ))}
          </ul>
        )}
        <div className="flex flex-col gap-2 rounded-lg border border-line p-3">
          <div className="flex justify-between text-xs font-medium text-ink-muted">
            <span>{t(`${k}.after`)}</span>
            <span>{t(`${k}.change`)}</span>
          </div>
          <dl className="flex flex-col gap-1 text-sm">
            {metrics.map((metric) => (
              <div key={metric} className="flex justify-between gap-3">
                <dt>{t(`forecasting.funnel.metric.${metric}`)}</dt>
                <dd className="flex gap-3 text-ink-muted">
                  <span>{t(`${k}.value`)}</span>
                  <span>{t(`${k}.noChange`)}</span>
                </dd>
              </div>
            ))}
          </dl>
          <p className="text-xs text-ink-muted">
            {t(`${k}.afterNeed`)} {source}
          </p>
        </div>
      </div>
    </div>
  );
}
