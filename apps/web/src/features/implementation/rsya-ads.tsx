import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { withListKeys } from '../../lib/list-keys';
import type {
  ProductPaidTools,
  RsyaAdList,
  RsyaAdView,
  RsyaCta,
  RsyaGroupEdit,
  RsyaGroupView,
  RsyaSitelinkField,
} from '@guru/api-client';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { StatusPill } from '../starting-point/status-pill';
import { smallBtn } from './blog-parts';
import type { ToolsScope } from './paid-tools-query';
import { RsyaImages } from './rsya-images';
import { type RsyaMutations, adIssue, rk } from './rsya-query';

const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';
const CTAS: RsyaCta[] = ['none', 'auto', 'learn_more', 'go_to_site', 'order'];
const SITELINK_FIELDS: RsyaSitelinkField[] = ['title', 'url', 'description'];

/** «Объявление N»: headings, texts, images, the button, callouts and sitelinks of one combinatorial ad. */
export function RsyaAd({
  scope,
  data,
  group,
  view,
  number,
  mutations,
}: {
  scope: ToolsScope;
  data: ProductPaidTools;
  group: RsyaGroupView;
  view: RsyaAdView;
  number: number;
  mutations: RsyaMutations;
}) {
  const { t } = useTranslation();
  const k = `${rk}.ads`;
  const a = view.ad;
  const send = (edit: RsyaGroupEdit) =>
    mutations.edit.mutate({ group: group.id, edit });
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line px-3 py-3'>
      <div className='flex flex-wrap items-center gap-2'>
        <span className='font-medium'>{t(`${k}.title`, { number })}</span>
        <StatusPill
          status={view.ready ? 'ready' : 'in_progress'}
          label={t(`${k}.${view.ready ? 'ready' : 'inProgress'}`)}
        />
        <span className='ml-auto flex gap-2'>
          <button
            type='button'
            className={smallBtn}
            disabled={group.ads.length >= 3}
            onClick={() => send({ op: 'ad_duplicate', ad: a.id })}
          >
            {t(`${k}.duplicate`)}
          </button>
          <button
            type='button'
            className={smallBtn}
            aria-label={t(`${k}.remove`)}
            disabled={group.ads.length <= 1}
            onClick={() => send({ op: 'ad_remove', ad: a.id })}
          >
            ×
          </button>
        </span>
      </div>
      <div className='flex flex-col gap-1 text-xs'>
        <span className='text-ink-muted'>{t(`${k}.landing`)}</span>
        <span className='break-all'>
          {data.rsya.launch.landing_url || t(`${k}.landingNone`)}
        </span>
      </div>
      <TextList
        ad={a.id}
        list='headings'
        values={a.headings}
        max={7}
        send={send}
      />
      <TextList ad={a.id} list='texts' values={a.texts} max={3} send={send} />
      <RsyaImages
        projectId={scope.projectId}
        ad={a}
        checks={view.images}
        send={(edit) => mutations.edit.mutateAsync({ group: group.id, edit })}
      />
      <RememberedDetails
        preference={`rsya-ad:${a.id}`}
        className='rounded-lg border border-line'
      >
        <summary className='cursor-pointer px-3 py-2 text-xs font-medium'>
          {t(`${k}.extras`)}
        </summary>
        <div className='flex flex-col gap-3 border-t border-line px-3 py-2'>
          <label className='flex flex-col gap-1'>
            <span className='text-xs text-ink-muted'>{t(`${k}.cta`)}</span>
            <select
              className={input}
              value={a.cta}
              onChange={(e) =>
                send({ op: 'cta', ad: a.id, value: e.target.value as RsyaCta })
              }
            >
              {CTAS.map((c) => (
                <option key={c} value={c}>
                  {t(`${k}.ctaOptions.${c}`)}
                </option>
              ))}
            </select>
            <span className='text-xs text-ink-muted'>{t(`${k}.ctaHint`)}</span>
            <span className='text-xs text-ink-muted'>
              {t(`${k}.ctaRecommendation`, {
                category: t(`${k}.ctaCategory.${data.rsya.cta_category}`),
              })}
            </span>
          </label>
          <Callouts view={view} send={send} />
          <Sitelinks view={view} send={send} />
          <div className='flex flex-col gap-1 text-xs'>
            <span className='text-ink-muted'>{t(`${k}.finalUrl`)}</span>
            <span className='break-all'>
              {data.rsya.launch.final_url || '—'}
            </span>
          </div>
        </div>
      </RememberedDetails>
      {view.issues.length > 0 && (
        <ul className='list-disc pl-5 text-xs text-ink-muted'>
          {view.issues.map((i, n) => (
            <li key={n}>{adIssue(t, i)}</li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** «Заголовки · n/7» / «Тексты · n/3»: one input per value, «+ Заголовок», «×» while more than one stays. */
function TextList({
  ad,
  list,
  values,
  max,
  send,
}: {
  ad: string;
  list: Extract<RsyaAdList, 'headings' | 'texts'>;
  values: string[];
  max: number;
  send: (edit: RsyaGroupEdit) => void;
}) {
  const { t } = useTranslation();
  const k = `${rk}.ads`;
  const one = list === 'headings' ? 'heading' : 'text';
  const filled = values.filter((v) => v.trim()).length;
  return (
    <div className='flex flex-col gap-1'>
      <span className='text-xs font-medium'>
        {t(`${k}.${list}`, { count: filled })}
      </span>
      {withListKeys(values).map(({ item: v, key }, i) => (
        <div key={key} className='flex items-center gap-2'>
          <input
            className={input}
            defaultValue={v}
            aria-label={t(`${k}.${one}`, { number: i + 1 })}
            placeholder={t(`${k}.${one}`, { number: i + 1 })}
            onBlur={(e) =>
              e.target.value !== v &&
              send({ op: 'item', ad, list, index: i, value: e.target.value })
            }
          />
          {values.length > 1 && (
            <button
              type='button'
              className={smallBtn}
              aria-label={t(`${k}.removeItem`)}
              onClick={() => send({ op: 'item_remove', ad, list, index: i })}
            >
              ×
            </button>
          )}
        </div>
      ))}
      {values.length < max && (
        <button
          type='button'
          className={`${smallBtn} self-start`}
          onClick={() => send({ op: 'item_add', ad, list })}
        >
          {t(`${k}.${list === 'headings' ? 'addHeading' : 'addText'}`)}
        </button>
      )}
    </div>
  );
}

/** «Уточнения · n/50»: stored callouts plus empty slots the page adds; typing into a slot stores it. */
function Callouts({
  view,
  send,
}: {
  view: RsyaAdView;
  send: (edit: RsyaGroupEdit) => void;
}) {
  const { t } = useTranslation();
  const k = `${rk}.ads`;
  const a = view.ad;
  const callouts = a.callouts ?? [];
  const [extra, setExtra] = useState(0);
  const slots = [...callouts, ...Array<string>(extra).fill('')].slice(0, 50);
  const filled = callouts.filter((v) => v.trim()).length;
  return (
    <div className='flex flex-col gap-1'>
      <span className='text-xs font-medium'>
        {t(`${k}.callouts`, { count: filled })}
      </span>
      {slots.length === 0 && (
        <span className='text-xs text-ink-muted'>{t(`${k}.optional`)}</span>
      )}
      {withListKeys(slots).map(({ item: v, key }, i) => (
        <div key={key} className='flex items-center gap-2'>
          <input
            className={input}
            defaultValue={v}
            placeholder={t(`${k}.callout`, { number: i + 1 })}
            onBlur={(e) => {
              if (e.target.value === v) return;
              send({
                op: 'item',
                ad: a.id,
                list: 'callouts',
                index: i,
                value: e.target.value,
              });
              if (i >= callouts.length) setExtra(Math.max(0, extra - 1));
            }}
          />
          {i < callouts.length && (
            <button
              type='button'
              className={smallBtn}
              aria-label={t(`${k}.removeItem`)}
              onClick={() =>
                send({
                  op: 'item_remove',
                  ad: a.id,
                  list: 'callouts',
                  index: i,
                })
              }
            >
              ×
            </button>
          )}
        </div>
      ))}
      {slots.length < 50 && (
        <button
          type='button'
          className={`${smallBtn} self-start`}
          onClick={() => setExtra(extra + 1)}
        >
          {t(`${k}.addCallout`)}
        </button>
      )}
      {filled > 0 && (
        <span className='text-xs text-ink-muted'>
          {t(`${k}.calloutSummary`, { count: filled })} ·{' '}
          {t(`${k}.calloutLength`, { length: view.callout_length })}
        </span>
      )}
    </div>
  );
}

/** «Быстрые ссылки · n/8»: title, URL and description; a repeated URL is flagged. */
function Sitelinks({
  view,
  send,
}: {
  view: RsyaAdView;
  send: (edit: RsyaGroupEdit) => void;
}) {
  const { t } = useTranslation();
  const k = `${rk}.ads`;
  const a = view.ad;
  const sitelinks = a.sitelinks ?? [];
  const [extra, setExtra] = useState(0);
  const blank = { title: '', url: '', description: '' };
  const slots = [
    ...sitelinks,
    ...Array.from({ length: extra }, () => blank),
  ].slice(0, 8);
  const filled = sitelinks.filter(
    (s) => s.title.trim() || s.url.trim() || s.description.trim(),
  ).length;
  return (
    <div className='flex flex-col gap-1'>
      <span className='text-xs font-medium'>
        {t(`${k}.sitelinks`, { count: filled })}
      </span>
      {slots.length === 0 && (
        <span className='text-xs text-ink-muted'>{t(`${k}.optional`)}</span>
      )}
      {withListKeys(slots).map(({ item: s, key }, i) => {
        const duplicate = view.sitelink_duplicates[i];
        return (
          <div
            key={key}
            className='flex flex-col gap-1 rounded-lg border border-line px-2 py-2'
          >
            <div className='grid gap-1 sm:grid-cols-3'>
              {SITELINK_FIELDS.map((f) => (
                <input
                  key={f}
                  className={input}
                  defaultValue={s[f]}
                  placeholder={t(
                    `${k}.sitelink${f === 'title' ? 'Title' : f === 'url' ? 'Url' : 'Description'}`,
                  )}
                  onBlur={(e) => {
                    if (e.target.value === s[f]) return;
                    send({
                      op: 'sitelink',
                      ad: a.id,
                      index: i,
                      field: f,
                      value: e.target.value,
                    });
                    if (i >= sitelinks.length) setExtra(Math.max(0, extra - 1));
                  }}
                />
              ))}
            </div>
            {duplicate != null && (
              <span className='text-xs text-ink-muted'>
                {t(`${k}.sitelinkDuplicate`, { number: duplicate })}
              </span>
            )}
            {i < sitelinks.length && (
              <button
                type='button'
                className={`${smallBtn} self-start`}
                onClick={() =>
                  send({
                    op: 'item_remove',
                    ad: a.id,
                    list: 'sitelinks',
                    index: i,
                  })
                }
              >
                {t(`${k}.removeItem`)}
              </button>
            )}
          </div>
        );
      })}
      {slots.length < 8 && (
        <button
          type='button'
          className={`${smallBtn} self-start`}
          onClick={() => setExtra(extra + 1)}
        >
          {t(`${k}.addSitelink`)}
        </button>
      )}
    </div>
  );
}
