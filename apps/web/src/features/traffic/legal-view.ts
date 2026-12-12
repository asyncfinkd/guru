import type { LegalJurisdiction, LegalStep } from '@guru/api-client';

/** The order of the chips (legacy `G2L_JURISDICTIONS`). */
export const jurisdictions: LegalJurisdiction[] = ['ru', 'eu', 'ge', 'other'];

/** Ticks or unticks a chip, keeping the chips' order. */
export function toggleJurisdiction(
  selected: LegalJurisdiction[],
  j: LegalJurisdiction,
): LegalJurisdiction[] {
  const next = selected.includes(j)
    ? selected.filter((x) => x !== j)
    : [...selected, j];
  return jurisdictions.filter((x) => next.includes(x));
}

/**
 * The badge word of a step that is not ready (legacy `pendingLabel`): «Не готово» for the scope, documents and
 * the banner, «Не проверено» for HTTPS, else the status label.
 */
export function pendingLabel(
  step: LegalStep,
): 'notReady' | 'notChecked' | null {
  if (step.state !== 'not_started') return null;
  if (step.kind === 'https') return 'notChecked';
  return step.kind === 'scope' || step.kind === 'page' || step.kind === 'cookie'
    ? 'notReady'
    : null;
}

/** The result line of a document: its state, or how it was confirmed. */
export function pageResultKey(step: LegalStep): string | null {
  const p = step.page;
  if (!p) return null;
  if (p.state === 'ready' && p.manual)
    return p.service_contract ? 'contractDone' : 'manual';
  return p.state;
}

/**
 * Where a document's action leads (legacy `g2LegalAction`): the Gate 0 field, the page itself, the page check, or
 * nowhere.
 */
export function pageAction(step: LegalStep): 'gate0' | 'open' | 'run' | null {
  const p = step.page;
  if (!p || p.state === 'ready') return null;
  if (p.state === 'unchecked' || p.state === 'no_answer') return 'run';
  return p.state === 'other_host' ||
    p.state === 'incomplete' ||
    p.state === 'manual_review'
    ? 'open'
    : 'gate0';
}

/** «Проверка: <время>, ответ получен / не получен (HTTP N)» of the details (legacy `g2LegalDetailsHtml`). */
export function checkAnswer(
  page: NonNullable<LegalStep['page']>,
): 'never' | 'ok' | 'code' | 'none' {
  if (!page.check) return 'never';
  if (page.check.available) return 'ok';
  return page.check.code ? 'code' : 'none';
}

/** A Gate 1 card title as the link names it: without « · Компания». */
export function cardTitle(full: string): string {
  return full.replace(/ · Компания$/, '');
}

/** The first step a confirmed test lead still waits for (legacy `g2ServiceBlockVerificationHint`). */
export type TestBlocker = {
  id: string;
  number: string;
  title: string;
  label: 'needsCheck' | 'problem' | 'notStarted';
};

/**
 * «Работает» of «Проверьте форму тестовой заявкой» (legacy `g2wCanConfirm`): possible once every other step is
 * ready; otherwise the hint names the first step that is not, numbered as shown.
 */
export function testGate(sections: { steps: LegalStep[] }[]): {
  canConfirm: boolean;
  blocker: TestBlocker | null;
} {
  for (const [si, section] of sections.entries())
    for (const [i, step] of section.steps.entries()) {
      if (step.kind === 'result' || step.state === 'ready') continue;
      // An unconfirmed scope and a step waiting for its input read «Требует проверки» (legacy `check.valid`).
      const label =
        step.state === 'problem'
          ? 'problem'
          : step.kind === 'scope' || step.result || step.state !== 'not_started'
            ? 'needsCheck'
            : 'notStarted';
      return {
        canConfirm: false,
        blocker: {
          id: step.id,
          number: `${si + 1}.${i + 1}`,
          title: step.title,
          label,
        },
      };
    }
  return { canConfirm: true, blocker: null };
}
