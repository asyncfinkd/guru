import type { TrafficStepResult, TrafficStepState, WebmasterService, WebmasterStep } from "@guru/api-client";

/** i18n key of a step state (legacy `g2wmLabel`). */
export function webmasterStateKey(state: TrafficStepState): string {
  switch (state) {
    case "needs_check":
    case "review":
      return "traffic.needsCheck";
    case "ready":
      return "traffic.status.ready";
    case "problem":
      return "traffic.status.problem";
    case "not_needed":
      return "traffic.status.not_needed";
    case "recheck":
      return "traffic.status.recheck";
    case "in_progress":
      return "traffic.status.in_progress";
    default:
      return "traffic.status.not_started";
  }
}

/** The marker before a step title: ✓ ready, ! problem. */
export function webmasterMarker(state: TrafficStepState): string {
  return state === "ready" ? "✓" : state === "problem" ? "!" : "";
}

export type WebmasterStepView = {
  /** «Текущее состояние: …» as an i18n key. */
  labelKey: string;
  /** «Результат: …» as i18n keys, joined. */
  factKeys: string[];
  /** «Как сделать» with «Где нажать / Как проверить» (and «Следующее действие» unless not needed); otherwise only
   * the instruction. */
  action: boolean;
  /** «Подтвердить успешную проверку в сервисе» with its «Критерий успеха». */
  confirm: boolean;
  /** «Снять подтверждение» is shown (enabled only for a confirmed step). */
  reset: boolean;
};

/**
 * What a step shows (legacy `g2wmDiagnosticStepHtml` without the Webmaster API and the automatic checks): 1.1 / 1.2
 * ask for the user's observation in the service; 2.1, 2.2, 3.4 wait for the automatic check.
 */
export function webmasterStepView(step: WebmasterStep, service: WebmasterService): WebmasterStepView {
  const k = "traffic.webmaster";
  const notNeeded = step.state === "not_needed";
  if (notNeeded)
    return {
      labelKey: "traffic.status.not_needed",
      factKeys: [`${k}.fact.notNeeded`],
      action: true,
      confirm: false,
      reset: false,
    };
  if (!step.manual)
    return {
      labelKey: `${k}.actionNeeded`,
      factKeys: [`${k}.fact.notRun`],
      action: true,
      confirm: false,
      reset: false,
    };
  const ready = step.state === "ready";
  const fact = [ready ? `${k}.fact.confirmed` : `${k}.fact.connection`];
  if (step.id === "s11" && service.https_confirmed) fact.push(`${k}.fact.https`);
  return {
    labelKey: webmasterStateKey(step.state),
    factKeys: fact,
    action: !ready,
    confirm: !ready && service.site_target,
    reset: !!step.result,
  };
}

/** The saved mark as legacy shows it in «История и сохранённые пользовательские отметки». */
export function webmasterHistory(step: WebmasterStep): string {
  if (!step.result) return "{}";
  const result: Record<TrafficStepResult, string> = {
    done: "passed",
    failed: "failed",
    review: "pending",
    not_needed: "not_needed",
  };
  return JSON.stringify({ result: result[step.result], fingerprint: step.made_for ?? "" }, null, 2);
}
