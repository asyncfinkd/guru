import {
  type BlockStatus,
  type DeliveryAudit,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { api } from '../../lib/api';
import { jump } from '../starting-point/company-foundation-model';
import { LazyDetails } from '../starting-point/lazy-details';
import {
  AuditPill,
  Decisions,
  Group,
  k,
  LocField,
  PageTop,
  type Save,
  SectionFrame,
  type SetField,
} from './site-audit-parts';
import { LegalPage } from './site-audit-generic';
import { PageSemanticsSection } from './site-audit-semantics';

const dl = `${k}.delivery`;
const lg = `${k}.generic.legal`;
const HELP = {
  cover: 'https://help-ru.tilda.cc/cover',
  text: 'https://tilda.cc/ru/answers/a/grid-on/',
};
const SETTINGS = ['page_heading', 'seo'];

type Ref = { name: string; url: string };
type Basis = { text: string; link: string; url: string };

/** «Доставка / гарантии · Компания» (docs/domain/01-gates-0-2.md «Доставка / гарантии · Компания»). */
export function DeliveryCard({
  projectId,
  status,
  decision,
  delivery,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  delivery: DeliveryAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = {
    params: { path: { id: projectId, card: 'delivery' as const } },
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
  const title = t(`${k}.cards.delivery`);
  const { assessment: a, legal } = delivery;
  const value = (key: string) => delivery.fields[key] ?? '';
  const label = (key: string) =>
    key.startsWith('seo_') ? t(`${dl}.${key}`) : t(`${dl}.fields.${key}.label`);
  const message = (() => {
    const m = a.message;
    if (m.kind === 'url')
      return t(`${dl}.messages.url`, {
        page: t(`startingPoint.platform.legalPages.${m.page}`),
      });
    if (m.kind === 'fill')
      return t(`${dl}.messages.fill`, { field: label(m.field) });
    return t(`${dl}.messages.${m.kind}`);
  })();
  const sections = delivery.sections.filter((s) => !SETTINGS.includes(s.key));
  const settings = (key: string) =>
    delivery.sections.find((s) => s.key === key);
  const setting = (name: string) => (
    <LocField
      base={`${k}.home.fields`}
      name={name}
      fields={delivery.fields}
      setField={setField}
      multiline={name !== 'page_title'}
    />
  );
  const link = (href: string, text: string) => (
    <a
      key={href + text}
      className='underline'
      href={href}
      target='_blank'
      rel='noopener noreferrer'
    >
      {text} ↗
    </a>
  );

  const section = (s: (typeof sections)[number]) => {
    const hero = s.key === 'hero';
    const refs = t(`${dl}.refs.${s.key}`, {
      returnObjects: true,
      defaultValue: [],
    }) as Ref[];
    return (
      <SectionFrame
        key={s.key}
        title={t(`${dl}.sections.${s.key}`)}
        tilda=''
        status={s.status}
        block={`delivery:${s.key}`}
      >
        <button
          type='button'
          className='self-end rounded border border-line px-2 py-0.5 text-xs'
          onClick={() =>
            void navigator.clipboard.writeText(
              s.fields
                .map(value)
                .filter((x) => x.trim())
                .join('\n\n'),
            )
          }
        >
          {t(`${lg}.copyAll`)}
        </button>
        <LegalPage
          title={hero ? null : t(`${dl}.headings.${s.key}`)}
          fields={s.fields.map((key) => ({
            key,
            label: t(`${dl}.fields.${key}.label`),
          }))}
          value={value}
          setField={setField}
        >
          {s.key === 'contacts' && (
            <div className='flex flex-col gap-1 text-sm'>
              {delivery.contacts.map((c) => (
                <p key={c}>{c}</p>
              ))}
              {delivery.contacts_url && (
                <p>{link(delivery.contacts_url, t(`${dl}.sellerContacts`))}</p>
              )}
              {delivery.documents.map((d) => (
                <p key={d.page}>
                  {link(d.url, t(`${dl}.documents.${d.page}`))}
                </p>
              ))}
            </div>
          )}
          {refs.length > 0 && (
            <aside className='flex flex-wrap gap-x-2 text-xs text-ink-muted'>
              {t(`${dl}.basesLabel`)} {refs.map((r) => link(r.url, r.name))}
            </aside>
          )}
        </LegalPage>
        <RememberedDetails
          preference='site-audit-delivery:DeliveryCard'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-3 py-2 text-xs text-ink-muted'>
            {t(`${lg}.purpose`)}
          </summary>
          <div className='flex flex-col gap-2 border-t border-line p-3 text-xs'>
            <p>{t(`${dl}.tasks.${s.key}`)}</p>
            <p>
              {link(
                hero ? HELP.cover : HELP.text,
                t(`${lg}.${hero ? 'cover' : 'text'}`).replace(/ ↗$/, ''),
              )}
            </p>
            <p>{t(`${dl}.${hero ? 'standardHero' : 'standard'}`)}</p>
          </div>
        </RememberedDetails>
      </SectionFrame>
    );
  };

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:delivery`}
      anchor='site-audit-delivery'
      className='rounded-lg border border-line'
      bodyClassName='flex flex-col gap-4 border-t border-line p-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
          <span className='font-medium'>{title}</span>
          {legal.needs_review ? (
            <span className='shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted'>
              {t(`${lg}.needsReview`)}
            </span>
          ) : (
            <AuditPill status={status} />
          )}
        </summary>
      }
    >
      <aside className='flex flex-col gap-2 rounded-lg border border-line bg-canvas p-3 text-xs'>
        <strong>{t(`${dl}.how`)}</strong>
        <p>
          {t(`${dl}.progress`, { done: a.done, total: a.total })} {message}
        </p>
        {a.target && (
          <button
            type='button'
            className='self-start underline'
            onClick={() => jump('marketing-system')}
          >
            {t(`${dl}.${a.target === 'url' ? 'openUrl' : 'openTerms'}`)}
          </button>
        )}
        {a.confirm && (
          <a
            className='self-start underline'
            href='#site-audit-delivery-implemented'
          >
            {t(`${dl}.confirm`)}
          </a>
        )}
      </aside>
      {legal.rules.length > 0 && (
        <aside className='flex flex-col gap-2 rounded-lg border border-line bg-canvas p-3 text-xs'>
          {legal.rules.map((r) => (
            <p key={r.page}>
              <strong>
                {t(`startingPoint.platform.legalPages.${r.page}`)} ·{' '}
                {t(`startingPoint.platform.labels.${r.label}`)}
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
            className='self-start underline'
            onClick={() => jump('marketing-system')}
          >
            {t(`${lg}.${legal.question_open ? 'openQuestion' : 'openTerms'}`)}
          </button>
        </aside>
      )}
      <PageTop url={delivery.url} />
      <Group title={t(`${k}.home.first`)}>
        {sections.slice(0, 1).map(section)}
      </Group>
      <Group title={t(`${k}.home.below`)}>
        {sections.slice(1).map(section)}
        <PageSemanticsSection page='delivery' name={t(`${k}.cards.delivery`)} />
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
          tilda=''
          status={settings('seo')?.status ?? 'not_started'}
        >
          {setting('seo_title')}
          {setting('seo_description')}
          {setting('seo_keywords')}
        </SectionFrame>
      </Group>
      <RememberedDetails
        preference='site-audit-delivery:DeliveryCard:2'
        className='rounded-lg border border-line'
      >
        <summary className='cursor-pointer px-3 py-2 text-xs text-ink-muted'>
          {t(`${dl}.bases.title`)}
        </summary>
        <div className='flex flex-col gap-2 border-t border-line p-3 text-xs'>
          <p>{t(`${dl}.bases.intro`)}</p>
          {(t(`${dl}.bases.items`, { returnObjects: true }) as Basis[]).map(
            (b) => (
              <p key={b.url + b.link}>
                {b.text} {link(b.url, b.link)}
              </p>
            ),
          )}
          <p>{t(`${dl}.bases.model`)}</p>
        </div>
      </RememberedDetails>
      <div id='site-audit-delivery-implemented'>
        <Decisions
          title={title}
          decision={decision}
          lockExclusion={legal.exclusion_locked}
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
      </div>
    </LazyDetails>
  );
}
