import type { ProductPageAudit } from '@guru/api-client';
import { useContext, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { apiUrl } from '../../lib/api';
import { k, Text } from './site-audit-parts';
import { ImageUpload } from './site-audit-parts-model';
import { SiteHint, SitePhoto, siteSmallButton } from './site-audit-site';
import { imageSrc, uploadedName } from './site-audit-view';

const pk = `${k}.product`;
const ACCEPT = 'image/jpeg,image/png,image/webp';
const MAX_PHOTOS = 4;
/** «×» on a photo or a card of the page editor. */
const removeButton =
  'grid size-5 place-items-center rounded-[5px] border border-line bg-surface text-xs leading-none text-ink hover:bg-canvas';

/** Uploads picked files with the block's image upload; resolves to their values (failures reported by `onError`). */
function useUpload(onError: (message: string) => void) {
  const upload = useContext(ImageUpload);
  const [busy, setBusy] = useState(false);
  return {
    busy,
    run: async (files: File[]) => {
      if (!upload) return [];
      setBusy(true);
      try {
        const results = await Promise.allSettled(
          files.map((file) => upload(file)),
        );
        const values: string[] = [];
        const failures: string[] = [];
        results.forEach((result, index) => {
          if (result.status === 'fulfilled') values.push(result.value);
          else {
            const message =
              result.reason instanceof Error ? result.reason.message : '';
            failures.push(`${files[index]?.name ?? ''}: ${message}`);
          }
        });
        if (failures.length) onError(failures.join('\n'));
        return values;
      } finally {
        setBusy(false);
      }
    },
  };
}

/** «+ Добавить фото» (legacy `v22-product-photo-add` of the product card): a small white button. */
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
    <label className='inline-flex min-h-8 w-max cursor-pointer items-center self-start rounded-[7px] border border-line bg-surface px-2.5 py-1.5 text-[11px] font-extrabold text-ink hover:bg-canvas focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ink'>
      <input
        type='file'
        className='sr-only'
        accept={ACCEPT}
        multiple={multiple}
        disabled={busy}
        onChange={(e) => {
          const files = Array.from(e.target.files ?? []);
          e.target.value = '';
          if (files.length) onFiles(files);
        }}
      />
      <span>
        {busy ? t(`${k}.image.uploading`) : (label ?? t(`${pk}.photos.add`))}
      </span>
    </label>
  );
}

function ErrorText({ error }: { error: string }) {
  if (!error) return null;
  return (
    <span role='alert' className='whitespace-pre-line text-xs text-danger'>
      {error}
    </span>
  );
}

/** Photos of «Галерея изделия», also the hero's main photo and thumbnails (`goatProductCardPhotoGridV515`): click a
 * photo to make it the main one, × removes it, «+ Добавить фото» (up to four). */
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
  const [error, setError] = useState('');
  const { busy, run } = useUpload(setError);
  const photos = page.photos;
  const main = page.main_photo ?? '';
  const add =
    photos.length >= MAX_PHOTOS ? (
      <span className='self-center text-xs text-ink-faint'>
        {t(`${pk}.photos.limit`, { count: MAX_PHOTOS })}
      </span>
    ) : (
      <AddPhoto
        multiple
        busy={busy}
        onFiles={(files) => {
          setError('');
          const room = MAX_PHOTOS - photos.length;
          const picked = files.slice(0, room);
          void run(picked).then((values) => {
            if (values.length) onAdd(values);
            if (files.length > room)
              setError(t(`${pk}.photos.tooMany`, { count: MAX_PHOTOS }));
          });
        }}
      />
    );
  // One photo of the grid (legacy `goat-product-photo-tile-v515`): 60 px thumbnails in the hero, 4:3 in the gallery.
  const tiles = photos.map((value, i) => {
    const name = uploadedName(value);
    return (
      <div
        key={value}
        className={`relative overflow-hidden border border-line bg-ink/[0.07] ${
          hero ? 'size-[60px] rounded-[7px]' : 'aspect-[4/3] w-full rounded-lg'
        } ${value === main ? 'outline-2 outline-offset-1 outline-ink-muted' : ''}`}
      >
        <button
          type='button'
          aria-label={t(`${pk}.photos.makeMain`, { n: i + 1 })}
          aria-pressed={value === main}
          onClick={() => onMain(value)}
          className='block size-full cursor-pointer'
        >
          <img
            src={imageSrc(value, apiUrl)}
            alt={name || t(`${pk}.photos.photo`, { n: i + 1 })}
            className='size-full object-cover'
          />
        </button>
        <button
          type='button'
          aria-label={t(`${pk}.photos.remove`, { n: i + 1 })}
          onClick={() => onRemove(value)}
          className={`absolute top-0.5 right-0.5 ${removeButton}`}
        >
          ×
        </button>
      </div>
    );
  });
  if (hero)
    return (
      <div className='flex min-w-0 flex-col gap-2.5'>
        <SiteHint>{t(`${pk}.photos.main`)}</SiteHint>
        <div className='grid aspect-[4/3] min-w-0 place-items-center overflow-hidden rounded-[10px] border border-line bg-ink/[0.07] text-center text-ink-muted'>
          {main ? (
            <img
              src={imageSrc(main, apiUrl)}
              alt={uploadedName(main) || t(`${pk}.photos.mainAlt`)}
              className='size-full object-cover'
            />
          ) : (
            <SitePhoto
              title={t(`${pk}.photos.mainEmpty`)}
              hint={t(`${pk}.photos.mainEmptyHint`)}
              className='text-xs font-extrabold'
            />
          )}
        </div>
        <div className='flex flex-wrap items-center gap-[7px]'>
          {photos.length ? (
            tiles
          ) : (
            <span className='grid size-[60px] place-items-center rounded-[7px] border border-dashed border-ink-faint text-center text-[9px] font-extrabold text-ink-muted'>
              {t(`${pk}.photos.thumbs`)}
            </span>
          )}
          {add}
        </div>
        <ErrorText error={error} />
      </div>
    );
  // «Галерея изделия» (legacy `goat-product-gallery-v515`): 4:3 photos in columns of at least 180 px, then the button.
  return (
    <div className='flex flex-col gap-2'>
      <div className='grid grid-cols-[repeat(auto-fill,minmax(180px,1fr))] items-start gap-3'>
        {photos.length ? (
          tiles
        ) : (
          <SitePhoto
            title={t(`${pk}.photos.galleryEmpty`)}
            hint={t(`${pk}.photos.galleryEmptyHint`)}
            className='rounded-lg'
          />
        )}
        {add}
      </div>
      <ErrorText error={error} />
    </div>
  );
}

/** «Фото · Иллюстрация смысла товара» of «Смысл товара» (legacy `product-card-meaning-photo-v256`): a tinted panel
 * with its caption and «+ Добавить фото», the photo (× removes it) or «▧ Фото пока не добавлено». */
export function MeaningPhoto({
  value,
  label,
  empty,
  removeLabel,
  onChange,
}: {
  value: string;
  label: string;
  empty: string;
  removeLabel: string;
  onChange: (value: string) => void;
}) {
  const [error, setError] = useState('');
  const { busy, run } = useUpload(setError);
  const pick = (files: File[]) => {
    setError('');
    void run(files.slice(0, 1)).then(([next]) => next && onChange(next));
  };
  const src = value ? imageSrc(value, apiUrl) : '';
  return (
    <div className='flex min-w-0 flex-col gap-2.5 rounded-xl border border-line bg-canvas p-3'>
      <div className='flex items-center justify-between gap-2.5'>
        <SiteHint>{label}</SiteHint>
        {!src && <AddPhoto busy={busy} onFiles={pick} />}
      </div>
      {src ? (
        <div className='relative grid min-h-[180px] place-items-center overflow-hidden rounded-[9px] border border-line bg-surface'>
          <img
            src={src}
            alt={uploadedName(value) || label}
            className='block max-h-[420px] w-full object-contain'
          />
          <button
            type='button'
            aria-label={removeLabel}
            onClick={() => onChange('')}
            className={`absolute top-2 right-2 ${removeButton}`}
          >
            ×
          </button>
        </div>
      ) : (
        <div className='grid min-h-[140px] place-content-center justify-items-center gap-1.5 rounded-[9px] border border-line bg-surface p-5 text-center text-ink-muted'>
          <span aria-hidden='true' className='text-[26px] leading-none'>
            ▧
          </span>
          <strong className='text-xs font-black'>{empty}</strong>
        </div>
      )}
      <ErrorText error={error} />
    </div>
  );
}

/** The round photo of a review card (legacy `goat-product-review-photo-field-v514`): caption, an 84 px circle, then
 * «+ Добавить фото» / «Заменить фото» and «Удалить фото». */
function ReviewPhoto({
  value,
  label,
  empty,
  removeLabel,
  onChange,
}: {
  value: string;
  label: string;
  empty: string;
  removeLabel: string;
  onChange: (value: string) => void;
}) {
  const { t } = useTranslation();
  const [error, setError] = useState('');
  const { busy, run } = useUpload(setError);
  const pick = (files: File[]) => {
    setError('');
    void run(files.slice(0, 1)).then(([next]) => next && onChange(next));
  };
  const src = value ? imageSrc(value, apiUrl) : '';
  return (
    <div className='flex flex-col items-start gap-[7px]'>
      <SiteHint>{label}</SiteHint>
      <div className='grid size-[84px] place-items-center overflow-hidden rounded-full border border-line bg-ink/[0.07] text-center text-[10px] text-ink-muted'>
        {src ? (
          <img
            src={src}
            alt={uploadedName(value) || label}
            className='size-full object-cover'
          />
        ) : (
          <span>{empty}</span>
        )}
      </div>
      <div className='flex flex-wrap gap-2'>
        <AddPhoto
          busy={busy}
          label={src ? t(`${pk}.photos.replace`) : undefined}
          onFiles={pick}
        />
        {src && (
          <button
            type='button'
            className={siteSmallButton}
            onClick={() => onChange('')}
          >
            {removeLabel}
          </button>
        )}
      </div>
      <ErrorText error={error} />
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
  sources: ProductPageAudit['delivery_sources'];
  block: 'delivery' | 'meaning';
  filled: boolean;
  onCopy: (from: string) => void;
}) {
  const { t } = useTranslation();
  const ref = useRef<HTMLSelectElement>(null);
  const [from, setFrom] = useState('');
  if (!sources.length) return null;
  return (
    <div className='flex min-w-0 flex-wrap items-end gap-2.5'>
      <label className='inline-flex max-w-full flex-wrap items-center gap-[7px] text-[11px] font-bold text-ink-muted'>
        <span>{t(`${pk}.copy.label`)}</span>
        <select
          ref={ref}
          className='min-h-8 max-w-[min(340px,100%)] min-w-0 rounded-lg border border-line bg-surface px-2.5 py-1 text-xs font-normal text-ink'
          aria-label={t(`${pk}.copy.${block}Aria`)}
          value={from}
          onChange={(e) => setFrom(e.target.value)}
        >
          <option value=''>{t(`${pk}.copy.choose`)}</option>
          {sources.map((s) => (
            <option key={s.product_id} value={s.product_id}>
              {s.name}
            </option>
          ))}
        </select>
      </label>
      <button
        type='button'
        disabled={!from}
        className={siteSmallButton}
        onClick={() => {
          const source = sources.find((s) => s.product_id === from);
          if (!source) return;
          if (
            filled &&
            !window.confirm(
              t(`${pk}.copy.${block}Confirm`, { name: source.name }),
            )
          )
            return;
          onCopy(from);
          setFrom('');
        }}
      >
        {t(`${pk}.copy.button`)}
      </button>
    </div>
  );
}

/** «Условие N» cards of «Доставка / оплата / гарантия» (`goatProductCardDeliveryMockupV515`): one column of
 * half-width cards on a wide page, full width when narrow; «+ Добавить условие» under them. */
export function Conditions({
  page,
  onAdd,
  onChange,
  onRemove,
}: {
  page: ProductPageAudit;
  onAdd: () => void;
  onChange: (id: string, key: 'title' | 'description', value: string) => void;
  onRemove: (id: string) => void;
}) {
  const { t } = useTranslation();
  const c = `${pk}.conditions`;
  return (
    <>
      <div className='grid gap-5 @2xl:grid-cols-[minmax(0,calc(50%-10px))]'>
        {page.conditions.map((item, i) => (
          <article
            key={item.id}
            className='flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line p-5 max-[760px]:p-3.5'
          >
            <div className='flex items-center justify-between gap-2.5'>
              <strong className='text-sm font-black'>
                {t(`${c}.item`, { n: i + 1 })}
              </strong>
              <button
                type='button'
                aria-label={t(`${c}.remove`, { n: i + 1 })}
                className={`${siteSmallButton} size-8 self-center px-0 text-[15px]`}
                onClick={() =>
                  window.confirm(t(`${c}.confirmRemove`)) && onRemove(item.id)
                }
              >
                ×
              </button>
            </div>
            <Text
              label={t(`${c}.title`)}
              hint={t(`${c}.titleHint`)}
              value={item.title}
              placeholder={t(`${pk}.titleEmpty`)}
              multiline
              rows={1}
              site
              onSave={(v) => onChange(item.id, 'title', v)}
            />
            <Text
              label={t(`${c}.description`)}
              hint={t(`${c}.descriptionHint`)}
              value={item.description}
              placeholder=' '
              multiline
              rows={1}
              site
              onSave={(v) => onChange(item.id, 'description', v)}
            />
          </article>
        ))}
      </div>
      <button type='button' className={siteSmallButton} onClick={onAdd}>
        {t(`${c}.add`)}
      </button>
    </>
  );
}

/** The three review cards of «Отзывы» (`goatProductCardReviewsEditorV514`): two columns on a wide page. */
export function Reviews({
  page,
  setField,
}: {
  page: ProductPageAudit;
  setField: (key: string, value: string) => void;
}) {
  const { t } = useTranslation();
  const r = `${pk}.review`;
  const value = (key: string) => page.fields[key] ?? '';
  return (
    <div className='grid gap-5 @2xl:grid-cols-2'>
      {[1, 2, 3].map((n) => {
        const key = (part: string) => `review_${n}_${part}`;
        return (
          <article
            key={n}
            className='flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line p-5 max-[760px]:p-3.5'
          >
            <ReviewPhoto
              value={value(key('photo'))}
              label={t(`${r}.photo`)}
              empty={t(`${r}.photoEmpty`)}
              removeLabel={t(`${r}.photoRemove`)}
              onChange={(v) => setField(key('photo'), v)}
            />
            {(['name', 'caption', 'text'] as const).map((part) => (
              <Text
                key={part}
                label={t(`${r}.${part}`)}
                hint={t(`${r}.${part}Hint`)}
                value={value(key(part))}
                placeholder={t(`${r}.${part}Empty`)}
                multiline={part === 'text'}
                rows={part === 'text' ? 2 : undefined}
                site
                onSave={(v) => setField(key(part), v)}
              />
            ))}
          </article>
        );
      })}
    </div>
  );
}
