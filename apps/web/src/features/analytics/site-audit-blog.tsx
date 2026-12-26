import {
  type BlockStatus,
  type BlogAudit,
  type BlogSection,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { LazyDetails } from '../starting-point/lazy-details';
import {
  AuditPill,
  Decisions,
  Group,
  Image,
  k,
  LocField,
  PageTop,
  type Save,
  SectionFrame,
  type SetField,
} from './site-audit-parts';
import { siteEmpty, SiteSetting, SiteSettings } from './site-audit-company';
import { PageSemanticsSection } from './site-audit-semantics';
import { SiteFrame, type SiteLook, SiteLocField } from './site-audit-site';

const bl = `${k}.blog`;
const HELP = {
  cover: 'https://help-ru.tilda.cc/mobile-version',
  ix: 'https://help-ru.tilda.cc/index',
  fd: 'https://help-ru.tilda.cc/feeds',
};

/** «Страница блога · Компания» (docs/domain/01-gates-0-2.md «Страница блога · Компания»). */
export function BlogCard({
  projectId,
  status,
  decision,
  blog,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  blog: BlogAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = { params: { path: { id: projectId, card: 'blog' as const } } };
  const setField: SetField = (key, value) =>
    void save(() =>
      unwrap(
        api.PATCH('/api/projects/{id}/site-audit/cards/{card}/fields', {
          ...params,
          body: { key, value },
        }),
      ),
    );
  const o = blog.options;
  const state = (s: BlogSection) => blog.sections.find((x) => x.section === s);
  const field = (name: string, multiline = false) => (
    <LocField
      base={`${bl}.fields`}
      name={name}
      fields={blog.fields}
      setField={setField}
      multiline={multiline}
    />
  );
  const settings = (name: string) => (
    <LocField
      base={`${k}.home.fields`}
      name={name}
      fields={blog.fields}
      setField={setField}
      multiline={name !== 'page_title'}
    />
  );
  /** A text of the blog page typed in place. */
  const page = (name: string, look: SiteLook) => (
    <SiteLocField
      base={`${bl}.fields`}
      name={name}
      fields={blog.fields}
      setField={setField}
      look={look}
    />
  );
  const option = (key: string, value: string, values: [string, string][]) => (
    <SiteSetting
      label={t(`${bl}.options.${key}`)}
      value={value}
      options={values}
      onChange={(v) => setField(key, v)}
    />
  );
  const yesNo: [string, string][] = [
    ['no', t(`${bl}.values.no`)],
    ['yes', t(`${bl}.values.yes`)],
  ];
  const component =
    o.method === 'fd' ? t(`${bl}.fd`) : t(`${bl}.ix`, { code: o.index_code });
  const help = o.method === 'fd' ? HELP.fd : HELP.ix;
  const section = (
    s: Exclude<BlogSection, 'page_heading' | 'seo'>,
    link: [string, string],
    body: ReactNode,
    controls: ReactNode,
  ) => {
    const st = state(s);
    return (
      <SectionFrame
        title={t(`${bl}.sections.${s}`)}
        tilda=''
        block={`blog:${s}`}
        status={st?.status ?? 'not_started'}
        label={st?.off ? t(`${k}.notNeededSection`) : undefined}
      >
        <p className='text-xs text-ink-muted'>{t(`${bl}.tasks.${s}`)}</p>
        <a
          className='self-start text-xs underline'
          href={link[1]}
          target='_blank'
          rel='noopener noreferrer'
        >
          {link[0]}
        </a>
        {st?.off ? (
          <p className='text-sm text-ink-muted'>{t(`${bl}.off`)}</p>
        ) : (
          <SiteFrame>{body}</SiteFrame>
        )}
        <SiteSettings>{controls}</SiteSettings>
      </SectionFrame>
    );
  };
  const title = t(`${k}.cards.blog`);

  return (
    <LazyDetails
      id='site-audit-blog'
      anchor='site-audit-blog'
      storageKey={`${projectId}:analytics:site-audit:blog`}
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
        value={blog.page_needed}
        url={blog.url}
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
      {blog.page_needed === 'needed' && (
        <div className='flex flex-col gap-4'>
          <Group title={t(`${k}.home.first`)}>
            {section(
              'hero',
              [t(`${bl}.cover`), HELP.cover],
              <>
                {o.breadcrumbs && page('breadcrumbs', 'path')}
                {page('h1', 'h1')}
                {page('summary', 'area')}
                {o.cover && (
                  <Image
                    site
                    className='[&>label]:aspect-[16/7]'
                    value={blog.fields.cover_url ?? ''}
                    summary={t(`${k}.image.url`)}
                    onSave={(v) => setField('cover_url', v)}
                  />
                )}
              </>,
              <>
                {option('opt_cover', o.cover ? 'yes' : 'no', yesNo)}
                {option('opt_breadcrumbs', o.breadcrumbs ? 'yes' : 'no', yesNo)}
                {o.cover && (
                  <div className='grid w-full gap-2 sm:grid-cols-3'>
                    {field('cover_url')}
                    {field('cover_alt')}
                    {field('cover_ratio')}
                  </div>
                )}
              </>,
            )}
          </Group>
          <BlogFeedPreview
            section={section}
            component={component}
            help={help}
            option={option}
            o={o}
            yesNo={yesNo}
            page={page}
            title={title}
            state={state}
            settings={settings}
          />
          <p className='text-xs text-ink-muted'>{t(`${bl}.footer`)}</p>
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

function BlogFeedPreview({
  section,
  component,
  help,
  option,
  o,
  yesNo,
  page,
  title,
  state,
  settings,
}: {
  section: (
    s: Exclude<BlogSection, 'page_heading' | 'seo'>,
    link: [string, string],
    body: ReactNode,
    controls: ReactNode,
  ) => import('react').JSX.Element;
  component: string;
  help: string;
  option: (
    key: string,
    value: string,
    values: [string, string][],
  ) => import('react').JSX.Element;
  o: BlogAudit['options'];
  yesNo: [string, string][];
  page: (name: string, look: SiteLook) => import('react').JSX.Element;
  title: string;
  state: (section: BlogSection) => BlogAudit['sections'][number] | undefined;
  settings: (name: string) => import('react').JSX.Element;
}) {
  const { t } = useTranslation();
  return (
    <Group title={t(`${k}.home.below`)}>
      {section(
        'rubrics',
        [component, help],
        <nav className='flex flex-wrap items-center gap-2'>
          <button
            type='button'
            aria-pressed='true'
            className='rounded border border-line px-2 py-0.5 text-xs'
          >
            {t(`${bl}.all`)}
          </button>
          <p className='text-ink-faint'>{t(`${bl}.noRubrics`)}</p>
        </nav>,
        option('opt_rubrics', o.rubrics ? 'yes' : 'no', yesNo),
      )}
      {section(
        'feed',
        [component, help],
        <>
          {page('feed_title', 'h2')}
          <p className={siteEmpty}>{t(`${bl}.noArticles`)}</p>
        </>,
        <>
          {option('opt_method', o.method, [
            ['ix', t(`${bl}.values.ix`)],
            ['fd', t(`${bl}.values.fd`)],
          ])}
          {o.method === 'ix' &&
            option('opt_index_code', o.index_code, [
              ['IX01', 'IX01'],
              ['IX02', 'IX02'],
            ])}
          {option('opt_dates', o.dates ? 'yes' : 'no', yesNo)}
        </>,
      )}
      {section(
        'navigation',
        [component, help],
        <small className='text-xs text-ink-muted'>
          {t(`${bl}.portion`, { size: o.page_size })}
        </small>,
        <>
          {option(
            'opt_navigation',
            o.navigation ? 'more' : 'none',
            o.method === 'ix'
              ? [
                  ['none', t(`${bl}.values.none`)],
                  ['more', t(`${bl}.values.more`)],
                ]
              : [['none', t(`${bl}.values.fdNavigation`)]],
          )}
          {o.navigation &&
            option(
              'opt_page_size',
              String(o.page_size),
              ['3', '6', '12'].map((v) => [v, v] as [string, string]),
            )}
        </>,
      )}
      <PageSemanticsSection page='blog' name={title} />
      <SectionFrame
        title={t(`${k}.home.sections.page_heading`)}
        tilda={t(`${k}.home.tilda.page_heading`)}
        status={state('page_heading')?.status ?? 'not_started'}
      >
        {settings('page_title')}
        {settings('page_description')}
      </SectionFrame>
      <SectionFrame
        title={t(`${k}.home.sections.seo`)}
        tilda={t(`${k}.home.tilda.seo`)}
        status={state('seo')?.status ?? 'not_started'}
      >
        {settings('seo_title')}
        {settings('seo_description')}
        {settings('seo_keywords')}
      </SectionFrame>
    </Group>
  );
}
