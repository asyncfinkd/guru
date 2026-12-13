import {
  Disclosure as RememberedDetails,
  DisclosureScope,
  useRememberedDisclosure,
} from '../../components/disclosure';
import { useClipboard } from '../../lib/clipboard';
import {
  type BlockStatus,
  type CategoriesAudit,
  type CategoryPageAudit,
  type CategoryProduct,
  type CategorySection,
  type CtaChoice,
  type LinkSource,
  type PageNeeded,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api, apiUrl } from '../../lib/api';
import { jump } from '../starting-point/company-foundation-model';
import { LazyDetails } from '../starting-point/lazy-details';
import { StatusPill } from '../starting-point/status-pill';
import {
  AuditPill,
  CtaPicker,
  Decisions,
  Group,
  Image,
  k,
  LinkItem,
  LocField,
  PagePicker,
  PaginationPreview,
  type Save,
  SectionFrame,
  type SetField,
} from './site-audit-parts';
import { PageSemanticsSection } from './site-audit-semantics';
import {
  SiteCtaField,
  SiteFrame,
  type SiteLook,
  SiteLocField,
  SiteText,
} from './site-audit-site';
import { imageSrc } from './site-audit-view';
import {
  siteEmpty,
  SiteGrid,
  siteKicker,
  SiteSetting,
  SiteSettings,
} from './site-audit-company';

const ct = `${k}.categories`;
type PageSection = Exclude<CategorySection, 'page_heading' | 'seo'>;

/** «Категории · Компания» (docs/domain/01-gates-0-2.md «Категории · Компания»). */
export function CategoriesCard({
  projectId,
  status,
  decision,
  categories,
  sources,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  categories: CategoriesAudit;
  sources: LinkSource[];
  save: Save;
}) {
  const { t } = useTranslation();
  const title = t(`${k}.cards.categories`);
  const params = {
    params: { path: { id: projectId, card: 'categories' as const } },
  };
  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:categories`}
      className='rounded-lg border border-line'
      bodyClassName='flex flex-col gap-3 border-t border-line p-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
          <span className='font-medium'>{title}</span>
          <AuditPill status={status} />
        </summary>
      }
    >
      {categories.pages.map((page) => (
        <CategoryPage
          key={page.id}
          projectId={projectId}
          page={page}
          sources={sources}
          save={save}
        />
      ))}
      <button
        type='button'
        className='self-start rounded border border-line px-2 py-1 text-xs'
        onClick={() =>
          void save(() =>
            unwrap(
              api.POST('/api/projects/{id}/site-audit/category-pages', {
                params: { path: { id: projectId } },
              }),
            ),
          )
        }
      >
        {t(`${ct}.add`)}
      </button>
      <Decisions
        title={title}
        decision={decision}
        onChange={(next) =>
          void save(() =>
            unwrap(
              api.PUT('/api/projects/{id}/site-audit/cards/{card}/decision', {
                ...params,
                body: { decision: next },
              }),
            ),
          )
        }
      />
    </LazyDetails>
  );
}

function CategoryPage({
  projectId,
  page,
  sources,
  save,
}: {
  projectId: string;
  page: CategoryPageAudit;
  sources: LinkSource[];
  save: Save;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useRememberedDisclosure(
    `category-page:${page.id}`,
    false,
  );
  const { copy, status } = useClipboard(1500);
  const path = { params: { path: { id: projectId, page: page.id } } };
  const isCategory = page.category_id != null;
  const setField: SetField = (key, value) =>
    void save(() =>
      unwrap(
        api.PATCH(
          '/api/projects/{id}/site-audit/category-pages/{page}/fields',
          { ...path, body: { key, value } },
        ),
      ),
    );
  const statusOf = (s: CategorySection) =>
    page.sections.find((x) => x.section === s)?.status ?? 'not_started';
  const field = (
    name: string,
    look: SiteLook = 'area',
    extra: { cta?: boolean; className?: string } = {},
  ) => (
    <SiteLocField
      base={`${ct}.fields`}
      name={name}
      fields={page.fields}
      setField={setField}
      look={look}
      {...extra}
    />
  );
  const settings = (name: string) => (
    <LocField
      base={`${k}.home.fields`}
      name={name}
      fields={page.fields}
      setField={setField}
      multiline={name !== 'page_title'}
    />
  );
  const section = (s: PageSection, body: ReactNode, label?: string) => (
    <SectionFrame
      title={t(`${ct}.sections.${s}`)}
      tilda={t(`${ct}.tilda.${s}`)}
      status={statusOf(s)}
      label={label}
      block={`categories:${s}`}
    >
      {body}
    </SectionFrame>
  );
  const reviews = page.fields.trust_has_reviews ?? '';
  const name = page.name || t(`${ct}.namePlaceholder`);

  return (
    <DisclosureScope name={`category-page:${page.id}`}>
      <section className='rounded-lg border border-line'>
        <CategoryPageHeader
          isCategory={isCategory}
          page={page}
          copy={copy}
          status={status}
          save={save}
          path={path}
          open={open}
          name={name}
          setOpen={setOpen}
        />
        {open && (
          <div className='flex flex-col gap-4 border-t border-line p-3'>
            <div className='flex flex-col gap-1'>
              <span className='text-xs text-ink-muted'>{t(`${k}.url`)}</span>
              <span className='flex flex-wrap items-baseline gap-2'>
                {page.url ? (
                  <span className='break-all'>{page.url}</span>
                ) : (
                  <span className='text-ink-faint'>{t(`${k}.noUrl`)}</span>
                )}
                <button
                  type='button'
                  className='text-xs text-ink-muted hover:underline'
                  onClick={() => jump('marketing-system')}
                >
                  {t(`${k}.fromPlatform`)}
                </button>
              </span>
            </div>
            {page.page_needed === 'needed' && (
              <>
                <h3 className='font-semibold'>{t(`${ct}.head`)}</h3>
                <Group title={t(`${k}.home.first`)}>
                  {section(
                    'hero',
                    <SiteFrame>
                      {field('breadcrumbs_path', 'path')}
                      {field('h1', 'h1')}
                      {isCategory ? (
                        <SiteText
                          label={t(`${ct}.fields.intro.label`)}
                          hint={t(`${ct}.fields.intro.hint`)}
                          value={page.description}
                          placeholder={t(`${ct}.fields.intro.placeholder`)}
                          look='area'
                          className='@2xl:max-w-[66%]'
                          onSave={(value) =>
                            void save(() =>
                              unwrap(
                                api.PUT(
                                  '/api/projects/{id}/site-audit/categories/{category_id}/description',
                                  {
                                    params: {
                                      path: {
                                        id: projectId,
                                        category_id: page.category_id!,
                                      },
                                    },
                                    body: { value },
                                  },
                                ),
                              ),
                            )
                          }
                        />
                      ) : (
                        field('intro', 'area', {
                          className: '@2xl:max-w-[66%]',
                        })
                      )}
                    </SiteFrame>,
                  )}
                </Group>
                <Group title={t(`${k}.home.below`)}>
                  {section(
                    'products',
                    <SiteFrame>
                      <Products
                        projectId={projectId}
                        page={page}
                        setField={setField}
                        save={save}
                      />
                    </SiteFrame>,
                  )}
                  {section(
                    'lead_magnet',
                    <SiteFrame>
                      <small className={siteKicker}>
                        {t(`${ct}.leadKicker`)}
                      </small>
                      {field('lead_title', 'h2')}
                      {field('lead_body', 'area', {
                        className: '@2xl:max-w-[66%]',
                      })}
                      <div className='flex flex-wrap gap-3'>
                        {field('lead_button', 'text', { cta: true })}
                        <span className='flex'>
                          <SiteCtaField
                            label={t(`${ct}.fields.lead_call.label`)}
                            caption={t(`${k}.cta`)}
                            title={`${t(`${ct}.fields.lead_call.label`)} · ${t(`${ct}.fields.lead_call.hint`)}`}
                            value={page.lead_call}
                            placeholder={t(
                              `${ct}.fields.lead_call.placeholder`,
                            )}
                            variant='secondary'
                            onSave={(v) => setField('lead_call', v)}
                          />
                        </span>
                      </div>
                    </SiteFrame>,
                  )}
                  {section(
                    'trust',
                    <CategoryTrustSection
                      field={field}
                      page={page}
                      setField={setField}
                      reviews={reviews}
                    />,
                  )}
                  {section(
                    'links',
                    <Links
                      projectId={projectId}
                      page={page}
                      sources={sources}
                      setField={setField}
                      save={save}
                    />,
                    statusOf('links') === 'not_required'
                      ? t(`${k}.notNeededSection`)
                      : undefined,
                  )}
                  {section(
                    'final_cta',
                    <SiteFrame>
                      {field('final_title', 'h2')}
                      {field('final_cta', 'text', { cta: true })}
                      {field('final_target', 'area', {
                        className: '@2xl:max-w-[40%]',
                      })}
                    </SiteFrame>,
                  )}
                  <PageSemanticsSection
                    page={`categories:${page.id}`}
                    name={name}
                  />
                  <SectionFrame
                    title={t(`${k}.home.sections.page_heading`)}
                    tilda={t(`${k}.home.tilda.page_heading`)}
                    status={statusOf('page_heading')}
                  >
                    {settings('page_title')}
                    {settings('page_description')}
                  </SectionFrame>
                  <SectionFrame
                    title={t(`${k}.home.sections.seo`)}
                    tilda={t(`${k}.home.tilda.seo`)}
                    status={statusOf('seo')}
                  >
                    {settings('seo_title')}
                    {settings('seo_description')}
                    {settings('seo_keywords')}
                  </SectionFrame>
                </Group>
              </>
            )}
          </div>
        )}
      </section>
    </DisclosureScope>
  );
}

function CategoryPageHeader({
  isCategory,
  page,
  copy,
  status,
  save,
  path,
  open,
  name,
  setOpen,
}: {
  isCategory: boolean;
  page: CategoryPageAudit;
  copy: (text: string) => Promise<void>;
  status: string;
  save: Save;
  path: { params: { path: { id: string; page: string } } };
  open: boolean;
  name: string;
  setOpen: import('react').Dispatch<import('react').SetStateAction<boolean>>;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-center gap-2 px-3 py-2'>
      <div className='flex min-w-0 flex-1 items-center gap-2'>
        {isCategory ? (
          <>
            <input
              readOnly
              aria-label={t(`${ct}.nameLabel`)}
              className='min-w-0 flex-1 rounded-lg border border-line bg-canvas px-2 py-1 font-medium'
              value={page.name}
            />
            <small className='text-xs text-ink-faint'>
              {t(`${k}.fromPlatform`)}
            </small>
            <button
              type='button'
              className='rounded border border-line px-1.5 text-xs'
              onClick={() => void copy(page.name)}
            >
              {t(
                status === 'error'
                  ? 'errors.clipboard'
                  : `${ct}.${status === 'copied' ? 'copied' : 'copy'}`,
              )}
            </button>
          </>
        ) : (
          <input
            key={page.name}
            aria-label={t(`${ct}.namePlaceholder`)}
            className='min-w-0 flex-1 rounded-lg border border-line bg-surface px-2 py-1 font-medium'
            placeholder={t(`${ct}.namePlaceholder`)}
            defaultValue={page.name}
            onBlur={(e) => {
              const value = e.target.value;
              if (value.trim() !== page.name)
                void save(() =>
                  unwrap(
                    api.PUT(
                      '/api/projects/{id}/site-audit/category-pages/{page}/name',
                      {
                        ...path,
                        body: { name: value },
                      },
                    ),
                  ),
                );
            }}
          />
        )}
        <button
          type='button'
          className='px-1 text-ink-muted'
          aria-expanded={open}
          aria-label={t(`${ct}.toggle`, { name })}
          onClick={() => setOpen(!open)}
        >
          <span
            aria-hidden='true'
            className={`inline-block transition-transform ${open ? 'rotate-90' : ''}`}
          >
            ›
          </span>
        </button>
      </div>
      <StatusPill status={page.page_status} />
      <select
        aria-label={t(`${ct}.usageLabel`)}
        className='rounded-lg border border-line bg-surface px-2 py-1'
        value={page.page_needed}
        onChange={(e) =>
          void save(() =>
            unwrap(
              api.PUT(
                '/api/projects/{id}/site-audit/category-pages/{page}/page-needed',
                {
                  ...path,
                  body: { page_needed: e.target.value as PageNeeded },
                },
              ),
            ),
          )
        }
      >
        {(['needed', 'not_needed', 'undecided'] as const).map((v) => (
          <option key={v} value={v}>
            {t(`${k}.needed.${v}`)}
          </option>
        ))}
      </select>
      {!isCategory && (
        <button
          type='button'
          className='rounded border border-line px-1.5 text-ink-muted hover:text-ink'
          aria-label={t(`${ct}.remove`, { name })}
          onClick={() =>
            void save(() =>
              unwrap(
                api.POST(
                  '/api/projects/{id}/site-audit/category-pages/{page}/remove',
                  path,
                ),
              ),
            )
          }
        >
          ×
        </button>
      )}
    </div>
  );
}

function CategoryTrustSection({
  field,
  page,
  setField,
  reviews,
}: {
  field: (
    name: string,
    look?: SiteLook,
    extra?: { cta?: boolean; className?: string },
  ) => import('react').JSX.Element;
  page: CategoryPageAudit;
  setField: SetField;
  reviews: string;
}) {
  const { t } = useTranslation();
  return (
    <>
      <SiteFrame>
        <small className={siteKicker}>{t(`${ct}.trustKicker`)}</small>
        {field('trust_title', 'h2')}
        <SiteGrid>
          {[1, 2, 3].map((n) => (
            <article
              key={n}
              className='flex min-w-0 flex-col gap-3 rounded-[14px] border border-line p-3.5'
            >
              <Image
                site
                className='[&>label]:aspect-square [&>label]:min-h-0 [&>label]:max-w-28 [&>label]:rounded-full'
                value={page.fields[`review${n}_photo`] ?? ''}
                summary={t(`${ct}.review.photo`)}
                label={t(`${ct}.review.photoLabel`)}
                onSave={(v) => setField(`review${n}_photo`, v)}
              />
              {(['name', 'caption', 'text'] as const).map((part) => (
                <SiteText
                  key={part}
                  label={t(`${ct}.review.${part}.label`)}
                  hint={t(`${ct}.review.${part}.hint`)}
                  value={page.fields[`review${n}_${part}`] ?? ''}
                  placeholder={t(`${ct}.review.${part}.placeholder`)}
                  look={part === 'text' ? 'area' : 'text'}
                  onSave={(v) => setField(`review${n}_${part}`, v)}
                />
              ))}
            </article>
          ))}
        </SiteGrid>
        {reviews === 'no' && <p className={siteEmpty}>{t(`${ct}.trustOff`)}</p>}
      </SiteFrame>
      <SiteSettings>
        <SiteSetting
          label={t(`${k}.hub.hasReviews`)}
          value={reviews}
          options={(['', 'yes', 'no'] as const).map((v) => [
            v,
            t(`${k}.hub.reviews.${v}`),
          ])}
          onChange={(v) => setField('trust_has_reviews', v)}
        />
      </SiteSettings>
    </>
  );
}

const descriptionId = (page: string, product: string) =>
  `category-description-${page}-${product}`;

/** «Товары · список»: the category's positions in order, «Что мешает готовности», card settings. */
function Products({
  projectId,
  page,
  setField,
  save,
}: {
  projectId: string;
  page: CategoryPageAudit;
  setField: SetField;
  save: Save;
}) {
  const { t } = useTranslation();
  const p = `${ct}.products`;
  const focus = (product: string) => {
    const input = document.getElementById(descriptionId(page.id, product));
    const details = input?.closest('details');
    if (details) details.open = true;
    input?.focus();
  };
  const issues = page.category_id
    ? page.products.flatMap((x) => [
        ...(x.description.trim()
          ? []
          : [
              <li key={`${x.id}-d`}>
                {t(`${p}.noDescription`, { name: x.name })}{' '}
                <button
                  type='button'
                  className='underline'
                  onClick={() => focus(x.id)}
                >
                  {t(`${p}.fillDescription`)}
                </button>
              </li>,
            ]),
        ...(x.url_issue === 'none'
          ? []
          : [
              <li key={`${x.id}-u`}>
                {t(x.url_issue === 'missing' ? `${p}.noUrl` : `${p}.badUrl`, {
                  name: x.name,
                })}{' '}
                <button
                  type='button'
                  className='underline'
                  onClick={() => jump('marketing-system')}
                >
                  {t(x.url_issue === 'missing' ? `${p}.setUrl` : `${p}.fixUrl`)}
                </button>
              </li>,
            ]),
      ])
    : [];
  if (page.products.length === 0)
    return <p className={siteEmpty}>{t(`${p}.empty`)}</p>;
  return (
    <div className='flex flex-col gap-3'>
      {issues.length > 0 && (
        <aside
          aria-live='polite'
          className='rounded-lg border border-line bg-canvas p-2 text-xs'
        >
          <strong>{t(`${p}.readiness`)}</strong>
          <ul className='mt-1 list-disc pl-4'>{issues}</ul>
        </aside>
      )}
      <SiteGrid>
        {page.products.map((x, i) => (
          <ProductCard
            key={x.id}
            projectId={projectId}
            page={page}
            product={x}
            first={i === 0}
            last={i === page.products.length - 1}
            setField={setField}
            save={save}
          />
        ))}
      </SiteGrid>
    </div>
  );
}

function ProductCard({
  projectId,
  page,
  product: x,
  first,
  last,
  setField,
  save,
}: {
  projectId: string;
  page: CategoryPageAudit;
  product: CategoryProduct;
  first: boolean;
  last: boolean;
  setField: SetField;
  save: Save;
}) {
  const { t } = useTranslation();
  const p = `${ct}.products`;
  const [broken, setBroken] = useState(false);
  const move = (direction: 'up' | 'down') =>
    void save(() =>
      unwrap(
        api.POST(
          '/api/projects/{id}/site-audit/categories/{category_id}/products/{product_id}/move',
          {
            params: {
              path: {
                id: projectId,
                category_id: page.category_id!,
                product_id: x.id,
              },
            },
            body: { direction },
          },
        ),
      ),
    );
  const key = (part: string) => `product:${x.id}:${part}`;
  const input = (
    part: string,
    label: string,
    value: string,
    placeholder: string,
  ) => (
    <label className='flex flex-col gap-1'>
      <span className='text-xs text-ink-muted'>{label}</span>
      <input
        key={value}
        id={part === 'description' ? descriptionId(page.id, x.id) : undefined}
        className='w-full rounded-lg border border-line bg-surface px-2 py-1.5'
        defaultValue={value}
        placeholder={placeholder}
        onBlur={(e) => {
          if (e.target.value !== value) setField(key(part), e.target.value);
        }}
      />
    </label>
  );
  return (
    <article className='flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line bg-surface p-3.5'>
      <div className='grid aspect-[4/3] place-content-center overflow-hidden rounded-[10px] bg-ink/[0.07] text-center text-xs font-bold text-ink-muted'>
        {x.image && !broken ? (
          <img
            src={imageSrc(x.image, apiUrl)}
            alt={x.name}
            className='h-full w-full object-cover'
            onError={() => setBroken(true)}
          />
        ) : (
          t(`${p}.photoLater`)
        )}
      </div>
      <div className='flex items-start justify-between gap-2'>
        <h3 className='text-base leading-snug font-bold'>
          {x.name}{' '}
          <button
            type='button'
            className='text-ink-muted'
            aria-label={t(`${p}.source`, { name: x.name })}
            title={t(`${p}.source`, { name: x.name })}
            onClick={() => jump('marketing-system')}
          >
            ↗
          </button>
        </h3>
        <div className='flex gap-1'>
          <button
            type='button'
            className='rounded border border-line px-1.5 text-xs disabled:opacity-40'
            title={t(`${p}.up`)}
            aria-label={t(`${p}.moveUp`, { name: x.name })}
            disabled={first}
            onClick={() => move('up')}
          >
            ↑
          </button>
          <button
            type='button'
            className='rounded border border-line px-1.5 text-xs disabled:opacity-40'
            title={t(`${p}.down`)}
            aria-label={t(`${p}.moveDown`, { name: x.name })}
            disabled={last}
            onClick={() => move('down')}
          >
            ↓
          </button>
        </div>
      </div>
      <p
        className={
          x.description ? 'text-sm' : 'text-sm font-semibold text-ink-muted'
        }
      >
        {x.description || t(`${p}.descriptionMissing`)}
      </p>
      {x.price && <strong className='text-base'>{x.price}</strong>}
      <div className='flex flex-wrap gap-2 text-[13px] font-semibold'>
        <span className='rounded-[7px] border border-brand bg-brand px-3 py-1.5 text-on-brand'>
          {x.order}
        </span>
        <span className='rounded-[7px] border border-brand px-3 py-1.5 text-brand'>
          {x.details}
        </span>
      </div>
      <RememberedDetails preference='site-audit-categories:ProductCard'>
        <summary className='cursor-pointer text-xs text-ink-muted'>
          {t(`${p}.customize`)}
        </summary>
        <div className='flex flex-col gap-2 pt-2'>
          {input('image', t(`${p}.image`), x.image, 'https://...')}
          {input(
            'description',
            t(`${p}.description`),
            x.description_input,
            x.description || t(`${p}.descriptionPlaceholder`),
          )}
          {input('price', t(`${p}.price`), x.price, t(`${p}.pricePlaceholder`))}
          <CtaInput
            label={t(`${p}.order`)}
            value={x.order}
            choices={x.cta_choices}
            onSave={(v) => setField(key('order'), v)}
          />
          <CtaInput
            label={t(`${p}.details`)}
            value={x.details}
            choices={x.cta_choices}
            onSave={(v) => setField(key('details'), v)}
          />
        </div>
      </RememberedDetails>
    </article>
  );
}

/** «Пагинация + перелинковка» of a category page: related pages (added first, then other categories), ×, the picker. */
function Links({
  projectId,
  page,
  sources,
  setField,
  save,
}: {
  projectId: string;
  page: CategoryPageAudit;
  sources: LinkSource[];
  setField: SetField;
  save: Save;
}) {
  const { t } = useTranslation();
  const l = `${k}.hub.links`;
  const [picker, setPicker] = useState(false);
  const [pending, setPending] = useState<string | null>(null);
  if (!page.category_id)
    return <p className='text-ink-faint'>{t(`${ct}.links.noKey`)}</p>;
  const edit = (key: string, remove: boolean) =>
    void save(() =>
      unwrap(
        api.POST('/api/projects/{id}/site-audit/category-pages/{page}/links', {
          params: { path: { id: projectId, page: page.id } },
          body: { key, remove },
        }),
      ),
    );
  const choices = page.choices
    .map((key) => sources.find((s) => s.key === key))
    .filter((s): s is LinkSource => !!s);
  const progress = page.links.length
    ? t(`${ct}.links.related`, { count: page.links.length })
    : t(
        choices.some((s) => s.group === 'categories')
          ? `${ct}.links.excluded`
          : `${ct}.links.noOthers`,
      );
  const heading = (
    <LocField
      base={`${ct}.fields`}
      name='related_heading'
      fields={page.fields}
      setField={setField}
    />
  );
  const add = choices.length > 0 && (
    <button
      type='button'
      className='self-start rounded border border-line px-2 py-1 text-xs'
      aria-label={t(`${l}.addLabel`)}
      title={t(`${l}.add`)}
      onClick={() => {
        setPending(null);
        setPicker(!picker);
      }}
    >
      <span aria-hidden='true'>+</span> {t(`${l}.add`)}
    </button>
  );
  return (
    <div className='flex flex-col gap-3'>
      <span className='text-xs text-ink-muted'>{progress}</span>
      {page.links.length > 0 && (
        <span className='text-xs font-semibold uppercase tracking-wide text-ink-muted'>
          {t(`${l}.seeAlso`)}
        </span>
      )}
      {heading}
      {page.links.length > 0 && (
        <div className='grid gap-2 sm:grid-cols-2'>
          {page.links.map((link) => (
            <LinkItem
              key={link.key}
              link={link}
              onRemove={() => edit(link.key, true)}
            />
          ))}
        </div>
      )}
      {add}
      <PaginationPreview total={page.products.length} />
      {page.links.length > 0 && (
        <>
          <p className='text-xs text-ink-muted'>
            {t(`${l}.toHub`, {
              name: page.name,
              names: page.incoming.join(', ') || t(`${l}.nobodyYet`),
            })}
          </p>
          <p className='text-xs text-ink-faint'>{t(`${l}.note`)}</p>
        </>
      )}
      {picker && (
        <PagePicker
          choices={choices}
          pending={pending}
          onPending={setPending}
          onConfirm={() => {
            if (pending) edit(pending, false);
            setPicker(false);
            setPending(null);
          }}
        />
      )}
    </div>
  );
}

/** «Кнопка заказа» / «Кнопка подробностей» with «⌄» «Стратегическая основа · Продукт/Услуга». */
function CtaInput({
  label,
  value,
  choices,
  onSave,
}: {
  label: string;
  value: string;
  choices: CtaChoice[];
  onSave: (value: string) => void;
}) {
  const [open, setOpen] = useState(false);
  return (
    <label className='flex flex-col gap-1'>
      <span className='text-xs text-ink-muted'>{label}</span>
      <span className='relative flex items-start gap-1'>
        <input
          key={value}
          className='w-full rounded-lg border border-line bg-surface px-2 py-1.5'
          defaultValue={value}
          placeholder={value}
          aria-haspopup='dialog'
          onClick={() => setOpen(true)}
          onBlur={(e) => {
            if (e.target.value !== value) onSave(e.target.value);
          }}
        />
        <CtaPicker
          open={open}
          value={value}
          onOpen={setOpen}
          onPick={onSave}
          product={choices}
        />
      </span>
    </label>
  );
}
