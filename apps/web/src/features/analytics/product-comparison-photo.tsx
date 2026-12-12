import { useParams } from '@tanstack/react-router';
import { type ChangeEvent, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { apiUrl, errorMessage, uploadSiteImage } from '../../lib/api';
import { photoProblem } from './product-comparison-view';
import { imageSrc } from './site-audit-view';

const k = 'analytics.productComparison.form.photo';

/**
 * The product photo tile of a search or landing card (docs/domain/01-gates-0-2.md «Сравнение проектов ·
 * Продукт/Услуга»; legacy `g1BergenLandingPhotoV575`). Without `onChange` it only shows the photo; with it the tile
 * is «Загрузить фото продукта» / «Заменить фото», with × to remove (`removable`) and a status line.
 */
export function ProductPhoto({
  value,
  alt,
  size,
  onChange,
  removable = false,
}: {
  value: string;
  alt: string;
  /** Tailwind size classes of the tile. */
  size: string;
  onChange?: (value: string) => Promise<unknown>;
  removable?: boolean;
}) {
  const { t } = useTranslation();
  const { projectId } = useParams({ strict: false });
  const [status, setStatus] = useState('');
  const src = imageSrc(value, apiUrl);
  const tile = `${size} flex shrink-0 items-center justify-center overflow-hidden rounded bg-canvas text-center text-[10px] text-ink-muted`;
  if (!onChange || !projectId)
    return src ? (
      <img
        src={src}
        alt={alt}
        className={`${size} shrink-0 rounded object-cover`}
        loading='lazy'
      />
    ) : (
      <span className={tile}>
        {t('analytics.productComparison.grid.photo')}
      </span>
    );

  const pick = async (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    const problem = photoProblem(file);
    if (problem) return setStatus(t(`${k}.${problem}`));
    setStatus(t(`${k}.preparing`));
    try {
      await onChange(
        await uploadSiteImage(projectId, file, t(`${k}.invalid`), 560),
      );
      setStatus(t(`${k}.saved`));
    } catch (err) {
      setStatus(errorMessage(err, t(`${k}.failed`)));
    }
  };
  const remove = async () => {
    try {
      await onChange('');
      setStatus(t(`${k}.removed`));
    } catch (err) {
      setStatus(errorMessage(err, t(`${k}.failed`)));
    }
  };
  return (
    <div className='flex shrink-0 flex-col items-start gap-1'>
      <div className='relative'>
        <label
          className={`${tile} cursor-pointer hover:ring-2 hover:ring-line`}
          title={t(`${k}.${src ? 'replaceTitle' : 'uploadTitle'}`)}
        >
          {src ? (
            <img
              src={src}
              alt={alt}
              className='h-full w-full object-cover'
              loading='lazy'
            />
          ) : (
            t(`${k}.upload`)
          )}
          <input
            type='file'
            accept='image/jpeg,image/png,image/webp'
            className='sr-only'
            aria-label={t(`${k}.${src ? 'replaceLabel' : 'uploadLabel'}`)}
            onChange={(e) => void pick(e)}
          />
        </label>
        {removable && src && (
          <button
            type='button'
            className='absolute -top-2 -right-2 h-5 w-5 rounded-full border border-line bg-surface text-xs leading-none'
            aria-label={t(`${k}.remove`)}
            title={t(`${k}.remove`)}
            onClick={() => void remove()}
          >
            ×
          </button>
        )}
      </div>
      {status && (
        <small
          role='status'
          className='max-w-[10rem] text-[10px] text-ink-muted'
        >
          {status}
        </small>
      )}
    </div>
  );
}
