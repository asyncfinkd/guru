import type { RsyaAdView, RsyaGroupEdit, RsyaImage } from '@guru/api-client';
import { type ChangeEvent, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { apiUrl } from '../../lib/api';
import { imageSrc } from '../analytics/site-audit-view';
import { smallBtn } from './blog-parts';
import { measureLink, rk, uploadAdImage } from './rsya-query';

const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';

export const rsyaImageLimit = 5;

export type RsyaImageEdit =
  | Extract<RsyaGroupEdit, { op: 'image_add' | 'image_set' | 'preview' }>
  | (Extract<RsyaGroupEdit, { op: 'item_remove' }> & { list: 'images' });

/** «Изображения · n/5»: uploaded files (sent as they are) and direct links, each with its Direct checks. */
export function RsyaImages({
  projectId,
  ad,
  checks,
  send,
}: {
  projectId: string;
  ad: Pick<RsyaAdView['ad'], 'id' | 'images' | 'preview_image'>;
  checks: (RsyaAdView['images'][number] | undefined)[];
  send: (edit: RsyaImageEdit) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const k = `${rk}.ads`;
  const a = ad;
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState('');
  const [link, setLink] = useState('');
  const room = rsyaImageLimit - a.images.length;
  const run = (edit: RsyaImageEdit) => void send(edit).catch(() => undefined);
  const upload = async (files: File[], index?: number) => {
    setProblem('');
    setBusy(true);
    try {
      for (const file of files) {
        const image = {
          id: '',
          // Updating the group must finish before the next image is added.
          // react-doctor-disable-next-line react-doctor/async-await-in-loop
          ...(await uploadAdImage(projectId, file)),
        };
        // One at a time: every edit reads the stored group.
        await send(
          index == null
            ? { op: 'image_add', ad: a.id, image }
            : { op: 'image_set', ad: a.id, index, image },
        );
      }
    } catch (e) {
      const reason = e instanceof Error ? e.message : '';
      setProblem(
        t(reason === 'size' ? `${k}.uploadTooBig` : `${k}.uploadInvalid`),
      );
    } finally {
      setBusy(false);
    }
  };
  const onFiles = (e: ChangeEvent<HTMLInputElement>, index?: number) => {
    const files = Array.from(e.target.files ?? []).slice(
      0,
      index == null ? room : 1,
    );
    e.target.value = '';
    if (files.length) void upload(files, index);
  };
  const addLink = async () => {
    const url = link.trim();
    if (!url) return;
    const { width, height } = await measureLink(url);
    const name = decodeURIComponent(
      url.split(/[?#]/)[0]?.split('/').pop() ?? '',
    );
    run({
      op: 'image_add',
      ad: a.id,
      image: {
        id: '',
        url,
        name,
        mime: '',
        size: 0,
        width,
        height,
        link: true,
      },
    });
    setLink('');
  };
  const set = (index: number, image: RsyaImage) =>
    run({ op: 'image_set', ad: a.id, index, image });
  return (
    <div className='flex flex-col gap-2'>
      <span className='text-xs font-medium'>
        {t(`${k}.images`, {
          count: a.images.filter((i) => i.url.trim()).length,
        })}
      </span>
      {a.images.map((im, i) => {
        const check = checks[i];
        const src = imageSrc(im.url, apiUrl);
        return (
          <div
            key={im.id}
            className='flex flex-wrap gap-3 rounded-lg border border-line px-2 py-2 text-xs'
          >
            {src && (
              <img
                src={src}
                alt={im.name}
                className='h-20 w-28 rounded object-cover'
              />
            )}
            <div className='flex min-w-48 flex-1 flex-col gap-1'>
              <label className='flex flex-col gap-1'>
                <span className='text-ink-muted'>{t(`${k}.fileName`)}</span>
                <input
                  key={im.name}
                  className={input}
                  defaultValue={im.name}
                  onBlur={(e) =>
                    e.target.value !== im.name &&
                    set(i, { ...im, name: e.target.value })
                  }
                />
              </label>
              {im.link && (
                <label className='flex flex-col gap-1'>
                  <span className='text-ink-muted'>{t(`${k}.directLink`)}</span>
                  <input
                    key={im.url}
                    className={input}
                    defaultValue={im.url}
                    onBlur={async (e) => {
                      const url = e.target.value.trim();
                      if (url === im.url) return;
                      set(i, { ...im, url, ...(await measureLink(url)) });
                    }}
                  />
                </label>
              )}
              {check && <span>{t(`${k}.family.${check.family}`)}</span>}
              <span className='text-ink-muted'>
                {im.width && im.height
                  ? t(`${k}.size`, {
                      width: im.width,
                      height: im.height,
                      kb: Math.round((im.size ?? 0) / 1024),
                    })
                  : t(`${k}.sizeUnknown`)}
              </span>
              {check && check.issues.length > 0 ? (
                <ul className='list-disc pl-5 text-ink-muted'>
                  {check.issues.map((issue) => (
                    <li key={issue}>{t(`${rk}.image.${issue}`)}</li>
                  ))}
                </ul>
              ) : check ? (
                <span>{t(`${k}.imageOk`)}</span>
              ) : null}
              <div className='flex flex-wrap items-center gap-2'>
                <button
                  type='button'
                  className={smallBtn}
                  onClick={() =>
                    run({
                      op: 'item_remove',
                      ad: a.id,
                      list: 'images',
                      index: i,
                    })
                  }
                >
                  {t(`${k}.removeItem`)}
                </button>
                {!im.link && (
                  <label className={`${smallBtn} cursor-pointer`}>
                    {t(`${k}.replace`)}
                    <input
                      type='file'
                      accept='image/jpeg,image/png,image/gif'
                      className='sr-only'
                      onChange={(e) => onFiles(e, i)}
                    />
                  </label>
                )}
                {a.preview_image === im.id ? (
                  <span className='text-ink-muted'>{t(`${k}.preview`)}</span>
                ) : (
                  <button
                    type='button'
                    className={smallBtn}
                    onClick={() =>
                      run({ op: 'preview', ad: a.id, image: im.id })
                    }
                  >
                    {t(`${k}.makePreview`)}
                  </button>
                )}
              </div>
            </div>
          </div>
        );
      })}
      {room > 0 && (
        <div className='flex flex-wrap items-center gap-2'>
          <label className={`${smallBtn} cursor-pointer`}>
            {busy ? t(`${k}.uploading`) : t(`${k}.upload`)}
            <input
              type='file'
              multiple
              accept='image/jpeg,image/png,image/gif'
              className='sr-only'
              disabled={busy}
              onChange={(e) => onFiles(e)}
            />
          </label>
          <input
            className={`${input} max-w-xs`}
            value={link}
            placeholder={t(`${k}.linkPlaceholder`)}
            onChange={(e) => setLink(e.target.value)}
          />
          <button
            type='button'
            className={smallBtn}
            disabled={!link.trim()}
            onClick={() => void addLink()}
          >
            {t(`${k}.addLink`)}
          </button>
        </div>
      )}
      {problem && <span className='text-xs text-ink-muted'>{problem}</span>}
    </div>
  );
}
