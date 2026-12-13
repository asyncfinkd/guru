import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import {
  type BlockStatus,
  type FooterAudit,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { jump } from '../starting-point/company-foundation-model';
import { LazyDetails } from '../starting-point/lazy-details';
import { StatusPill } from '../starting-point/status-pill';
import { AuditPill, Decisions, k, type Save, Text } from './site-audit-parts';

const fk = `${k}.footer`;
type Item = FooterAudit['items'][number];
type Reason = FooterAudit['checks'][number];
const GROUPS = ['navigation', 'buyers', 'legal', 'contacts', 'seller'] as const;
const button = 'rounded border border-line px-2 py-0.5 text-xs';

/** Opens another audit card (wrapped in `#site-audit-<card>`) and scrolls to it. */
function openAuditCard(card: string, focusId?: string) {
  const root = document.getElementById(`site-audit-${card}`);
  const details = root?.querySelector('details');
  if (details) details.open = true;
  const target = focusId ? document.getElementById(focusId) : root;
  target?.scrollIntoView({ behavior: 'smooth', block: 'center' });
  if (target instanceof HTMLInputElement) target.focus({ preventScroll: true });
}

function checkId(key: string) {
  return `footer-check-${encodeURIComponent(key)}`;
}

/** «Футер: навигация, доверие и юридическая база · Компания» (docs/domain/01-gates-0-2.md «Футер · Компания»). */
export function FooterCard({
  projectId,
  status,
  decision,
  footer,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  footer: FooterAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const [copied, setCopied] = useState('');
  const params = {
    params: { path: { id: projectId, card: 'footer' as const } },
  };
  const setField = (key: string, value: string) =>
    void save(() =>
      unwrap(
        api.PATCH('/api/projects/{id}/site-audit/cards/{card}/fields', {
          ...params,
          body: { key, value },
        }),
      ),
    );
  const title = t(`${k}.cards.footer`);
  const checked = (key: string) => footer.fields[`check:${key}`] === 'yes';
  const name = (i: Item) =>
    i.name ??
    (i.page
      ? t(`startingPoint.platform.legalPages.${i.page}`)
      : t(`${fk}.items.${i.key}`));
  const itemName = (key: string) => {
    const i = footer.items.find((x) => x.key === key);
    return i ? name(i) : key;
  };
  const copy = (text: string, label: string) =>
    void navigator.clipboard.writeText(text).then(
      () => setCopied(label),
      () => setCopied(''),
    );

  const action = (label: string, onClick: () => void) => (
    <button type='button' className='underline' onClick={onClick}>
      {label}
    </button>
  );
  const gate0 = () => jump('marketing-system');
  const reason = (r: Reason) =>
    renderFooterReason(r, t, action, gate0, itemName);
  const pill = (i: Item) => {
    if (!i.status) return null;
    if (i.missing_data) return <Badge>{t(`${fk}.missingData`)}</Badge>;
    if (i.status === 'in_progress')
      return <Badge>{t(`${fk}.pageInProgress`)}</Badge>;
    return <StatusPill status={i.status} />;
  };
  const copyButton = (text: string, label: string) => (
    <button
      type='button'
      className={button}
      aria-label={label}
      title={label}
      onClick={() => copy(text, label)}
    >
      ⧉
    </button>
  );
  const row = (i: Item, nested = false) => {
    const n = name(i);
    const [first, ...rest] = i.reasons;
    return (
      <li
        key={i.key}
        className={`flex flex-col gap-1 rounded-[10px] border border-line px-3 py-2 ${nested ? 'bg-canvas' : 'bg-surface'}`}
      >
        <div className='flex flex-wrap items-center gap-2 text-sm'>
          <input
            id={checkId(i.key)}
            type='checkbox'
            aria-label={`${n} · ${t(`${fk}.onSite`)}`}
            checked={checked(i.key)}
            onChange={(e) =>
              setField(`check:${i.key}`, e.target.checked ? 'yes' : '')
            }
          />
          <span className='font-bold'>{n}</span>
          {i.status && copyButton(n, t(`${fk}.copyName`, { name: n }))}
          {pill(i)}
          {i.status && i.show_url && (
            <>
              <span className='text-xs text-ink-muted'>
                {i.url || t(`${k}.noUrl`)}
              </span>
              {i.url && copyButton(i.url, t(`${fk}.copyUrl`, { name: n }))}
            </>
          )}
          <small className='ml-auto text-xs text-ink-muted'>
            {t(`${fk}.${checked(i.key) ? 'onSite' : 'notOnSite'}`)}
          </small>
        </div>
        {i.copy_text && (
          <p className='flex items-center gap-2 text-xs'>
            <span>{i.copy_text}</span>
            {copyButton(
              i.copy_text,
              t(
                `${fk}.copyText.${i.key === 'contacts' ? 'contacts' : 'seller'}`,
              ),
            )}
          </p>
        )}
        {i.note && (
          <p className='text-xs text-ink-muted'>
            {t(`startingPoint.platform.labels.${i.note}`)}
          </p>
        )}
        {first && (
          <div className='text-xs'>
            <p>{reason(first)}</p>
            {rest.length > 0 && (
              <RememberedDetails preference='site-audit-footer:FooterCard'>
                <summary className='cursor-pointer text-ink-muted'>
                  {t(`${fk}.otherReasons`, { count: rest.length })}
                </summary>
                <ul className='list-disc pl-5'>
                  {withListKeys(rest).map(({ item: r, key }) => (
                    <li key={key}>{reason(r)}</li>
                  ))}
                </ul>
              </RememberedDetails>
            )}
          </div>
        )}
      </li>
    );
  };
  const needsContacts = footer.items.some((i) => i.missing_data);
  const openContacts = (
    <button
      type='button'
      className={`${button} self-start`}
      onClick={() => openAuditCard('contacts')}
    >
      {t(`${fk}.openContacts`)}
    </button>
  );
  const source = (label: string, value: string) => (
    <div className='flex flex-col text-xs'>
      <strong>{label}</strong>
      <span>{value || t(`${fk}.notFilled`)}</span>
    </div>
  );

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:footer`}
      className='rounded-lg border border-line'
      bodyClassName='flex flex-col gap-4 border-t border-line p-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
          <span className='font-medium'>{title}</span>
          <AuditPill status={status} />
        </summary>
      }
    >
      {decision !== 'excluded' && footer.checks.length > 0 && (
        <aside
          className='flex flex-col gap-1 rounded-[10px] border border-line bg-surface p-3 text-xs'
          aria-label={t(`${fk}.checks`)}
        >
          <strong>{t(`${fk}.checks`)}</strong>
          <ul className='list-disc pl-5'>
            {withListKeys(footer.checks).map(({ item: r, key }) => (
              <li key={key}>{reason(r)}</li>
            ))}
          </ul>
        </aside>
      )}
      <section className='flex flex-col gap-2 rounded-[14px] border border-line bg-surface p-4'>
        <h4 className='font-bold'>{t(`${fk}.reference`)}</h4>
        <div className='grid gap-3 rounded-[10px] border border-line bg-surface p-3 text-xs sm:grid-cols-4'>
          {(
            t(`${fk}.referenceColumns`, { returnObjects: true }) as [
              string,
              string[],
            ][]
          ).map(([head, items]) => (
            <div key={head} className='flex flex-col gap-1'>
              <strong className='text-[13px]'>{head}</strong>
              {items.map((x) => (
                <span key={x} className='text-ink-muted'>
                  {x}
                </span>
              ))}
            </div>
          ))}
        </div>
        <p className='text-xs text-ink-muted'>{t(`${fk}.referenceNote`)}</p>
      </section>
      <FooterProposal
        copied={copied}
        footer={footer}
        row={row}
        needsContacts={needsContacts}
        openContacts={openContacts}
        setField={setField}
        source={source}
        gate0={gate0}
      />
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

function renderFooterReason(
  r: Reason,
  t: ReturnType<typeof useTranslation>['t'],
  action: (label: string, onClick: () => void) => ReactNode,
  gate0: () => void,
  itemName: (key: string) => string,
): ReactNode {
  switch (r.kind) {
    case 'question':
      return (
        <>
          {t(`${fk}.reasons.question`, {
            name: t(`startingPoint.platform.questions.${r.question}.label`),
          })}{' '}
          {action(t(`${fk}.actions.answer`), gate0)}
        </>
      );
    case 'url':
      return (
        <>
          {t(`${fk}.reasons.url`, {
            name: t(`startingPoint.platform.legalPages.${r.page}`),
          })}{' '}
          {action(t(`${fk}.actions.url`), gate0)}
        </>
      );
    case 'confirm':
      return (
        <>
          {t(`${fk}.reasons.confirm`, { name: t(`${k}.cards.${r.card}`) })}{' '}
          {action(t(`${fk}.actions.confirm`), () => openAuditCard(r.card))}
        </>
      );
    case 'phone':
    case 'email':
    case 'address':
      return (
        <>
          {t(`${fk}.reasons.${r.kind}`)}{' '}
          {action(t(`${fk}.actions.${r.kind}`), () =>
            openAuditCard('contacts'),
          )}
        </>
      );
    case 'seller':
      return (
        <>
          {t(`${fk}.reasons.seller`, {
            missing: r.missing
              .map((m) => t(`${fk}.sellerParts.${m}`))
              .join(', '),
          })}{' '}
          {action(t(`${fk}.actions.seller`), () => openAuditCard('contacts'))}
        </>
      );
    case 'unmarked':
      return (
        <>
          {t(`${fk}.reasons.unmarked`, { name: itemName(r.key) })}{' '}
          {action(t(`${fk}.actions.unmarked`), () =>
            openAuditCard('footer', checkId(r.key)),
          )}
        </>
      );
    case 'page_needed':
      return t(`${fk}.reasons.pageNeeded`);
    case 'page_url':
      return (
        <>
          {t(`${fk}.reasons.pageUrl`)} {action(t(`${fk}.actions.url`), gate0)}
        </>
      );
    case 'section': {
      const section = t(`${fk}.sections.${r.section}`, {
        defaultValue: r.section,
      });
      const missing = r.missing;
      const card = r.page === 'hub' ? 'catalog-hub' : 'categories';
      return (
        <>
          {missing.length
            ? t(`${fk}.reasons.section`, {
                section,
                fields: missing
                  .map((f) => t(`${fk}.fields.${f}`, { defaultValue: f }))
                  .join(', '),
              })
            : t(`${fk}.reasons.sectionOpen`, { section })}{' '}
          {action(
            missing[0] === 'trust_has_reviews'
              ? t(`${fk}.actions.reviews`)
              : missing[0] === 'trust_reference'
                ? t(`${fk}.actions.review`)
                : t(`${fk}.actions.fill`, { section }),
            () => openAuditCard(card),
          )}
        </>
      );
    }
    case 'no_categories':
      return (
        <>
          {t(`${fk}.reasons.noCategories`)}{' '}
          {action(t(`${fk}.actions.addCategory`), () =>
            openAuditCard('catalog-hub'),
          )}
        </>
      );
    case 'showcase_url':
      return (
        <>
          {t(`${fk}.reasons.showcaseUrl`, { name: r.name })}{' '}
          {action(t(`${fk}.actions.categoryUrl`), gate0)}
        </>
      );
    case 'showcase_text':
      return (
        <>
          {t(`${fk}.reasons.showcaseText`, { name: r.name })}{' '}
          {action(t(`${fk}.actions.showcaseText`), () =>
            openAuditCard('catalog-hub'),
          )}
        </>
      );
    case 'no_products':
      return (
        <>
          {t(`${fk}.reasons.noProducts`)}{' '}
          {action(t(`${fk}.actions.addProducts`), gate0)}
        </>
      );
    case 'product_description':
      return (
        <>
          {t(`${fk}.reasons.productDescription`, { name: r.name })}{' '}
          {action(t(`${fk}.actions.productDescription`), () =>
            openAuditCard('categories'),
          )}
        </>
      );
    case 'product_url':
      return (
        <>
          {t(
            `${fk}.reasons.${r.invalid ? 'productUrlInvalid' : 'productUrl'}`,
            { name: r.name },
          )}{' '}
          {action(
            t(`${fk}.actions.${r.invalid ? 'productUrlFix' : 'productUrlSet'}`),
            gate0,
          )}
        </>
      );
    case 'delivery':
      return (
        <>
          {t(`${fk}.reasons.delivery`)}{' '}
          {action(t(`${fk}.actions.delivery`), () => openAuditCard('delivery'))}
        </>
      );
    case 'cookie_settings':
      return (
        <>
          {t(`${fk}.reasons.cookie`)}{' '}
          {action(t(`${fk}.actions.cookie`), () => openAuditCard('cookie'))}
        </>
      );
  }
}

function FooterProposal({
  copied,
  footer,
  row,
  needsContacts,
  openContacts,
  setField,
  source,
  gate0,
}: {
  copied: string;
  footer: FooterAudit;
  row: (i: Item, nested?: boolean) => import('react').JSX.Element;
  needsContacts: boolean;
  openContacts: import('react').JSX.Element;
  setField: (key: string, value: string) => undefined;
  source: (label: string, value: string) => import('react').JSX.Element;
  gate0: () => void;
}) {
  const { t } = useTranslation();
  return (
    <section className='flex flex-col gap-3 rounded-[14px] border border-line bg-surface p-4'>
      <h4 className='font-bold'>{t(`${fk}.proposal`)}</h4>
      <p className='text-xs text-ink-muted'>{t(`${fk}.proposalIntro`)}</p>
      {copied && (
        <span className='sr-only' role='status'>
          {copied}
        </span>
      )}
      {GROUPS.map((g) => {
        const items = footer.items.filter((i) => i.group === g && !i.parent);
        if (!items.length) return null;
        return (
          <div key={g} className='flex flex-col gap-2'>
            <h5 className='text-sm font-bold'>{t(`${fk}.groups.${g}`)}</h5>
            <ul className='flex flex-col gap-2'>
              {items.flatMap((i) => [
                row(i),
                ...footer.items
                  .filter((c) => c.parent === i.key)
                  .map((c) => row(c, true)),
              ])}
            </ul>
          </div>
        );
      })}
      {needsContacts && openContacts}
      <Text
        label={t(`${fk}.contactSocial`)}
        placeholder={t(`${fk}.contactSocialPlaceholder`)}
        value={footer.fields.contact_social ?? ''}
        multiline
        rows={3}
        onSave={(v) => setField('contact_social', v)}
      />
      <RememberedDetails
        preference='site-audit-footer:FooterProposal'
        className='rounded-lg border border-line'
      >
        <summary className='flex cursor-pointer items-center gap-2 px-3 py-2 text-sm'>
          {t(`${fk}.sources`)} <StatusPill status={footer.legal_status} />
        </summary>
        <div className='flex flex-col gap-2 border-t border-line p-3'>
          {source(t(`${fk}.sourceLegal`), footer.contacts_legal)}
          {source(t(`${fk}.sourceAddress`), footer.contacts_address)}
          {source(t(`${fk}.sourceEmail`), footer.contacts_email)}
          {!needsContacts && openContacts}
          <div className='flex flex-wrap gap-2'>
            {footer.legal_cards.map((c) => (
              <button
                key={c.page}
                type='button'
                className={button}
                onClick={() => openAuditCard(c.card)}
              >
                {t(`startingPoint.platform.legalPages.${c.page}`)}
              </button>
            ))}
          </div>
          {footer.manual_statuses.map((page) => {
            const key = page === 'offer' ? 'offer_status' : 'return_status';
            return (
              <label key={page} className='flex flex-col gap-1 text-xs'>
                <span className='text-ink-muted'>
                  {t(`${fk}.manual.${page}`)}
                </span>
                <select
                  className='rounded-lg border border-line bg-surface px-2 py-1.5'
                  value={footer.fields[key] ?? ''}
                  onChange={(e) => setField(key, e.target.value)}
                >
                  <option value=''>
                    {t('startingPoint.status.not_started')}
                  </option>
                  <option value='ready'>
                    {t('startingPoint.status.ready')}
                  </option>
                </select>
              </label>
            );
          })}
          <button
            type='button'
            className={`${button} self-start`}
            onClick={gate0}
          >
            {t(`${fk}.${footer.question_open ? 'clarifyTerms' : 'openTerms'}`)}
          </button>
        </div>
      </RememberedDetails>
    </section>
  );
}

function Badge({ children }: { children: ReactNode }) {
  return (
    <span className='shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted'>
      {children}
    </span>
  );
}
