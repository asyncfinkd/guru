import {
  type ImplementationToolGroup,
  type PlanBaseAd,
  type PlanBaseFormat,
  type PlanPeriodUnit,
  type PlanPriority,
  type PlanRow,
  type PlanTopic,
  unwrap,
} from "@guru/api-client";
import { keepPreviousData, queryOptions, useMutation, useQueryClient } from "@tanstack/react-query";

import { api } from "../../lib/api";

export const kp = "implementation.plan";
export const kv = "implementation.viz";

export const contentPlanQuery = (projectId: string, priority: PlanPriority) =>
  queryOptions({
    queryKey: ["project", projectId, "implementation", "plan", priority],
    queryFn: () =>
      unwrap(
        api.GET("/api/projects/{id}/implementation/plan", {
          params: { path: { id: projectId }, query: { priority } },
        }),
      ),
    placeholderData: keepPreviousData,
  });

/** Every change of the plan answers 204; the plan (all priorities) is read again. */
export function usePlanMutations(projectId: string) {
  const qc = useQueryClient();
  const path = { params: { path: { id: projectId } } };
  const onSuccess = () => qc.invalidateQueries({ queryKey: ["project", projectId, "implementation", "plan"] });
  const period = useMutation({
    mutationFn: (body: { count: number; unit: PlanPeriodUnit }) =>
      unwrap(api.PUT("/api/projects/{id}/implementation/plan/period", { ...path, body })),
    onSuccess,
  });
  const base = useMutation({
    mutationFn: (body: { format: PlanBaseFormat; ad: PlanBaseAd }) =>
      unwrap(api.PUT("/api/projects/{id}/implementation/plan/base", { ...path, body })),
    onSuccess,
  });
  const add = useMutation({
    mutationFn: (body: { row: PlanRow; topic: PlanTopic }) =>
      unwrap(api.POST("/api/projects/{id}/implementation/plan/activities", { ...path, body })),
    onSuccess,
  });
  const date = useMutation({
    mutationFn: ({ activity, scheduled_date }: { activity: string; scheduled_date: string | null }) =>
      unwrap(
        api.PATCH("/api/projects/{id}/implementation/plan/activities/{activity}", {
          params: { path: { id: projectId, activity } },
          body: { scheduled_date },
        }),
      ),
    onSuccess,
  });
  const remove = useMutation({
    mutationFn: (activity: string) =>
      unwrap(
        api.DELETE("/api/projects/{id}/implementation/plan/activities/{activity}", {
          params: { path: { id: projectId, activity } },
        }),
      ),
    onSuccess,
  });
  const dock = useMutation({
    mutationFn: (body: { group: ImplementationToolGroup; activity: string | null }) =>
      unwrap(api.PUT("/api/projects/{id}/implementation/plan/tools", { ...path, body })),
    onSuccess,
  });
  return { period, base, add, date, remove, dock };
}

export const visualizationQuery = (projectId: string, priority: PlanPriority, week: string | undefined) =>
  queryOptions({
    queryKey: ["project", projectId, "implementation", "plan", "visualization", priority, week ?? "current"],
    queryFn: () =>
      unwrap(
        api.GET("/api/projects/{id}/implementation/plan/visualization", {
          params: { path: { id: projectId }, query: { priority, week } },
        }),
      ),
    placeholderData: keepPreviousData,
  });

/** «День активности» of a blog article (`null` = «Банк идей»); the plan and the calendar are read again. */
export function useArticleDate(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ article, scheduled_date }: { article: string; scheduled_date: string | null }) =>
      unwrap(
        api.PUT("/api/projects/{id}/implementation/plan/articles/{article}", {
          params: { path: { id: projectId, article } },
          body: { scheduled_date },
        }),
      ),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["project", projectId, "implementation", "plan"] }),
  });
}

const dayMonth = new Intl.DateTimeFormat("ru-RU", { day: "numeric", month: "long", timeZone: "UTC" });
const utc = (iso: string) => new Date(`${iso}T00:00:00Z`);

/** «30 ноября» (legacy `Intl` `day: numeric, month: long`). */
export const dayLabel = (iso: string) => dayMonth.format(utc(iso));

/** The parts of a week label: «1–7 декабря 2026», «30 ноября – 6 декабря 2026», «28 декабря 2026 – 3 января 2027». */
export function weekParts(start: string, end: string) {
  const a = utc(start);
  const b = utc(end);
  const monthOf = (d: Date) => dayMonth.format(d).replace(/^\d+\s*/, "");
  const key =
    a.getUTCFullYear() !== b.getUTCFullYear()
      ? "weekYears"
      : a.getUTCMonth() === b.getUTCMonth()
        ? "weekSame"
        : "weekLabel";
  return {
    key,
    from: a.getUTCDate(),
    fromMonth: monthOf(a),
    fromYear: a.getUTCFullYear(),
    to: b.getUTCDate(),
    month: monthOf(b),
    year: b.getUTCFullYear(),
  } as const;
}

const month = new Intl.DateTimeFormat("ru-RU", { month: "long", timeZone: "UTC" });

/** «30 ноябрь – 6 декабрь 2026» / «1–30 ноябрь 2026» (legacy month names in the nominative). */
export function periodParts(start: string, end: string) {
  const a = new Date(`${start}T00:00:00Z`);
  const b = new Date(`${end}T00:00:00Z`);
  return {
    same: a.getUTCFullYear() === b.getUTCFullYear() && a.getUTCMonth() === b.getUTCMonth(),
    from: a.getUTCDate(),
    fromMonth: month.format(a),
    to: b.getUTCDate(),
    month: month.format(b),
    year: b.getUTCFullYear(),
  };
}
