import {
  type BlockStatus,
  type HubAudit,
  type HubSection,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { LazyDetails } from '../starting-point/lazy-details';
import {
  CategoryCard,
  SiteGrid,
  siteEmpty,
  SiteSetting,
  SiteSettings,
} from './site-audit-company';
import {
  AuditPill,
  Decisions,
  Group,
  k,
  LinkItem,
  LocField,
  PagePicker,
  PageTop,
  PaginationPreview,
  type Save,
  SectionFrame,
  type SetField,
} from './site-audit-parts';
import { PageSemanticsSection } from './site-audit-semantics';
import { SiteFrame, type SiteLook, SiteLocField } from './site-audit-site';

const hb = `${k}.hub`;

/** «Каталог (хаб) · Компания» (docs/domain/01-gates-0-2.md «Каталог (хаб) · Компания»). */
export function HubCard({
  projectId,
  status,
  decision,
  hub,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  hub: HubAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = {
    params: { path: { id: projectId, card: 'catalog-hub' as const } },
  };
  const setField: SetField = (key, value) =>
    void save(() =>
      unwrap(
        api.PATCH('/api/projects/{id}/site-audit/cards/{card}/fields', {
          ...params,
          body: { key, value },
        }),
      ),
    );
  const statusOf = (s: HubSection) =>
    hub.sections.find((x) => x.section === s)?.status ?? 'not_started';
  const field = (
    name: string,
    look: SiteLook = 'area',
    extra: { cta?: boolean; className?: string } = {},
  ) => (
    <div id={`catalog-hub-field-${name}`}>
      <SiteLocField
        base={`${hb}.fields`}
        name={name}
        fields={hub.fields}
        setField={setField}
        look={look}
        {...extra}
      />
    </div>
  );
  const page = (name: string) => (
    <div id={`catalog-hub-field-${name}`}>
      <LocField
        base={`${k}.home.fields`}
        name={name}
        fields={hub.fields}
        setField={setField}
        multiline={name !== 'page_title'}
      />
    </div>
  );
  const section = (
    s: Exclude<HubSection, 'page_heading' | 'seo'>,
    body: ReactNode,
    label?: string,
  ) => (
    <SectionFrame
      title={t(`${hb}.sections.${s}`)}
      tilda={t(`${hb}.tilda.${s}`)}
      status={statusOf(s)}
      label={label}
      block={`catalog-hub:${s}`}
    >
      {body}
    </SectionFrame>
  );
  const title = t(`${k}.cards.catalog-hub`);
  const reviews = hub.fields.trust_has_reviews ?? '';

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:catalog-hub`}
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
        value={hub.page_needed}
        url={hub.url}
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
      {hub.page_needed === 'needed' && (
        <div className='flex flex-col gap-4'>
          <div>
            <h3 className='font-semibold'>{t(`${hb}.head`)}</h3>
            <p className='text-xs text-ink-muted'>{t(`${hb}.lead`)}</p>
          </div>
          <Group title={t(`${k}.home.first`)}>
            {section(
              'hero',
              <SiteFrame>
                {field('breadcrumbs_path', 'path')}
                {field('h1', 'h1')}
                {field('intro', 'area', { className: '@2xl:max-w-[66%]' })}
              </SiteFrame>,
            )}
          </Group>
          <Group title={t(`${k}.home.below`)}>
            {section(
              'showcase',
              <SiteFrame>
                {hub.categories.length === 0 ? (
                  <p className={siteEmpty}>{t(`${hb}.noCategories`)}</p>
                ) : (
                  <SiteGrid>
                    {hub.categories.map((c) => (
                      <CategoryCard
                        key={c.id}
                        projectId={projectId}
                        category={c}
                        imageSummary={t(`${k}.image.url`)}
                        imageLabel={t(`${hb}.imageLabel`)}
                        ctaTitle={t(`${hb}.ctaTitle`)}
                        onImage={(v) => setField(`image:${c.id}`, v)}
                        save={save}
                      />
                    ))}
                  </SiteGrid>
                )}
              </SiteFrame>,
            )}
            {section(
              'lead_magnet',
              <SiteFrame>
                {field('lead_title', 'h2')}
                {field('lead_body', 'area', { className: '@2xl:max-w-[66%]' })}
                {field('lead_button', 'text', { cta: true })}
              </SiteFrame>,
            )}
            {section(
              'trust',
              <>
                <SiteFrame>
                  {reviews === 'yes' ? (
                    field('trust_reference')
                  ) : (
                    <p className={siteEmpty}>
                      {t(
                        reviews === 'no'
                          ? `${hb}.trustHidden`
                          : `${hb}.trustAsk`,
                      )}
                    </p>
                  )}
                </SiteFrame>
                <SiteSettings>
                  <SiteSetting
                    label={t(`${hb}.hasReviews`)}
                    value={reviews}
                    options={(['', 'yes', 'no'] as const).map((v) => [
                      v,
                      t(`${hb}.reviews.${v}`),
                    ])}
                    onChange={(v) => setField('trust_has_reviews', v)}
                  />
                </SiteSettings>
              </>,
            )}
            {section(
              'links',
              <Links projectId={projectId} hub={hub} save={save} />,
              statusOf('links') === 'not_required'
                ? t(`${k}.notNeededSection`)
                : undefined,
            )}
            {section(
              'final_cta',
              <SiteFrame>
                {field('final_cta', 'text', { cta: true })}
                {field('final_target', 'text', {
                  className: '@2xl:max-w-[40%]',
                })}
              </SiteFrame>,
            )}
            <PageSemanticsSection page='catalog-hub' name={hub.name} />
            <SectionFrame
              title={t(`${k}.home.sections.page_heading`)}
              tilda={t(`${k}.home.tilda.page_heading`)}
              status={statusOf('page_heading')}
            >
              {page('page_title')}
              {page('page_description')}
            </SectionFrame>
            <SectionFrame
              title={t(`${k}.home.sections.seo`)}
              tilda={t(`${k}.home.tilda.seo`)}
              status={statusOf('seo')}
            >
              {page('seo_title')}
              {page('seo_description')}
              {page('seo_keywords')}
            </SectionFrame>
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

/** «Пагинация + перелинковка»: chosen project pages, the picker, «Подтвердить готовность», the pagination preview. */
function Links({
  projectId,
  hub,
  save,
}: {
  projectId: string;
  hub: HubAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const l = `${hb}.links`;
  const [picker, setPicker] = useState(false);
  const [pending, setPending] = useState<string | null>(null);
  const params = {
    params: { path: { id: projectId, card: 'catalog-hub' as const } },
  };
  const keys = hub.links.map((x) => x.key);
  const put = (links: string[]) =>
    void save(() =>
      unwrap(
        api.PUT('/api/projects/{id}/site-audit/cards/{card}/links', {
          ...params,
          body: { links },
        }),
      ),
    );
  const selected = new Set(
    hub.links.filter((x) => x.available).map((x) => x.key),
  ).size;
  const valid = hub.links.every((x) => x.available && x.path);
  const used = new Set([...keys, 'fixed:catalog']);
  const choices = hub.sources.filter((s) => !used.has(s.key));
  const open = (key: string | null) => {
    setPending(key);
    setPicker(true);
  };
  const confirm = () => {
    if (pending) put([...keys, pending]);
    setPicker(false);
    setPending(null);
  };
  const name = (key: string) =>
    hub.sources.find((s) => s.key === key)?.name ?? '';

  const add = choices.length > 0 && (
    <button
      type='button'
      className='self-start rounded border border-line px-2 py-1 text-xs'
      aria-label={t(`${l}.addLabel`)}
      title={t(`${l}.add`)}
      onClick={() => (picker ? setPicker(false) : open(null))}
    >
      <span aria-hidden='true'>+</span> {t(`${l}.add`)}
    </button>
  );

  return (
    <div className='flex flex-col gap-3'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <span className='text-xs text-ink-muted'>
          {t(`${l}.progress`, { selected, left: Math.max(0, 6 - selected) })}
        </span>
        {keys.length > 0 &&
          selected < 6 &&
          (hub.links_approved && valid ? (
            <span className='text-xs text-status-ready'>
              {t(`${l}.approved`)}
            </span>
          ) : (
            <button
              type='button'
              className='rounded border border-line px-2 py-1 text-xs disabled:opacity-40'
              disabled={!valid}
              title={valid ? undefined : t(`${l}.approveDisabled`)}
              onClick={() =>
                void save(() =>
                  unwrap(
                    api.POST(
                      '/api/projects/{id}/site-audit/cards/{card}/links/approve',
                      params,
                    ),
                  ),
                )
              }
            >
              {t(`${l}.approve`)}
            </button>
          ))}
      </div>
      {keys.length > 0 ? (
        <>
          <span className='text-xs font-semibold uppercase tracking-wide text-ink-muted'>
            {t(`${l}.seeAlso`)}
          </span>
          <div className='grid gap-2 sm:grid-cols-2'>
            {hub.links.map((link, i) => (
              <LinkItem
                key={link.key}
                link={link}
                onRemove={() => put(keys.filter((_, j) => j !== i))}
              />
            ))}
          </div>
          {add}
          <PaginationPreview total={hub.products_total} />
          <p className='text-xs text-ink-muted'>
            {t(`${l}.toHub`, {
              name: hub.name,
              names: hub.incoming.join(', ') || t(`${l}.nobodyYet`),
            })}
          </p>
          <p className='text-xs text-ink-faint'>{t(`${l}.note`)}</p>
        </>
      ) : (
        <>
          {add}
          {hub.suggestions.length > 0 && (
            <div className='flex flex-wrap items-center gap-2'>
              <small className='text-xs text-ink-muted'>
                {t(`${l}.suggested`)}
              </small>
              {hub.suggestions.map((key) => (
                <button
                  key={key}
                  type='button'
                  className='rounded border border-line px-2 py-0.5 text-xs'
                  onClick={() => open(key)}
                >
                  {name(key)}
                </button>
              ))}
            </div>
          )}
        </>
      )}
      {picker && (
        <PagePicker
          choices={choices}
          pending={pending}
          onPending={setPending}
          onConfirm={confirm}
        />
      )}
    </div>
  );
}
