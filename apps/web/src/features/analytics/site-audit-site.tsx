import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { CtaPicker, k, SiteCaption } from './site-audit-parts';
import { isCtaKey } from './site-audit-parts-model';
import { siteLook } from './site-audit-site-model';
import { useSiteAuditText } from './site-audit-text';

/** Building blocks of the site-like page cards («Карточка товара», «Страница услуги»): each section is drawn as the
 * page the visitor sees, with its fields typed in place. Presentation only. */

/** The page inside a browser window with its address (the product URL from «Платформа»). */
export function SiteWindow({
  url,
  label,
  children,
}: {
  url: string;
  label: string;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <section
      aria-label={label}
      className='overflow-hidden rounded-xl border border-line bg-surface'
    >
      <div className='flex items-center gap-2 border-b border-line bg-canvas px-3 py-2'>
        <span aria-hidden='true' className='flex gap-1'>
          {[0, 1, 2].map((i) => (
            <span key={i} className='size-2.5 rounded-full bg-line' />
          ))}
        </span>
        <span className='min-w-0 flex-1 truncate rounded-md border border-line bg-surface px-2 py-0.5 text-xs text-ink-muted'>
          {url || t(`${k}.site.noUrl`)}
        </span>
      </div>
      <div className='flex flex-col gap-3 p-3'>{children}</div>
    </section>
  );
}

/** The page inside the editor (legacy `goat-product-page-frame-v515`): a white page with its own padding. */
export function SiteFrame({ children }: { children: ReactNode }) {
  return (
    <div className='@container flex min-w-0 flex-col gap-5 rounded-[11px] border border-line bg-surface p-[clamp(14px,2.4vw,28px)]'>
      {children}
    </div>
  );
}

/** A muted bold caption of a page area (legacy `goat-product-field-hint-v515`: «Главное фото», «CTA · …»). */
export function SiteHint({ children }: { children: ReactNode }) {
  return (
    <span className='block text-[11px] leading-snug font-bold text-ink-muted'>
      {children}
    </span>
  );
}

/** A grey 4:3 photo stand-in of the page (legacy `goat-product-photo-placeholder-v515`). */
export function SitePhoto({
  title,
  hint,
  className = '',
}: {
  title: string;
  hint?: string;
  className?: string;
}) {
  return (
    <span
      className={`grid aspect-[4/3] min-w-0 place-content-center gap-2 overflow-hidden rounded-[10px] border border-line bg-ink/[0.07] text-center text-ink-muted ${className}`}
    >
      <b className='text-xs font-black'>{title}</b>
      {hint && <small className='text-[11px]'>{hint}</small>}
    </span>
  );
}

/** A small white action inside the page editor (legacy `small-btn` of the product card). */
export const siteSmallButton =
  'inline-flex min-h-8 items-center justify-center gap-1 self-start rounded-full border border-ink-faint/60 bg-surface px-3 py-1 text-[13px] font-semibold text-ink hover:bg-canvas disabled:cursor-default disabled:opacity-50';

/** A CTA of the page drawn as its button with the text typed in it, «⌄» (CTA from the strategic foundation) and «→»
 * (legacy `guru-site-editor-cta-v543`). Saves on blur when changed. */
export function SiteCtaField({
  label,
  value,
  placeholder,
  variant = 'primary',
  caption,
  title,
  onSave,
}: {
  label: string;
  value: string;
  placeholder?: string;
  variant?: 'primary' | 'secondary' | 'inverse';
  /** A small caption inside the button before its text («CTA» on the company pages). */
  caption?: string;
  /** The full name of the CTA as a tooltip. */
  title?: string;
  onSave: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const { inputProps, submit } = useSiteAuditText(value, onSave);
  const look = {
    primary: 'border-brand bg-brand text-on-brand',
    secondary: 'border-brand bg-surface text-brand',
    inverse: 'border-on-brand bg-on-brand text-brand',
  }[variant];
  return (
    <span
      title={title}
      className={`relative inline-flex min-h-[38px] max-w-full items-center gap-[7px] rounded-[7px] border px-[14px] py-[9px] focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ink ${look}`}
    >
      {caption && (
        <span className='text-[11px] leading-snug font-[650] opacity-90'>
          {caption}
        </span>
      )}
      <input
        {...inputProps}
        aria-label={label}
        placeholder={placeholder}
        className='field-sizing-content max-w-[42ch] min-w-[6ch] border-0 bg-transparent p-0 text-[13px] font-semibold text-inherit outline-none placeholder:text-current placeholder:opacity-70'
        onClick={() => setOpen(true)}
        aria-haspopup='dialog'
      />
      <CtaPicker
        open={open}
        value={value}
        onOpen={setOpen}
        onPick={submit}
        triggerClassName='rounded px-1 text-current opacity-80 hover:opacity-100'
      />
      <span aria-hidden='true' className='text-[17px] leading-none'>
        →
      </span>
    </span>
  );
}

/** A box of a field typed in place on the page (legacy `goat-product-field-v514` input): sizes and fonts are added by
 * the place it stands in; the text colour is the page's. */
export const siteBox =
  'min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted placeholder:font-normal';

/** The common page field: 15 px text in a 42 px box. */
export const siteField = `${siteBox} w-full min-h-[42px] px-[11px] py-[9px] text-[15px] leading-normal`;

/** A text of the page typed in place, drawn by `className` (a heading, a lead, a badge…); a multi-line text grows
 * with its content (add `resize-y` to let it be dragged). Saves on blur when changed. */
export function SiteInput({
  label,
  value,
  placeholder,
  multiline = false,
  className,
  onSave,
}: {
  label: string;
  value: string;
  placeholder?: string;
  multiline?: boolean;
  className: string;
  onSave: (value: string) => void;
}) {
  const blur = (next: string) => next !== value && onSave(next);
  return multiline ? (
    <textarea
      key={value}
      rows={1}
      aria-label={label}
      placeholder={placeholder}
      defaultValue={value}
      className={`field-sizing-content ${className}`}
      onBlur={(e) => blur(e.target.value)}
    />
  ) : (
    <input
      key={value}
      aria-label={label}
      placeholder={placeholder}
      defaultValue={value}
      className={className}
      onBlur={(e) => blur(e.target.value)}
    />
  );
}

export type SiteLook = keyof typeof siteLook;

/** A text of a company page typed in place (legacy `guru-hub-inline-edit-v507`): the caption (bold label, muted
 * hint) over the text drawn as the page element `look`. Saves on blur when changed. */
export function SiteText({
  label,
  hint,
  value,
  placeholder,
  look,
  title,
  pickCta = false,
  className = '',
  onSave,
}: {
  label: string;
  hint?: string;
  value: string;
  placeholder?: string;
  look: SiteLook;
  title?: string;
  /** «⌄» with the CTAs of the strategic foundation (a text that names a CTA, e.g. «CTA под схемой»). */
  pickCta?: boolean;
  className?: string;
  onSave: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const input = (
    <SiteInput
      label={label}
      value={value}
      placeholder={placeholder || label}
      multiline={look !== 'text' && look !== 'path'}
      className={siteLook[look]}
      onSave={onSave}
    />
  );
  return (
    <div
      role='group'
      aria-label={label}
      title={title}
      className={`flex min-w-0 flex-col gap-1 ${className}`}
    >
      <SiteCaption label={label} hint={hint} />
      {pickCta ? (
        <span className='relative flex min-w-0 items-center gap-1'>
          {input}
          <CtaPicker
            open={open}
            value={value}
            onOpen={setOpen}
            onPick={onSave}
            triggerClassName='absolute right-2 rounded px-1 text-ink-muted hover:text-ink'
          />
        </span>
      ) : (
        input
      )}
    </div>
  );
}

/** A boxed group of the page (legacy `guru-home-hero-proof-v509`, a fact card, a case card…). */
export const siteCard =
  'flex min-w-0 flex-col gap-2 rounded-[10px] border border-line bg-surface p-3';

/** A page text by key on a company page, labelled from `<base>.<name>.{label,hint,placeholder}` (as `LocField`):
 * typed in place as `look`, or, with `cta`, as the page's button with «CTA» in it (`variant` for the second one). */
export function SiteLocField({
  base,
  name,
  fields,
  setField,
  look = 'text',
  cta = false,
  variant = 'primary',
  className,
}: {
  base: string;
  name: string;
  fields: Record<string, string>;
  setField: (key: string, value: string) => void;
  look?: SiteLook;
  cta?: boolean;
  variant?: 'primary' | 'secondary';
  className?: string;
}) {
  const { t } = useTranslation();
  const f = `${base}.${name}`;
  const label = t(`${f}.label`);
  const hint = t(`${f}.hint`);
  const value = fields[name] ?? '';
  if (cta)
    return (
      <span className={`flex min-w-0 ${className ?? ''}`}>
        <SiteCtaField
          label={label}
          caption={t(`${k}.cta`)}
          title={`${label} · ${hint}`}
          value={value}
          placeholder={t(`${f}.placeholder`)}
          variant={variant}
          onSave={(v) => setField(name, v)}
        />
      </span>
    );
  return (
    <SiteText
      label={label}
      hint={hint}
      value={value}
      placeholder={t(`${f}.placeholder`)}
      look={look}
      pickCta={isCtaKey(name)}
      className={className}
      onSave={(v) => setField(name, v)}
    />
  );
}
