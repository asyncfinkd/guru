import type {
  TrafficService,
  TrafficServiceStep,
  TrafficStepResult,
  ProductTrafficService,
} from '@guru/api-client';

/** The DOM id of a step, for «Открыть шаг …» links. */
export const stepAnchor = (serviceId: string, stepId: string) =>
  `g2-${serviceId}-${stepId}`;

/** The DOM id of a step's title row (a sidebar target that opens no guide). */
export const stepTitleAnchor = (serviceId: string, stepId: string) =>
  `${stepAnchor(serviceId, stepId)}-title`;

/** The DOM id of a numbered section's header (`n` from 1). */
export const sectionAnchor = (serviceId: string, n: number) =>
  `g2-${serviceId}-section-${n}`;

/** A step is titled by its title, or by «что сделать» when it has none (legacy `g2UnifiedStepHtml`). */
export function stepTitle(step: TrafficServiceStep): string {
  return step.title || step.what;
}

/** «01», «02» … of a plain list; «1.1», «2.1» … of a sectioned service; a step's own number («3.1.1») wins. */
export function stepNumber(
  sectioned: boolean,
  section: number,
  index: number,
  own = '',
): string {
  if (own) return own;
  return sectioned
    ? `${section + 1}.${index + 1}`
    : String(index + 1).padStart(2, '0');
}

/** The first step that is neither ready nor «Не требуется»: it opens by default (legacy `currentId`). */
export function currentStep(service: TrafficService): string | null {
  if (service.status === 'not_needed') return null;
  for (const section of service.sections)
    for (const s of section.steps)
      if (s.state !== 'ready' && s.state !== 'not_needed') return s.id;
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

/**
 * The buttons of a reviewed step (legacy `g2directStepHtml`, `g2muStepHtml`): «Готово» / «Требует проверки» /
 * «Проблема», or «Подтвердить сверку» / «Проблема»; an optional step adds «Не требуется».
 */
export function reviewButtons(step: TrafficServiceStep): TrafficStepResult[] {
  if (step.review === 'none') return [];
  const base: TrafficStepResult[] =
    step.review === 'three' ? ['done', 'review', 'failed'] : ['done', 'failed'];
  return step.optional ? [...base, 'not_needed'] : base;
}

/** «N из M разделов готово · K не требуется» of a group of services (legacy `g2yCompanyRefreshSummary`). */
export function groupProgress(services: Pick<TrafficService, 'status'>[]): {
  ready: number;
  total: number;
  notNeeded: number;
} {
  const notNeeded = services.filter((s) => s.status === 'not_needed').length;
  return {
    ready: services.filter((s) => s.status === 'ready').length,
    total: services.length - notNeeded,
    notNeeded,
  };
}

export function groupStatus(
  services: Pick<TrafficService, 'status'>[],
): TrafficService['status'] {
  const active = services.filter(({ status }) => status !== 'not_needed');
  if (active.length === 0) return 'not_needed';
  if (active.some(({ status }) => status === 'problem')) return 'problem';
  if (active.some(({ status }) => status === 'recheck')) return 'recheck';
  if (active.every(({ status }) => status === 'ready')) return 'ready';
  if (active.some(({ status }) => status !== 'not_started'))
    return 'in_progress';
  return 'not_started';
}

/**
 * The «VK» group header (legacy `g2VkStatus` over its two services): «N из M шагов», «N из 2 разделов готово» and
 * the badge — a problem wins, all ready (or not needed) is ready, anything started is in progress.
 */
export function vkGroup(services: TrafficService[]): {
  status: TrafficService['status'];
  done: number;
  total: number;
  ready: number;
  count: number;
} {
  const statuses = services.map((s) => s.status);
  const status: TrafficService['status'] =
    statuses.length > 0 && statuses.every((x) => x === 'not_needed')
      ? 'not_needed'
      : statuses.includes('problem')
        ? 'problem'
        : statuses.every((x) => x === 'ready' || x === 'not_needed')
          ? 'ready'
          : statuses.some((x) => x !== 'not_started' && x !== 'not_needed')
            ? 'in_progress'
            : 'not_started';
  return {
    status,
    done: services.reduce((n, s) => n + s.done, 0),
    total: services.reduce((n, s) => n + s.total, 0),
    ready: statuses.filter((x) => x === 'ready' || x === 'not_needed').length,
    count: services.length,
  };
}

/** Product service steps are numbered 01, 02, … across its sections (live «Посадочная товара»). */
export function productNumbers(
  service: ProductTrafficService,
): Record<string, string> {
  const steps = service.sections.flatMap((s) => s.steps);
  return Object.fromEntries(
    steps.map((s, i) => [s.id, String(i + 1).padStart(2, '0')]),
  );
}

/** «Шаг 1.1 «…» · Требует проверки»: the first step of the lead test that does not count yet, numbered
 * section.step (legacy outcome hint). */
export function productHint(
  service: ProductTrafficService,
): { id: string; number: string; what: string } | null {
  for (const [si, section] of service.sections.entries()) {
    const i = section.steps.findIndex((s) => !s.ready);
    if (i >= 0) {
      const s = section.steps[i]!;
      return { id: s.id, number: `${si + 1}.${i + 1}`, what: s.what };
    }
  }
  return null;
}
