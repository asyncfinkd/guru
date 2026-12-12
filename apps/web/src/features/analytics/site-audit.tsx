import {
  type AuditCard,
  type BlockStatus,
  type CaseField,
  type HomeAudit,
  type HomeSection,
  type SiteAudit,
  type SiteCase,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { queryOptions, useQuery, useQueryClient } from '@tanstack/react-query';
import { Fragment, type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage, uploadSiteImage } from '../../lib/api';
import { useSerial } from '../../lib/autosave';
import { LazyDetails } from '../starting-point/lazy-details';
import { BlogCard } from './site-audit-blog';
import { CookieCard } from './site-audit-cookie';
import { DeliveryCard } from './site-audit-delivery';
import { FooterCard } from './site-audit-footer';
import { HeaderCard } from './site-audit-header';
import { GenericPageCard } from './site-audit-generic';
import { LandingCard } from './site-audit-landing';
import { CategoriesCard } from './site-audit-categories';
import { HubCard } from './site-audit-hub';
import { PageSemanticsCtx, PageSemanticsSection } from './site-audit-semantics';
import {
  CategoryCard,
  FactCard,
  pageButton,
  siteEmpty,
  SiteGrid,
} from './site-audit-company';
import {
  AuditPill,
  CtaChoices,
  ImageUpload,
  Decisions,
  Group,
  Image,
  k,
  LocField,
  PageTop,
  type Save,
  SectionFrame,
  type SetField,
  TildaBlocks,
} from './site-audit-parts';
import {
  siteCard,
  SiteFrame,
  type SiteLook,
  SiteLocField,
  SiteText,
} from './site-audit-site';
import { facts, firstOpen, joinFacts } from './site-audit-view';

export const siteAuditQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'site-audit'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/site-audit', {
          params: { path: { id: projectId } },
        }),
      ),
  });

const h = `${k}.home`;

export { AuditPill };

/** The block's query and its serialized writes: every write answers with the whole block; the Gate 0 catalog
 * refetches (category order and descriptions). */
export function useSiteAudit(projectId: string) {
  const queryClient = useQueryClient();
  const audit = useQuery(siteAuditQuery(projectId));
  const serial = useSerial();
  const [error, setError] = useState<unknown>(null);
  const save: Save = (task) =>
    serial(async () => {
      setError(null);
      try {
        const next = await task();
        queryClient.setQueryData(siteAuditQuery(projectId).queryKey, next);
        void queryClient.invalidateQueries({
          queryKey: ['project', projectId],
          predicate: (q) => q.queryKey[2] !== 'site-audit',
        });
        return next;
      } catch (e) {
        setError(e);
        return null;
      }
    }) as Promise<SiteAudit | null>;
  return { audit, save, error, setError };
}

/** Image upload, CTA choices, Tilda codes and «Семантика страницы» for the pages inside. */
export function SiteAuditContext({
  projectId,
  data,
  save,
  setError,
  children,
}: {
  projectId: string;
  data: SiteAudit;
  save: Save;
  setError: (e: unknown) => void;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const path = { params: { path: { id: projectId } } };
  return (
    <ImageUpload
      value={(file) =>
        uploadSiteImage(projectId, file, t(`${k}.image.invalid`))
      }
    >
      <CtaChoices value={data.cta_choices}>
        <TildaBlocks
          value={{
            blocks: data.tilda,
            save: (block, rows) =>
              save(() =>
                unwrap(
                  api.PUT('/api/projects/{id}/site-audit/tilda', {
                    ...path,
                    body: { block, rows },
                  }),
                ),
              ),
          }}
        >
          <PageSemanticsCtx
            value={{
              projectId,
              pages: data.semantics,
              pick: (page, key) =>
                save(() =>
                  unwrap(
                    api.POST('/api/projects/{id}/site-audit/semantics/pick', {
                      ...path,
                      body: { page, key },
                    }),
                  ),
                ),
              notRelevant: async (page, key, value) => {
                const product = page.slice(page.indexOf(':') + 1);
                setError(null);
                try {
                  await unwrap(
                    api.PUT(
                      '/api/projects/{id}/products/{product_id}/demand/not-relevant',
                      {
                        params: {
                          path: { id: projectId, product_id: product },
                        },
                        body: { key, not_relevant: value },
                      },
                    ),
                  );
                } catch (e) {
                  setError(e);
                }
                await queryClient.invalidateQueries({
                  queryKey: ['project', projectId],
                });
              },
              save: (page, keywords) =>
                save(() =>
                  unwrap(
                    api.PUT('/api/projects/{id}/site-audit/semantics', {
                      ...path,
                      body: { page, keywords },
                    }),
                  ),
                ),
              analyze: (page) =>
                save(() =>
                  unwrap(
                    api.POST(
                      '/api/projects/{id}/site-audit/semantics/analyze',
                      { ...path, body: { page } },
                    ),
                  ),
                ),
              preview: async (rows) => {
                setError(null);
                try {
                  return await unwrap(
                    api.POST(
                      '/api/projects/{id}/site-audit/semantics/import/preview',
                      { ...path, body: { rows } },
                    ),
                  );
                } catch (e) {
                  setError(e);
                  return null;
                }
              },
              apply: (page, mode, rows) =>
                save(() =>
                  unwrap(
                    api.POST('/api/projects/{id}/site-audit/semantics/import', {
                      ...path,
                      body: { page, mode, rows },
                    }),
                  ),
                ),
            }}
          >
            {children}
          </PageSemanticsCtx>
        </TildaBlocks>
      </CtaChoices>
    </ImageUpload>
  );
}

/** Gate 1 «Структура сайта — аудит · Компания» (docs/domain/01-gates-0-2.md). */
export function SiteAuditBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const { audit, save, error, setError } = useSiteAudit(projectId);

  if (audit.isError)
    return <Alert>{errorMessage(audit.error, t('errors.generic'))}</Alert>;
  if (!audit.data) return <Skeleton className='h-40 w-full' />;
  const data = audit.data;
  const home = data.cards.find((c) => c.card === 'home');
  const hub = data.cards.find((c) => c.card === 'catalog-hub');
  const categories = data.cards.find((c) => c.card === 'categories');
  const blog = data.cards.find((c) => c.card === 'blog');
  const landingCard = data.cards.find((c) => c.card === 'landing');

  return (
    <SiteAuditContext
      projectId={projectId}
      data={data}
      save={save}
      setError={setError}
    >
      <div className='flex flex-col gap-4 text-sm'>
        <p className='text-ink-muted'>{t(`${k}.intro`)}</p>
        <button
          type='button'
          className='self-start text-xs text-ink-muted hover:underline'
          onClick={() => window.scrollTo({ top: 0, behavior: 'smooth' })}
        >
          {t(`${k}.back`)}
        </button>
        {error != null && (
          <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
        )}
        {home && (
          <HomeCard
            projectId={projectId}
            status={home.status}
            decision={home.decision ?? null}
            home={data.home}
            save={save}
          />
        )}
        {hub && (
          <div id='site-audit-catalog-hub'>
            <HubCard
              projectId={projectId}
              status={hub.status}
              decision={hub.decision ?? null}
              hub={data.hub}
              save={save}
            />
          </div>
        )}
        {categories && (
          <div id='site-audit-categories'>
            <CategoriesCard
              projectId={projectId}
              status={categories.status}
              decision={categories.decision ?? null}
              categories={data.categories}
              sources={data.hub.sources}
              save={save}
            />
          </div>
        )}
        {blog && (
          <BlogCard
            projectId={projectId}
            status={blog.status}
            decision={blog.decision ?? null}
            blog={data.blog}
            save={save}
          />
        )}
        {data.pages.map((page) => {
          const card = data.cards.find((c) => c.card === page.card);
          const delivery = data.cards.find((c) => c.card === 'delivery');
          const cookie = data.cards.find((c) => c.card === 'cookie');
          const header = data.cards.find((c) => c.card === 'header');
          const footer = data.cards.find((c) => c.card === 'footer');
          return (
            <Fragment key={page.card}>
              {page.card === 'contacts' && delivery && (
                <div id='site-audit-delivery'>
                  <DeliveryCard
                    projectId={projectId}
                    status={delivery.status}
                    decision={delivery.decision ?? null}
                    delivery={data.delivery}
                    save={save}
                  />
                </div>
              )}
              <GenericPageCard
                projectId={projectId}
                status={card?.status ?? page.page_status}
                decision={card?.decision ?? null}
                page={page}
                save={save}
              />
              {page.card === 'data-consent' && cookie && (
                <div id='site-audit-cookie'>
                  <CookieCard
                    projectId={projectId}
                    status={cookie.status}
                    decision={cookie.decision ?? null}
                    cookie={data.cookie}
                    save={save}
                  />
                </div>
              )}
              {page.card === 'data-consent' && header && (
                <div id='site-audit-header'>
                  <HeaderCard
                    projectId={projectId}
                    status={header.status}
                    decision={header.decision ?? null}
                    header={data.header}
                    save={save}
                  />
                </div>
              )}
              {page.card === 'data-consent' && footer && (
                <div id='site-audit-footer'>
                  <FooterCard
                    projectId={projectId}
                    status={footer.status}
                    decision={footer.decision ?? null}
                    footer={data.footer}
                    save={save}
                  />
                </div>
              )}
            </Fragment>
          );
        })}
        {landingCard && (
          <LandingCard
            projectId={projectId}
            status={landingCard.status}
            decision={landingCard.decision ?? null}
            landing={data.landing}
            save={save}
          />
        )}
      </div>
    </SiteAuditContext>
  );
}

function HomeCard({
  projectId,
  status,
  decision,
  home,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  home: HomeAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const card: AuditCard = 'home';
  const params = { params: { path: { id: projectId, card } } };
  const setField = (key: string, value: string) =>
    void save(() =>
      unwrap(
        api.PATCH('/api/projects/{id}/site-audit/cards/{card}/fields', {
          ...params,
          body: { key, value },
        }),
      ),
    );
  const sectionStatus = (s: HomeSection) =>
    home.sections.find((x) => x.section === s)?.status ?? 'not_started';
  const page: HomeSection[] = [
    'hero',
    'segments',
    'about',
    'cases',
    'process',
    'benefits',
    'reviews',
    'final_cta',
  ];
  const open = firstOpen(page.map(sectionStatus));
  const title = t(`${k}.cards.home`);

  return (
    <LazyDetails
      id='site-audit-home'
      storageKey={`${projectId}:analytics:site-audit:home`}
      className='rounded-lg border border-line'
      bodyClassName='flex flex-col gap-4 border-t border-line p-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
          <span className='font-medium'>{title}</span>
          <AuditPill status={status} />
        </summary>
      }
    >
      <PageTop
        value={home.page_needed}
        url={home.url}
        onChange={(page_needed) =>
          void save(() =>
            unwrap(
              api.PUT(
                '/api/projects/{id}/site-audit/cards/{card}/page-needed',
                { ...params, body: { page_needed } },
              ),
            ),
          )
        }
      />

      {home.page_needed === 'needed' && (
        <div className='flex flex-col gap-4'>
          <div>
            <h3 className='font-semibold'>{t(`${h}.head`)}</h3>
            <p className='text-xs text-ink-muted'>{t(`${h}.lead`)}</p>
          </div>
          <Group title={t(`${h}.first`)}>
            <Section
              section='hero'
              status={sectionStatus('hero')}
              open={open === 0}
            >
              <Hero home={home} setField={setField} />
            </Section>
          </Group>
          <Group title={t(`${h}.below`)}>
            <Section
              section='segments'
              status={sectionStatus('segments')}
              open={open === 1}
            >
              <Segments
                projectId={projectId}
                home={home}
                setField={setField}
                save={save}
              />
            </Section>
            <Section
              section='about'
              status={sectionStatus('about')}
              open={open === 2}
            >
              <About home={home} setField={setField} />
            </Section>
            <Section
              section='cases'
              status={sectionStatus('cases')}
              open={open === 3}
            >
              <Cases
                projectId={projectId}
                home={home}
                setField={setField}
                save={save}
              />
            </Section>
            {(['process', 'benefits', 'reviews', 'final_cta'] as const).map(
              (s, i) => (
                <Section
                  key={s}
                  section={s}
                  status={sectionStatus(s)}
                  open={open === 4 + i}
                >
                  <Generic section={s} home={home} setField={setField} />
                </Section>
              ),
            )}
            <PageSemanticsSection page='home' name={title} />
            <Section
              section='page_heading'
              status={sectionStatus('page_heading')}
            >
              <Settings
                section='page_heading'
                home={home}
                setField={setField}
              />
            </Section>
            <Section section='seo' status={sectionStatus('seo')}>
              <Settings section='seo' home={home} setField={setField} />
            </Section>
          </Group>
        </div>
      )}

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

const TILDA: Partial<Record<HomeSection, true>> = {
  segments: true,
  reviews: true,
  final_cta: true,
  page_heading: true,
  seo: true,
};

function Section({
  section,
  status,
  open = false,
  children,
}: {
  section: HomeSection;
  status: BlockStatus;
  open?: boolean;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <SectionFrame
      title={t(`${h}.sections.${section}`)}
      tilda={
        TILDA[section] ? t(`${h}.tilda.${section}`) : t(`${k}.tildaUnknown`)
      }
      status={status}
      open={open}
      block={`home:${section}`}
    >
      {section === 'page_heading' || section === 'seo' ? (
        children
      ) : (
        <SiteFrame>{children}</SiteFrame>
      )}
    </SectionFrame>
  );
}

function Field(props: {
  name: string;
  home: HomeAudit;
  setField: SetField;
  multiline?: boolean;
  cta?: boolean;
  rows?: number;
}) {
  const { home, ...rest } = props;
  return <LocField base={`${h}.fields`} fields={home.fields} {...rest} />;
}

/** A text of «Главная» typed in place on the page (docs «Главная · Компания»). */
function At(props: {
  name: string;
  home: HomeAudit;
  setField: SetField;
  look?: SiteLook;
  cta?: boolean;
  variant?: 'primary' | 'secondary';
  className?: string;
}) {
  const { home, ...rest } = props;
  return <SiteLocField base={`${h}.fields`} fields={home.fields} {...rest} />;
}

function Hero({ home, setField }: { home: HomeAudit; setField: SetField }) {
  const { t } = useTranslation();
  const at = (name: string, look: SiteLook = 'area') => (
    <At name={name} home={home} setField={setField} look={look} />
  );
  return (
    <div className='grid min-w-0 items-start gap-6 @2xl:grid-cols-[minmax(0,5fr)_minmax(0,3fr)]'>
      <div className='flex min-w-0 flex-col gap-3'>
        {at('h1', 'h1')}
        {at('hero_usp')}
        <div className={siteCard}>{at('hero_proof', 'text')}</div>
        <div className={siteCard}>{at('hero_mini_blocks')}</div>
        <div className='grid gap-3 @xl:grid-cols-2 [&_span.inline-flex]:w-full'>
          <At name='primary_button' home={home} setField={setField} cta />
          <At
            name='secondary_button'
            home={home}
            setField={setField}
            cta
            variant='secondary'
          />
        </div>
      </div>
      <div className='flex min-w-0 flex-col gap-3'>
        <Image
          site
          className='[&>label]:min-h-56'
          value={home.fields.hero_image ?? ''}
          summary={t(`${k}.image.url`)}
          onSave={(v) => setField('hero_image', v)}
        />
        {at('hero_visual', 'text')}
      </div>
    </div>
  );
}

function Segments({
  projectId,
  home,
  setField,
  save,
}: {
  projectId: string;
  home: HomeAudit;
  setField: SetField;
  save: Save;
}) {
  const { t } = useTranslation();
  return (
    <>
      <At name='segment_title' home={home} setField={setField} look='h2' />
      <At
        name='segment_description'
        home={home}
        setField={setField}
        className='@2xl:max-w-[66%]'
      />
      {home.categories.length === 0 ? (
        <p className={siteEmpty}>{t(`${h}.noCategories`)}</p>
      ) : (
        <SiteGrid>
          {home.categories.map((c, i) => (
            <CategoryCard
              key={c.id}
              projectId={projectId}
              category={c}
              move={{ first: i === 0, last: i === home.categories.length - 1 }}
              imageSummary={t(`${k}.image.photo`)}
              ctaTitle={t(`${h}.ctaTitle`)}
              onImage={(v) => setField(`segment_image:${c.id}`, v)}
              save={save}
            />
          ))}
        </SiteGrid>
      )}
    </>
  );
}

function About({ home, setField }: { home: HomeAudit; setField: SetField }) {
  const { t } = useTranslation();
  const raw = home.fields.about_facts ?? '';
  const three = facts(raw);
  return (
    <>
      <At name='about_title' home={home} setField={setField} look='h2' />
      {three ? (
        <div className='rounded-[14px] border border-line p-3'>
          <SiteGrid cols={2}>
            {three.map((value, i) => (
              <FactCard
                key={i}
                label={t(`${h}.fact`, { n: i + 1 })}
                hint={t(`${h}.fields.about_facts.hint`)}
                value={value}
                placeholder={t(`${h}.factPlaceholder`, { n: i + 1 })}
                onSave={(v) =>
                  setField(
                    'about_facts',
                    joinFacts(three.map((x, j) => (j === i ? v : x))),
                  )
                }
              />
            ))}
          </SiteGrid>
        </div>
      ) : (
        <At name='about_facts' home={home} setField={setField} />
      )}
      <At
        name='about_text'
        home={home}
        setField={setField}
        className='@2xl:max-w-[66%]'
      />
    </>
  );
}

function Cases({
  projectId,
  home,
  setField,
  save,
}: {
  projectId: string;
  home: HomeAudit;
  setField: SetField;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = { params: { path: { id: projectId, card: 'home' as const } } };
  const one = (id: string) => ({
    params: { path: { id: projectId, card: 'home' as const, case_id: id } },
  });
  const update = (item: SiteCase, field: CaseField, value: string) =>
    void save(() =>
      unwrap(
        api.PATCH(
          '/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}',
          {
            ...one(item.id),
            body: { field, value },
          },
        ),
      ),
    );
  return (
    <>
      <At name='cases_title' home={home} setField={setField} look='h2' />
      {home.cases.length > 0 && (
        <SiteGrid cols={2}>
          {home.cases.map((item, i) => (
            <article
              key={item.id}
              className='flex min-w-0 flex-col gap-3 rounded-[14px] border border-line p-3.5'
            >
              <div className='flex items-center justify-between gap-2'>
                <strong className='text-[11px] font-extrabold tracking-[0.04em] text-ink-muted uppercase'>
                  {t(`${h}.case`, { n: i + 1 })}
                </strong>
                <button
                  type='button'
                  className={pageButton}
                  onClick={() =>
                    void save(() =>
                      unwrap(
                        api.POST(
                          '/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}/remove',
                          one(item.id),
                        ),
                      ),
                    )
                  }
                >
                  {t(`${h}.removeCase`)}
                </button>
              </div>
              {(['title', 'category', 'result'] as const).map((field) => (
                <SiteText
                  key={field}
                  label={t(`${h}.caseFields.${field}.label`)}
                  hint={t(`${h}.caseFields.${field}.hint`)}
                  value={item[field] ?? ''}
                  placeholder={t(`${h}.caseFields.${field}.placeholder`)}
                  look={
                    field === 'result'
                      ? 'area'
                      : field === 'title'
                        ? 'text'
                        : 'path'
                  }
                  onSave={(v) => update(item, field, v)}
                />
              ))}
            </article>
          ))}
        </SiteGrid>
      )}
      <div className='flex flex-wrap items-center gap-3'>
        <button
          type='button'
          className={pageButton}
          onClick={() =>
            void save(() =>
              unwrap(
                api.POST(
                  '/api/projects/{id}/site-audit/cards/{card}/cases',
                  params,
                ),
              ),
            )
          }
        >
          {t(`${h}.addCase`)}
        </button>
        <At name='portfolio_button' home={home} setField={setField} cta />
      </div>
    </>
  );
}

/** Sections 5–7 and «Финальный CTA» (legacy `guru-home-generic-v509`): the H2 typed in place, then each text in its
 * own card. */
const GENERIC: Record<
  'process' | 'benefits' | 'reviews' | 'final_cta',
  [string, ...[string, 'area' | 'text' | 'cta'][]]
> = {
  process: [
    'process_title',
    ['process_steps', 'area'],
    ['process_button', 'text'],
  ],
  benefits: ['benefits_title', ['benefits', 'area']],
  reviews: ['reviews_title', ['reviews', 'area'], ['reviews_button', 'text']],
  final_cta: ['final_headline', ['final_button', 'cta'], ['final_alt', 'cta']],
};

function Generic({
  section,
  home,
  setField,
}: {
  section: keyof typeof GENERIC;
  home: HomeAudit;
  setField: SetField;
}) {
  const [title, ...items] = GENERIC[section];
  return (
    <>
      <At name={title} home={home} setField={setField} look='h2' />
      <SiteGrid cols={2}>
        {items.map(([name, kind], i) => (
          <div
            key={name}
            className='flex min-w-0 flex-col gap-2 rounded-[14px] border border-line p-3.5'
          >
            {kind === 'cta' ? (
              <At
                name={name}
                home={home}
                setField={setField}
                cta
                variant={i === 0 ? 'primary' : 'secondary'}
              />
            ) : (
              <At name={name} home={home} setField={setField} look={kind} />
            )}
          </div>
        ))}
      </SiteGrid>
    </>
  );
}

/** «Заголовок и описание страницы» and «SEO-сниппет»: page settings, not page blocks. */
const SETTINGS: Record<'page_heading' | 'seo', [string, boolean][]> = {
  page_heading: [
    ['page_title', false],
    ['page_description', true],
  ],
  seo: [
    ['seo_title', true],
    ['seo_description', true],
    ['seo_keywords', true],
  ],
};

function Settings({
  section,
  home,
  setField,
}: {
  section: keyof typeof SETTINGS;
  home: HomeAudit;
  setField: SetField;
}) {
  return (
    <>
      {SETTINGS[section].map(([name, multiline]) => (
        <Field
          key={name}
          name={name}
          home={home}
          setField={setField}
          multiline={multiline}
        />
      ))}
    </>
  );
}
