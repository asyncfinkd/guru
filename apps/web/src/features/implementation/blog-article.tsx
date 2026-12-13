import type {
  BlogArticle,
  BlogArticleField,
  BlogBlockKind,
  BlogEdit,
  BlogProduct,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { uploadSiteImage } from '../../lib/api';
import {
  BlogImage,
  BodyView,
  InlineField,
  kb,
  SettingInput,
  smallBtn,
} from './blog-parts';
import { BlogUpload, PreviewMode } from './blog-parts-model';

const ADD: BlogBlockKind[] = ['paragraph', 'h2', 'h3', 'image'];
const SETTINGS: BlogArticleField[] = [
  'seo_title',
  'seo_description',
  'public_url',
  'cover_url',
  'cover_alt',
  'cover_ratio',
  'cta_url',
  'updated_date',
  'author_social_url',
];

/**
 * One article as the GURU page model (legacy `guruBlogModelV1`, docs «Блог · Компания · Article editor»): the page
 * with inline fields, «Редактировать» / «Предпросмотр», «Компьютер» / «Мобильный», the settings, the TOC / FAQ
 * actions and «Связанные товары и услуги».
 */
export function BlogArticleEditor({
  projectId,
  article,
  products,
  onEdit,
}: {
  projectId: string;
  article: BlogArticle;
  products: BlogProduct[];
  onEdit: (edit: BlogEdit) => void;
}) {
  const { t } = useTranslation();
  const [preview, setPreview] = useState(false);
  const [mobile, setMobile] = useState(false);
  const get = (field: BlogArticleField) => article.fields[field] ?? '';
  const setField = (field: BlogArticleField) => (value: string) =>
    onEdit({ op: 'field', field, value });
  const field = (name: BlogArticleField, rows = 1, display?: string) => (
    <InlineField
      label={t(`${kb}.field.${name}`)}
      value={get(name)}
      display={display}
      rows={rows}
      onSave={setField(name)}
    />
  );
  const articleProducts = new Set(article.products);
  const day = article.publication_day
    ? new Date(`${article.publication_day}T12:00:00`).toLocaleDateString(
        'ru-RU',
        {
          day: 'numeric',
          month: 'long',
          year: 'numeric',
        },
      )
    : undefined;
  const minutes = get('reading_minutes');
  const toggle = (pressed: boolean, label: string, onClick: () => void) => (
    <button
      type='button'
      className={smallBtn}
      aria-pressed={pressed}
      onClick={onClick}
    >
      {label}
    </button>
  );
  const editOnly = (node: ReactNode) => (preview ? null : node);

  return (
    <PreviewMode value={preview}>
      <BlogUpload
        value={(file) =>
          uploadSiteImage(
            projectId,
            file,
            t('analytics.siteAudit.image.invalid'),
          )
        }
      >
        <article
          className='flex flex-col gap-3 rounded-lg border border-line p-4'
          data-blog-article={article.id}
        >
          <div className='flex flex-wrap items-center justify-between gap-2'>
            <strong>{get('title') || t(`${kb}.newArticle`)}</strong>
            <div className='flex flex-wrap gap-1'>
              {toggle(!preview, t(`${kb}.mode.edit`), () => setPreview(false))}
              {toggle(preview, t(`${kb}.mode.preview`), () => setPreview(true))}
              {toggle(!mobile, t(`${kb}.device.desktop`), () =>
                setMobile(false),
              )}
              {toggle(mobile, t(`${kb}.device.mobile`), () => setMobile(true))}
            </div>
          </div>
          <p className='text-xs text-ink-muted'>{t(`${kb}.note`)}</p>
          <div className={`mx-auto w-full ${mobile ? 'max-w-[390px]' : ''}`}>
            <div className='flex flex-col gap-5 rounded-lg border border-line bg-surface p-5'>
              <nav
                aria-label={t(`${kb}.crumbs`)}
                className='text-xs text-ink-muted'
              >
                {field('breadcrumbs')}
              </nav>
              <header className='flex flex-col gap-2'>
                <h1 className='text-2xl font-semibold'>{field('title', 2)}</h1>
                <p className='text-ink-muted'>{field('summary', 2)}</p>
                <div className='flex flex-wrap gap-3 text-xs text-ink-muted'>
                  <span>{field('author_name')}</span>
                  <time>{field('publication_date', 1, day)}</time>
                  <span>
                    {field(
                      'reading_minutes',
                      1,
                      minutes && t(`${kb}.minutes`, { n: minutes }),
                    )}
                  </span>
                </div>
              </header>
              <BlogImage
                cover
                ratio={article.ratio}
                src={get('cover_url')}
                alt={get('cover_alt')}
                caption={get('cover_caption')}
                onSrc={setField('cover_url')}
                onCaption={setField('cover_caption')}
              />
              <div>{field('introduction', 3)}</div>
              <nav aria-label={t(`${kb}.tocNav`)}>
                <ol className='flex list-decimal flex-col gap-1 pl-5'>
                  {article.toc.map((entry, index) => (
                    <li key={index}>
                      <InlineField
                        label={t(`${kb}.toc`)}
                        value={entry}
                        onSave={(value) => onEdit({ op: 'toc', index, value })}
                      />
                      {editOnly(
                        <button
                          type='button'
                          className={`${smallBtn} mt-1`}
                          disabled={article.toc.length <= 1}
                          onClick={() => onEdit({ op: 'remove_toc', index })}
                        >
                          {t(`${kb}.removeToc`)}
                        </button>,
                      )}
                    </li>
                  ))}
                </ol>
              </nav>
              <div className='flex flex-col gap-3'>
                <BodyView nodes={article.body} />
                {article.blocks.map((block, i) => (
                  <section key={block.id} className='flex flex-col gap-2'>
                    {editOnly(
                      <div className='flex gap-1'>
                        <button
                          type='button'
                          className={smallBtn}
                          disabled={i === 0}
                          aria-label={t(`${kb}.block.up`)}
                          onClick={() =>
                            onEdit({
                              op: 'move_block',
                              block: block.id,
                              direction: 'up',
                            })
                          }
                        >
                          ↑
                        </button>
                        <button
                          type='button'
                          className={smallBtn}
                          disabled={i === article.blocks.length - 1}
                          aria-label={t(`${kb}.block.down`)}
                          onClick={() =>
                            onEdit({
                              op: 'move_block',
                              block: block.id,
                              direction: 'down',
                            })
                          }
                        >
                          ↓
                        </button>
                        <button
                          type='button'
                          className={smallBtn}
                          onClick={() =>
                            onEdit({ op: 'remove_block', block: block.id })
                          }
                        >
                          {t(`${kb}.block.remove`)}
                        </button>
                      </div>,
                    )}
                    {block.kind === 'image' ? (
                      <BlogImage
                        cover={false}
                        src={block.src}
                        alt={block.alt}
                        caption={block.caption}
                        onSrc={(value) =>
                          onEdit({
                            op: 'block',
                            block: block.id,
                            field: 'src',
                            value,
                          })
                        }
                        onCaption={(value) =>
                          onEdit({
                            op: 'block',
                            block: block.id,
                            field: 'caption',
                            value,
                          })
                        }
                      />
                    ) : (
                      <div
                        className={
                          block.kind === 'h2'
                            ? 'text-xl font-semibold'
                            : block.kind === 'h3'
                              ? 'text-lg font-semibold'
                              : ''
                        }
                      >
                        <InlineField
                          label={t(
                            `${kb}.block.${block.kind === 'paragraph' ? 'paragraph' : 'heading'}`,
                          )}
                          value={block.text}
                          onSave={(value) =>
                            onEdit({
                              op: 'block',
                              block: block.id,
                              field: 'text',
                              value,
                            })
                          }
                        />
                      </div>
                    )}
                  </section>
                ))}
                {editOnly(
                  <div className='flex flex-wrap gap-1'>
                    {ADD.map((kind) => (
                      <button
                        key={kind}
                        type='button'
                        className={smallBtn}
                        onClick={() => onEdit({ op: 'add_block', kind })}
                      >
                        {t(`${kb}.addBlock.${kind}`)}
                      </button>
                    ))}
                  </div>,
                )}
              </div>
              <section className='flex flex-col gap-2'>
                {article.faq.map((item, index) => (
                  <details
                    key={index}
                    className='rounded-lg border border-line px-3 py-2'
                  >
                    <summary className='cursor-pointer font-medium'>
                      <InlineField
                        label={t(`${kb}.faq.question`)}
                        value={item.question}
                        onSave={(value) =>
                          onEdit({ op: 'faq', index, part: 'question', value })
                        }
                      />
                    </summary>
                    <div className='pt-2'>
                      <InlineField
                        label={t(`${kb}.faq.answer`)}
                        value={item.answer}
                        rows={2}
                        onSave={(value) =>
                          onEdit({ op: 'faq', index, part: 'answer', value })
                        }
                      />
                    </div>
                    {editOnly(
                      <button
                        type='button'
                        className={`${smallBtn} mt-2`}
                        disabled={article.faq.length <= 1}
                        onClick={() => onEdit({ op: 'remove_faq', index })}
                      >
                        {t(`${kb}.faq.remove`)}
                      </button>,
                    )}
                  </details>
                ))}
              </section>
              <aside className='flex flex-col gap-1 rounded-lg bg-canvas p-3'>
                {field('author_name')}
                {field('author_role')}
                {field('author_credentials')}
                {article.social_href && (
                  <a
                    href={article.social_href}
                    target='_blank'
                    rel='noopener noreferrer'
                    className='text-xs underline'
                  >
                    {t(`${kb}.social`)}
                  </a>
                )}
              </aside>
              <section className='flex flex-col gap-2 rounded-lg border border-line p-3'>
                {field('cta_text')}
                {article.cta_href && (
                  <a
                    href={article.cta_href}
                    target='_blank'
                    rel='noopener noreferrer'
                    className='text-xs underline'
                  >
                    {t(`${kb}.ctaGo`)}
                  </a>
                )}
              </section>
            </div>
          </div>
          <Settings article={article} onEdit={onEdit} />
          <div className='flex flex-wrap gap-1'>
            <button
              type='button'
              className={smallBtn}
              onClick={() => onEdit({ op: 'add_toc' })}
            >
              {t(`${kb}.addToc`)}
            </button>
            <button
              type='button'
              className={smallBtn}
              onClick={() => onEdit({ op: 'add_faq' })}
            >
              {t(`${kb}.addFaq`)}
            </button>
          </div>
          <section className='flex flex-col gap-2'>
            <strong>{t(`${kb}.links`)}</strong>
            {products.length === 0 ? (
              <p className='text-ink-muted'>{t(`${kb}.noProducts`)}</p>
            ) : (
              <div className='flex flex-wrap gap-3'>
                {products.map((p) => (
                  <label key={p.id} className='flex items-center gap-1.5'>
                    <input
                      type='checkbox'
                      checked={articleProducts.has(p.id)}
                      onChange={(e) =>
                        onEdit({
                          op: 'product',
                          product: p.id,
                          linked: e.target.checked,
                        })
                      }
                    />
                    <span>{p.name}</span>
                  </label>
                ))}
              </div>
            )}
          </section>
        </article>
      </BlogUpload>
    </PreviewMode>
  );
}

/** «SEO, изображения и настройки» (legacy `guruBlogMetadataV1`). */
function Settings({
  article,
  onEdit,
}: {
  article: BlogArticle;
  onEdit: (edit: BlogEdit) => void;
}) {
  const { t } = useTranslation();
  const photos = article.blocks
    .map((b, i) => [b, i + 1] as const)
    .filter(([b]) => b.kind === 'image');
  return (
    <details className='rounded-lg border border-line'>
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {t(`${kb}.meta.summary`)}
      </summary>
      <div className='grid gap-3 border-t border-line p-3 sm:grid-cols-2'>
        {SETTINGS.map((f) => (
          <SettingInput
            key={f}
            label={t(`${kb}.meta.${f}`)}
            value={article.fields[f] ?? ''}
            onSave={(value) => onEdit({ op: 'field', field: f, value })}
          />
        ))}
        {photos.map(([b, n]) => (
          <fieldset
            key={b.id}
            className='flex flex-col gap-2 rounded-lg border border-line p-2'
          >
            <legend className='px-1 text-xs'>
              {t(`${kb}.meta.photo`, { n })}
            </legend>
            <SettingInput
              label={t(`${kb}.meta.url`)}
              value={b.src}
              onSave={(value) =>
                onEdit({ op: 'block', block: b.id, field: 'src', value })
              }
            />
            <SettingInput
              label={t(`${kb}.meta.alt`)}
              value={b.alt}
              onSave={(value) =>
                onEdit({ op: 'block', block: b.id, field: 'alt', value })
              }
            />
          </fieldset>
        ))}
        <label className='flex flex-col gap-1 text-xs text-ink-muted sm:col-span-2'>
          <span>{t(`${kb}.meta.body`)}</span>
          <textarea
            key={article.fields.body ?? ''}
            rows={6}
            defaultValue={article.fields.body ?? ''}
            className='rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink'
            onBlur={(e) => {
              if (e.target.value !== (article.fields.body ?? ''))
                onEdit({ op: 'field', field: 'body', value: e.target.value });
            }}
          />
        </label>
      </div>
    </details>
  );
}
