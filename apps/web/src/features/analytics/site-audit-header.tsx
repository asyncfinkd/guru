import {
  type BlockStatus,
  type HeaderAudit,
  type SiteDecision,
  unwrap,
} from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { api } from '../../lib/api';
import { LazyDetails } from '../starting-point/lazy-details';
import { StatusPill } from '../starting-point/status-pill';
import { AuditPill, Decisions, k, type Save, Text } from './site-audit-parts';

const hk = `${k}.header`;
const UTILITIES = ['phone', 'hours', 'search', 'cart'];

/** «Хедер · Компания» (docs/domain/01-gates-0-2.md «Хедер · Компания»). */
export function HeaderCard({
  projectId,
  status,
  decision,
  header,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  header: HeaderAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = {
    params: { path: { id: projectId, card: 'header' as const } },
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
  const title = t(`${k}.cards.header`);
  const checked = (key: string) => header.fields[`check:${key}`] === 'yes';
  const check = (
    key: string,
    name: string,
    extra?: { status: BlockStatus; url: string },
  ) => (
    <label className='flex flex-wrap items-center gap-2 text-sm'>
      <input
        type='checkbox'
        checked={checked(key)}
        onChange={(e) =>
          setField(`check:${key}`, e.target.checked ? 'yes' : '')
        }
      />
      <span className='font-bold'>{name}</span>
      {extra && (
        <>
          <StatusPill status={extra.status} />
          <span className='text-xs text-ink-muted'>
            {extra.url || t(`${k}.noUrl`)}
          </span>
        </>
      )}
      <small className='ml-auto text-xs text-ink-muted'>
        {t(`${hk}.${checked(key) ? 'onSite' : 'notOnSite'}`)}
      </small>
    </label>
  );
  /** A boxed part of the guide (legacy `guru-site-chrome-v497 section`). */
  const part =
    'flex flex-col gap-2 rounded-[14px] border border-line bg-surface p-4';
  const row =
    'flex flex-col gap-1 rounded-[10px] border border-line bg-surface px-3 py-2';
  const catalog = header.entries.find((e) => e.key === 'catalog');

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:header`}
      className='rounded-lg border border-line'
      bodyClassName='flex flex-col gap-4 border-t border-line p-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-4 py-3'>
          <span className='font-medium'>{title}</span>
          <AuditPill status={status} />
        </summary>
      }
    >
      <section className={part}>
        <h4 className='font-bold'>{t(`${hk}.reference`)}</h4>
        <p className='text-xs text-ink-muted'>{t(`${hk}.referenceIntro`)}</p>
        <div className='flex flex-col gap-2 rounded-[10px] border border-line bg-surface p-3 text-sm'>
          <div className='self-end text-xs text-ink-muted'>
            {t(`${hk}.utilityRow`)} <em>{t(`${hk}.optional`)}</em>
          </div>
          <div className='flex flex-wrap gap-2'>
            {(
              t(`${hk}.mainRow`, { returnObjects: true }) as [string, string][]
            ).map(([name, note]) => (
              <span
                key={name}
                className='rounded-lg border border-line px-2.5 py-1.5 text-[13px] font-bold'
              >
                {name}{' '}
                {note && (
                  <small className='text-[11px] font-normal text-ink-muted'>
                    {note}
                  </small>
                )}
              </span>
            ))}
          </div>
        </div>
        <p className='text-xs text-ink-muted'>{t(`${hk}.referenceNote`)}</p>
      </section>
      <section className={part}>
        <h4 className='font-bold'>{t(`${hk}.proposal`)}</h4>
        <p className='text-xs text-ink-muted'>{t(`${hk}.proposalIntro`)}</p>
        <ol className='flex list-decimal flex-col gap-2 pl-6 text-sm marker:font-bold'>
          {header.entries.map((e) => (
            <li key={e.key} className='pl-1'>
              <div className={row}>
                {check(e.key, e.name ?? t(`${hk}.items.${e.key}`), e)}
                {e.key === 'logo' && (
                  <p className='text-xs text-ink-muted'>
                    {t(`${hk}.logoNote`)}
                  </p>
                )}
                {e.children.length > 0 && (
                  <ul className='flex flex-col gap-1'>
                    {e.children.map((c) => (
                      <li
                        key={c.key}
                        className='rounded-[10px] border border-line bg-canvas px-3 py-2'
                      >
                        {check(c.key, c.name, c)}
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            </li>
          ))}
        </ol>
        {catalog && catalog.children.length > 0 && (
          <p className='text-xs text-ink-muted'>
            {t(`${hk}.catalogCount`, { count: catalog.children.length })}
          </p>
        )}
        <div className='flex flex-col gap-2'>
          <strong className='text-sm'>{t(`${hk}.utilities`)}</strong>
          {UTILITIES.map((key) => (
            <div key={key}>{check(key, t(`${hk}.items.${key}`))}</div>
          ))}
          <strong className='text-sm'>{t(`${hk}.special`)}</strong>
          {check('special', t(`${hk}.showSpecial`))}
          {checked('special') ? (
            <Text
              label={t(`${hk}.specialName`)}
              placeholder={t(`${hk}.specialPlaceholder`)}
              value={header.fields.special_name ?? ''}
              onSave={(v) => setField('special_name', v)}
            />
          ) : (
            <label className='flex flex-col gap-1'>
              <span className='text-xs font-medium'>
                {t(`${hk}.specialName`)}
              </span>
              <input
                className='w-full rounded-lg border border-line bg-surface px-2 py-1.5'
                disabled
                value={header.fields.special_name ?? ''}
                placeholder={t(`${hk}.specialPlaceholder`)}
              />
            </label>
          )}
        </div>
      </section>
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
