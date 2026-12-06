import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { CtaPicker, k } from "./site-audit-parts";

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

/** The page inside the editor (legacy `goat-product-page-frame-v515`): a white page with its own padding. */
export function SiteFrame({ children }: { children: ReactNode }) {
  return (
    <div className="@container flex min-w-0 flex-col gap-5 rounded-[11px] border border-line bg-surface p-[clamp(14px,2.4vw,28px)]">
      {children}
    </div>
  );
}

/** A muted bold caption of a page area (legacy `goat-product-field-hint-v515`: «Главное фото», «CTA · …»). */
export function SiteHint({ children }: { children: ReactNode }) {
  return <span className="block text-[11px] leading-snug font-bold text-ink-muted">{children}</span>;
}

/** A grey 4:3 photo stand-in of the page (legacy `goat-product-photo-placeholder-v515`). */
export function SitePhoto({ title, hint, className = "" }: { title: string; hint?: string; className?: string }) {
  return (
    <span
      className={`grid aspect-[4/3] min-w-0 place-content-center gap-2 overflow-hidden rounded-[10px] border border-line bg-ink/[0.07] text-center text-ink-muted ${className}`}
    >
      <b className="text-xs font-black">{title}</b>
      {hint && <small className="text-[11px]">{hint}</small>}
    </span>
  );
}

/** A small white action inside the page editor (legacy `small-btn` of the product card). */
export const siteSmallButton =
  "inline-flex min-h-8 items-center justify-center gap-1 self-start rounded-full border border-ink-faint/60 bg-surface px-3 py-1 text-[13px] font-semibold text-ink hover:bg-canvas disabled:cursor-default disabled:opacity-50";

/** A CTA of the page drawn as its button with the text typed in it, «⌄» (CTA from the strategic foundation) and «→»
 * (legacy `guru-site-editor-cta-v543`). Saves on blur when changed. */
export function SiteCtaField({
  label,
  value,
  placeholder,
  variant = "primary",
  onSave,
}: {
  label: string;
  value: string;
  placeholder?: string;
  variant?: "primary" | "secondary";
  onSave: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const look = variant === "primary" ? "bg-brand text-on-brand" : "bg-surface text-brand";
  return (
    <span
      className={`relative inline-flex min-h-[38px] max-w-full items-center gap-[7px] rounded-[7px] border border-brand px-[14px] py-[9px] focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ink ${look}`}
    >
      <input
        key={value}
        aria-label={label}
        defaultValue={value}
        placeholder={placeholder}
        className="field-sizing-content max-w-[42ch] min-w-[6ch] border-0 bg-transparent p-0 text-[13px] font-semibold text-inherit outline-none placeholder:text-current placeholder:opacity-70"
        onBlur={(e) => e.target.value !== value && onSave(e.target.value)}
        onClick={() => setOpen(true)}
        aria-haspopup="dialog"
        aria-expanded={open}
      />
      <CtaPicker
        open={open}
        value={value}
        onOpen={setOpen}
        onPick={onSave}
        triggerClassName="rounded px-1 text-current opacity-80 hover:opacity-100"
      />
      <span aria-hidden="true" className="text-[17px] leading-none">
        →
      </span>
    </span>
  );
}
