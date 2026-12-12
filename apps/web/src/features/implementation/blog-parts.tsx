import type { BlogNode, BlogSpan } from '@guru/api-client';
import { createContext, useContext, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { apiUrl } from '../../lib/api';
import { imageSrc } from '../analytics/site-audit-view';

export const kb = 'implementation.blog';
export const smallBtn =
  'rounded-lg border border-line px-2.5 py-1 text-xs font-medium hover:bg-canvas disabled:cursor-not-allowed disabled:opacity-50';

/** «Редактировать» shows the inline editors; «Предпросмотр» only the values. */
export const PreviewMode = createContext(false);

/** Uploads a picked image; resolves to the value the image field keeps (docs «Image upload»). */
export const BlogUpload = createContext<
  ((file: File) => Promise<string>) | null
>(null);

/**
 * An inline page field (legacy `guruBlogFieldV1`): in edit mode a labelled textarea saved on blur; in preview the
 * value (`display` when given), or the label in italics while empty.
 */
export function InlineField({
  label,
  value,
  display,
  rows = 1,
  onSave,
}: {
  label: string;
  value: string;
  display?: string;
  rows?: number;
  onSave: (value: string) => void;
}) {
  const preview = useContext(PreviewMode);
  if (preview)
    return value ? (
      <span className='whitespace-pre-wrap'>{display ?? value}</span>
    ) : (
      <span className='italic text-ink-faint'>{label}</span>
    );
  return (
    <label className='flex w-full flex-col gap-0.5'>
      <span className='text-[11px] font-normal text-ink-faint'>{label}</span>
      <textarea
        key={value}
        rows={rows}
        aria-label={label}
        placeholder={label}
        defaultValue={value}
        className='w-full resize-y rounded-md border border-dashed border-line bg-transparent px-2 py-1 font-[inherit] text-[length:inherit]'
        onBlur={(e) => {
          if (e.target.value !== value) onSave(e.target.value);
        }}
      />
    </label>
  );
}

/** A plain settings input («SEO, изображения и настройки»), saved on blur. */
export function SettingInput({
  label,
  value,
  onSave,
}: {
  label: string;
  value: string;
  onSave: (v: string) => void;
}) {
  return (
    <label className='flex flex-col gap-1 text-xs text-ink-muted'>
      <span>{label}</span>
      <input
        key={value}
        aria-label={label}
        defaultValue={value}
        className='rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink'
        onBlur={(e) => {
          if (e.target.value !== value) onSave(e.target.value);
        }}
      />
    </label>
  );
}

/** The cover or a photo block (legacy `guruBlogImageV1`): preview, «Выбрать изображение», caption. */
export function BlogImage({
  cover,
  ratio,
  src,
  alt,
  caption,
  onSrc,
  onCaption,
}: {
  cover: boolean;
  /** The cover's aspect ratio (16/9 · 3/2 · 4/3 · 1/1). */
  ratio?: string;
  src: string;
  alt: string;
  caption: string;
  onSrc: (value: string) => void;
  onCaption: (value: string) => void;
}) {
  const { t } = useTranslation();
  const preview = useContext(PreviewMode);
  const upload = useContext(BlogUpload);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const url = imageSrc(src, apiUrl);
  const pick = async (file: File) => {
    if (!upload) return;
    setBusy(true);
    setError('');
    try {
      onSrc(await upload(file));
    } catch (e) {
      setError(
        e instanceof Error && e.message ? e.message : t(`${kb}.image.failed`),
      );
    } finally {
      setBusy(false);
    }
  };
  return (
    <figure className='flex flex-col gap-2'>
      <div
        className='flex min-h-32 items-center justify-center overflow-hidden rounded-lg bg-canvas'
        style={ratio ? { aspectRatio: ratio } : undefined}
      >
        {url ? (
          <img
            src={url}
            alt={alt}
            loading='lazy'
            className='h-full w-full object-cover'
          />
        ) : (
          <span className='italic text-ink-faint'>
            {t(`${kb}.image.${cover ? 'cover' : 'photo'}`)}
          </span>
        )}
      </div>
      {!preview && (
        <label className={`${smallBtn} cursor-pointer self-start`}>
          <input
            type='file'
            className='sr-only'
            accept='image/png,image/jpeg,image/webp,image/gif'
            aria-label={t(
              `${kb}.image.${cover ? 'uploadCover' : 'uploadPhoto'}`,
            )}
            disabled={busy || !upload}
            onChange={(e) => {
              const file = e.target.files?.[0];
              e.target.value = '';
              if (file) void pick(file);
            }}
          />
          <span>{t(`${kb}.image.pick`)}</span>
        </label>
      )}
      {error && (
        <small role='alert' className='text-xs text-danger'>
          {error}
        </small>
      )}
      <figcaption className='text-xs text-ink-muted'>
        <InlineField
          label={t(cover ? `${kb}.field.cover_caption` : `${kb}.block.caption`)}
          value={caption}
          onSave={onCaption}
        />
      </figcaption>
    </figure>
  );
}

function Spans({ spans }: { spans: BlogSpan[] }) {
  return (
    <>
      {spans.map((s, i) =>
        s.href ? (
          <a
            key={i}
            href={s.href}
            target='_blank'
            rel='noopener noreferrer'
            className='underline'
          >
            {s.text}
          </a>
        ) : (
          <span key={i}>{s.text}</span>
        ),
      )}
    </>
  );
}

/** The saved main text as the API rendered it (docs «Блог · Компания · Saved text»). */
export function BodyView({ nodes }: { nodes: BlogNode[] }) {
  return (
    <div className='flex flex-col gap-3'>
      {nodes.map((n, i) => {
        if (n.kind === 'h2')
          return (
            <h2 key={i} className='text-xl font-semibold'>
              <Spans spans={n.spans} />
            </h2>
          );
        if (n.kind === 'h3')
          return (
            <h3 key={i} className='text-lg font-semibold'>
              <Spans spans={n.spans} />
            </h3>
          );
        if (n.kind === 'figure') {
          const src = imageSrc(n.src, apiUrl);
          return src ? (
            <figure key={i}>
              <img
                src={src}
                alt={n.alt}
                loading='lazy'
                className='rounded-lg'
              />
              {n.caption && (
                <figcaption className='text-xs text-ink-muted'>
                  {n.caption}
                </figcaption>
              )}
            </figure>
          ) : null;
        }
        return (
          <p key={i}>
            <Spans spans={n.spans} />
          </p>
        );
      })}
    </div>
  );
}
