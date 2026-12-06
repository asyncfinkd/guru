import type { ProductPageAudit } from "@guru/api-client";
import { useContext, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { apiUrl } from "../../lib/api";
import { ImageUpload, k, Text } from "./site-audit-parts";
import { SitePlaceholder } from "./site-audit-site";
import { imageSrc, uploadedName } from "./site-audit-view";

const pk = `${k}.product`;
const ACCEPT = "image/jpeg,image/png,image/webp";
export const MAX_PHOTOS = 4;

/** Uploads picked files with the block's image upload; resolves to their values (failures reported by `onError`). */
function useUpload(onError: (message: string) => void) {
  const upload = useContext(ImageUpload);
  const [busy, setBusy] = useState(false);
  return {
    busy,
    run: async (files: File[]) => {
      if (!upload) return [];
      setBusy(true);
      const values: string[] = [];
      const failures: string[] = [];
      for (const file of files) {
        try {
          values.push(await upload(file));
        } catch (e) {
          failures.push(`${file.name}: ${e instanceof Error ? e.message : ""}`);
        }
      }
      setBusy(false);
      if (failures.length) onError(failures.join("\n"));
      return values;
    },
  };
}

function AddPhoto({
  multiple = false,
  label,
  busy,
  onFiles,
}: {
  multiple?: boolean;
  label?: string;
  busy: boolean;
  onFiles: (files: File[]) => void;
}) {
  const { t } = useTranslation();
  return (
    <label className="inline-flex min-h-8 cursor-pointer items-center self-start rounded-[7px] border border-line bg-surface px-2.5 py-1.5 text-[11px] hover:bg-canvas">
      <input
        type="file"
        hidden
        accept={ACCEPT}
        multiple={multiple}
        disabled={busy}
        onChange={(e) => {
          const files = Array.from(e.target.files ?? []);
          e.target.value = "";
          if (files.length) onFiles(files);
        }}
      />
      <span>{busy ? t(`${k}.image.uploading`) : (label ?? t(`${pk}.photos.add`))}</span>
    </label>
  );
}

/** Photos of «Галерея изделия», also the hero's main photo and thumbnails (`goatProductCardPhotoGridV515`): click a
 * thumbnail to make it the main one, × removes it, «+ Добавить фото» (up to four). */
export function Gallery({
  page,
  hero = false,
  onAdd,
  onRemove,
  onMain,
}: {
  page: ProductPageAudit;
  hero?: boolean;
  onAdd: (values: string[]) => void;
  onRemove: (value: string) => void;
  onMain: (value: string) => void;
}) {
  const { t } = useTranslation();
  const [error, setError] = useState("");
  const { busy, run } = useUpload(setError);
  const photos = page.photos;
  const main = page.main_photo ?? "";
  const add =
    photos.length >= MAX_PHOTOS ? (
      <span className="text-xs text-ink-faint">{t(`${pk}.photos.limit`, { count: MAX_PHOTOS })}</span>
    ) : (
      <AddPhoto
        multiple
        busy={busy}
        onFiles={(files) => {
          setError("");
          const room = MAX_PHOTOS - photos.length;
          const picked = files.slice(0, room);
          void run(picked).then((values) => {
            if (values.length) onAdd(values);
            if (files.length > room) setError(t(`${pk}.photos.tooMany`, { count: MAX_PHOTOS }));
          });
        }}
      />
    );
  const tiles = photos.map((value, i) => {
    const name = uploadedName(value);
    return (
      <div key={value} className="relative">
        <button
          type="button"
          aria-label={t(`${pk}.photos.makeMain`, { n: i + 1 })}
          aria-pressed={value === main}
          onClick={() => onMain(value)}
          className="block size-[60px] overflow-hidden rounded-[7px] border border-line bg-ink/[0.07] aria-pressed:outline-2 aria-pressed:outline-offset-1 aria-pressed:outline-ink-muted"
        >
          <img
            src={imageSrc(value, apiUrl)}
            alt={name || t(`${pk}.photos.photo`, { n: i + 1 })}
            className="h-full w-full object-cover"
          />
        </button>
        <button
          type="button"
          aria-label={t(`${pk}.photos.remove`, { n: i + 1 })}
          onClick={() => onRemove(value)}
          className="absolute -top-1.5 -right-1.5 rounded-full border border-line bg-surface px-1 text-xs leading-4"
        >
          ×
        </button>
      </div>
    );
  });
  const status = error && (
    <span role="alert" className="whitespace-pre-line text-xs text-danger">
      {error}
    </span>
  );
  if (hero)
    return (
      <div className="flex min-w-0 flex-col gap-2.5">
        <span className="text-[11px] font-bold text-ink-muted">{t(`${pk}.photos.main`)}</span>
        <div className="grid aspect-[4/3] min-w-0 place-items-center overflow-hidden rounded-[10px] border border-line bg-ink/[0.07] text-center text-ink-muted">
          {main ? (
            <img
              src={imageSrc(main, apiUrl)}
              alt={uploadedName(main) || t(`${pk}.photos.mainAlt`)}
              className="size-full object-cover"
            />
          ) : (
            <span className="flex flex-col gap-2">
              <b className="text-xs">{t(`${pk}.photos.mainEmpty`)}</b>
              <small className="text-[11px]">{t(`${pk}.photos.mainEmptyHint`)}</small>
            </span>
          )}
        </div>
        <div className="flex flex-wrap items-center gap-[7px]">
          {photos.length ? (
            tiles
          ) : (
            <span className="grid size-[60px] place-items-center rounded-[7px] border border-dashed border-ink-faint text-center text-[9px] text-ink-muted">
              {t(`${pk}.photos.thumbs`)}
            </span>
          )}
          {add}
        </div>
        {status}
      </div>
    );
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2">
        {photos.length ? (
          tiles
        ) : (
          <div className="w-full">
            <SitePlaceholder title={t(`${pk}.photos.galleryEmpty`)} hint={t(`${pk}.photos.galleryEmptyHint`)} />
          </div>
        )}
        {add}
      </div>
      {status}
    </div>
  );
}

/** One uploaded photo kept in a page text («Смысл товара», a review): preview, add / replace, remove. */
export function SinglePhoto({
  value,
  label,
  empty,
  round = false,
  removeLabel,
  replace = false,
  onChange,
}: {
  value: string;
  label: string;
  empty: string;
  round?: boolean;
  removeLabel: string;
  /** A review offers «Заменить фото» and «Удалить фото»; «Смысл товара» only × until the photo is removed. */
  replace?: boolean;
  onChange: (value: string) => void;
}) {
  const { t } = useTranslation();
  const [error, setError] = useState("");
  const { busy, run } = useUpload(setError);
  const pick = (files: File[]) => {
    setError("");
    void run(files.slice(0, 1)).then(([next]) => next && onChange(next));
  };
  const src = value ? imageSrc(value, apiUrl) : "";
  return (
    <div className="flex flex-col gap-1">
      <div className="flex items-center justify-between gap-2">
        <span className="text-xs text-ink-muted">{label}</span>
        {!src && !replace && <AddPhoto busy={busy} onFiles={pick} />}
      </div>
      {src ? (
        <div className="relative self-start">
          <img
            src={src}
            alt={uploadedName(value) || label}
            className={
              round
                ? "h-20 w-20 rounded-full border border-line object-cover"
                : "max-h-48 rounded-lg border border-line"
            }
          />
          {!replace && (
            <button
              type="button"
              aria-label={removeLabel}
              onClick={() => onChange("")}
              className="absolute -top-1.5 -right-1.5 rounded-full border border-line bg-surface px-1 text-xs leading-4"
            >
              ×
            </button>
          )}
        </div>
      ) : round ? (
        <span className="flex h-20 w-20 items-center justify-center rounded-full border border-dashed border-line text-center text-xs text-ink-faint">
          {empty}
        </span>
      ) : (
        <SitePlaceholder title={empty} />
      )}
      {replace && (
        <div className="flex flex-wrap gap-2">
          <AddPhoto busy={busy} label={src ? t(`${pk}.photos.replace`) : undefined} onFiles={pick} />
          {src && (
            <button type="button" className="rounded border border-line px-2 py-1 text-xs" onClick={() => onChange("")}>
              {removeLabel}
            </button>
          )}
        </div>
      )}
      {error && (
        <span role="alert" className="whitespace-pre-line text-xs text-danger">
          {error}
        </span>
      )}
    </div>
  );
}

/** «Скопировать из карточки» (`goatProductDeliverySourcesV550`, `goatProductMeaningSourcesV560`): another product's
 * block replaces this one, after a confirm when this one has content. */
export function CopyFromCard({
  sources,
  block,
  filled,
  onCopy,
}: {
  sources: ProductPageAudit["delivery_sources"];
  block: "delivery" | "meaning";
  filled: boolean;
  onCopy: (from: string) => void;
}) {
  const { t } = useTranslation();
  const ref = useRef<HTMLSelectElement>(null);
  const [from, setFrom] = useState("");
  if (!sources.length) return null;
  return (
    <div className="flex flex-wrap items-end gap-2">
      <label className="flex flex-col gap-1 text-xs">
        <span className="text-ink-muted">{t(`${pk}.copy.label`)}</span>
        <select
          ref={ref}
          className="rounded-lg border border-line bg-surface px-2 py-1"
          aria-label={t(`${pk}.copy.${block}Aria`)}
          value={from}
          onChange={(e) => setFrom(e.target.value)}
        >
          <option value="">{t(`${pk}.copy.choose`)}</option>
          {sources.map((s) => (
            <option key={s.product_id} value={s.product_id}>
              {s.name}
            </option>
          ))}
        </select>
      </label>
      <button
        type="button"
        disabled={!from}
        className="rounded border border-line px-2 py-1 text-xs disabled:opacity-40"
        onClick={() => {
          const source = sources.find((s) => s.product_id === from);
          if (!source) return;
          if (filled && !window.confirm(t(`${pk}.copy.${block}Confirm`, { name: source.name }))) return;
          onCopy(from);
          setFrom("");
        }}
      >
        {t(`${pk}.copy.button`)}
      </button>
    </div>
  );
}

/** «Условие N» cards of «Доставка / оплата / гарантия» (`goatProductCardDeliveryMockupV515`). */
export function Conditions({
  page,
  onAdd,
  onChange,
  onRemove,
}: {
  page: ProductPageAudit;
  onAdd: () => void;
  onChange: (id: string, key: "title" | "description", value: string) => void;
  onRemove: (id: string) => void;
}) {
  const { t } = useTranslation();
  const c = `${pk}.conditions`;
  return (
    <div className="flex flex-col gap-2">
      <div className="grid gap-2 md:grid-cols-2">
        {page.conditions.map((item, i) => (
          <article key={item.id} className="flex flex-col gap-2 rounded-lg border border-line p-3">
            <div className="flex items-center justify-between">
              <strong className="text-xs">{t(`${c}.item`, { n: i + 1 })}</strong>
              <button
                type="button"
                aria-label={t(`${c}.remove`, { n: i + 1 })}
                className="rounded border border-line px-1.5 text-ink-muted hover:text-ink"
                onClick={() => window.confirm(t(`${c}.confirmRemove`)) && onRemove(item.id)}
              >
                ×
              </button>
            </div>
            <Text
              label={t(`${c}.title`)}
              hint={t(`${c}.titleHint`)}
              value={item.title}
              placeholder=" "
              multiline
              rows={1}
              onSave={(v) => onChange(item.id, "title", v)}
            />
            <Text
              label={t(`${c}.description`)}
              hint={t(`${c}.descriptionHint`)}
              value={item.description}
              placeholder=" "
              multiline
              rows={1}
              onSave={(v) => onChange(item.id, "description", v)}
            />
          </article>
        ))}
      </div>
      <button type="button" className="self-start rounded border border-line px-2 py-1 text-xs" onClick={onAdd}>
        {t(`${c}.add`)}
      </button>
    </div>
  );
}

/** The three review cards of «Отзывы» (`goatProductCardReviewsEditorV514`). */
export function Reviews({
  page,
  setField,
}: {
  page: ProductPageAudit;
  setField: (key: string, value: string) => void;
}) {
  const { t } = useTranslation();
  const r = `${pk}.review`;
  const value = (key: string) => page.fields[key] ?? "";
  return (
    <div className="grid gap-3 md:grid-cols-3">
      {[1, 2, 3].map((n) => {
        const key = (part: string) => `review_${n}_${part}`;
        return (
          <article key={n} className="flex flex-col gap-2 rounded-lg border border-line p-3">
            <SinglePhoto
              value={value(key("photo"))}
              label={t(`${r}.photo`)}
              empty={t(`${r}.photoEmpty`)}
              removeLabel={t(`${r}.photoRemove`)}
              round
              replace
              onChange={(v) => setField(key("photo"), v)}
            />
            {(["name", "caption", "text"] as const).map((part) => (
              <Text
                key={part}
                label={t(`${r}.${part}`)}
                hint={t(`${r}.${part}Hint`)}
                value={value(key(part))}
                placeholder={t(`${r}.${part}Empty`)}
                multiline={part === "text"}
                onSave={(v) => setField(key(part), v)}
              />
            ))}
          </article>
        );
      })}
    </div>
  );
}
