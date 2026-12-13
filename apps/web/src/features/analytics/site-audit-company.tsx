import { type HomeCategory, unwrap } from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { Image, k, type Save } from './site-audit-parts';
import { SiteCtaField, SiteInput } from './site-audit-site';
import { siteLook } from './site-audit-site-model';
import { charCount } from './site-audit-view';

/** Pieces of the company page cards of «Структура сайта — аудит» drawn as the site the visitor sees (legacy
 * `guru-hub-preview-page-v504`, `guru-site-editor-canvas-v543`). Presentation only. */

/** A small white action on the page (legacy `small-btn`). */
export const pageButton =
  'inline-flex min-h-8 items-center justify-center gap-1 self-start rounded-lg border border-line bg-surface px-3 py-1 text-xs font-bold text-ink hover:bg-canvas disabled:cursor-default disabled:opacity-40';

/** A grid of page cards (categories, facts, cases, reviews…): one column on a narrow page, `cols` on a wide one. */
export function SiteGrid({
  cols = 3,
  children,
}: {
  cols?: 2 | 3;
  children: ReactNode;
}) {
  return (
    <div
      className={`grid min-w-0 gap-4 ${cols === 3 ? '@lg:grid-cols-2 @2xl:grid-cols-3' : '@lg:grid-cols-2'}`}
    >
      {children}
    </div>
  );
}

/** A category card of «Навигация по сегментам» / «Витрина категорий» (legacy `guru-hub-preview-category-v504`): the
 * photo area, the name with ↑ / ↓ (only on «Главная»), the registry description with its meter, the shared CTA. */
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
  const [count, setCount] = useState(() => charCount(c.description));
  const path = { params: { path: { id: projectId, category_id: c.id } } };
  const move = (direction: 'up' | 'down') =>
    void save(() =>
      unwrap(
        api.POST(
          '/api/projects/{id}/site-audit/categories/{category_id}/move',
          { ...path, body: { direction } },
        ),
      ),
    );
  const hub = {
    params: { path: { id: projectId, card: 'catalog-hub' as const } },
  };
  const arrow =
    'rounded-md px-1.5 text-sm text-ink-muted hover:bg-canvas hover:text-ink disabled:opacity-30';
  return (
    <article className='flex min-w-0 flex-col overflow-hidden rounded-[14px] border border-line bg-surface'>
      <Image
        site
        className='[&>label]:aspect-[4/3] [&>label]:rounded-none'
        value={c.image}
        summary={imageSummary}
        label={imageLabel}
        onSave={onImage}
      />
      <div className='flex min-w-0 flex-col gap-3 p-3.5'>
        <div className='flex items-start justify-between gap-2'>
          <h3
            className='text-lg leading-snug font-bold'
            title={t(`${k}.home.categoryName`)}
          >
            {c.name}
          </h3>
          {order && (
            <span className='flex gap-0.5'>
              <button
                type='button'
                className={arrow}
                title={t(`${k}.home.up`)}
                aria-label={t(`${k}.home.moveUp`, { name: c.name })}
                disabled={order.first}
                onClick={() => move('up')}
              >
                ↑
              </button>
              <button
                type='button'
                className={arrow}
                title={t(`${k}.home.down`)}
                aria-label={t(`${k}.home.moveDown`, { name: c.name })}
                disabled={order.last}
                onClick={() => move('down')}
              >
                ↓
              </button>
            </span>
          )}
        </div>
        <div className='flex min-w-0 flex-col gap-1'>
          <span className='flex flex-wrap justify-between gap-x-2 text-[11px] leading-snug'>
            <span className='font-[650] text-ink'>
              {t(`${k}.home.categoryDescription`)}
            </span>
            <small aria-hidden='true' className='text-[11px] text-ink-muted'>
              {t(`${k}.home.meter`, { count })}
            </small>
          </span>
          <textarea
            key={c.description}
            rows={1}
            aria-label={t(`${k}.home.categoryDescription`)}
            className={`field-sizing-content ${siteLook.area}`}
            placeholder={t(`${k}.home.categoryPlaceholder`)}
            defaultValue={c.description}
            onChange={(e) => setCount(charCount(e.target.value))}
            onBlur={(e) => {
              const value = e.target.value;
              if (value !== c.description)
                void save(() =>
                  unwrap(
                    api.PUT(
                      '/api/projects/{id}/site-audit/categories/{category_id}/description',
                      {
                        ...path,
                        body: { value },
                      },
                    ),
                  ),
                );
            }}
          />
        </div>
        <span className='flex'>
          <SiteCtaField
            label={t(`${k}.cta`)}
            caption={t(`${k}.cta`)}
            title={ctaTitle}
            value={c.cta}
            placeholder={t(`${k}.home.ctaPlaceholder`)}
            onSave={(value) =>
              void save(() =>
                unwrap(
                  api.PATCH(
                    '/api/projects/{id}/site-audit/cards/{card}/fields',
                    {
                      ...hub,
                      body: { key: `cta:${c.id}`, value },
                    },
                  ),
                ),
              )
            }
          />
        </span>
      </div>
    </article>
  );
}

/** «3 фактоида» of «Главная»: each fact typed in its own card. */
export function FactCard({
  label,
  hint,
  value,
  placeholder,
  onSave,
}: {
  label: string;
  hint: string;
  value: string;
  placeholder: string;
  onSave: (value: string) => void;
}) {
  return (
    <div
      role='group'
      aria-label={label}
      className='flex min-w-0 flex-col gap-1 rounded-[14px] border border-line p-3'
    >
      <span className='flex flex-wrap items-baseline gap-x-[7px] text-[11px] leading-snug font-[650]'>
        {label}
        <small className='text-[11px] font-normal text-ink-muted'>{hint}</small>
      </span>
      <SiteInput
        label={label}
        value={value}
        placeholder={placeholder}
        className={siteLook.text}
        onSave={onSave}
      />
    </div>
  );
}

/** An empty state inside the page («Категории не добавлены», «Укажите, есть ли отзывы/кейсы»…). */
export const siteEmpty =
  'self-start rounded-md border border-line px-2 py-1 text-[11px] leading-snug font-semibold text-ink-muted';

/** The section's own settings under the page (legacy `guru-hub-inline-compact-v507`): «Есть отзывы/кейсы»,
 * «Обложка», «Способ вывода»… */
export function SiteSettings({ children }: { children: ReactNode }) {
  return (
    <div className='flex flex-wrap items-center gap-x-6 gap-y-3 border-t border-line pt-3'>
      {children}
    </div>
  );
}

/** One setting of `SiteSettings`: its label on the left, the choice on the right. */
export function SiteSetting({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: [string, string][];
  onChange: (value: string) => void;
}) {
  return (
    <label className='flex items-center gap-3 text-[11px] leading-snug font-bold'>
      <span className='max-w-28'>{label}</span>
      <select
        className='min-h-[42px] min-w-40 rounded-[10px] border border-line bg-surface px-2 text-sm font-semibold'
        value={value}
        onChange={(e) => onChange(e.target.value)}
      >
        {options.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </label>
  );
}

/** A small muted line over a page block («Помощь с выбором», «Отзывы и кейсы»). */
export const siteKicker =
  'text-[11px] leading-snug font-extrabold tracking-[0.04em] text-ink-muted uppercase';
