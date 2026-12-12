import {
  type BlockStatus,
  type LandingAudit,
  type LandingPageAudit,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { LazyDetails } from '../starting-point/lazy-details';
import { StatusPill } from '../starting-point/status-pill';
import { ElementField, ElementGrid } from './site-audit-generic';
import {
  AuditPill,
  Decisions,
  k,
  LocField,
  PageTop,
  type Save,
  SectionFrame,
  type SetField,
} from './site-audit-parts';
import { PageSemanticsSection } from './site-audit-semantics';

const lk = `${k}.generic.landing`;

/** «Лендинг · Компания» (docs/domain/01-gates-0-2.md «Лендинг · Компания»): one or more landing pages. */
export function LandingCard({
  projectId,
  status,
  decision,
  landing,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  landing: LandingAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const title = t(`${k}.cards.landing`);
  const params = {
    params: { path: { id: projectId, card: 'landing' as const } },
  };
  const single = landing.pages.length <= 1;
  return (
    <div id='site-audit-landing'>
      <LazyDetails
        storageKey={`${projectId}:analytics:site-audit:landing`}
        className='rounded-lg border border-line'
        bodyClassName='flex flex-col gap-4 border-t border-line p-4'
        summary={
          <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
            <span className='font-medium'>{title}</span>
            <AuditPill status={status} />
          </summary>
        }
      >
        {landing.pages.map((page) => (
          <LandingPage
            key={page.id}
            projectId={projectId}
            page={page}
            removable={!single}
            save={save}
          />
        ))}
        <button
          type='button'
          className='self-start rounded border border-line px-2 py-1 text-xs'
          onClick={() =>
            void save(() =>
              unwrap(
                api.POST('/api/projects/{id}/site-audit/landing-pages', {
                  params: { path: { id: projectId } },
                }),
              ),
            )
          }
        >
          {t(`${lk}.add`)}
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
    </div>
  );
}

function LandingPage({
  projectId,
  page,
  removable,
  save,
}: {
  projectId: string;
  page: LandingPageAudit;
  removable: boolean;
  save: Save;
}) {
  const { t } = useTranslation();
  const path = { params: { path: { id: projectId, page: page.id } } };
  const setField: SetField = (key, value) =>
    void save(() =>
      unwrap(
        api.PATCH('/api/projects/{id}/site-audit/landing-pages/{page}/fields', {
          ...path,
          body: { key, value },
        }),
      ),
    );
  const name = page.name || t(`${lk}.defaultName`);
  const section = (key: string) => page.sections.find((s) => s.key === key);
  const setting = (field: string) => (
    <LocField
      base={`${k}.home.fields`}
      name={field}
      fields={page.fields}
      setField={setField}
      multiline={field !== 'page_title'}
    />
  );
  return (
    <section className='flex flex-col gap-4 rounded-lg border border-line p-3'>
      <div className='flex flex-wrap items-center gap-2'>
        <input
          key={name}
          aria-label={t(`${lk}.name`)}
          readOnly={page.linked}
          className={`min-w-0 flex-1 rounded-lg border border-line px-2 py-1 font-medium ${page.linked ? 'bg-canvas' : 'bg-surface'}`}
          placeholder={t(`${lk}.name`)}
          defaultValue={name}
          onBlur={(e) => {
            const value = e.target.value.trim();
            if (!page.linked && value !== name)
              void save(() =>
                unwrap(
                  api.PUT(
                    '/api/projects/{id}/site-audit/landing-pages/{page}/name',
                    {
                      ...path,
                      body: { name: value },
                    },
                  ),
                ),
              );
          }}
        />
        {page.linked && (
          <small className='text-xs text-ink-faint'>
            {t(`${k}.fromPlatform`)}
          </small>
        )}
        <StatusPill status={page.page_status} />
        {!page.linked && (
          <button
            type='button'
            className='rounded border border-line px-1.5 text-ink-muted hover:text-ink disabled:opacity-40'
            aria-label={t(`${lk}.remove`, { name })}
            disabled={!removable}
            onClick={() =>
              void save(() =>
                unwrap(
                  api.POST(
                    '/api/projects/{id}/site-audit/landing-pages/{page}/remove',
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
      <PageTop
        value={page.page_needed}
        url={page.url}
        onChange={(page_needed) =>
          void save(() =>
            unwrap(
              api.PUT(
                '/api/projects/{id}/site-audit/landing-pages/{page}/page-needed',
                {
                  ...path,
                  body: { page_needed },
                },
              ),
            ),
          )
        }
      />
      {page.page_needed === 'needed' && (
        <>
          {page.sections
            .filter((s) => s.key !== 'page_heading' && s.key !== 'seo')
            .map((s) => (
              <SectionFrame
                key={s.key}
                title={t(`${lk}.sections.${s.key}`)}
                tilda=''
                status={s.status}
                block={`landing:${s.key}`}
              >
                <ElementGrid>
                  {s.fields.map((f) => (
                    <ElementField
                      key={f}
                      name={f}
                      label={t(`${lk}.fields.${f}.label`)}
                      hint={t(`${lk}.fields.${f}.hint`)}
                      fields={page.fields}
                      setField={setField}
                    />
                  ))}
                </ElementGrid>
              </SectionFrame>
            ))}
          <PageSemanticsSection page={`landing:${page.id}`} name={name} />
          <SectionFrame
            title={t(`${k}.home.sections.page_heading`)}
            tilda={t(`${k}.home.tilda.page_heading`)}
            status={section('page_heading')?.status ?? 'not_started'}
          >
            {setting('page_title')}
            {setting('page_description')}
          </SectionFrame>
          <SectionFrame
            title={t(`${k}.home.sections.seo`)}
            tilda={t(`${k}.home.tilda.seo`)}
            status={section('seo')?.status ?? 'not_started'}
          >
            {setting('seo_title')}
            {setting('seo_description')}
            {setting('seo_keywords')}
          </SectionFrame>
        </>
      )}
    </section>
  );
}
