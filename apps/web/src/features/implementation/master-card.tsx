import type { MasterCampaignField, ProductPaidTools } from "@guru/api-client";
import { useTranslation } from "react-i18next";

import { Alert } from "../../components/ui";
import { errorMessage } from "../../lib/api";
import { StatusPill } from "../starting-point/status-pill";
import { type ToolsScope, kt } from "./paid-tools-query";
import { useMasterMutations } from "./rsya-query";

const k = `${kt}.master`;
const input = "w-full rounded-lg border border-line bg-surface px-2 py-1";
const DECISIONS = ["prepare", "hold", "launched"] as const;
const LAUNCH_STATUSES = ["draft", "ready", "launched", "paused"] as const;

/**
 * «Яндекс Директ / Мастер кампаний · Продукт/Услуга» (docs/domain/02-gates-3-5.md «Яндекс Директ / Мастер кампаний
 * · Продукт/Услуга»): the campaign card of a Gate 0 paid channel with its audience panel.
 */
export function MasterCard({ scope, data }: { scope: ToolsScope; data: ProductPaidTools }) {
  const { t } = useTranslation();
  const m = data.master;
  const mutations = useMasterMutations(scope);
  const error = mutations.field.error ?? mutations.segment.error;
  const save = (field: MasterCampaignField, value: string) => mutations.field.mutate({ field, value });
  const label = m.label === "status" ? t(`${kt}.rsya.status.${m.status}`) : t(`${k}.label.${m.label}`);
  const text = (field: MasterCampaignField, value: string, title: string, placeholder?: string | null) => (
    <label className="flex flex-col gap-1">
      <span className="text-xs text-ink-muted">{title}</span>
      <input
        key={value}
        className={input}
        defaultValue={value}
        placeholder={placeholder ?? undefined}
        onBlur={(e) => e.target.value !== value && save(field, e.target.value)}
      />
    </label>
  );
  return (
    <details className="rounded-lg border border-line">
      <summary className="flex cursor-pointer items-center justify-between gap-3 px-3 py-2">
        <span className="flex flex-col">
          <span className="font-medium">{t(`${kt}.cards.master.title`)}</span>
          <span className="text-xs text-ink-muted">{t(`${kt}.cards.master.subtitle`)}</span>
        </span>
        <StatusPill status={m.status} label={label} />
      </summary>
      <div className="flex flex-col gap-3 border-t border-line px-3 py-3 text-sm">
        <span className="text-xs font-medium uppercase tracking-wide text-ink-muted">{t(`${k}.role`)}</span>
        {error && <Alert>{errorMessage(error, t("errors.generic"))}</Alert>}
        <details className="rounded-lg border border-line">
          <summary className="cursor-pointer px-3 py-2 text-xs font-medium">{t(`${k}.audienceTitle`)}</summary>
          <div className="flex flex-col gap-2 border-t border-line px-3 py-2">
            <label className="flex flex-col gap-1">
              <span className="text-xs text-ink-muted">{t(`${k}.segment`)}</span>
              <select
                className={input}
                value={m.segment_id ?? ""}
                onChange={(e) => mutations.segment.mutate(e.target.value || null)}
              >
                <option value="">{t(`${k}.segmentNone`)}</option>
                {m.segments.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name || t(`${kt}.search.segmentUnnamed`)}
                  </option>
                ))}
              </select>
            </label>
            {m.segment_id && (
              <label className="flex flex-col gap-1">
                <span className="text-xs text-ink-muted">{t(`${k}.jtbd`)}</span>
                <select className={input} value={m.jtbd_key} onChange={(e) => save("jtbd", e.target.value)}>
                  <option value="">{t(`${k}.jtbdNone`)}</option>
                  {m.jtbd_options.map((j) => (
                    <option key={j.key} value={j.key}>
                      {j.text}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {m.summary && (
              <dl className="grid gap-1 text-xs sm:grid-cols-[10rem_1fr]">
                {(["who", "need", "jtbd", "value"] as const).map((key) => (
                  <div key={key} className="contents">
                    <dt className="text-ink-muted">{t(`${k}.summary.${key}`)}</dt>
                    <dd>{m.summary?.[key] || "—"}</dd>
                  </div>
                ))}
              </dl>
            )}
            <div className="grid gap-2 sm:grid-cols-2">
              {m.targeting.map((f) => (
                <label key={f.field} className="flex flex-col gap-1">
                  <span className="text-xs text-ink-muted">{t(`${kt}.search.targeting.${f.field}.label`)}</span>
                  <textarea
                    key={f.value}
                    rows={2}
                    defaultValue={f.value}
                    placeholder={t(`${kt}.search.targeting.${f.field}.placeholder`)}
                    className={input}
                    onBlur={(e) => e.target.value !== f.value && save(f.field, e.target.value)}
                  />
                </label>
              ))}
            </div>
          </div>
        </details>
        <div className="grid gap-2 sm:grid-cols-2">
          <label className="flex flex-col gap-1">
            <span className="text-xs text-ink-muted">{t(`${k}.decision`)}</span>
            <select className={input} value={m.decision ?? ""} onChange={(e) => save("decision", e.target.value)}>
              <option value="">{t(`${k}.unset`)}</option>
              {DECISIONS.map((d) => (
                <option key={d} value={d}>
                  {t(`${k}.decisions.${d}`)}
                </option>
              ))}
            </select>
          </label>
          <label className="flex flex-col gap-1">
            <span className="text-xs text-ink-muted">{t(`${k}.launchStatus`)}</span>
            <select
              className={input}
              value={m.launch_status ?? ""}
              onChange={(e) => save("launch_status", e.target.value)}
            >
              <option value="">{t(`${k}.unset`)}</option>
              {LAUNCH_STATUSES.map((s) => (
                <option key={s} value={s}>
                  {t(`${k}.launchStatuses.${s}`)}
                </option>
              ))}
            </select>
          </label>
          {text("campaign_name", m.campaign_name, t(`${k}.name`), m.default_name)}
          {text("objective", m.objective, t(`${k}.objective`), m.default_objective)}
          <div className="flex flex-col gap-1">
            <span className="text-xs text-ink-muted">
              {t(`${k}.landing`)} · {t(`${k}.landingSource`)}
            </span>
            <input className={input} readOnly value={m.landing_url} placeholder={t(`${k}.landingNone`)} />
          </div>
          {text("budget", m.budget, t(`${k}.budget`))}
          {text("utm", m.utm, t(`${k}.utm`), t(`${k}.utmPlaceholder`))}
        </div>
        <p className="text-xs italic text-ink-muted">{t(`${k}.note`)}</p>
      </div>
    </details>
  );
}
