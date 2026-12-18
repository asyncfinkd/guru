import { type ReactNode, useContext, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { apiUrl } from '../../lib/api';
import { useSerial } from '../../lib/autosave';
import { k } from './site-audit-parts';
import { ImageUpload } from './site-audit-parts-model';
import {
  SiteInput,
  SitePhoto,
  siteField,
  siteSmallButton,
} from './site-audit-site';
import { imageSrc, joinSiteCards, siteCards } from './site-audit-view';

const s = `${k}.service.site`;
type Photo = { url: string; alt: string };
type Photos = { after: Photo | null; before: Photo | null };
type Card = { id: string; text: string; photos: Photos };
type Cards = { source: string; cards: Card[] };
export type SaveMedia = (key: string, value: string) => Promise<boolean>;
const emptyPhotos = (): Photos => ({ after: null, before: null });

function parse<T>(value: string | undefined, fallback: T): T {
  try {
    return value ? (JSON.parse(value) as T) : fallback;
  } catch {
    return fallback;
  }
}

// Keep later edits visible until their own save succeeds, including while an upload finishes.
function useMediaDraft<T extends object>(
  saved: T,
  savedWire: string,
  persist: (next: T, previous: T, previousWire: string) => Promise<boolean>,
) {
  const [draft, setDraft] = useState<T | null>(null);
  const latest = useRef(saved);
  const confirmed = useRef({ value: saved, wire: savedWire });
  const pending = useRef<T | null>(null);
  const serial = useSerial();
  useEffect(() => {
    if (!pending.current) {
      latest.current = saved;
      confirmed.current = { value: saved, wire: savedWire };
    }
  }, [saved, savedWire]);
  const [failed, setFailed] = useState(false);
  const update = (transform: (current: T) => T) => {
    const current = latest.current;
    const next = transform(current);
    if (next === current) return;
    latest.current = next;
    pending.current = next;
    setDraft(next);
    setFailed(false);
    void serial(async () => {
      const previous = confirmed.current;
      const ok = await persist(next, previous.value, previous.wire);
      if (ok) confirmed.current = { value: next, wire: JSON.stringify(next) };
      if (pending.current !== next) return;
      if (ok) {
        pending.current = null;
        setDraft(null);
      } else setFailed(true);
    });
  };
  return {
    value: draft ?? saved,
    update,
    failed,
    retry: () => update((value) => ({ ...value })),
  };
}

function PhotoEditor({
  label,
  photo,
  onChange,
}: {
  label: string;
  photo: Photo | null;
  onChange: (change: (photo: Photo | null) => Photo | null) => void;
}) {
  const { t } = useTranslation();
  const upload = useContext(ImageUpload);
  const [url, setUrl] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [broken, setBroken] = useState(false);
  const attach = async (task: () => Promise<string>) => {
    setBusy(true);
    setError('');
    try {
      const next = await task();
      setBroken(false);
      onChange((current) => ({ url: next, alt: current?.alt ?? '' }));
      setUrl('');
    } catch (e) {
      setError(
        e instanceof Error && e.message
          ? e.message
          : t(`${s}.imageUnavailable`),
      );
    } finally {
      setBusy(false);
    }
  };
  const link = async () => {
    const value = url.trim();
    let parsed: URL;
    try {
      parsed = new URL(value);
      if (parsed.protocol !== 'https:' || parsed.username || parsed.password)
        throw new Error();
    } catch {
      throw new Error(t(`${s}.imageHttps`));
    }
    const image = new window.Image();
    image.src = parsed.href;
    try {
      await image.decode();
    } catch {
      throw new Error(t(`${s}.imageUnavailable`));
    }
    return value;
  };
  return (
    <fieldset className='flex min-w-0 flex-col gap-2'>
      <legend className='text-xs font-semibold text-ink-muted'>{label}</legend>
      {photo && !broken ? (
        <img
          key={photo.url}
          src={imageSrc(photo.url, apiUrl)}
          alt={photo.alt}
          className='aspect-[16/9] w-full rounded-lg bg-canvas object-contain'
          onError={() => setBroken(true)}
        />
      ) : (
        <SitePhoto
          title={label}
          hint={broken ? t(`${s}.imageUnavailable`) : t(`${s}.imageMissing`)}
          className='aspect-[16/9]!'
        />
      )}
      <label className={siteSmallButton}>
        <input
          type='file'
          accept='image/jpeg,image/png,image/webp'
          className='sr-only'
          aria-label={`${label} · ${t(`${k}.image.upload`)}`}
          disabled={busy || !upload}
          onChange={(event) => {
            const file = event.target.files?.[0];
            event.target.value = '';
            if (!file || !upload) return;
            void attach(async () => {
              if (
                !['image/jpeg', 'image/png', 'image/webp'].includes(file.type)
              )
                throw new Error(t(`${s}.imageFormat`));
              return upload(file);
            });
          }}
        />
        {t(busy ? `${k}.image.uploading` : `${k}.image.upload`)}
      </label>
      <div className='flex flex-wrap gap-1'>
        <input
          type='url'
          aria-label={`${label} · ${t(`${s}.imageUrl`)}`}
          placeholder='https://...'
          className={`${siteField} min-w-0 flex-1`}
          value={url}
          disabled={busy}
          onChange={(event) => setUrl(event.target.value)}
        />
        <button
          type='button'
          className={siteSmallButton}
          disabled={busy || !url.trim()}
          onClick={() => void attach(link)}
        >
          {t(`${s}.imageAttach`)}
        </button>
      </div>
      {photo && (
        <>
          {photo.url.startsWith('https://') && (
            <a
              className='text-xs break-all text-brand underline'
              href={photo.url}
              target='_blank'
              rel='noreferrer'
            >
              {photo.url}
            </a>
          )}
          <SiteInput
            label={`${label} · ${t(`${s}.imageAlt`)}`}
            placeholder={t(`${s}.imageAlt`)}
            value={photo.alt}
            className={siteField}
            onSave={(alt) =>
              onChange((current) => current && { ...current, alt })
            }
          />
          <button
            type='button'
            className={siteSmallButton}
            disabled={busy}
            onClick={() => {
              setBroken(false);
              onChange(() => null);
            }}
          >
            {t(`${s}.imageRemove`)}
          </button>
        </>
      )}
      {error && (
        <small role='alert' className='text-danger'>
          {error}
        </small>
      )}
    </fieldset>
  );
}

function PhotoPair({
  title,
  photos,
  pair,
  onChange,
}: {
  title: string;
  photos: Photos;
  pair: boolean;
  onChange: (change: (current: Photos) => Photos) => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='grid min-w-0 gap-3'>
      <PhotoEditor
        label={title}
        photo={photos.after}
        onChange={(change) =>
          onChange((current) => ({ ...current, after: change(current.after) }))
        }
      />
      {pair && (
        <PhotoEditor
          label={`${title} · ${t(`${s}.imageBefore`)}`}
          photo={photos.before}
          onChange={(change) =>
            onChange((current) => ({
              ...current,
              before: change(current.before),
            }))
          }
        />
      )}
    </div>
  );
}

function Retry({ failed, retry }: { failed: boolean; retry: () => void }) {
  const { t } = useTranslation();
  return failed ? (
    <button type='button' className={siteSmallButton} onClick={retry}>
      {t(`${s}.imageRetry`)}
    </button>
  ) : null;
}

export function ServiceMedia({
  field,
  title,
  pair = false,
  fields,
  save,
}: {
  field: string;
  title: string;
  pair?: boolean;
  fields: Record<string, string>;
  save: SaveMedia;
}) {
  const draft = useMediaDraft(
    parse(fields[field], emptyPhotos()),
    fields[field] ?? '',
    (next, _previous, previousWire) =>
      save(
        field,
        JSON.stringify({
          previous_media: previousWire,
          value: JSON.stringify(next),
        }),
      ),
  );
  return (
    <div className='min-w-0'>
      <PhotoPair
        title={title}
        photos={draft.value}
        pair={pair}
        onChange={draft.update}
      />
      <Retry failed={draft.failed} retry={draft.retry} />
    </div>
  );
}

function savedCards(
  source: string,
  value: string | undefined,
  min: number,
): Cards {
  const saved = parse<Cards>(value, { source, cards: [] });
  const available = [...saved.cards];
  const cards =
    saved.source === source && saved.cards.length
      ? [...saved.cards]
      : siteCards(source).map((text, i) => {
          const index = available.findIndex((card) => card.text === text);
          if (index >= 0) return available.splice(index, 1)[0]!;
          let id = `legacy-new-${i}`;
          while (saved.cards.some((card) => card.id === id)) id += '-new';
          return { id, text, photos: emptyPhotos() };
        });
  // Persisted empty cards may have an existing id after earlier removals.
  for (let i = 0; cards.length < min; i++) {
    const id = `empty-${i}`;
    if (!cards.some((card) => card.id === id))
      cards.push({ id, text: '', photos: emptyPhotos() });
  }
  return { source, cards };
}

export function ServiceMediaCards({
  source,
  field,
  fields,
  save,
  label,
  title,
  placeholder,
  min,
  grid,
  pair,
  head,
}: {
  source: string;
  field: string;
  fields: Record<string, string>;
  save: SaveMedia;
  label: string;
  title: string;
  placeholder: string;
  min: number;
  grid: string;
  pair: boolean;
  head: (i: number) => ReactNode;
}) {
  const { t } = useTranslation();
  const saved = savedCards(source, fields[field], min);
  const draft = useMediaDraft(
    saved,
    fields[field] ?? '',
    (next, previous, previousWire) =>
      save(
        field,
        JSON.stringify({
          previous_source: previous.source,
          previous_media: previousWire,
          value: JSON.stringify(next),
        }),
      ),
  );
  const updateCard = (
    id: string,
    change: (card: Card) => Card,
    textChanged = false,
  ) =>
    draft.update((current) => {
      if (!current.cards.some((card) => card.id === id)) return current;
      const cards = current.cards.map((card) =>
        card.id === id ? change(card) : card,
      );
      return {
        cards,
        source: textChanged
          ? joinSiteCards(cards.map((card) => card.text))
          : current.source,
      };
    });
  const remove = (id: string) =>
    draft.update((current) => {
      const removed = current.cards.find((card) => card.id === id);
      if (!removed) return current;
      const cards = current.cards.filter((card) => card.id !== id);
      return {
        cards,
        source: removed.text.trim()
          ? joinSiteCards(cards.map((card) => card.text))
          : current.source,
      };
    });
  const add = () =>
    draft.update((current) => ({
      ...current,
      cards: [
        ...current.cards,
        { id: crypto.randomUUID(), text: '', photos: emptyPhotos() },
      ],
    }));
  return (
    <div className='flex min-w-0 flex-col gap-3'>
      <div className={`grid min-w-0 items-start gap-5 ${grid}`}>
        {draft.value.cards.map((card, i) => (
          <article
            key={card.id}
            className='flex min-w-0 flex-col gap-3 rounded-[14px] border border-line bg-surface p-4'
          >
            {head(i)}
            <PhotoPair
              title={`${title} · ${i + 1}`}
              photos={card.photos}
              pair={pair}
              onChange={(change) =>
                updateCard(card.id, (current) => ({
                  ...current,
                  photos: change(current.photos),
                }))
              }
            />
            <SiteInput
              label={`${label} · ${i + 1}`}
              placeholder={placeholder}
              value={card.text}
              multiline
              className={`${siteField} min-h-[52px] resize-y`}
              onSave={(text) =>
                updateCard(card.id, (current) => ({ ...current, text }), true)
              }
            />
            <button
              type='button'
              className={siteSmallButton}
              onClick={() => remove(card.id)}
            >
              {t(`${s}.remove`, { label, n: i + 1 })}
            </button>
          </article>
        ))}
      </div>
      <button
        type='button'
        className={siteSmallButton}
        disabled={draft.value.cards.length >= 50}
        onClick={add}
      >
        {t(`${s}.add`)}
      </button>
      <Retry failed={draft.failed} retry={draft.retry} />
    </div>
  );
}
