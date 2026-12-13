import type { NavTarget } from './navigator-anchors';
import type { GateSlug, NavigatorMissingItem } from '@guru/api-client';
import type { TFunction } from 'i18next';

export const k = 'navigator.missing';

/** Where the field labels of a Gate 0 block live. */
const FIELD_LABELS: Record<string, string> = {
  'project-goal': 'startingPoint.goal.fields',
  'brand-purpose': 'startingPoint.brand.fields',
  positioning: 'startingPoint.positioning.fields',
};

const sel = (x: string) => `#${CSS.escape(x)}`;

/** The deep link of one «Не хватает:» line: the block's own target narrowed to the field or the step
 * (docs/domain/05 «What blocks readiness»). */
export function missingTarget(
  base: NavTarget,
  gate: GateSlug,
  key: string,
  item: NavigatorMissingItem,
): NavTarget {
  const inside = { ...base, parent: base.parent ?? base.selector };
  if (item.kind === 'field' && item.field) {
    const scope =
      key === 'project-goal'
        ? `${base.selector} [data-goal-primary]`
        : base.selector;
    return { ...inside, selector: `${scope} [data-field="${item.field}"]` };
  }
  if (item.kind === 'step' && item.step && gate === 'traffic-readiness') {
    const ids = key.startsWith('product-')
      ? [`product-step-${key}-${item.step}`, `g2-${key}-${item.step}`]
      : [`g2-${key}-${item.step}`];
    return { ...inside, selector: ids.map(sel).join(', ') };
  }
  return base;
}

/** The text of one line. */
export function missingLabel(
  t: TFunction,
  key: string,
  item: NavigatorMissingItem,
): string {
  switch (item.kind) {
    case 'field': {
      const field = item.field ?? '';
      if (key.startsWith('tool:'))
        return t(`${k}.${item.filled ? 'checkField' : 'fillField'}`, {
          label: t(`implementation.tools.${field}`),
        });
      const base = FIELD_LABELS[key];
      return base
        ? t(`${base}.${field}`)
        : t(`${k}.fillField`, { label: field });
    }
    case 'step':
      return t(`${k}.step`, {
        n: String(item.number ?? 0).padStart(2, '0'),
        title: item.title ?? '',
      });
    case 'site_check':
      return t(`${k}.siteCheck`);
    default:
      return t(`${k}.block`);
  }
}
