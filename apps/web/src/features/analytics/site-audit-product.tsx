import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import {
  type BlockStatus,
  type ProductPageAudit,
  type ProductPageSection,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Card, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { StatusPill } from '../starting-point/status-pill';
import { SiteAuditContext, useSiteAudit } from './site-audit';
import {
  Decisions,
  k,
  type Save,
  SectionFrame,
  SiteCaption,
  Text,
} from './site-audit-parts';
import { isCtaKey, ProductCtaChoices } from './site-audit-parts-model';
import {
  Conditions,
  CopyFromCard,
  Gallery,
  MeaningPhoto,
  Reviews,
} from './site-audit-product-parts';
import { PageSemanticsSection } from './site-audit-semantics';
import {
  SiteCtaField,
  SiteFrame,
  SiteHint,
  SitePhoto,
} from './site-audit-site';
import { siteHeading } from './site-audit-site-model';
import { phoneMask } from './site-audit-view';

const pk = `${k}.product`;

/** «Карточка товара · Продукт/Услуга» of the selected product (docs/domain/01-gates-0-2.md «Карточка товара»). */
export function ProductCardBlock({
  projectId,
  productId,
  name,
}: {
  projectId: string;
  productId: string;
  name: string;
}) {
  const { t } = useTranslation();
  const { audit, save, error, setError } = useSiteAudit(projectId);
  if (audit.isError)
    return <Alert>{errorMessage(audit.error, t('errors.generic'))}</Alert>;
  if (!audit.data) return <Skeleton className='h-24 w-full rounded-xl' />;
  const data = audit.data;
  if (!data.product_card_products.includes(productId)) return null;
  const page = data.products.find((p) => p.product_id === productId);
  return (
    <Card className='p-0' id='product-card-block'>
      <RememberedDetails
        preference='site-audit-product:ProductCardBlock'
        open
        className='group'
      >
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='font-semibold'>{t(`${pk}.title`)}</span>
          <StatusPill
            status={
              page?.status ??
              (data.product_card_decision === 'implemented'
                ? 'ready'
                : 'not_started')
            }
          />
        </summary>
        <div className='flex flex-col gap-3 border-t border-line p-4 text-sm'>
          {error != null && (
            <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
          )}
          {page ? (
            <SiteAuditContext
              projectId={projectId}
              data={data}
              save={save}
              setError={setError}
            >
              <ProductCtaChoices value={page.cta_choices}>
                <ProductPage projectId={projectId} page={page} save={save} />
              </ProductCtaChoices>
            </SiteAuditContext>
          ) : (
            <>
              <div id='product-card-price'>
                <span id='product-card-description' />
                <span id='product-card-result' />
                <span id='product-card-conditions' />
                <p className='text-ink-muted'>{t(`${pk}.empty`, { name })}</p>
              </div>
              <button
                type='button'
                className='self-start rounded border border-line px-2 py-1 text-xs'
                onClick={() =>
                  void save(() =>
                    unwrap(
                      api.POST(
                        '/api/projects/{id}/site-audit/product-pages/{product}',
                        {
                          params: {
                            path: { id: projectId, product: productId },
                          },
                        },
                      ),
                    ),
                  )
                }
              >
                {t(`${pk}.add`)}
              </button>
            </>
          )}
          <Decisions
            title={t(`${pk}.title`)}
            decision={data.product_card_decision ?? null}
            onChange={(decision) =>
              void save(() =>
                unwrap(
                  api.PUT(
                    '/api/projects/{id}/site-audit/product-cards/{kind}/decision',
                    {
                      params: { path: { id: projectId, kind: 'product-card' } },
                      body: { decision },
                    },
                  ),
                ),
              )
            }
          />
        </div>
      </RememberedDetails>
    </Card>
  );
}

function ProductPage({
  projectId,
  page,
  save,
}: {
  projectId: string;
  page: ProductPageAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const path = {
    params: { path: { id: projectId, product: page.product_id } },
  };
  const value = (key: string) => page.fields[key] ?? '';
  const shown = (key: string) => value(key).trim() || page.defaults[key] || '';
  const setField = (key: string, next: string) =>
    void save(() =>
      unwrap(
        api.PATCH(
          '/api/projects/{id}/site-audit/product-pages/{product}/fields',
          {
            ...path,
            body: { key, value: next },
          },
        ),
      ),
    );
  const field = (
    key: string,
    opts: {
      multiline?: boolean;
      rows?: number;
      placeholder?: string;
      base?: string;
      inputClassName?: string;
    } = {},
  ) => {
    const base = opts.base ?? `${pk}.fields`;
    return (
      <Text
        id={`product-card-field-${key}`}
        key={key}
        label={t(`${base}.${key}.label`)}
        hint={t(`${base}.${key}.hint`)}
        value={value(key)}
        placeholder={opts.placeholder ?? (page.defaults[key] || ' ')}
        multiline={opts.multiline}
        rows={opts.rows}
        inputClassName={opts.inputClassName}
        site
        pickCta={isCtaKey(key)}
        onSave={(v) => setField(key, v)}
      />
    );
  };
  const pages = '/api/projects/{id}/site-audit/product-pages/{product}';
  const photos = {
    add: (values: string[]) =>
      void save(() =>
        unwrap(api.POST(`${pages}/photos`, { ...path, body: { values } })),
      ),
    remove: (value: string) =>
      void save(() =>
        unwrap(
          api.POST(`${pages}/photos/remove`, { ...path, body: { value } }),
        ),
      ),
    main: (value: string) =>
      void save(() =>
        unwrap(api.PUT(`${pages}/photos/main`, { ...path, body: { value } })),
      ),
  };
  const conditions = {
    add: () => void save(() => unwrap(api.POST(`${pages}/conditions`, path))),
    change: (condition: string, key: 'title' | 'description', value: string) =>
      void save(() =>
        unwrap(
          api.PATCH(`${pages}/conditions/{condition}`, {
            params: { path: { ...path.params.path, condition } },
            body: { key, value },
          }),
        ),
      ),
    remove: (condition: string) =>
      void save(() =>
        unwrap(
          api.POST(`${pages}/conditions/{condition}/remove`, {
            params: { path: { ...path.params.path, condition } },
          }),
        ),
      ),
  };
  const copy = (block: 'delivery' | 'meaning', from: string) =>
    void save(() =>
      unwrap(api.POST(`${pages}/copy`, { ...path, body: { block, from } })),
    );
  const state = (s: ProductPageSection) =>
    page.sections.find((x) => x.section === s);
  const decide = (s: ProductPageSection, decision: SiteDecision | null) =>
    void save(() =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/site-audit/product-pages/{product}/sections/{section}/decision',
          {
            params: { path: { ...path.params.path, section: s } },
            body: { decision },
          },
        ),
      ),
    );
  const decisions = (s: ProductPageSection, title: string) => (
    <Decisions
      site
      title={title}
      decision={state(s)?.decision ?? null}
      onChange={(next) => decide(s, next)}
    />
  );
  const section = (
    s: ProductPageSection,
    n: number | null,
    title: string,
    body: ReactNode,
    tilda?: string,
  ) => {
    const st = state(s);
    const status: BlockStatus = st?.status ?? 'in_progress';
    const heading = n ? `${n}. ${title}` : title;
    return (
      <SectionFrame
        key={s}
        id={`product-card-section-${s}`}
        title={heading}
        tilda={tilda ?? (st?.tilda ? `Tilda: ${st.tilda}` : '')}
        status={status}
        label={status === 'not_required' ? t(`${k}.notCounted`) : undefined}
        block={`product:${s}`}
        site
        caps={n !== null}
      >
        {body}
        {decisions(s, title)}
      </SectionFrame>
    );
  };
  const sec = (
    s: Exclude<ProductPageSection, 'page_semantics' | 'page_heading' | 'seo'>,
  ) => t(`${pk}.sections.${s}`);
  const setting = (key: string) =>
    field(key, { base: `${k}.home.fields`, multiline: key !== 'page_title' });
  const semantics = state('page_semantics');

  return (
    <div className='flex flex-col gap-3.5'>
      {section(
        'hero',
        1,
        sec('hero'),
        <ProductPageHero
          page={page}
          photos={photos}
          value={value}
          setField={setField}
          field={field}
          shown={shown}
        />,
      )}
      {section(
        'gallery',
        2,
        sec('gallery'),
        <SiteFrame>
          <SiteHint>{t(`${pk}.photos.galleryCaption`)}</SiteHint>
          <Gallery
            page={page}
            onAdd={photos.add}
            onRemove={photos.remove}
            onMain={photos.main}
          />
        </SiteFrame>,
      )}
      {section(
        'delivery',
        3,
        sec('delivery'),
        <SiteFrame>
          <section
            id='product-card-conditions'
            className='flex min-w-0 flex-col gap-4'
          >
            <CopyFromCard
              sources={page.delivery_sources}
              block='delivery'
              filled={page.delivery_filled}
              onCopy={(from) => copy('delivery', from)}
            />
            <h2>
              {field('delivery_title', {
                placeholder: t(`${pk}.titleEmpty`),
                inputClassName: siteHeading.h2,
              })}
            </h2>
            {field('delivery_description', { multiline: true })}
            <Conditions
              page={page}
              onAdd={conditions.add}
              onChange={conditions.change}
              onRemove={conditions.remove}
            />
          </section>
        </SiteFrame>,
      )}
      <ProductMeaningAndReviews
        section={section}
        sec={sec}
        page={page}
        copy={copy}
        field={field}
        value={value}
        setField={setField}
      />
      {section(
        'final_cta',
        7,
        sec('final_cta'),
        <SiteFrame>
          <FinalCta page={page} shown={shown} field={field} />
        </SiteFrame>,
      )}
      {section(
        'related',
        8,
        sec('related'),
        <SiteFrame>
          <div className='flex min-w-0 flex-col'>
            <SiteHint>{t(`${pk}.related.caption`)}</SiteHint>
            <div className='grid gap-3 @md:grid-cols-3'>
              {[0, 1, 2].map((i) => (
                <SitePhoto
                  key={i}
                  title={t(`${pk}.related.image`)}
                  className='min-h-[130px]'
                />
              ))}
            </div>
          </div>
        </SiteFrame>,
      )}
      <PageSemanticsSection
        page={`product:${page.product_id}`}
        name={page.name}
        linkable
        status={semantics?.status ?? 'in_progress'}
      >
        {decisions('page_semantics', t(`${k}.semantics.title`))}
      </PageSemanticsSection>
      {section(
        'page_heading',
        null,
        t(`${k}.home.sections.page_heading`),
        <>
          {setting('page_title')}
          {setting('page_description')}
        </>,
        t(`${k}.home.tilda.page_heading`),
      )}
      {section(
        'seo',
        null,
        t(`${k}.home.sections.seo`),
        <>
          {setting('seo_title')}
          {setting('seo_description')}
          {setting('seo_keywords')}
        </>,
        t(`${pk}.seoTilda`),
      )}
    </div>
  );
}

function ProductMeaningAndReviews({
  section,
  sec,
  page,
  copy,
  field,
  value,
  setField,
}: {
  section: (
    s: ProductPageSection,
    n: number | null,
    title: string,
    body: ReactNode,
    tilda?: string,
  ) => import('react').JSX.Element;
  sec: (
    s: Exclude<ProductPageSection, 'page_semantics' | 'page_heading' | 'seo'>,
  ) => string;
  page: ProductPageAudit;
  copy: (block: 'delivery' | 'meaning', from: string) => undefined;
  field: (
    key: string,
    opts?: {
      multiline?: boolean;
      rows?: number;
      placeholder?: string;
      base?: string;
      inputClassName?: string;
    },
  ) => import('react').JSX.Element;
  value: (key: string) => string;
  setField: (key: string, next: string) => undefined;
}) {
  const { t } = useTranslation();
  return (
    <>
      {section(
        'meaning',
        4,
        sec('meaning'),
        <SiteFrame>
          <div className='flex min-w-0 flex-col gap-3'>
            <CopyFromCard
              sources={page.meaning_sources}
              block='meaning'
              filled={page.meaning_filled}
              onCopy={(from) => copy('meaning', from)}
            />
            {field('meaning_title', { placeholder: t(`${pk}.titleEmpty`) })}
            <div id='product-card-result'>
              {field('meaning_text', { multiline: true })}
            </div>
            <MeaningPhoto
              value={value('meaning_photo')}
              label={t(`${pk}.photos.meaning`)}
              empty={t(`${pk}.photos.meaningEmpty`)}
              removeLabel={t(`${pk}.photos.meaningRemove`)}
              onChange={(v) => setField('meaning_photo', v)}
            />
            {field('meaning_button')}
          </div>
        </SiteFrame>,
      )}
      {section(
        'creation',
        5,
        sec('creation'),
        <SiteFrame>{field('creation', { multiline: true })}</SiteFrame>,
      )}
      {section(
        'reviews',
        6,
        sec('reviews'),
        <>
          <SiteFrame>
            <div className='flex min-w-0 flex-col gap-3'>
              {field('reviews_title', { placeholder: t(`${pk}.titleEmpty`) })}
              <Reviews page={page} setField={setField} />
            </div>
          </SiteFrame>
          <HasCases
            value={value('reviews_has_cases')}
            onChange={(v) => setField('reviews_has_cases', v)}
          />
        </>,
      )}
    </>
  );
}

function ProductPageHero({
  page,
  photos,
  value,
  setField,
  field,
  shown,
}: {
  page: ProductPageAudit;
  photos: {
    add: (values: string[]) => void;
    remove: (value: string) => void;
    main: (value: string) => void;
  };
  value: (key: string) => string;
  setField: (key: string, value: string) => void;
  field: (
    key: string,
    opts?: {
      multiline?: boolean;
      rows?: number;
      placeholder?: string;
      base?: string;
      inputClassName?: string;
    },
  ) => import('react').JSX.Element;
  shown: (key: string) => string;
}) {
  const { t } = useTranslation();
  return (
    <SiteFrame>
      <div className='flex min-w-0 flex-col'>
        <SiteCaption
          label={t(`${pk}.path.title`)}
          hint={t(`${pk}.path.hint`)}
        />
        <nav
          aria-label={t(`${pk}.path.label`)}
          className='mt-[5px] flex min-h-[42px] flex-wrap items-center gap-1.5 rounded-lg border border-line bg-surface px-[11px] py-[9px] text-sm leading-[1.45] font-extrabold'
        >
          {withListKeys(page.path).map(({ item: crumb, key }, i) => {
            const label =
              crumb.name ??
              (i === 2
                ? t(`${pk}.path.noCategory`)
                : t(`${pk}.path.noProduct`));
            const last = i === page.path.length - 1;
            return (
              <span key={key} className='flex items-center gap-1.5'>
                {i > 0 && (
                  <span aria-hidden='true' className='text-ink-muted'>
                    →
                  </span>
                )}
                {crumb.href ? (
                  <a
                    href={crumb.href}
                    target='_blank'
                    rel='noopener noreferrer'
                    className='hover:underline'
                  >
                    {label}
                  </a>
                ) : (
                  <span aria-current={last ? 'page' : undefined}>{label}</span>
                )}
              </span>
            );
          })}
        </nav>
      </div>
      <div className='grid min-w-0 items-start gap-[clamp(20px,4vw,48px)] @3xl:grid-cols-[minmax(270px,0.92fr)_minmax(0,1.08fr)]'>
        <Gallery
          page={page}
          hero
          onAdd={photos.add}
          onRemove={photos.remove}
          onMain={photos.main}
        />
        <div className='flex min-w-0 flex-col gap-[15px]'>
          <Text
            id='product-card-field-h1'
            label={t(`${pk}.fields.h1.label`)}
            hint={t(`${pk}.fields.h1.hint`)}
            value={value('h1')}
            placeholder=' '
            inputClassName={siteHeading.h1}
            site
            onSave={(v) => setField('h1', v)}
          />
          <div id='product-card-price'>{field('price')}</div>
          <div className='flex flex-col gap-[7px]'>
            <SiteHint>{t(`${pk}.heroCta`)}</SiteHint>
            <div className='flex flex-wrap gap-[9px]'>
              {(['button_primary', 'button_secondary'] as const).map((key) => (
                <SiteCtaField
                  key={key}
                  label={t(
                    `${pk}.${key === 'button_primary' ? 'primaryButton' : 'secondaryButton'}`,
                  )}
                  value={shown(key)}
                  placeholder={page.defaults[key]}
                  variant={key === 'button_primary' ? 'primary' : 'secondary'}
                  onSave={(v) => setField(key, v)}
                />
              ))}
            </div>
          </div>
          <div
            id='product-card-description'
            className="relative pl-[18px] before:absolute before:top-[7px] before:left-[3px] before:content-['•']"
          >
            {field('short_description', { multiline: true, rows: 4 })}
          </div>
        </div>
      </div>
    </SiteFrame>
  );
}

/** «Есть отзывы/кейсы» under the reviews page (legacy `goat-product-compact-row-v515`): Да / Нет pills, «Не указано»
 * while unanswered. */
function HasCases({
  value,
  onChange,
}: {
  value: string;
  onChange: (value: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <div
      role='group'
      aria-label={t(`${pk}.hasCases`)}
      className='flex flex-wrap items-center gap-1.5 border-t border-line px-0.5 pt-3 text-[11px] font-extrabold text-ink-muted'
    >
      <strong className='mr-[3px] font-black'>{t(`${pk}.hasCases`)}</strong>
      {(['yes', 'no'] as const).map((v) => (
        <button
          key={v}
          type='button'
          aria-pressed={value === v}
          onClick={() => onChange(v)}
          className='min-h-7 rounded-full border border-ink-faint/60 bg-surface px-2.5 py-1 aria-pressed:border-ink-faint aria-pressed:bg-ink/[0.08] aria-pressed:text-ink'
        >
          {t(`${pk}.${v}`)}
        </button>
      ))}
      {value === '' && (
        <span className='text-ink-faint'>{t(`${pk}.unset`)}</span>
      )}
    </div>
  );
}

/** «7. Финальный CTA» (`goatProductCardFinalCtaFormV552`): the centred form as the visitor sees it (large heading,
 * muted lead, boxed fields, consent, dark submit), then «Редактировать тексты и CTA». */
function FinalCta({
  page,
  shown,
  field,
}: {
  page: ProductPageAudit;
  shown: (key: string) => string;
  field: (
    key: string,
    opts?: { multiline?: boolean; placeholder?: string },
  ) => ReactNode;
}) {
  const { t } = useTranslation();
  const [phone, setPhone] = useState('');
  const f = `${pk}.final`;
  const input =
    'min-h-[42px] w-full min-w-0 rounded-lg border border-line bg-surface px-[11px] py-[9px] text-sm leading-[1.45] font-extrabold text-ink placeholder:text-ink-muted';
  return (
    <section className='flex min-w-0 flex-col gap-5'>
      <div
        role='group'
        aria-label={t(`${k}.site.preview`)}
        className='mx-auto flex w-full max-w-[900px] flex-col items-center gap-[clamp(20px,3vw,36px)] py-[clamp(24px,4vw,56px)]'
      >
        <h2 className='max-w-full text-center text-[clamp(24px,2.2vw,32px)] leading-[1.2] font-bold tracking-[-0.025em] [overflow-wrap:anywhere]'>
          {shown('final_heading')}
        </h2>
        <p className='max-w-[760px] text-center text-[clamp(16px,1.5vw,20px)] leading-normal font-extrabold text-ink-muted'>
          {shown('final_cta_description')}
        </p>
        <div className='mt-3 flex w-full max-w-[680px] flex-col gap-6'>
          <label className='flex min-w-0 flex-col'>
            <span className='sr-only'>{t(`${f}.name`)}</span>
            <input
              type='text'
              autoComplete='off'
              className={input}
              placeholder={shown('final_cta_name')}
            />
          </label>
          <label className='flex min-w-0 flex-col gap-[5px]'>
            <span className='text-[11px] leading-snug font-semibold'>
              {shown('final_cta_phone')}
            </span>
            <input
              type='tel'
              inputMode='tel'
              autoComplete='off'
              maxLength={18}
              className={input}
              placeholder={t(`${f}.phonePlaceholder`)}
              value={phone}
              onChange={(e) => setPhone(phoneMask(e.target.value))}
            />
          </label>
          <label className='flex min-w-0 flex-col'>
            <span className='sr-only'>{t(`${f}.topic`)}</span>
            <textarea
              rows={1}
              className={`${input} min-h-[52px] resize-y`}
              placeholder={shown('final_cta_topic')}
            />
          </label>
          <div className='flex flex-col gap-1.5 text-[13px] leading-[1.45] font-extrabold'>
            <label className='flex cursor-pointer items-start gap-2.5'>
              <input
                type='checkbox'
                className='size-[18px] flex-none accent-ink'
              />
              <span>{shown('final_cta_consent')}</span>
            </label>
            {page.consent_url ? (
              <a
                href={page.consent_url}
                target='_blank'
                rel='noopener noreferrer'
                className='ml-7 self-start text-xs text-ink-muted hover:underline'
              >
                {shown('final_cta_consent_link')}
              </a>
            ) : (
              <span className='ml-7 text-xs text-ink-muted'>
                {t(`${f}.noConsentUrl`)}
              </span>
            )}
          </div>
          <button
            type='button'
            className='mt-2 min-h-12 min-w-[210px] cursor-default self-center rounded-lg border border-ink bg-ink px-6 py-3 text-[15px] font-bold text-surface'
          >
            {shown('final_cta_button')}
          </button>
        </div>
      </div>
      <RememberedDetails
        preference='site-audit-product:FinalCta'
        className='w-full border-t border-line'
      >
        <summary className='w-max max-w-full cursor-pointer list-none py-3 text-xs font-bold text-ink-muted [&::-webkit-details-marker]:hidden'>
          {t(`${f}.edit`)}
        </summary>
        <div className='grid gap-3 pt-2 pb-4 min-[651px]:grid-cols-2 [&>*:first-child]:col-span-full [&>*:last-child]:col-span-full [&>*:nth-child(2)]:col-span-full'>
          {field('final_heading', { placeholder: t(`${pk}.titleEmpty`) })}
          {field('final_cta_description', { multiline: true })}
          {field('final_cta_name')}
          {field('final_cta_phone')}
          {field('final_cta_topic')}
          {field('final_cta_consent')}
          {field('final_cta_consent_link')}
          {field('final_cta_button')}
          {field('final_cta_destination')}
        </div>
      </RememberedDetails>
    </section>
  );
}
