import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { useClipboard } from '../../lib/clipboard';
import {
  type BlockStatus,
  type GenericPageAudit,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { jump } from '../starting-point/company-foundation-model';
import { LazyDetails } from '../starting-point/lazy-details';
import {
  AuditPill,
  CtaPicker,
  Decisions,
  k,
  LocField,
  PageTop,
  type Save,
  SectionFrame,
  type SetField,
  SiteCaption,
  Text,
} from './site-audit-parts';
import { isCtaKey } from './site-audit-parts-model';
import { PageSemanticsSection } from './site-audit-semantics';
import {
  siteBox,
  siteField,
  SiteFrame,
  SiteInput,
  SiteText,
} from './site-audit-site';

const g = `${k}.generic`;
const lg = `${g}.legal`;
const FLAGS = [
  '',
  'works',
  'needs_improvement',
  'broken',
  'missing',
  'not_needed',
] as const;
const SETTINGS = ['page_heading', 'seo', 'final_cta'];
const HELP = {
  cover: 'https://help-ru.tilda.cc/cover',
  text: 'https://tilda.cc/ru/answers/a/grid-on/',
};

type Section = GenericPageAudit['sections'][number];

/** «Пользовательское соглашение» reads an unknown rule as «Не известно» (as Gate 0 does). */
const ruleLabel = (page: string, label: string) =>
  page === 'user_agreement' && label === 'unknown' ? 'unknown_rules' : label;

/** A page card on the shared page model: «О нас», «Контакты» (docs/domain/01-gates-0-2.md «Common page model»). */
export function GenericPageCard({
  projectId,
  status,
  decision,
  page,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  page: GenericPageAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = { params: { path: { id: projectId, card: page.card } } };
  const setField: SetField = (key, value) =>
    void save(() =>
      unwrap(
        api.PATCH('/api/projects/{id}/site-audit/cards/{card}/fields', {
          ...params,
          body: { key, value },
        }),
      ),
    );
  const c = `${g}.${page.card}`;
  const title = t(`${k}.cards.${page.card}`);
  const legal = page.legal ?? null;
  const sections = page.sections.filter((s) => !SETTINGS.includes(s.key));
  const settings = (key: string) => page.sections.find((s) => s.key === key);
  const value = (key: string) => page.fields[key] ?? '';

  const flagged = (
    key: string,
    label: string,
    hint: string,
    multiline = true,
  ) => (
    <Flagged
      key={key}
      name={key}
      label={label}
      hint={hint}
      multiline={multiline}
      fields={page.fields}
      setField={setField}
    />
  );
  const choice = (
    key: string,
    label: string,
    options: Record<string, string>,
    fallback: string,
  ) => (
    <label className='flex flex-col gap-1'>
      <span className='text-xs text-ink-muted'>{label}</span>
      <select
        aria-label={label}
        className='self-start rounded-lg border border-line bg-surface px-2 py-1'
        value={value(key) || fallback}
        onChange={(e) => setField(key, e.target.value)}
      >
        {Object.entries(options).map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </label>
  );

  const setting = (name: string) => (
    <LocField
      base={`${k}.home.fields`}
      name={name}
      fields={page.fields}
      setField={setField}
      multiline={name !== 'page_title'}
    />
  );
  const cta = settings('final_cta');

  return (
    <div id={`site-audit-${page.card}`}>
      <LazyDetails
        storageKey={`${projectId}:analytics:site-audit:${page.card}`}
        anchor={`site-audit-${page.card}`}
        className='rounded-lg border border-line'
        bodyClassName='flex flex-col gap-4 border-t border-line p-4'
        summary={
          <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
            <span className='font-medium'>{title}</span>
            {legal?.status_label ? (
              <span className='shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted'>
                {t(
                  `startingPoint.platform.labels.${ruleLabel('user_agreement', legal.status_label)}`,
                )}
              </span>
            ) : legal?.needs_review ? (
              <span className='shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted'>
                {t(`${lg}.needsReview`)}
              </span>
            ) : (
              <AuditPill status={status} />
            )}
          </summary>
        }
      >
        {legal && legal.rules.length > 0 && (
          <aside className='flex flex-col gap-2 rounded-lg border border-line bg-canvas p-3 text-xs'>
            {legal.rules.map((r) => (
              <p key={r.page}>
                <strong>
                  {t(`startingPoint.platform.legalPages.${r.page}`)} ·{' '}
                  {t(
                    `startingPoint.platform.labels.${ruleLabel(r.page, r.label)}`,
                  )}
                </strong>{' '}
                <span className='text-ink-muted'>
                  {t(`startingPoint.platform.help.${r.page}`)}{' '}
                </span>
                <a
                  className='underline'
                  href={t(`startingPoint.platform.helpUrls.${r.page}`)}
                  target='_blank'
                  rel='noopener noreferrer'
                >
                  {t(`${lg}.source`)}
                </a>
              </p>
            ))}
            <button
              type='button'
              className='self-start text-xs underline'
              onClick={() => jump('marketing-system')}
            >
              {t(`${lg}.${legal.question_open ? 'openQuestion' : 'openTerms'}`)}
            </button>
          </aside>
        )}
        {legal?.in_offer ? (
          <button
            type='button'
            className='self-start rounded border border-line px-2 py-1 text-xs'
            onClick={() => {
              const offer = document.getElementById('site-audit-legal-offer');
              offer?.querySelector('details')?.setAttribute('open', '');
              offer?.scrollIntoView({ behavior: 'smooth' });
            }}
          >
            {t(`${lg}.openOffer`)}
          </button>
        ) : (
          <>
            <PageTop
              value={page.page_needed}
              url={page.url}
              onChange={(page_needed) =>
                void save(() =>
                  unwrap(
                    api.PUT(
                      '/api/projects/{id}/site-audit/cards/{card}/page-needed',
                      {
                        ...params,
                        body: { page_needed },
                      },
                    ),
                  ),
                )
              }
            />
            {page.page_needed === 'needed' && (
              <div className='flex flex-col gap-4'>
                {sections.map((s, i) =>
                  legal ? (
                    <GenericLegalSection
                      key={s.key}
                      s={s}
                      index={i}
                      c={c}
                      card={page.card}
                      value={value}
                      setField={setField}
                      choice={choice}
                      flagged={flagged}
                    />
                  ) : (
                    <SectionFrame
                      key={s.key}
                      title={t(`${c}.sections.${s.key}`)}
                      tilda=''
                      status={s.status}
                      block={`${page.card}:${s.key}`}
                    >
                      <ElementGrid>
                        {s.fields.map((f) => (
                          <ElementField
                            key={f}
                            name={f}
                            label={t(`${c}.fields.${f}.label`)}
                            hint={t(`${c}.fields.${f}.hint`)}
                            fields={page.fields}
                            setField={setField}
                          />
                        ))}
                      </ElementGrid>
                    </SectionFrame>
                  ),
                )}
                <PageSemanticsSection
                  page={page.card}
                  name={t(`${k}.cards.${page.card}`)}
                />
                <SectionFrame
                  title={t(`${k}.home.sections.page_heading`)}
                  tilda={t(`${k}.home.tilda.page_heading`)}
                  status={settings('page_heading')?.status ?? 'not_started'}
                >
                  {setting('page_title')}
                  {setting('page_description')}
                </SectionFrame>
                <SectionFrame
                  title={t(`${k}.home.sections.seo`)}
                  tilda={legal ? '' : t(`${k}.home.tilda.seo`)}
                  status={settings('seo')?.status ?? 'not_started'}
                >
                  {setting('seo_title')}
                  {setting('seo_description')}
                  {setting('seo_keywords')}
                </SectionFrame>
                <GenericPageNextSteps
                  cta={cta}
                  choice={choice}
                  flagged={flagged}
                  legal={legal}
                />
              </div>
            )}
            {page.card === 'data-consent' && (
              <FormsCheck fields={page.fields} setField={setField} />
            )}
            <Decisions
              title={title}
              decision={decision}
              lockExclusion={legal?.exclusion_locked ?? false}
              onChange={(next) =>
                void save(() =>
                  unwrap(
                    api.PUT(
                      '/api/projects/{id}/site-audit/cards/{card}/decision',
                      {
                        ...params,
                        body: { decision: next },
                      },
                    ),
                  ),
                )
              }
            />
          </>
        )}
      </LazyDetails>
    </div>
  );
}

function GenericPageNextSteps({
  cta,
  choice,
  flagged,
  legal,
}: {
  cta: Section | undefined;
  choice: (
    key: string,
    label: string,
    options: Record<string, string>,
    fallback: string,
  ) => import('react').JSX.Element;
  flagged: (
    key: string,
    label: string,
    hint: string,
    multiline?: boolean,
  ) => import('react').JSX.Element;
  legal: GenericPageAudit['legal'];
}) {
  const { t } = useTranslation();
  return (
    <>
      {cta && (
        <SectionFrame title={t(`${lg}.cta`)} tilda='' status={cta.status}>
          {choice(
            'cta_mode',
            t(`${lg}.ctaMode`),
            t(`${lg}.ctaModes`, { returnObjects: true }) as Record<
              string,
              string
            >,
            'needed',
          )}
          <small className='text-xs text-ink-muted'>
            {t(`${lg}.ctaModeHint`)}
          </small>
          {!cta.off &&
            flagged(
              'final_cta',
              t(`${lg}.ctaText.label`),
              t(`${lg}.ctaText.hint`),
            )}
        </SectionFrame>
      )}
      {legal && (
        <RememberedDetails
          preference='site-audit-generic:GenericPageNextSteps'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-3 py-2 text-xs text-ink-muted'>
            {t(`${lg}.related`)}
          </summary>
          <p className='border-t border-line p-3 text-xs'>
            {Object.entries(
              t(`${lg}.relatedNames`, {
                returnObjects: true,
              }) as Record<string, string>,
            )
              .filter(([kind]) => !legal.rules.some((r) => r.page === kind))
              .map(([, name]) => name)
              .join(' · ')}
          </p>
        </RememberedDetails>
      )}
    </>
  );
}

function GenericLegalSection({
  s,
  index,
  c,
  card,
  value,
  setField,
  choice,
  flagged,
}: {
  s: Section;
  index: number;
  c: string;
  card: GenericPageAudit['card'];
  value: (key: string) => string;
  setField: SetField;
  choice: (
    key: string,
    label: string,
    options: Record<string, string>,
    fallback: string,
  ) => ReactNode;
  flagged: (
    key: string,
    label: string,
    hint: string,
    multiline?: boolean,
  ) => ReactNode;
}) {
  const { t } = useTranslation();
  const hero = index === 0;
  const checklist = t(`${c}.checklists.${s.key}`, {
    returnObjects: true,
    defaultValue: [],
  }) as string[];
  return (
    <SectionFrame
      title={t(`${c}.sections.${s.key}`)}
      tilda=''
      status={s.status}
      label={s.off ? t(`${k}.notNeededSection`) : undefined}
      block={`${card}:${s.key}`}
    >
      <CopyAll texts={s.fields.map(value)} />
      <LegalPage
        title={
          hero ? null : t(`${c}.sections.${s.key}`).replace(/^\d+\.\s*/, '')
        }
        fields={s.fields.map((key) => ({
          key,
          label: t(`${c}.fields.${key}.label`),
        }))}
        value={value}
        setField={setField}
      />
      <GenericPagePurpose
        hero={hero}
        c={c}
        s={s}
        checklist={checklist}
        choice={choice}
        flagged={flagged}
      />
    </SectionFrame>
  );
}

function GenericPagePurpose({
  hero,
  c,
  s,
  checklist,
  choice,
  flagged,
}: {
  hero: boolean;
  c: string;
  s: GenericPageAudit['sections'][number];
  checklist: string[];
  choice: (
    key: string,
    label: string,
    options: Record<string, string>,
    fallback: string,
  ) => ReactNode;
  flagged: (
    key: string,
    label: string,
    hint: string,
    multiline?: boolean,
  ) => ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='site-audit-generic:GenericPagePurpose'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 text-xs text-ink-muted'>
        {t(`${lg}.purpose`)}
      </summary>
      <div className='flex flex-col gap-2 border-t border-line p-3 text-xs'>
        <p>{hero ? t(`${lg}.heroTask`) : t(`${c}.tasks.${s.key}`)}</p>
        <a
          className='self-start underline'
          href={hero ? HELP.cover : HELP.text}
          target='_blank'
          rel='noopener noreferrer'
        >
          {t(`${lg}.${hero ? 'cover' : 'text'}`)}
        </a>
        <p>
          {t(`${c}.standards.${s.key}`, {
            defaultValue: t(`${lg}.${hero ? 'heroStandard' : 'textStandard'}`),
          })}
        </p>
        {checklist.length > 0 && (
          <ul className='list-disc pl-5'>
            {checklist.map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        )}
        {choice(
          `${s.key}__mode`,
          t(`${lg}.mode`),
          t(`${lg}.modes`, { returnObjects: true }) as Record<string, string>,
          'needed',
        )}
        {flagged(
          `${s.key}__result`,
          t(`${lg}.result.label`),
          t(`${lg}.result.hint`),
        )}
        {flagged(
          `${s.key}__proof`,
          t(`${lg}.proof.label`),
          t(`${lg}.proof.hint`),
          false,
        )}
      </div>
    </RememberedDetails>
  );
}

/** «Копировать все»: the section's texts, one per paragraph. */
function CopyAll({ texts }: { texts: string[] }) {
  const { t } = useTranslation();
  const { copy, status } = useClipboard();
  return (
    <button
      type='button'
      className='self-end rounded border border-line px-2 py-0.5 text-xs'
      onClick={() =>
        void copy(texts.filter((text) => text.trim()).join('\n\n'))
      }
    >
      {t(
        status === 'error'
          ? 'errors.clipboard'
          : `${lg}.${status === 'copied' ? 'copied' : 'copyAll'}`,
      )}
    </button>
  );
}

const PLACES = [
  'home',
  'service',
  'landing',
  'product',
  'cart',
  'contacts',
  'footer',
  'popup',
  'auth',
  'other',
];
const fm = `${g}.forms`;

/** «Проверка согласия в формах» of «Согласие» (docs «Legal page cards»): data only, no status. */
function FormsCheck({
  fields,
  setField,
}: {
  fields: Record<string, string>;
  setField: SetField;
}) {
  const { t } = useTranslation();
  const select = (key: string, options: string, label: string) => (
    <select
      aria-label={label}
      className='rounded border border-line bg-surface px-1 py-0.5'
      value={fields[key] ?? ''}
      onChange={(e) => setField(key, e.target.value)}
    >
      {Object.entries(
        t(options, { returnObjects: true }) as Record<string, string>,
      ).map(([v, l]) => (
        <option key={v} value={v}>
          {l}
        </option>
      ))}
    </select>
  );
  return (
    <RememberedDetails
      preference='site-audit-generic:FormsCheck'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 text-xs text-ink-muted'>
        {t(`${fm}.title`)}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line p-3 text-xs'>
        <label className='flex items-center gap-2'>
          {t(`${fm}.zone`)}
          {select('forms_zone', `${fm}.zones`, t(`${fm}.zone`))}
        </label>
        <div className='overflow-x-auto'>
          <table className='w-full text-left'>
            <thead>
              <tr>
                {(
                  [
                    'place',
                    'form',
                    'pdn',
                    'policy',
                    'ad',
                    'status',
                    'evidence',
                  ] as const
                ).map((c) => (
                  <th key={c} className='px-1 py-1 font-medium text-ink-muted'>
                    {t(`${fm}.columns.${c}`)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {PLACES.map((p) => {
                const [place, form] = t(`${fm}.places.${p}`, {
                  returnObjects: true,
                }) as [string, string];
                const key = (c: string) => `forms_${p}_${c}`;
                return (
                  <tr key={p} className='border-t border-line'>
                    <td className='px-1 py-1 font-medium whitespace-nowrap'>
                      {place}
                    </td>
                    <td className='px-1 py-1 text-ink-muted'>{form}</td>
                    {(['pdn', 'policy', 'ad'] as const).map((c) => (
                      <td key={c} className='px-1 py-1'>
                        {select(
                          key(c),
                          `${fm}.${c}`,
                          `${place} · ${t(`${fm}.columns.${c}`)}`,
                        )}
                      </td>
                    ))}
                    <td className='px-1 py-1'>
                      <select
                        aria-label={`${place} · ${t(`${fm}.columns.status`)}`}
                        className='rounded border border-line bg-surface px-1 py-0.5'
                        value={fields[key('status')] ?? ''}
                        onChange={(e) =>
                          setField(key('status'), e.target.value)
                        }
                      >
                        {FLAGS.map((f) => (
                          <option key={f} value={f}>
                            {t(`${g}.flags.${f || 'none'}`)}
                          </option>
                        ))}
                      </select>
                    </td>
                    <td className='px-1 py-1'>
                      <input
                        key={fields[key('evidence')] ?? ''}
                        aria-label={`${place} · ${t(`${fm}.columns.evidence`)}`}
                        className='w-full rounded border border-line bg-surface px-1 py-0.5'
                        placeholder={t(`${fm}.evidencePlaceholder`)}
                        defaultValue={fields[key('evidence')] ?? ''}
                        onBlur={(e) => {
                          if (
                            e.target.value !== (fields[key('evidence')] ?? '')
                          )
                            setField(key('evidence'), e.target.value);
                        }}
                      />
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </div>
    </RememberedDetails>
  );
}

/** A text with «Статус элемента»: «Требует улучшения» adds the note, «Не работает» / «Отсутствует» edit it. */
function Flagged({
  name,
  label,
  hint,
  multiline = true,
  fields,
  setField,
}: {
  name: string;
  label: string;
  hint: string;
  multiline?: boolean;
  fields: Record<string, string>;
  setField: SetField;
}) {
  const { t } = useTranslation();
  const value = (key: string) => fields[key] ?? '';
  const flag = value(`${name}__flag`);
  const inline = flag === 'broken' || flag === 'missing';
  const target = inline ? `${name}__flagNote` : name;
  return (
    <div
      className={`flex flex-col gap-2 rounded-lg border border-line p-2 ${flag === 'not_needed' ? 'opacity-60' : ''}`}
    >
      <Text
        label={label}
        hint={hint}
        value={value(target)}
        multiline={multiline}
        pickCta={isCtaKey(target)}
        onSave={(v) => setField(target, v)}
      />
      {flag === 'needs_improvement' && (
        <Text
          label={t(`${g}.improvement`)}
          value={value(`${name}__flagNote`)}
          placeholder={t(`${g}.improvementPlaceholder`)}
          multiline
          onSave={(v) => setField(`${name}__flagNote`, v)}
        />
      )}
      <FlagSelect
        label={label}
        flag={flag}
        className='self-start rounded-lg border border-line bg-surface px-2 py-1 text-xs'
        onChange={(next) => setField(`${name}__flag`, next)}
      />
    </div>
  );
}

/** «Статус элемента» of a page text: «Выбрать», «Работает», «Требует улучшения», «Не работает», «Отсутствует»,
 * «Не требуется». */
function FlagSelect({
  label,
  flag,
  className,
  onChange,
}: {
  label: string;
  flag: string;
  className: string;
  onChange: (flag: string) => void;
}) {
  const { t } = useTranslation();
  return (
    <select
      aria-label={`${t(`${g}.flag`)} · ${label}`}
      title={t(`${g}.flag`)}
      className={className}
      value={flag}
      onChange={(e) => onChange(e.target.value)}
    >
      {FLAGS.map((f) => (
        <option key={f} value={f} className='bg-surface text-ink'>
          {t(`${g}.flags.${f || 'none'}`)}
        </option>
      ))}
    </select>
  );
}

/** The compact status pill of a field on a site-like page, toned by its value (the label is shown, not colour only). */
const FLAG_TONE: Record<string, string> = {
  works: 'border-status-ready/60 text-status-ready',
  needs_improvement: 'border-status-work/70 text-status-work',
  broken: 'border-status-problem/70 text-status-problem',
  missing: 'border-status-problem/70 text-status-problem',
};

/** A text of a site-like page with «Статус элемента» (as `Flagged`): the caption (bold label, muted hint) with a
 * compact status pill on its right, then the text typed in place, drawn by `children`. «Требует улучшения» adds the
 * note under it; «Не работает» / «Отсутствует» edit the note in its place; «Не требуется» dims it. */
export function SiteFlagged({
  name,
  label,
  hint,
  fields,
  setField,
  inverse = false,
  className = '',
  children,
}: {
  name: string;
  label: string;
  hint: string;
  fields: Record<string, string>;
  setField: SetField;
  /** On a brand-coloured band of the page. */
  inverse?: boolean;
  className?: string;
  children: (text: {
    value: string;
    save: (value: string) => void;
  }) => ReactNode;
}) {
  const { t } = useTranslation();
  const value = (key: string) => fields[key] ?? '';
  const flag = value(`${name}__flag`);
  const note = `${name}__flagNote`;
  const inline = flag === 'broken' || flag === 'missing';
  return (
    <div
      role='group'
      aria-label={label}
      className={`flex min-w-0 flex-col gap-[5px] ${flag === 'not_needed' ? 'opacity-60' : ''} ${className}`}
    >
      <div className='flex min-w-0 flex-wrap items-center justify-between gap-x-2.5 gap-y-1 text-left'>
        <SiteCaption label={label} hint={hint} large inverse={inverse} />
        <FlagSelect
          label={label}
          flag={flag}
          className={`h-6 max-w-full shrink-0 cursor-pointer rounded-full border bg-surface px-2 text-[11px] leading-none font-semibold ${
            FLAG_TONE[flag] ?? 'border-line text-ink-muted'
          }`}
          onChange={(next) => setField(`${name}__flag`, next)}
        />
      </div>
      {inline ? (
        <SiteInput
          label={label}
          value={value(note)}
          placeholder={label}
          multiline
          className={`${siteField} min-h-[52px] resize-y text-left`}
          onSave={(v) => setField(note, v)}
        />
      ) : (
        children({ value: value(name), save: (v) => setField(name, v) })
      )}
      {flag === 'needs_improvement' && (
        <SiteInput
          label={t(`${g}.improvement`)}
          value={value(note)}
          placeholder={t(`${g}.improvementPlaceholder`)}
          multiline
          className={`${siteBox} w-full min-h-9 resize-y border-dashed border-status-work/70! px-[11px] py-1.5 text-[13px] text-left`}
          onSave={(v) => setField(note, v)}
        />
      )}
    </div>
  );
}

/** The kind of a page element on the field-card pages («О нас», «Thank you page», «404», «Лендинг»; legacy
 * `page-element-<kind>`): its width on the page grid. Others are `content`. */
const ELEMENT_KIND: Record<
  string,
  'heading' | 'media' | 'action' | 'standard' | 'compact'
> = {
  h1: 'heading',
  landing_subhead: 'heading',
  landing_pain_title: 'heading',
  landing_solution_title: 'heading',
  landing_process_title: 'heading',
  landing_final_cta_headline: 'heading',
  about_hero_photo: 'media',
  landing_visual: 'media',
  about_final_cta: 'action',
  notfound_home_button: 'action',
  landing_main_button: 'action',
  landing_solution_cta: 'action',
  landing_cases_cta: 'action',
  landing_faq_button: 'action',
  landing_final_cta_button: 'action',
  landing_final_cta_alt: 'action',
  thankyou_goal: 'standard',
  notfound_search: 'standard',
  landing_result_formula: 'standard',
  landing_recommended: 'standard',
  landing_form: 'standard',
  landing_answer_promise: 'standard',
  landing_price: 'compact',
};

/** Columns of the 12-column page grid each kind takes (legacy `guru-site-editor-canvas-v543 .page-element-*`). */
const ELEMENT_SPAN = {
  heading: '@2xl:col-span-7',
  content: '@2xl:col-span-8',
  media: '@2xl:col-span-5',
  action: '@2xl:col-span-4',
  standard: '@2xl:col-span-6',
  compact: '@2xl:col-span-4',
} as const;

/** The page of a field-card section (legacy `route-section-grid v22-site-canvas`): a 12-column grid of element cards. */
export function ElementGrid({ children }: { children: ReactNode }) {
  return (
    <div className='@container min-w-0'>
      <div className='grid min-w-0 gap-3 rounded-2xl border border-line bg-surface p-3 @2xl:grid-cols-12'>
        {children}
      </div>
    </div>
  );
}

/** One element of the page as its own card (legacy `page-element`): name, hint, «Статус элемента» and the text, as
 * `Flagged` («Требует улучшения» adds the note, «Не работает» / «Отсутствует» edit it, «Не требуется» dims it). */
export function ElementField({
  name,
  label,
  hint,
  fields,
  setField,
}: {
  name: string;
  label: string;
  hint: string;
  fields: Record<string, string>;
  setField: SetField;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const kind = ELEMENT_KIND[name] ?? 'content';
  const value = (key: string) => fields[key] ?? '';
  const flag = value(`${name}__flag`);
  const note = `${name}__flagNote`;
  const inline = flag === 'broken' || flag === 'missing';
  const target = inline ? note : name;
  const pick = isCtaKey(target);
  const box =
    'w-full min-h-[52px] resize-y rounded-[10px] border border-line bg-surface px-3 py-2 leading-snug placeholder:text-ink-muted';
  return (
    <div
      role='group'
      aria-label={label}
      className={`flex min-w-0 flex-col gap-1.5 self-start rounded-[14px] border border-line bg-surface/90 p-3 ${ELEMENT_SPAN[kind]} ${
        flag === 'not_needed' ? 'opacity-60' : ''
      }`}
    >
      <span className='text-[14.5px] leading-snug font-semibold'>{label}</span>
      <small className='text-[11px] text-ink-muted'>{hint}</small>
      <FlagSelect
        label={label}
        flag={flag}
        className={`h-[42px] w-[210px] max-w-full rounded-[10px] border bg-surface px-2 text-[13px] font-semibold ${
          FLAG_TONE[flag] ?? 'border-line text-ink'
        }`}
        onChange={(next) => setField(`${name}__flag`, next)}
      />
      <span className={pick ? 'relative flex items-start' : 'contents'}>
        <SiteInput
          label={label}
          value={value(target)}
          multiline
          className={`${box} ${kind === 'heading' && !inline ? 'text-[25.6px] font-bold tracking-[-0.02em]' : 'text-[15px] font-bold'}`}
          onSave={(v) => setField(target, v)}
        />
        {pick && (
          <CtaPicker
            open={open}
            value={value(target)}
            onOpen={setOpen}
            onPick={(v) => setField(target, v)}
            triggerClassName='absolute top-2 right-2 rounded px-1 text-ink-muted hover:text-ink'
          />
        )}
      </span>
      {flag === 'needs_improvement' && (
        <SiteInput
          label={t(`${g}.improvement`)}
          value={value(note)}
          placeholder={t(`${g}.improvementPlaceholder`)}
          multiline
          className={`${box} border-dashed border-status-work/70! text-[13px]`}
          onSave={(v) => setField(note, v)}
        />
      )}
    </div>
  );
}

/** A section of a document page («Контакты», the legal cards, «Доставка / гарантии»; legacy
 * `guruLegalPageSectionHtml`) drawn as the page: the first screen is the H1 and the short description typed in place;
 * a content section is its H2, then each text under its H3. `children` go under the texts (legal bases…). */
export function LegalPage({
  title,
  fields,
  value,
  setField,
  children,
}: {
  /** The H2 of a content section; `null` on the first screen. */
  title: string | null;
  fields: { key: string; label: string }[];
  value: (key: string) => string;
  setField: SetField;
  children?: ReactNode;
}) {
  const text = (f: { key: string; label: string }, look: 'h1' | 'area') => (
    <SiteText
      key={f.key}
      label={f.label}
      value={value(f.key)}
      placeholder={f.label}
      look={look}
      className={look === 'area' ? '[&_textarea]:font-semibold' : ''}
      onSave={(v) => setField(f.key, v)}
    />
  );
  return (
    <SiteFrame>
      {title === null ? (
        fields.map((f, i) => text(f, i === 0 ? 'h1' : 'area'))
      ) : (
        <>
          <h2 className='text-[clamp(24px,2.2vw,32px)] leading-[1.2] font-bold tracking-[-0.025em]'>
            {title}
          </h2>
          {fields.map((f) => (
            <div key={f.key} className='flex min-w-0 flex-col gap-2'>
              <h3 className='text-[clamp(18px,1.6vw,22px)] leading-snug font-bold tracking-[-0.015em]'>
                {f.label}
              </h3>
              {text(f, 'area')}
            </div>
          ))}
        </>
      )}
      {children}
    </SiteFrame>
  );
}
