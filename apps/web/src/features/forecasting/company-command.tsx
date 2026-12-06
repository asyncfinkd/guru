import {
  type CompanyForecast,
  type ForecastGoal,
  type ForecastPeriodKey,
  type GoalMetric,
  type PassportPeriodLength,
  type PassportRange,
  unwrap,
} from "@guru/api-client";
import { queryOptions, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Card, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { CompanyAladdinParts, companyAladdinQuery } from "./company-aladdin";
import { CALENDAR_ANCHOR } from "../implementation/marketing-calendar-query";

const k = "forecasting";
const LENGTHS: PassportPeriodLength[] = ["7", "14", "28", "custom"];
const MONEY: GoalMetric[] = ["cpl", "cpa", "revenue", "profit"];
const linkCls = "text-sm font-medium text-brand underline-offset-2 hover:underline";
const fieldCls = "w-full rounded-lg border border-line bg-canvas px-3 py-2 text-sm text-ink disabled:opacity-100";

export const companyForecastQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "forecast", "company"],
    queryFn: () => unwrap(api.GET("/api/projects/{id}/forecast/company", { params: { path: { id: projectId } } })),
  });

/** `YYYY-MM-DD` → `DD.MM.YYYY` (legacy `gsfV14Date`). */
function day(value: string | null | undefined, fallback: string) {
  return value && /^\d{4}-\d{2}-\d{2}$/.test(value) ? value.split("-").reverse().join(".") : fallback;
}

/** ru-RU, up to two decimals, with the metric's unit (legacy `gsfV14Format`). */
function amount(metric: GoalMetric | null | undefined, value: string) {
  const text = new Intl.NumberFormat("ru-RU", { maximumFractionDigits: 2 }).format(Number(value));
  return text + (metric === "roi" ? "%" : metric && MONEY.includes(metric) ? " ₽" : "");
}

/** Gate 5 «Цель и период» and «Исходные показатели» of the company (docs/domain/02-gates-3-5.md «Цель и период ·
 * Исходные показатели»). Everything is read from the server; only the period controls write. */
export function CompanyCommand({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(companyForecastQuery(projectId));
  if (query.isPending) return <Skeleton className="h-64" />;
  if (query.isError) return <Alert>{errorMessage(query.error, t("errors.generic"))}</Alert>;
  const data = query.data;
  return (
    <Card id="forecast-plan" className="flex flex-col gap-6 p-6">
      <section aria-label={t(`${k}.command`)} className="flex flex-col gap-6">
        <GoalPart projectId={projectId} data={data} />
        <InputsPart projectId={projectId} data={data} />
        <CompanyAladdinParts projectId={projectId} />
      </section>
    </Card>
  );
}

function Readout({ label, value, hint, id }: { label: string; value: string; hint: string; id: string }) {
  return (
    <label htmlFor={id} className="flex flex-1 flex-col gap-1 text-sm">
      <span className="text-ink-muted">{label}</span>
      <input id={id} type="number" readOnly value={value} placeholder={hint} className={fieldCls} />
    </label>
  );
}

function GoalPart({ projectId, data }: { projectId: string; data: CompanyForecast }) {
  const { t } = useTranslation();
  const { goal, timing } = data;
  const range = (r: PassportRange | null | undefined) =>
    r
      ? `${day(r.start, t(`${k}.period.undefined`))} – ${day(r.end, t(`${k}.period.undefined`))}`
      : t(`${k}.period.undefined`);
  return (
    <div id="command-goal" className="flex flex-col gap-4">
      <div className="flex flex-wrap items-baseline gap-3">
        <h2 className="text-lg font-semibold">{t(`${k}.goal.title`)}</h2>
        <span className="text-sm text-ink-muted">{t(`${k}.goal.${goal.valid ? "valid" : "invalid"}`)}</span>
      </div>
      <div className="flex flex-wrap gap-4">
        <label className="flex flex-1 flex-col gap-1 text-sm">
          <span className="text-ink-muted">{t(`${k}.goal.goal`)}</span>
          <select disabled aria-label={t(`${k}.goal.goal`)} className={fieldCls}>
            <option>{goal.metric ? t(`${k}.goal.metric.${goal.metric}`) : t(`${k}.goal.noMetric`)}</option>
          </select>
        </label>
        <Readout
          id="forecast-target"
          label={t(`${k}.goal.target`)}
          value={goal.target_readout ?? ""}
          hint={t(`${k}.goal.targetHint`)}
        />
      </div>
      <div className="flex flex-col gap-3 rounded-lg border border-line px-4 py-3">
        <div className="flex flex-wrap items-baseline gap-3">
          <span className="text-sm font-semibold">{t(`${k}.period.label`)}</span>
          <span className="text-sm text-ink-muted">{t(`passportMetrics.status.${timing.status}`)}</span>
        </div>
        <PeriodControls projectId={projectId} data={data} />
        <div className="flex flex-wrap gap-8 text-sm">
          <div>
            <small className="block text-ink-muted">{t(`${k}.period.before`)}</small>
            <b>{range(timing.before)}</b>
          </div>
          <div>
            <small className="block text-ink-muted">{t(`${k}.period.after`)}</small>
            <b>{range(timing.after)}</b>
          </div>
        </div>
        {timing.planned ? (
          <div className="flex flex-col gap-1">
            <div
              role="progressbar"
              aria-label={t(`${k}.period.track`)}
              aria-valuemin={0}
              aria-valuemax={timing.n}
              aria-valuenow={timing.elapsed}
              className="h-2 overflow-hidden rounded-full bg-canvas"
            >
              <span
                className="block h-full bg-status-ready"
                style={{ width: `${(timing.elapsed / timing.n) * 100}%` }}
              />
            </div>
            <span className="text-sm text-ink-muted">
              {t(`${k}.period.elapsed`, { elapsed: timing.elapsed, n: timing.n })}
            </span>
          </div>
        ) : (
          timing.why && <span className="text-sm text-ink-muted">{t(`passportMetrics.why.${timing.why}`)}</span>
        )}
      </div>
      <p className="text-sm text-ink-muted">
        <GoalNote goal={goal} lastDay={timing.planned ? timing.after?.end : undefined} />
        <Link
          to="/projects/$projectId/gates/$gateSlug"
          params={{ projectId, gateSlug: "starting-point" }}
          hash="gate0-block-project-goal"
          className={linkCls}
        >
          {t(`${k}.goal.open`)}
        </Link>
      </p>
    </div>
  );
}

/** «Сохранённая цель: …» or «Для проверки достижения цели укажите …». */
function GoalNote({ goal, lastDay }: { goal: ForecastGoal; lastDay: string | undefined }) {
  const { t } = useTranslation();
  if (goal.valid && goal.target != null) {
    return (
      <>
        {t(`${k}.goal.saved`, {
          target: amount(goal.metric, goal.target),
          deadline: day(goal.deadline, t(`${k}.period.undefined`)),
        })}
        {!goal.current && t(`${k}.goal.checkDeadline`)}
      </>
    );
  }
  const fields = goal.missing.map((gap) =>
    t(`${k}.goal.gap.${gap}`, { date: day(lastDay, t(`${k}.period.undefined`)) }),
  );
  return <>{t(`${k}.goal.need`, { fields: fields.join(", ") || t(`${k}.goal.needDates`) })}</>;
}

function useSetPeriod(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (body: { key: ForecastPeriodKey; value: string }) =>
      unwrap(api.PUT("/api/projects/{id}/forecast/company/period", { params: { path: { id: projectId } }, body })),
    onSuccess: (next: CompanyForecast) => {
      qc.setQueryData(companyForecastQuery(projectId).queryKey, next);
      // The recommendations and their confirmations follow the period.
      void qc.invalidateQueries({ queryKey: companyAladdinQuery(projectId).queryKey });
    },
  });
}

/** «Дата изменений», «Длительность» and «Дней» (legacy `gsfV14Command` period fields). */
function PeriodControls({ projectId, data }: { projectId: string; data: CompanyForecast }) {
  const { t } = useTranslation();
  const save = useSetPeriod(projectId);
  const { settings } = data;
  const set = (key: ForecastPeriodKey, value: string) => save.mutate({ key, value });
  const custom = settings.duration === "custom";
  const days = custom ? settings.custom : (settings.duration ?? "");
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap items-end gap-6">
        <Field label={t(`${k}.period.change`)}>
          {/* Saved on blur: a date field reports valid partial years (0002…) while the year is being typed. */}
          <input
            key={settings.change}
            type="date"
            aria-label={t(`${k}.period.change`)}
            className="w-44 rounded-lg border border-line bg-surface px-2 py-1 text-sm"
            defaultValue={settings.change}
            disabled={save.isPending}
            onBlur={(e) => e.target.value !== settings.change && set("change", e.target.value)}
          />
        </Field>
        <div className="flex flex-col gap-1 text-xs">
          <span className="text-ink-muted">{t(`${k}.period.duration`)}</span>
          <div role="group" aria-label={t(`${k}.period.durationGroup`)} className="flex gap-1">
            {LENGTHS.map((length) => (
              <button
                key={length}
                type="button"
                aria-pressed={settings.duration === length}
                disabled={save.isPending}
                onClick={() => set("duration", length)}
                className={`rounded-lg border px-3 py-1 text-sm ${
                  settings.duration === length ? "border-brand bg-brand-soft font-medium" : "border-line bg-surface"
                }`}
              >
                {length === "custom" ? t(`${k}.period.custom`) : t(`${k}.period.days`, { n: length })}
              </button>
            ))}
          </div>
        </div>
        <Field label={t(`${k}.period.customDays`)}>
          <input
            key={`${settings.duration ?? ""}:${days}`}
            type="number"
            min={1}
            max={550}
            step={1}
            readOnly={!custom}
            disabled={save.isPending}
            aria-label={t(`${k}.period.customDaysLabel`)}
            defaultValue={days}
            className="w-24 rounded-lg border border-line bg-surface px-2 py-1 text-sm read-only:bg-canvas"
            onBlur={(e) => custom && e.target.value !== settings.custom && set("custom", e.target.value)}
          />
        </Field>
      </div>
      {save.isError && (
        <span className="text-xs text-status-problem">{errorMessage(save.error, t("errors.generic"))}</span>
      )}
    </div>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="flex flex-col gap-1 text-xs">
      <span className="text-ink-muted">{label}</span>
      {children}
    </label>
  );
}

function InputsPart({ projectId, data }: { projectId: string; data: CompanyForecast }) {
  const { t } = useTranslation();
  const { inputs } = data;
  return (
    <div id="command-inputs" className="flex flex-col gap-4">
      <h2 className="text-lg font-semibold">{t(`${k}.inputs.title`)}</h2>
      <div className="flex flex-wrap gap-4">
        <Readout
          id="forecast-budget"
          label={t(`${k}.inputs.budget`)}
          value={inputs.budget ?? ""}
          hint={t(`${k}.inputs.budgetHint`)}
        />
        <Readout
          id="forecast-cpl"
          label={t(`${k}.inputs.cpl`)}
          value={inputs.desired_cpl ?? ""}
          hint={t(`${k}.inputs.cplHint`)}
        />
      </div>
      <div className="flex flex-col gap-1 text-sm text-ink-muted">
        <span>{t(`${k}.inputs.noFacts`)}</span>
        <span>{t(`${k}.inputs.campaigns`, { n: inputs.campaigns })}</span>
        {inputs.calendar && <span>{t(`${k}.inputs.calendar`, inputs.calendar)}</span>}
        <span>
          <Link to="/projects/$projectId/passport" params={{ projectId }} className={linkCls}>
            {t(`${k}.inputs.passport`)}
          </Link>
          {" · "}
          <Link
            to="/projects/$projectId/gates/$gateSlug"
            params={{ projectId, gateSlug: "implementation" }}
            className={linkCls}
          >
            {t(`${k}.inputs.campaignsLink`)}
          </Link>
          {" · "}
          <Link
            to="/projects/$projectId/gates/$gateSlug"
            params={{ projectId, gateSlug: "implementation" }}
            hash={CALENDAR_ANCHOR}
            className={linkCls}
          >
            {t(`${k}.inputs.calendarLink`)}
          </Link>
        </span>
      </div>
    </div>
  );
}
