import type { TrafficService, TrafficServiceStatus, TrafficServiceStep } from "@guru/api-client";

/** The DOM id of a step, for «Открыть шаг …» links. */
export const stepAnchor = (serviceId: string, stepId: string) => `g2-${serviceId}-${stepId}`;

/** A step is titled by its title, or by «что сделать» when it has none (legacy `g2UnifiedStepHtml`). */
export function stepTitle(step: TrafficServiceStep): string {
  return step.title || step.what;
}

/** «01», «02» … of a plain list; «1.1», «2.1» … of a sectioned service. */
export function stepNumber(sectioned: boolean, section: number, index: number): string {
  return sectioned ? `${section + 1}.${index + 1}` : String(index + 1).padStart(2, "0");
}

/**
 * Ready steps of a section and its status (legacy `g2SectionedGroupProgress`): a problem wins; a step that
 * waits for Gate 0 («Требует проверки») already makes the section «В работе».
 */
export function sectionProgress(
  steps: TrafficServiceStep[],
  notNeeded: boolean,
): { done: number; total: number; status: TrafficServiceStatus } {
  const done = notNeeded ? 0 : steps.filter((s) => s.state === "ready").length;
  const status: TrafficServiceStatus = notNeeded
    ? "not_needed"
    : steps.some((s) => s.state === "problem")
      ? "problem"
      : done === steps.length
        ? "ready"
        : done || steps.some((s) => s.state === "needs_check" || s.state === "review")
          ? "in_progress"
          : "not_started";
  return { done, total: steps.length, status };
}

/** The first step that is not ready: it opens by default (legacy `currentId`). */
export function currentStep(service: TrafficService): string | null {
  if (service.status === "not_needed") return null;
  for (const section of service.sections) for (const s of section.steps) if (s.state !== "ready") return s.id;
  return null;
}

/** Steps before each section, so a plain list keeps counting «01»… across its titled groups. */
export function stepOffsets(service: TrafficService): number[] {
  let n = 0;
  return service.sections.map((s) => {
    const at = n;
    n += s.steps.length;
    return at;
  });
}
