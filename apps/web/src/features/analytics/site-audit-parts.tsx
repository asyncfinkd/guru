import {
  type BlockStatus,
  type CtaChoice,
  type HomeCategory,
  type HubLink,
  type LinkGroup,
  type LinkSource,
  type PageNeeded,
  type SiteAudit,
  type SiteDecision,
  type TildaBlock,
  unwrap,
} from "@guru/api-client";
import { createContext, type ReactNode, useContext, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";

import { api, apiUrl } from "../../lib/api";
import { jump } from "../starting-point/company-foundation";
import { StatusPill } from "../starting-point/status-pill";
import { charCount, imageSrc, isUploaded, pagination, tildaCodes, uploadedName } from "./site-audit-view";

/** Shared parts of the «Структура сайта — аудит» page cards (docs/domain/01-gates-0-2.md). */
export const k = "analytics.siteAudit";

export type Save = (task: () => Promise<SiteAudit>) => Promise<SiteAudit | null>;
export type SetField = (key: string, value: string) => void;

/** Card pill: an excluded card reads «Не учитывается». */
export function AuditPill({ status }: { status: BlockStatus }) {
  const { t } = useTranslation();
  if (status !== "not_required") return <StatusPill status={status} />;
  return (
    <span className="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">
      {t(`${k}.notCounted`)}
    </span>
  );
}

/** «Использование страницы» (when the card has it) and the URL from «Платформа». */
export function PageTop({
  value,
  url,
  onChange,
}: {
  value?: PageNeeded;
  url: string;
  onChange?: (value: PageNeeded) => void;
}) {
  const { t } = useTranslation();
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      {value && (
        <label className="flex flex-col gap-1">
          <span className="text-xs text-ink-muted">{t(`${k}.usage`)}</span>
          <select
            className="rounded-lg border border-line bg-surface px-2 py-1.5"
            value={value}
            onChange={(e) => onChange?.(e.target.value as PageNeeded)}
          >
            {(["needed", "not_needed", "undecided"] as const).map((v) => (
              <option key={v} value={v}>
                {t(`${k}.needed.${v}`)}
              </option>
            ))}
          </select>
        </label>
      )}
      <div className="flex flex-col gap-1">
        <span className="text-xs text-ink-muted">{t(`${k}.url`)}</span>
        <span className="flex flex-wrap items-baseline gap-2 py-1.5">
          {url ? (
            <a className="break-all underline" href={url} target="_blank" rel="noopener noreferrer">
              {url}
            </a>
          ) : (
            <span className="text-ink-faint">{t(`${k}.noUrl`)}</span>
          )}
          <button
            type="button"
            className="text-xs text-ink-muted hover:underline"
            onClick={() => jump("marketing-system")}
          >
            {t(`${k}.fromPlatform`)}
          </button>
        </span>
      </div>
    </div>
  );
}

/** A page section: title, Tilda label, status (or a custom label). */
/** Saved Tilda codes of the block and how to save a block's rows (docs «Tilda codes»). */
export const TildaBlocks = createContext<{
  blocks: TildaBlock[];
  save: (block: string, rows: string[]) => Promise<unknown>;
}>({
  blocks: [],
  save: async () => null,
});

export function SectionFrame({
  title,
  tilda,
  status,
  label,
  open = false,
  block,
  site = false,
  caps = site,
  children,
}: {
  title: string;
  tilda: string;
  status: BlockStatus;
  label?: string;
  open?: boolean;
  /** A block of a site-like page card (legacy `goat-product-section-head-v515`): bold uppercase title, Tilda pill. */
  site?: boolean;
  /** The title in capitals (the numbered page blocks; not the page settings). */
  caps?: boolean;
  /** `<card>:<section>` of a site block: shows «✎» («Изменить коды Tilda»). */
  block?: string;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  const { blocks } = useContext(TildaBlocks);
  const [editing, setEditing] = useState(false);
  const siteBlock = block && !/^не блок Tilda/i.test(tilda) ? block : undefined;
  const saved = siteBlock ? blocks.find((b) => b.block === siteBlock) : undefined;
  const shown = saved?.codes
    ? saved.codes.length
      ? `Tilda: ${saved.codes.join(" / ")}`
      : t(`${k}.tildaEditor.none`)
    : tilda;
  return (
    <details
      open={open}
      className={site ? "min-w-0 rounded-[11px] border border-line" : "rounded-lg border border-line"}
    >
      <summary
        className={
          site
            ? "flex min-h-[50px] cursor-pointer flex-wrap items-center gap-x-2.5 gap-y-1 px-4 py-3"
            : "flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1 px-3 py-2"
        }
      >
        <span
          className={
            site ? `text-sm leading-[1.35] font-[650] tracking-[-0.01em] ${caps ? "uppercase" : ""}` : "font-medium"
          }
        >
          {title}
        </span>
        <span className="ml-auto flex flex-wrap items-center justify-end gap-2">
          {shown && (
            <small
              className={
                site && caps
                  ? "rounded-full border border-line px-[9px] py-1 text-[11px] font-semibold text-ink-muted"
                  : site
                    ? "text-[11px] font-semibold text-ink-muted"
                    : "text-xs text-ink-faint"
              }
            >
              {shown}
            </small>
          )}
          {siteBlock && (
            <button
              type="button"
              className="rounded border border-line px-1.5 text-xs text-ink-muted hover:text-ink"
              title={t(`${k}.tildaEditor.edit`)}
              aria-label={t(`${k}.tildaEditor.edit`)}
              onClick={(e) => {
                e.preventDefault();
                e.stopPropagation();
                setEditing(true);
              }}
            >
              ✎
            </button>
          )}
          {label ? (
            <span className="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">
              {label}
            </span>
          ) : (
            <StatusPill status={status} />
          )}
        </span>
      </summary>
      {editing &&
        siteBlock &&
        createPortal(
          <TildaDialog
            block={siteBlock}
            title={title}
            initial={saved?.draft ?? saved?.codes ?? tildaCodes(tilda)}
            onClose={() => setEditing(false)}
          />,
          document.body,
        )}
      <div
        className={
          site
            ? "flex min-w-0 flex-col gap-4 border-t border-line px-5 pt-[18px] pb-5 max-[700px]:p-3.5"
            : "flex flex-col gap-3 border-t border-line p-3"
        }
      >
        {children}
      </div>
    </details>
  );
}

/** «Блоки Tilda · <block>» (legacy `guruTildaOpenV528`): rows of codes saved as they change, reordered by the
 * handle (drag or ↑ / ↓), «+ Добавить код», ×, «Закрыть». */
function TildaDialog({
  block,
  title,
  initial,
  onClose,
}: {
  block: string;
  title: string;
  initial: string[];
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const { blocks, save } = useContext(TildaBlocks);
  const [rows, setRows] = useState(() => (initial.length ? initial : [""]).map((value, i) => ({ id: i, value })));
  const [nextId, setNextId] = useState(rows.length);
  const [written, setWritten] = useState(false);
  const [drag, setDrag] = useState<number | null>(null);
  const last = useRef(JSON.stringify(initial));
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const invalid = blocks.find((b) => b.block === block)?.invalid;

  const commit = (next = rows) => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    const values = next.map((r) => r.value);
    const key = JSON.stringify(values);
    if (key === last.current) return;
    last.current = key;
    void save(block, values).then(() => setWritten(true));
  };
  const change = (next: typeof rows, now = false) => {
    setRows(next);
    setWritten(false);
    if (now) commit(next);
    else {
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(() => commit(next), 800);
    }
  };
  const move = (from: number, to: number) => {
    if (to < 0 || to >= rows.length || from === to) return;
    const next = [...rows];
    const [row] = next.splice(from, 1);
    if (row) next.splice(to, 0, row);
    change(next, true);
  };
  const close = () => {
    commit();
    onClose();
  };

  return (
    <dialog
      ref={(el) => {
        if (el && !el.open) el.showModal();
      }}
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
      onClick={(e) => e.stopPropagation()}
      aria-labelledby={`tilda-${block}`}
      className="m-auto w-full max-w-md cursor-default rounded-xl border border-line bg-surface p-5 text-ink backdrop:bg-black/30"
    >
      <header className="flex items-start justify-between gap-3">
        <div>
          <small className="text-xs font-medium tracking-wide text-ink-muted uppercase">
            {t(`${k}.tildaEditor.eyebrow`)}
          </small>
          <h2 id={`tilda-${block}`} className="text-base font-semibold">
            {title}
          </h2>
        </div>
        <button
          type="button"
          className="px-1 text-ink-muted hover:text-ink"
          aria-label={t(`${k}.tildaEditor.close`)}
          onClick={close}
        >
          ×
        </button>
      </header>
      <p className="mt-2 text-xs text-ink-muted">{t(`${k}.tildaEditor.note`)}</p>
      <div className="mt-3 flex flex-col gap-2">
        {rows.map((row, i) => (
          <div
            key={row.id}
            className={`flex items-center gap-2 ${drag === i ? "opacity-60" : ""}`}
            onDragOver={(e) => {
              if (drag === null || drag === i) return;
              e.preventDefault();
              const next = [...rows];
              const [moved] = next.splice(drag, 1);
              if (moved) next.splice(i, 0, moved);
              setRows(next);
              setDrag(i);
            }}
            onDrop={(e) => e.preventDefault()}
          >
            <button
              type="button"
              draggable={rows.length > 1}
              className="cursor-grab px-1 text-ink-faint"
              aria-label={t(`${k}.tildaEditor.reorder`, { code: row.value || "Tilda" })}
              title={t(`${k}.tildaEditor.reorderHint`)}
              onDragStart={() => setDrag(i)}
              onDragEnd={() => {
                setDrag(null);
                commit();
              }}
              onKeyDown={(e) => {
                if (e.key === "ArrowUp" || e.key === "ArrowDown") {
                  e.preventDefault();
                  move(i, e.key === "ArrowUp" ? i - 1 : i + 1);
                }
              }}
            >
              <svg viewBox="0 0 12 18" width="12" height="18" aria-hidden="true" fill="currentColor">
                {[3, 9, 15].flatMap((cy) => [3, 9].map((cx) => <circle key={`${cx}${cy}`} cx={cx} cy={cy} r="1.25" />))}
              </svg>
            </button>
            <input
              type="text"
              className="min-w-0 flex-1 rounded-lg border border-line bg-surface px-2 py-1.5"
              aria-label={t(`${k}.tildaEditor.code`)}
              placeholder={t(`${k}.tildaEditor.placeholder`)}
              autoComplete="off"
              spellCheck={false}
              maxLength={32}
              autoFocus={i === 0}
              value={row.value}
              onChange={(e) => change(rows.map((r) => (r.id === row.id ? { ...r, value: e.target.value } : r)))}
              onBlur={() => commit()}
            />
            <button
              type="button"
              className="rounded border border-line px-1.5 text-ink-muted hover:text-ink"
              aria-label={t(`${k}.tildaEditor.remove`)}
              title={t(`${k}.tildaEditor.remove`)}
              onClick={() => {
                const next = rows.filter((r) => r.id !== row.id);
                change(next.length ? next : [{ id: nextId, value: "" }], true);
                if (!next.length) setNextId(nextId + 1);
              }}
            >
              ×
            </button>
          </div>
        ))}
      </div>
      <span role="status" aria-live="polite" className="mt-2 block text-xs text-ink-muted">
        {written && !invalid ? t(`${k}.tildaEditor.written`) : ""}
      </span>
      <button
        type="button"
        className="mt-2 rounded border border-line px-2 py-1 text-xs"
        onClick={() => {
          setRows([...rows, { id: nextId, value: "" }]);
          setNextId(nextId + 1);
        }}
      >
        {t(`${k}.tildaEditor.add`)}
      </button>
      {invalid && (
        <p role="alert" className="mt-2 text-xs text-danger">
          {t(`${k}.tildaEditor.invalid`, { code: invalid })}
        </p>
      )}
      <footer className="mt-4 flex justify-end">
        <button type="button" className="rounded border border-line px-3 py-1 text-sm" onClick={close}>
          {t(`${k}.tildaEditor.close`)}
        </button>
      </footer>
    </dialog>
  );
}

/** A page text by key, labelled from `<base>.<name>.{label,hint,placeholder}`. `cta` renders «CTA» with the full name as a tooltip. */
export function LocField({
  base,
  name,
  fields,
  setField,
  multiline,
  cta = false,
  rows,
  site = false,
}: {
  base: string;
  name: string;
  fields: Record<string, string>;
  setField: SetField;
  multiline?: boolean;
  cta?: boolean;
  rows?: number;
  /** A setting of a site-like page card (as `Text` `site`). */
  site?: boolean;
}) {
  const { t } = useTranslation();
  const f = `${base}.${name}`;
  const label = t(`${f}.label`);
  const hint = t(`${f}.hint`);
  return (
    <Text
      label={cta ? t(`${k}.cta`) : label}
      hint={cta ? undefined : hint}
      title={cta ? `${label} · ${hint}` : undefined}
      value={fields[name] ?? ""}
      placeholder={t(`${f}.placeholder`)}
      multiline={multiline}
      rows={rows}
      pickCta={isCtaKey(name)}
      site={site}
      onSave={(v) => setField(name, v)}
    />
  );
}

export function Decisions({
  title,
  decision,
  onChange,
  lockExclusion = false,
  site = false,
}: {
  title: string;
  decision: SiteDecision | null;
  onChange: (next: SiteDecision | null) => void;
  /** A required or unknown legal rule disables «Не учитывать». */
  lockExclusion?: boolean;
  /** Under a site-like page block (legacy `goat-product-decisions-v554`): bold labels, larger boxes. */
  site?: boolean;
}) {
  const { t } = useTranslation();
  return (
    <div
      role="group"
      aria-label={t(`${k}.decisionGroup`, { title })}
      className={
        site
          ? "flex flex-wrap gap-x-6 gap-y-3 border-t border-line px-0.5 pt-3.5 text-[13px] font-extrabold [&_input]:size-5 [&_input]:accent-status-ready"
          : "flex flex-wrap gap-4 border-t border-line pt-3"
      }
    >
      {(
        [
          ["implemented", t(`${k}.implemented`)],
          ["excluded", t(`${k}.exclude`)],
        ] as const
      ).map(([value, label]) => (
        <label key={value} className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={decision === value}
            disabled={value === "excluded" && lockExclusion && decision !== "excluded"}
            onChange={(e) => onChange(e.target.checked ? value : null)}
          />
          <span>{label}</span>
        </label>
      ))}
    </div>
  );
}

export function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-xs font-semibold uppercase tracking-wide text-ink-muted">{title}</h3>
      {children}
    </section>
  );
}

/** An inline text of the page model; saves on blur when changed. */
/** CTAs of «Стратегическая основа · Компания» offered by every CTA and button field of the block. */
export const CtaChoices = createContext<CtaChoice[]>([]);
/** On a product page («Карточка товара»): that product's offer CTAs instead of the company's. */
export const ProductCtaChoices = createContext<CtaChoice[] | null>(null);

/** A page field that takes a CTA (legacy `guruStrategicCtaIsPageKeyV1`): its key names a CTA or a button. */
export function isCtaKey(key: string): boolean {
  return (
    /(?:cta|button)/i.test(key) &&
    !/(?:target|url|link|mode|status|present|implemented|flag|note|check|enabled|needed)/i.test(key)
  );
}

export function Text({
  label,
  hint,
  title,
  value,
  placeholder,
  multiline = false,
  rows = 2,
  pickCta = false,
  inputClassName = "",
  site = false,
  onSave,
}: {
  label: string;
  hint?: string;
  title?: string;
  value: string;
  placeholder?: string;
  multiline?: boolean;
  rows?: number;
  /** «Выбрать CTA из стратегической основы» (docs «CTA from the strategic foundation»). */
  pickCta?: boolean;
  /** Extra classes of the input, e.g. the large H1 of a page hero. */
  inputClassName?: string;
  /** A field of a site-like product page (legacy `goat-product-field-v514`): larger caption, 15 px text. */
  site?: boolean;
  onSave: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const look = site ? "min-w-0 text-[15px] leading-normal placeholder:text-ink-muted" : "";
  const cls = `min-h-[42px] w-full rounded-lg border border-line bg-surface px-[11px] py-[9px] ${look} ${inputClassName}`;
  const blur = (next: string) => {
    if (next !== value) onSave(next);
  };
  return (
    <label className={site ? "flex min-w-0 flex-col gap-[5px]" : "flex flex-col gap-1"} title={title}>
      <SiteCaption label={label} hint={hint} large={site} />
      <span className={pickCta ? "relative flex items-start gap-1" : "contents"}>
        {multiline ? (
          <textarea
            key={value}
            className={site ? `${cls} min-h-[52px] resize-y` : cls}
            rows={site ? 1 : rows}
            aria-label={label}
            placeholder={placeholder || label}
            defaultValue={value}
            onBlur={(e) => blur(e.target.value)}
            onClick={pickCta ? () => setOpen(true) : undefined}
            aria-haspopup={pickCta ? "dialog" : undefined}
            aria-expanded={pickCta ? open : undefined}
          />
        ) : (
          <input
            key={value}
            className={cls}
            aria-label={label}
            placeholder={placeholder || label}
            defaultValue={value}
            onBlur={(e) => blur(e.target.value)}
            onClick={pickCta ? () => setOpen(true) : undefined}
            aria-haspopup={pickCta ? "dialog" : undefined}
            aria-expanded={pickCta ? open : undefined}
          />
        )}
        {pickCta && <CtaPicker open={open} value={value} onOpen={setOpen} onPick={(v) => onSave(v)} />}
      </span>
    </label>
  );
}

/** Uploads a picked image file; resolves to the value its image field keeps (docs «Image upload»). */
/** The caption of a page field (legacy `guru-site-field-caption-v542`): the label in bold, its hint muted. */
export function SiteCaption({
  label,
  hint,
  large = false,
  inverse = false,
}: {
  label: string;
  hint?: string;
  large?: boolean;
  /** On a brand-coloured band of the page. */
  inverse?: boolean;
}) {
  return (
    <span
      className={`flex min-w-0 flex-wrap items-baseline gap-x-[7px] gap-y-0.5 font-semibold ${
        inverse ? "text-on-brand" : "text-ink"
      } ${large ? "text-[14.5px] leading-[1.4]" : "text-[11px] leading-snug"}`}
    >
      <span>{label}</span>
      {hint && (
        <small className={`text-[11px] font-normal ${inverse ? "text-on-brand/80" : "text-ink-muted"}`}>{hint}</small>
      )}
    </span>
  );
}

export const ImageUpload = createContext<((file: File) => Promise<string>) | null>(null);

/** «Добавить изображение · по желанию» (legacy `guruHomeImageHtmlV509`): click the preview to upload a file, or
 * paste a direct link under `summary`. */
export function Image({
  value,
  summary,
  label,
  onSave,
}: {
  value: string;
  summary: string;
  /** Overrides «Изображение · прямая ссылка на файл». */
  label?: string;
  onSave: (value: string) => void;
}) {
  const { t } = useTranslation();
  const upload = useContext(ImageUpload);
  const [broken, setBroken] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const src = imageSrc(value, apiUrl);
  const name = uploadedName(value);
  const pick = async (file: File) => {
    if (!upload) return;
    setBusy(true);
    setError("");
    try {
      const next = await upload(file);
      setBroken(false);
      onSave(next);
    } catch (e) {
      setError(e instanceof Error && e.message ? e.message : t(`${k}.image.failed`));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="flex flex-col gap-1">
      <label
        className="flex min-h-24 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border border-dashed border-line bg-canvas text-xs text-ink-faint hover:border-ink-faint"
        title={t(`${k}.image.upload`)}
      >
        {src && !broken ? (
          <>
            <img src={src} alt="" className="max-h-40 rounded-lg object-contain" onError={() => setBroken(true)} />
            {name && <small>{name}</small>}
          </>
        ) : (
          <span>{busy ? t(`${k}.image.uploading`) : t(`${k}.image.add`)}</span>
        )}
        <input
          type="file"
          className="sr-only"
          accept="image/png,image/jpeg,image/webp,image/gif"
          aria-label={t(`${k}.image.upload`)}
          disabled={busy || !upload}
          onChange={(e) => {
            const file = e.target.files?.[0];
            e.target.value = "";
            if (file) void pick(file);
          }}
        />
      </label>
      {error && (
        <small role="alert" className="text-xs text-danger">
          {error}
        </small>
      )}
      <details>
        <summary className="cursor-pointer text-xs text-ink-muted">{summary}</summary>
        <div className="pt-1">
          <Text
            label={label ?? t(`${k}.image.label`)}
            hint={label ? undefined : t(`${k}.image.hint`)}
            value={isUploaded(value) ? "" : value}
            placeholder="https://..."
            onSave={(v) => {
              setBroken(false);
              onSave(v);
            }}
          />
        </div>
      </details>
    </div>
  );
}

/** A category card of «Навигация по сегментам» / «Витрина категорий»: photo, name, registry description, shared CTA. */
export function CategoryCard({
  projectId,
  category: c,
  move: order,
  imageSummary,
  imageLabel,
  ctaTitle,
  onImage,
  save,
}: {
  projectId: string;
  category: HomeCategory;
  /** «↑ / ↓» of the registry (only on «Главная»). */
  move?: { first: boolean; last: boolean };
  imageSummary: string;
  imageLabel?: string;
  ctaTitle: string;
  onImage: (value: string) => void;
  save: Save;
}) {
  const { t } = useTranslation();
  const [count, setCount] = useState(charCount(c.description));
  const path = { params: { path: { id: projectId, category_id: c.id } } };
  const move = (direction: "up" | "down") =>
    void save(() =>
      unwrap(api.POST("/api/projects/{id}/site-audit/categories/{category_id}/move", { ...path, body: { direction } })),
    );
  const hub = { params: { path: { id: projectId, card: "catalog-hub" as const } } };
  return (
    <article className="flex flex-col gap-2 rounded-lg border border-line p-3">
      <Image value={c.image} summary={imageSummary} label={imageLabel} onSave={onImage} />
      <div className="flex items-start justify-between gap-2">
        <div>
          <h4 className="font-semibold">{c.name}</h4>
          <span className="text-xs text-ink-faint">{t(`${k}.home.categoryName`)}</span>
        </div>
        {order && (
          <div className="flex gap-1">
            <button
              type="button"
              className="rounded border border-line px-1.5 text-xs disabled:opacity-40"
              title={t(`${k}.home.up`)}
              aria-label={t(`${k}.home.moveUp`, { name: c.name })}
              disabled={order.first}
              onClick={() => move("up")}
            >
              ↑
            </button>
            <button
              type="button"
              className="rounded border border-line px-1.5 text-xs disabled:opacity-40"
              title={t(`${k}.home.down`)}
              aria-label={t(`${k}.home.moveDown`, { name: c.name })}
              disabled={order.last}
              onClick={() => move("down")}
            >
              ↓
            </button>
          </div>
        )}
      </div>
      <label className="flex flex-col gap-1">
        <span className="flex justify-between gap-2 text-xs text-ink-muted">
          <span className="font-medium text-ink">{t(`${k}.home.categoryDescription`)}</span>
          <small aria-hidden="true">{t(`${k}.home.meter`, { count })}</small>
        </span>
        <textarea
          key={c.description}
          className="w-full rounded-lg border border-line bg-surface px-2 py-1.5"
          rows={2}
          placeholder={t(`${k}.home.categoryPlaceholder`)}
          defaultValue={c.description}
          onChange={(e) => setCount(charCount(e.target.value))}
          onBlur={(e) => {
            const value = e.target.value;
            if (value !== c.description)
              void save(() =>
                unwrap(
                  api.PUT("/api/projects/{id}/site-audit/categories/{category_id}/description", {
                    ...path,
                    body: { value },
                  }),
                ),
              );
          }}
        />
      </label>
      <Text
        label={t(`${k}.cta`)}
        title={ctaTitle}
        value={c.cta}
        placeholder={t(`${k}.home.ctaPlaceholder`)}
        pickCta
        onSave={(value) =>
          void save(() =>
            unwrap(
              api.PATCH("/api/projects/{id}/site-audit/cards/{card}/fields", {
                ...hub,
                body: { key: `cta:${c.id}`, value },
              }),
            ),
          )
        }
      />
    </article>
  );
}

const links = `${k}.hub.links`;

/** A linked page of «Пагинация + перелинковка»: name ↗, URL path (or «нет URL в Платформе · Указать»), «ссылаются», ×. */
export function LinkItem({ link, onRemove }: { link: HubLink; onRemove: () => void }) {
  const { t } = useTranslation();
  const label = link.available ? link.name : t(`${links}.unavailable`);
  return (
    <div className="flex flex-col gap-0.5 rounded-lg border border-line p-2">
      <div className="flex items-start justify-between gap-2">
        <span className={link.path ? "font-medium" : "font-medium text-ink-faint"}>
          {link.available ? label : `${label} ?`}
          {link.path && <span aria-hidden="true"> ↗</span>}
        </span>
        <button
          type="button"
          className="text-ink-muted hover:text-ink"
          aria-label={t(`${links}.remove`, { name: label })}
          title={t(`${links}.removeTitle`)}
          onClick={onRemove}
        >
          ×
        </button>
      </div>
      <small className="text-xs text-ink-muted">
        {link.path || (
          <>
            {t(`${links}.noUrl`)}{" "}
            {link.available && (
              <button type="button" className="underline" onClick={() => jump("marketing-system")}>
                {t(`${links}.set`)}
              </button>
            )}
          </>
        )}
      </small>
      <small className="text-xs text-ink-faint">
        {t(`${links}.incoming`, { names: link.incoming.join(", ") || t(`${links}.nobody`) })}
      </small>
    </div>
  );
}

const GROUPS: LinkGroup[] = ["categories", "hub", "products", "company", "other"];

/** «Страницы проекта»: pages grouped as in legacy; a pick is applied by «Подтвердить». */
export function PagePicker({
  choices,
  pending,
  onPending,
  onConfirm,
}: {
  choices: LinkSource[];
  pending: string | null;
  onPending: (key: string) => void;
  onConfirm: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div
      role="menu"
      aria-label={t(`${links}.pages`)}
      className="flex flex-col gap-2 rounded-lg border border-line bg-surface p-2"
    >
      {GROUPS.map((g) => {
        const items = choices.filter((s) => s.group === g);
        if (items.length === 0) return null;
        return (
          <div key={g} role="group" aria-label={t(`${links}.groups.${g}`)} className="flex flex-col gap-1">
            <span className="text-xs font-semibold text-ink-muted">{t(`${links}.groups.${g}`)}</span>
            {items.map((s) => (
              <button
                key={s.key}
                type="button"
                role="menuitemradio"
                aria-checked={pending === s.key}
                className={`flex justify-between gap-2 rounded px-2 py-1 text-left ${pending === s.key ? "bg-brand-soft" : "hover:bg-canvas"}`}
                onClick={() => onPending(s.key)}
              >
                <span>{s.name}</span>
                <small className="text-xs text-ink-muted">{s.path || t(`${links}.noUrl`)}</small>
              </button>
            ))}
          </div>
        );
      })}
      <button
        type="button"
        className="self-end rounded border border-line px-2 py-1 text-xs disabled:opacity-40"
        disabled={!pending}
        onClick={onConfirm}
      >
        {t(`${links}.confirm`)}
      </button>
    </div>
  );
}

/** «Товары A-B из N» with page numbers and «Показать ещё». */
export function PaginationPreview({ total }: { total: number }) {
  const { t } = useTranslation();
  const [view, setView] = useState({ page: 1, shown: 0, more: false });
  const p = pagination(total, view);
  return (
    <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
      <span>
        {t(`${links}.products`, { start: p.start, end: p.end, total })}
        {p.pages === 1 && t(`${links}.noPagination`)}
      </span>
      {p.pages > 1 && (
        <nav aria-label={t(`${links}.pagesNav`)} className="flex gap-1">
          {Array.from({ length: p.pages }, (_, i) => (
            <button
              key={i}
              type="button"
              className="rounded border border-line px-1.5"
              aria-current={!view.more && i + 1 === p.page ? "page" : undefined}
              onClick={() => setView({ page: i + 1, shown: 0, more: false })}
            >
              {i + 1}
            </button>
          ))}
        </nav>
      )}
      {p.pages > 1 && p.shown < total && (
        <button
          type="button"
          className="rounded border border-line px-1.5"
          onClick={() => setView({ page: 1, shown: (view.more ? p.shown : 0) + p.size, more: true })}
        >
          {t(`${links}.more`)}
        </button>
      )}
    </div>
  );
}

/** «⌄» and the panel «Стратегическая основа · Компания» (legacy `guruStrategicCtaOpenV1`); with `product`
 * choices, «Стратегическая основа · Продукт/Услуга» (that product's offers only). */
export function CtaPicker({
  open,
  value,
  onOpen,
  onPick,
  product,
  triggerClassName = "rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink",
}: {
  open: boolean;
  value: string;
  onOpen: (open: boolean) => void;
  onPick: (value: string) => void;
  product?: CtaChoice[];
  triggerClassName?: string;
}) {
  const { t } = useTranslation();
  const company = useContext(CtaChoices);
  const productPage = useContext(ProductCtaChoices);
  const own = product ?? productPage ?? undefined;
  const choices = own ?? company;
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      const field = ref.current?.parentElement;
      if (field && !field.contains(e.target as Node)) onOpen(false);
    };
    const escape = (e: KeyboardEvent) => e.key === "Escape" && onOpen(false);
    document.addEventListener("pointerdown", outside);
    document.addEventListener("keydown", escape);
    return () => {
      document.removeEventListener("pointerdown", outside);
      document.removeEventListener("keydown", escape);
    };
  }, [open, onOpen]);
  return (
    <span ref={ref} className="contents">
      <button
        type="button"
        className={triggerClassName}
        aria-label={t(`${k}.ctaPicker.trigger`)}
        title={t(`${k}.ctaPicker.trigger`)}
        aria-haspopup="dialog"
        aria-expanded={open}
        onClick={(e) => {
          e.preventDefault();
          onOpen(!open);
        }}
      >
        ⌄
      </button>
      {open && (
        <span
          role="dialog"
          aria-label={t(`${k}.ctaPicker.label`)}
          className="absolute top-full left-0 z-20 mt-1 flex w-72 flex-col gap-1 rounded-lg border border-line bg-surface p-2 text-sm shadow-lg"
        >
          <strong className="text-xs">{t(own ? `${k}.ctaPicker.productTitle` : `${k}.ctaPicker.title`)}</strong>
          {choices.length > 0 ? (
            choices.map((c) => (
              <button
                key={`${c.role}:${c.value}`}
                type="button"
                disabled={c.value === value}
                className="flex flex-col items-start rounded px-2 py-1 text-left hover:bg-canvas disabled:opacity-50"
                onClick={(e) => {
                  e.preventDefault();
                  onOpen(false);
                  onPick(c.value);
                }}
              >
                <small className="text-xs text-ink-muted">{t(`${k}.ctaPicker.roles.${c.role}`)}</small>
                <span>{c.value}</span>
              </button>
            ))
          ) : (
            <p className="text-xs text-ink-muted">{t(`${k}.ctaPicker.empty`)}</p>
          )}
        </span>
      )}
    </span>
  );
}
