import type { GateSlug } from '@guru/api-client';
import type { TFunction } from 'i18next';

import { stepTitle, stepTitleKey } from '../gates/sidebar-anchors';

/** A sidebar unit's title in the navigator: the sidebar's own titles for company steps, the navigator's for product
 * and mixed units (and for every unit of the product route) (docs/domain/05 «Quick routes»). */
export function unitTitle(
  t: TFunction,
  exists: (key: string) => boolean,
  gate: GateSlug,
  key: string,
  title?: string | null,
  product = false,
): string {
  if (title != null || gate === 'reports')
    return stepTitle(t, gate, { key, title });
  const own = `navigator.units.${gate}.${key.replace(':', '.')}`;
  // A product step shares its key with the company unit of Gate 4 / Gate 5 («Настройка отчётности», «Узнал»).
  if (product && exists(own)) return t(own);
  if (exists(stepTitleKey(gate, key))) return t(stepTitleKey(gate, key));
  if (gate === 'analytics' && key.startsWith('product-card:'))
    return t('navigator.units.analytics.product-card-section', {
      section: t(
        `analytics.siteAudit.product.sections.${key.slice('product-card:'.length)}`,
      ),
    });
  return exists(own) ? t(own) : key;
}
