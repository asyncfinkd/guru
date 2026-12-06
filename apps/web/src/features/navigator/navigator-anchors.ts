import type { GateSlug } from "@guru/api-client";

import { stepAnchor } from "../gates/sidebar-anchors";
import type { Level } from "./navigator-store";

/** Where a navigator step leads: a gate page (or the passport) and the element to open there (CSS selectors). */
export type NavTarget = {
  page: { gate: GateSlug } | { passport: true };
  /** The element to open, scroll to and focus. */
  selector: string;
  /** A lazily mounted ancestor to open first (e.g. «Структура сайта - аудит»). */
  parent?: string;
  /** The product the page must show (set in the shared «категория → позиция» selector before opening). */
  productId?: string;
};

const id = (x: string) => `#${CSS.escape(x)}`;
const plan = (level: Level) => (level === "product" ? "g4-product" : "g4-company");

const GATE1_PRODUCT: Record<string, string> = {
  "product-demand": "product-demand-block",
  "product-comparison": "product-comparison-block",
  "unit-economics": "unit-economics-block",
  "product-card": "product-card-block",
  "service-page": "service-page-block",
};

/** The deep link of a step: `key` is a sidebar unit key of `gate` or a navigator block key (docs/domain/05 «Step
 * addresses»). `null`: there is no element to open. */
export function navTarget(gate: GateSlug, key: string, level: Level, productId: string | null): NavTarget | null {
  const product = productId ?? undefined;
  const on = (selector: string, extra: Partial<NavTarget> = {}): NavTarget => ({ page: { gate }, selector, ...extra });
  switch (gate) {
    case "starting-point":
      if (key === "product-catalog")
        return product ? { page: { passport: true }, selector: id(`passport-product-${product}`) } : null;
      if (key === "product-goal") return on(id("gate0-block-product-goal"), { productId: product });
      if (key === "product-foundation") return on(id("gate0-product-foundation"), { productId: product });
      if (key === "product") return on(id("gate0-block-product"), { productId: product });
      return on(id(`gate0-block-${key}`));
    case "analytics": {
      if (key.startsWith("product-card")) return on(id("product-card-block"), { productId: product });
      const block = GATE1_PRODUCT[key];
      if (block) return on(id(block), { productId: product });
      const a = stepAnchor(gate, key);
      return a ? on(id(a.id), { parent: a.parent && id(a.parent) }) : null;
    }
    case "traffic-readiness": {
      if (key.startsWith("product-")) return on(id(`g2-${key}`), { productId: product });
      const a = stepAnchor(gate, key);
      return a ? on(id(a.id), { parent: a.parent && id(a.parent) }) : null;
    }
    case "implementation": {
      if (key === "calendar") return on(id("marketing-calendar"));
      if (key === "blog") return on(id("g4-company-blog"), { parent: id("g4-company-plan") });
      if (key === "tools") return on(id("g4-company-tools"), { parent: id("g4-company-plan") });
      const p = plan(level);
      const productPart = level === "product" ? { productId: product } : {};
      if (key === "visualization") return on(id(`${p}-visualization`), productPart);
      if (key === "plan") return on(id(`${p}-plan`), productPart);
      if (key.startsWith("plan:"))
        return on(`${id(`${p}-plan`)} [data-plan-row="${key.slice(5)}"]`, { parent: id(`${p}-plan`), ...productPart });
      return null;
    }
    case "evaluation":
      if (key.startsWith("tool:"))
        return on(`section[data-gate-scope="${level}"] [data-evaluation-tool="${key.slice(5)}"]`, {
          ...(level === "product" ? { productId: product } : {}),
        });
      return null;
    case "forecasting":
      if (key === "recommendations") return on(id("command-recommendations"));
      if (key === "forecast") return on(id("summary"));
      // The product scope of Gate 5 is not ported: its stages have no element.
      return level === "company" ? on(id(`stage-${key}`)) : null;
    case "reports": {
      const a = stepAnchor(gate, key);
      return a ? on(id(a.id), { parent: a.parent && id(a.parent) }) : null;
    }
    default:
      return null;
  }
}

function openDetailsAround(el: Element) {
  for (let p = el.parentElement?.closest("details"); p; p = p.parentElement?.closest("details")) p.open = true;
  if (el instanceof HTMLDetailsElement) el.open = true;
}

/** Opens the target (its lazily mounted parent first) once the page has it, scrolls to it and moves focus there. */
export function revealTarget(target: Pick<NavTarget, "selector" | "parent">, timeoutMs = 6000) {
  const until = Date.now() + timeoutMs;
  const tick = () => {
    if (target.parent) {
      const parent = document.querySelector(target.parent);
      if (parent) openDetailsAround(parent);
    }
    const el = document.querySelector<HTMLElement>(target.selector);
    if (!el) {
      if (Date.now() < until) requestAnimationFrame(tick);
      return;
    }
    openDetailsAround(el);
    setTimeout(() => {
      // The page may still re-mount the block (a product switch, data arriving): wait for the settled element.
      if (document.querySelector(target.selector) !== el) {
        if (Date.now() < until) tick();
        return;
      }
      const focusable = el.matches("summary, a, button, input, select, textarea, [tabindex]")
        ? el
        : (el.querySelector<HTMLElement>(":scope > summary") ?? el);
      if (!focusable.hasAttribute("tabindex") && focusable === el && !el.matches("summary, a, button"))
        el.setAttribute("tabindex", "-1");
      // Focus first: focusing during a smooth scroll cancels it.
      focusable.focus({ preventScroll: true });
      el.scrollIntoView({ behavior: "smooth", block: "start" });
    }, 300);
  };
  tick();
}
