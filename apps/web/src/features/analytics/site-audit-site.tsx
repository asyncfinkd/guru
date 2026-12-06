import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { k } from "./site-audit-parts";

/** Building blocks of the site-like page cards («Карточка товара», «Страница услуги»): each section shows the block
 * as the visitor sees it, with its editors under it. Presentation only. */

/** A dashed stand-in for an image, a video or an empty list on the page. */
export function SitePlaceholder({ title, hint }: { title: string; hint?: string }) {
  return (
    <div className="flex flex-col items-center justify-center gap-0.5 rounded-lg border border-dashed border-line bg-canvas px-3 py-6 text-center">
      <b className="text-xs">{title}</b>
      {hint && <small className="text-xs text-ink-faint">{hint}</small>}
    </div>
  );
}

/** The block as the visitor sees it. */
export function SitePreview({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div
      role="group"
      aria-label={label}
      className="@container flex flex-col gap-3 rounded-lg border border-line bg-canvas p-4"
    >
      {children}
    </div>
  );
}

/** A button of the page; an empty text shows its field label, dashed. */
export function SiteButton({
  text,
  empty,
  variant = "primary",
}: {
  text: string;
  empty?: string;
  variant?: "primary" | "secondary" | "inverse";
}) {
  const base = "inline-flex self-start rounded-lg px-3 py-1.5 text-sm font-medium";
  if (!text) return <span className={`${base} border border-dashed border-line text-ink-faint`}>{empty}</span>;
  const look = {
    primary: "bg-brand text-on-brand",
    secondary: "border border-brand text-brand",
    inverse: "bg-surface text-ink",
  }[variant];
  return (
    <button type="button" className={`${base} ${look}`}>
      {text}
    </button>
  );
}

/** A text of the page; empty, it shows its field label in faint italics. */
export function SiteText({ value, empty, className = "" }: { value: string; empty: string; className?: string }) {
  return <p className={value ? className : `${className} italic text-ink-faint`}>{value || empty}</p>;
}

/** The page inside a browser window with its address (the product URL from «Платформа»). */
export function SiteWindow({ url, label, children }: { url: string; label: string; children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <section aria-label={label} className="overflow-hidden rounded-xl border border-line bg-surface">
      <div className="flex items-center gap-2 border-b border-line bg-canvas px-3 py-2">
        <span aria-hidden="true" className="flex gap-1">
          {[0, 1, 2].map((i) => (
            <span key={i} className="size-2.5 rounded-full bg-line" />
          ))}
        </span>
        <span className="min-w-0 flex-1 truncate rounded-md border border-line bg-surface px-2 py-0.5 text-xs text-ink-muted">
          {url || t(`${k}.site.noUrl`)}
        </span>
      </div>
      <div className="flex flex-col gap-3 p-3">{children}</div>
    </section>
  );
}

/** «Тексты и статусы элементов»: the block's editors under its preview. */
export function SiteEditors({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <section aria-label={t(`${k}.site.editors`)} className="@container flex flex-col gap-2">
      <h3 className="text-xs font-semibold uppercase tracking-wide text-ink-muted">{t(`${k}.site.editors`)}</h3>
      <div className="grid gap-2 @xl:grid-cols-2">{children}</div>
    </section>
  );
}

const MARKED = new Set(["needs_improvement", "broken", "missing", "not_needed"]);

/** An element of the preview with its «Статус элемента» when it asks for work (not colour only: the label is shown). */
export function SiteMark({ flag, children }: { flag: string; children: ReactNode }) {
  const { t } = useTranslation();
  if (!MARKED.has(flag)) return <>{children}</>;
  const tone =
    flag === "needs_improvement"
      ? "border-status-work text-status-work"
      : flag === "not_needed"
        ? "border-line text-ink-faint"
        : "border-status-problem text-status-problem";
  return (
    <div className={`relative flex flex-col gap-1 ${flag === "not_needed" ? "opacity-60" : ""}`}>
      <span className={`self-start rounded-full border px-2 text-[11px] font-medium ${tone}`}>
        {t(`${k}.generic.flags.${flag}`)}
      </span>
      {children}
    </div>
  );
}
