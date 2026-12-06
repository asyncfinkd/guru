import type { BlockStatus, PaidChannel, ProductPaidTools, SearchCampaignStatus } from "@guru/api-client";
import { useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Skeleton } from "../../components/ui";
import { errorMessage } from "../../lib/api";
import { AUDIENCE_ANCHOR } from "../analytics/target-audience";
import { StatusPill } from "../starting-point/status-pill";
import { type SearchMutations, type ToolsScope, kt, paidToolsQuery, useSearchMutations } from "./paid-tools-query";
import { SearchGroupsStep } from "./search-groups";
import { SearchLaunchStep, SearchPlanStep } from "./search-launch";

export const CAMPAIGN_PILL: Record<SearchCampaignStatus, BlockStatus> = {
  not_started: "not_started",
  in_progress: "in_progress",
  ready_to_launch: "ready",
};

const hidden = (channels: PaidChannel[], key: string) => channels.find((c) => c.key === key)?.status === "not_needed";

/**
 * «Платные инструменты продукта · Поиск, РСЯ, ретаргетинг» inside «Контент-план · Продукт/Услуга»
 * (docs/domain/02-gates-3-5.md «Яндекс Директ / Поиск · Продукт/Услуга»): the РСЯ / Мастер кампаний / VK cards as
 * headers, the full «Яндекс Директ / Поиск» editor and the static «Ретаргетинг · VK Реклама».
 */
export function ProductPaidTools({ projectId, productId }: ToolsScope) {
  const { t } = useTranslation();
  const scope = { projectId, productId };
  const query = useQuery(paidToolsQuery(scope));
  const data = query.data;
  return (
    <details className="g4-platform-guide rounded-xl border border-line bg-surface">
      <summary className="cursor-pointer px-4 py-3 text-sm font-medium">{t(`${kt}.title`)}</summary>
      <div className="flex flex-col gap-3 border-t border-line px-4 py-3 text-sm">
        {query.isPending && <Skeleton className="h-24" />}
        {query.isError && <Alert>{errorMessage(query.error, t("errors.generic"))}</Alert>}
        {data && <Tools scope={scope} data={data} />}
      </div>
    </details>
  );
}

function Tools({ scope, data }: { scope: ToolsScope; data: ProductPaidTools }) {
  const { t } = useTranslation();
  const ch = data.channels;
  const rsya = ch.find((c) => c.key === "direct-rsya");
  const search = ch.find((c) => c.key === "direct-search");
  const gate0 = (c: PaidChannel | undefined) =>
    t(`${kt}.gate0`, {
      status: c?.status ? t(`startingPoint.marketing.statuses.${c.status}`) : t(`${kt}.gate0None`),
    });
  const vkHidden = hidden(ch, "vk-target");
  return (
    <>
      {!(hidden(ch, "direct-rsya") && hidden(ch, "direct-master")) && (
        <NavRow parts={["rsya.platform", "rsya.tool", "rsya.formats"]}>
          {!hidden(ch, "direct-rsya") && (
            <ToolCard
              title={t(`${kt}.cards.rsya.title`)}
              subtitle={[t(`${kt}.cards.rsya.kind`), gate0(rsya), rsya?.materials].filter(Boolean).join(" · ")}
            />
          )}
          {!hidden(ch, "direct-master") && (
            <ToolCard title={t(`${kt}.cards.master.title`)} subtitle={t(`${kt}.cards.master.subtitle`)} />
          )}
        </NavRow>
      )}
      {!vkHidden && (
        <NavRow parts={["vk.platform", "vk.tool", "vk.formats"]}>
          <VkPaidSummary />
          <ToolCard title={t(`${kt}.cards.vkTarget.title`)} subtitle={t(`${kt}.cards.vkTarget.subtitle`)} />
        </NavRow>
      )}
      {!hidden(ch, "direct-search") && (
        <SearchCard
          scope={scope}
          data={data}
          subtitle={[t(`${kt}.cards.search.kind`), gate0(search), search?.materials].filter(Boolean).join(" · ")}
        />
      )}
      <div className="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2">
        <div className="flex flex-col">
          <span className="font-medium">{t(`${kt}.cards.retarget.title`)}</span>
          <span className="text-xs text-ink-muted">{t(`${kt}.cards.retarget.subtitle`)}</span>
          <span className="text-xs text-ink-faint">{t(`${kt}.cards.retarget.materials`)}</span>
        </div>
        <StatusPill status="not_required" label={t(`${kt}.noImplementation`)} />
      </div>
    </>
  );
}

/** A platform row of the paid-reach slot: «Яндекс Директ | РСЯ | Баннер, видео | Не начато | ›». */
function NavRow({ parts, children }: { parts: string[]; children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <details className="rounded-lg border border-line">
      <summary className="flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2">
        {parts.map((p, i) => (
          <span key={p} className={i === 0 ? "font-medium" : "text-ink-muted"}>
            {t(`${kt}.nav.${p}`)}
          </span>
        ))}
        <span className="ml-auto">
          <StatusPill status="not_started" label={t(`${kt}.notStarted`)} />
        </span>
        <span aria-hidden>›</span>
      </summary>
      <div className="flex flex-col gap-2 border-t border-line px-3 py-2">{children}</div>
    </details>
  );
}

/** A tool not ported yet: its header and «Не начато». */
function ToolCard({ title, subtitle }: { title: string; subtitle: string }) {
  const { t } = useTranslation();
  return (
    <details className="rounded-lg border border-line">
      <summary className="flex cursor-pointer items-center justify-between gap-3 px-3 py-2">
        <span className="flex flex-col">
          <span className="font-medium">{title}</span>
          <span className="text-xs text-ink-muted">{subtitle}</span>
        </span>
        <StatusPill status="not_started" label={t(`${kt}.notStarted`)} />
      </summary>
      <p className="border-t border-line px-3 py-2 text-xs text-ink-muted">{t(`${kt}.cards.notPorted`)}</p>
    </details>
  );
}

/** «VK Реклама»: the paid SMM stages and the empty plan / fact (not ported beyond the header). */
function VkPaidSummary() {
  const { t } = useTranslation();
  const k = `${kt}.vkPaid`;
  const facts: [string, string][] = [
    ["planned", "0"],
    ["ready", "0"],
    ["launched", "0"],
    ["spent", "0 ₽"],
    ["result", "—"],
  ];
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-dashed border-line px-3 py-2">
      <div className="flex flex-wrap items-center gap-2">
        <span className="font-medium">{t(`${k}.title`)}</span>
        <span className="text-ink-muted">{t(`${k}.flow`)}</span>
        <span className="ml-auto text-xs text-ink-muted">{t(`${k}.stages`, { done: 0, total: 9 })}</span>
      </div>
      <span className="text-xs text-ink-muted">{t(`${k}.formats`)}</span>
      <span className="text-xs text-ink-muted">{t(`${k}.creatives`, { count: 0 })}</span>
      <div className="flex flex-wrap gap-3 text-xs">
        <span className="font-medium">{t(`${k}.planFact`)}</span>
        {facts.map(([key, v]) => (
          <span key={key}>
            {t(`${k}.${key}`)}: {v}
          </span>
        ))}
      </div>
    </section>
  );
}

/** «Яндекс Директ / Поиск · Продукт/Услуга». */
function SearchCard({ scope, data, subtitle }: { scope: ToolsScope; data: ProductPaidTools; subtitle: string }) {
  const { t } = useTranslation();
  const s = data.search;
  const mutations = useSearchMutations(scope);
  const error = Object.values(mutations).find((m) => m.error)?.error;
  return (
    <details className="rounded-lg border border-line">
      <summary className="flex cursor-pointer items-center justify-between gap-3 px-3 py-2">
        <span className="flex flex-col">
          <span className="font-medium">{t(`${kt}.cards.search.title`)}</span>
          <span className="text-xs text-ink-muted">{subtitle}</span>
        </span>
        <StatusPill status={CAMPAIGN_PILL[s.status]} label={t(`${kt}.status.${s.status}`)} />
      </summary>
      <div className="flex flex-col gap-4 border-t border-line px-3 py-3">
        <span className="text-xs font-medium uppercase tracking-wide text-ink-muted">{t(`${kt}.search.stage`)}</span>
        <Audience scope={scope} data={data} mutations={mutations} />
        {error && <Alert>{errorMessage(error, t("errors.generic"))}</Alert>}
        <Step
          number={1}
          title={t(`${kt}.search.steps.groups`)}
          meta={String(s.jtbd.reduce((n, j) => n + j.groups.length, 0))}
        >
          <SearchGroupsStep data={data} mutations={mutations} />
        </Step>
        <Step
          number={2}
          title={t(`${kt}.search.steps.launch`)}
          meta={t(`${kt}.search.launchMeta`, { ready: s.launch.count.ready, total: s.launch.count.total })}
        >
          <SearchLaunchStep data={data} mutations={mutations} />
        </Step>
        <Step number={3} title={t(`${kt}.search.steps.plan`)} meta={t(`${kt}.search.planNotApproved`)}>
          <SearchPlanStep data={data} mutations={mutations} />
        </Step>
      </div>
    </details>
  );
}

/** A collapsible step: «N Title · meta · развернуть ▸ / свернуть ▾». */
function Step({ number, title, meta, children }: { number: number; title: string; meta: string; children: ReactNode }) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <section className="rounded-lg border border-line">
      <button
        type="button"
        className="flex w-full items-center gap-3 px-3 py-2 text-left"
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        <span className="flex size-6 items-center justify-center rounded-full border border-line text-xs">
          {number}
        </span>
        <span className="font-medium">{title}</span>
        <span className="text-xs text-ink-muted">{meta}</span>
        <span className="ml-auto text-xs text-ink-muted">{t(`${kt}.${open ? "collapse" : "expand"}`)}</span>
      </button>
      {open && <div className="flex flex-col gap-4 border-t border-line px-3 py-3">{children}</div>}
    </section>
  );
}

/** «Аудитория и настройки канала»: the Gate 1 segment and the nine targeting fields. */
function Audience({
  scope,
  data,
  mutations,
}: {
  scope: ToolsScope;
  data: ProductPaidTools;
  mutations: SearchMutations;
}) {
  const { t } = useTranslation();
  const k = `${kt}.search`;
  const s = data.search;
  return (
    <section className="flex flex-col gap-2">
      <h5 className="font-semibold">{t(`${k}.audienceTitle`)}</h5>
      <p className="text-xs text-ink-muted">{t(`${k}.audienceLead`)}</p>
      <label className="flex flex-col gap-1">
        <span className="text-xs text-ink-muted">{t(`${k}.segment`)}</span>
        <select
          className="rounded-lg border border-line bg-surface px-2 py-1"
          value={s.segment_id ?? ""}
          onChange={(e) => mutations.segment.mutate(e.target.value || null)}
        >
          <option value="">{t(`${k}.segmentNone`)}</option>
          {s.segments.map((x) => (
            <option key={x.id} value={x.id}>
              {x.name || t(`${k}.segmentUnnamed`)}
            </option>
          ))}
        </select>
      </label>
      {s.segments.length === 0 && (
        <Link
          to="/projects/$projectId/gates/$gateSlug"
          params={{ projectId: scope.projectId, gateSlug: "analytics" }}
          hash={AUDIENCE_ANCHOR}
          className="text-xs text-accent underline"
        >
          {t(`${k}.segmentEmpty`)}
        </Link>
      )}
      <details className="rounded-lg border border-line">
        <summary className="cursor-pointer px-3 py-2 text-xs font-medium">{t(`${k}.targetingTitle`)}</summary>
        <div className="grid gap-2 border-t border-line px-3 py-2 sm:grid-cols-2">
          {s.targeting.map((f) => (
            <label key={f.field} className="flex flex-col gap-1">
              <span className="text-xs text-ink-muted">{t(`${k}.targeting.${f.field}.label`)}</span>
              <textarea
                key={f.value}
                rows={2}
                defaultValue={f.value}
                placeholder={t(`${k}.targeting.${f.field}.placeholder`)}
                className="rounded-lg border border-line bg-surface px-2 py-1"
                onBlur={(e) => {
                  if (e.target.value !== f.value) mutations.field.mutate({ field: f.field, value: e.target.value });
                }}
              />
            </label>
          ))}
        </div>
      </details>
    </section>
  );
}
