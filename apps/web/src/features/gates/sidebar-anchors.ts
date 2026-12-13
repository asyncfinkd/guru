import type { GateSlug } from '@guru/api-client';

/** Where a sidebar step lives on its gate page: the element `id`, inside a lazily mounted `parent` when there is one. */
export type StepAnchor = { id: string; parent?: string };

const TRAFFIC_GROUP: Record<string, string> = {
  'company-webmaster': 'g2-group-yandex',
  'company-yandex-business': 'g2-group-yandex',
  'company-yandex-direct': 'g2-group-yandex',
  'company-ga4': 'g2-group-google',
  'company-gsc': 'g2-group-google',
  'company-google-ads': 'g2-group-google',
};

const METRIKA = 'g2-company-yandex-metrika';

/** The block a sidebar step opens (docs/domain/00 «Sidebar block lists»). `null`: the gate page has no such block yet. */
export function stepAnchor(slug: GateSlug, key: string): StepAnchor | null {
  switch (slug) {
    case 'starting-point':
      return { id: `gate0-block-${key}` };
    case 'analytics':
      if (key === 'target-audience') return { id: 'gate1-target-audience' };
      if (key.startsWith('site-audit:'))
        return {
          id: `site-audit-${key.slice('site-audit:'.length)}`,
          parent: 'site-audit',
        };
      return { id: `analytics-${key}` };
    case 'traffic-readiness':
      if (key === 'company-vk') return { id: 'g2-group-vk' };
      if (key === 'company-vk-ads')
        return { id: 'g2-company-vk-ads', parent: 'g2-group-vk' };
      // «Яндекс Метрика · Компания» is two live units: «счётчик» opens step 1.2, «конверсионная цель» section 3.
      if (key === 'company-counter')
        return { id: `${METRIKA}-s12-title`, parent: 'g2-group-yandex' };
      if (key === 'company-goal')
        return { id: `${METRIKA}-section-3`, parent: 'g2-group-yandex' };
      return TRAFFIC_GROUP[key]
        ? { id: `g2-${key}`, parent: TRAFFIC_GROUP[key] }
        : { id: `g2-${key}` };
    case 'implementation':
      // Gate 3 company units (00 «Sidebar block lists»): the message, a 5A tool card, the blog.
      if (key === 'message') return { id: 'g4-company-message' };
      if (key === 'blog')
        return { id: 'g4-company-blog', parent: 'g4-company-plan' };
      // A tool card shows in «Рекомендации по работе с инструментами» or docked under a plan activity.
      if (key.startsWith('tool:'))
        return {
          id: `g4-tool-${key.slice('tool:'.length)}`,
          parent: 'g4-company-plan',
        };
      return null;
    case 'reports': {
      // A journal task `<section>:<id>`: its row, inside its section.
      const [section, id] = key.split(':');
      return id
        ? { id: `journal-task-${id}`, parent: `journal-section-${section}` }
        : null;
    }
    default:
      return null;
  }
}

/** i18n key of a step's title (`site-audit:home` → `…analytics.site-audit.home`). */
export function stepTitleKey(slug: GateSlug, key: string): string {
  return `gates.sidebar.steps.${slug}.${key.replace(':', '.')}`;
}

/** A step's title: its own (a journal task's «Название», empty → «Задача») or the block's by key. */
export function stepTitle(
  t: (key: string) => string,
  slug: GateSlug,
  step: { key: string; title?: string | null },
) {
  if (step.title != null)
    return step.title.trim() || t('reports.journal.untitled');
  return t(stepTitleKey(slug, step.key));
}

function openAt(id: string): HTMLElement | null {
  const el = document.getElementById(id);
  if (!el) return null;
  for (
    let p = el.parentElement?.closest('details');
    p;
    p = p.parentElement?.closest('details')
  )
    p.open = true;
  const details =
    el instanceof HTMLDetailsElement ? el : el.querySelector('details');
  if (details) details.open = true;
  return el;
}

/** Open the step's block (and its parent, which mounts it) once the page has it, then bring it into view. */
export function reveal(anchor: StepAnchor, timeoutMs = 5000) {
  const until = Date.now() + timeoutMs;
  const tick = () => {
    if (anchor.parent) openAt(anchor.parent);
    const el = openAt(anchor.id);
    // Let the page settle (router scroll reset, blocks above loading) before scrolling.
    if (el)
      setTimeout(
        () => el.scrollIntoView({ behavior: 'smooth', block: 'start' }),
        300,
      );
    else if (Date.now() < until) requestAnimationFrame(tick);
  };
  tick();
}
