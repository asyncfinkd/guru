import { type FunnelEntry, type FunnelSource, type FunnelStage, type FunnelStageKey, unwrap } from "@guru/api-client";
import { queryOptions, useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";

import { Alert, Card, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { blockAnchor } from "../starting-point/company-foundation";
import { StatusPill } from "../starting-point/status-pill";
import { StageAladdin } from "./company-aladdin";

const k = "forecasting.funnel";
const linkCls = "text-sm font-medium text-brand underline-offset-2 hover:underline";

type Target = { gateSlug: string; hash?: string } | "passport";

/** Where «Источник» leads: the source block's page and anchor. */
const SOURCE_TARGET: Record<FunnelSource, Target> = {
  brand_purpose: { gateSlug: "starting-point", hash: blockAnchor("brand-purpose") },
  segmentation: { gateSlug: "starting-point", hash: blockAnchor("segmentation") },
  smm_strategy: { gateSlug: "implementation" },
  channels: { gateSlug: "implementation", hash: "g4-company-tools" },
  positioning: { gateSlug: "starting-point", hash: blockAnchor("positioning") },
  offer: { gateSlug: "starting-point", hash: blockAnchor("offer") },
  site_pages: { gateSlug: "starting-point", hash: blockAnchor("marketing-system") },
  project_comparison: { gateSlug: "analytics", hash: "analytics-company-comparison" },
  trust_block: { gateSlug: "starting-point", hash: blockAnchor("marketing-system") },
  keyword_foundation: { gateSlug: "starting-point", hash: blockAnchor("keyword-foundation") },
  metrika: { gateSlug: "traffic-readiness", hash: "g2-company-yandex-metrika" },
  legal_pages: { gateSlug: "starting-point", hash: blockAnchor("marketing-system") },
};

/** «Открыть источник» of the «Показатели» rail: the measurement source of the stage. */
const METRIC_TARGET: Record<FunnelStageKey, Target> = {
  aware: "passport",
  appeal: "passport",
  ask: { gateSlug: "evaluation" },
  act: { gateSlug: "evaluation" },
  advocate: { gateSlug: "implementation", hash: "g4-company-tools" },
};

export const companyFunnelQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "forecast", "company", "funnel"],
    queryFn: () =>
      unwrap(api.GET("/api/projects/{id}/forecast/company/funnel", { params: { path: { id: projectId } } })),
  });

function TargetLink({ projectId, target, label }: { projectId: string; target: Target; label: string }) {
  if (target === "passport")
    return (
      <Link to="/projects/$projectId/passport" params={{ projectId }} className={linkCls}>
        {label}
      </Link>
    );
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

/** Gate 5 «Маркетинговая воронка 5A» of the company (docs/domain/02-gates-3-5.md «Маркетинговая воронка 5A ·
 * Компания»): per stage the «Текущий прогноз» checklist and the «Показатели» rail, then the stage's «Рекомендации
 * Aladdin» and «После корректировок», all read from the server. */
export function CompanyFunnel({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(companyFunnelQuery(projectId));
  return (
    <section aria-labelledby="forecast-funnel-title" className="mt-6 flex flex-col gap-3">
      <h2 id="forecast-funnel-title" className="text-lg font-semibold">
        {t(`${k}.title`)}
      </h2>
      <p className="text-sm text-ink-muted">{t(`${k}.note`)}</p>
      {query.isPending ? (
        <Skeleton className="h-64" />
      ) : query.isError ? (
        <Alert>{errorMessage(query.error, t("errors.generic"))}</Alert>
      ) : (
        query.data.stages.map((stage, index) => (
          <StageCard key={stage.stage} projectId={projectId} stage={stage} index={index} />
        ))
      )}
    </section>
  );
}

function StageCard({ projectId, stage, index }: { projectId: string; stage: FunnelStage; index: number }) {
  const { t } = useTranslation();
  const titleId = `stage-${stage.stage}-title`;
  return (
    <Card id={`stage-${stage.stage}`} className="flex flex-col gap-4 p-6">
      <div className="flex flex-wrap items-center gap-3">
        <span className="rounded-md bg-canvas px-2 py-0.5 text-sm font-semibold">
          {t(`${k}.num`, { n: index + 1 })}
        </span>
        <h3 id={titleId} className="text-base font-semibold">
          {t(`${k}.stage.${stage.stage}`)}
        </h3>
        <StatusPill
          status={stage.complete ? "ready" : "in_progress"}
          label={t(`${k}.${stage.complete ? "complete" : "open"}`)}
        />
      </div>
      <div className="flex flex-col gap-2">
        <h4 className="text-sm font-semibold">{t(`${k}.current`)}</h4>
        <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_minmax(0,18rem)]">
          <ul aria-labelledby={titleId} className="flex flex-col gap-3">
            {stage.entries.length === 0 ? (
              <li className="text-sm text-ink-muted">{t(`${k}.none`)}</li>
            ) : (
              stage.entries.map((entry) => <EntryLine key={entry.source} projectId={projectId} entry={entry} />)
            )}
          </ul>
          <div className="flex flex-col gap-2 rounded-lg border border-line p-3">
            <span className="text-xs font-medium text-ink-muted">{t(`${k}.metrics`)}</span>
            <dl className="flex flex-col gap-1 text-sm">
              {stage.metrics.map((metric) => (
                <div key={metric} className="flex justify-between gap-3">
                  <dt>{t(`${k}.metric.${metric}`)}</dt>
                  <dd className="text-ink-muted">{t(`${k}.missing`)}</dd>
                </div>
              ))}
            </dl>
            <p className="text-xs text-ink-muted">
              {t(`${k}.need.${stage.stage}`)}{" "}
              <TargetLink projectId={projectId} target={METRIC_TARGET[stage.stage]} label={t(`${k}.openSource`)} />
            </p>
          </div>
        </div>
      </div>
      <StageAladdin
        projectId={projectId}
        stage={stage.stage}
        metrics={stage.metrics}
        source={<TargetLink projectId={projectId} target={METRIC_TARGET[stage.stage]} label={t(`${k}.openSource`)} />}
      />
    </Card>
  );
}

function EntryLine({ projectId, entry }: { projectId: string; entry: FunnelEntry }) {
  const { t } = useTranslation();
  const s = `${k}.source.${entry.source}`;
  // The fact, else the gap of an open item, else where the item comes from (legacy `gsfV14Stages`).
  const detail = entry.fact
    ? [t(`${k}.certainty.${entry.fact.certainty}`), entry.fact.items.join(" · ")].join(" · ")
    : t(`${s}.${entry.ready ? "origin" : "gap"}`);
  return (
    <li className="flex flex-col gap-0.5 text-sm">
      <span className="flex flex-wrap items-baseline gap-2">
        <span className="font-medium">{t(`${s}.label`)}</span>
        <span className={`text-xs ${entry.ready ? "text-status-ready" : "text-status-work"}`}>
          {t(`${k}.${entry.ready ? "complete" : "open"}`)}
        </span>
      </span>
      <span className="text-ink-muted">
        {detail} <TargetLink projectId={projectId} target={SOURCE_TARGET[entry.source]} label={t(`${k}.sourceLink`)} />
      </span>
    </li>
  );
}
