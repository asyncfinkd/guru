import type { LegalJurisdiction, LegalStep } from "@guru/api-client";

/** The order of the chips (legacy `G2L_JURISDICTIONS`). */
export const jurisdictions: LegalJurisdiction[] = ["ru", "eu", "ge", "other"];

/** Ticks or unticks a chip, keeping the chips' order. */
export function toggleJurisdiction(selected: LegalJurisdiction[], j: LegalJurisdiction): LegalJurisdiction[] {
  const next = selected.includes(j) ? selected.filter((x) => x !== j) : [...selected, j];
  return jurisdictions.filter((x) => next.includes(x));
}

/**
 * The badge word of a step that is not ready (legacy `pendingLabel`): «Не готово» for the scope, documents and
 * the banner, «Не проверено» for HTTPS, else the status label.
 */
export function pendingLabel(step: LegalStep): "notReady" | "notChecked" | null {
  if (step.state !== "not_started") return null;
  if (step.kind === "https") return "notChecked";
  return step.kind === "scope" || step.kind === "page" || step.kind === "cookie" ? "notReady" : null;
}

/** The result line of a document: its state, or how it was confirmed. */
export function pageResultKey(step: LegalStep): string | null {
  const p = step.page;
  if (!p) return null;
  if (p.state === "ready") return p.service_contract ? "contractDone" : "manual";
  return p.state;
}

/** Where a document's action leads: the Gate 0 field, the page itself, or nowhere. */
export function pageAction(step: LegalStep): "gate0" | "open" | null {
  const p = step.page;
  if (!p || p.state === "ready") return null;
  return p.state === "other_host" || p.state === "unchecked" ? "open" : "gate0";
}
