import type { GateSlug } from "@guru/api-client";
import type { TFunction } from "i18next";

import { stepTitle, stepTitleKey } from "../gates/sidebar-anchors";

/** A sidebar unit's title in the navigator: the sidebar's own titles for company steps, the navigator's for product
 * and mixed units (docs/domain/05 «Quick routes»). */
export function unitTitle(
  t: TFunction,
  exists: (key: string) => boolean,
  gate: GateSlug,
  key: string,
  title?: string | null,
): string {
  if (title != null || gate === "reports") return stepTitle(t, gate, { key, title });
  if (exists(stepTitleKey(gate, key))) return t(stepTitleKey(gate, key));
  if (gate === "analytics" && key.startsWith("product-card:"))
    return t("navigator.units.analytics.product-card-section", {
      section: t(`analytics.siteAudit.product.sections.${key.slice("product-card:".length)}`),
    });
  const own = `navigator.units.${gate}.${key.replace(":", ".")}`;
  return exists(own) ? t(own) : key;
}
