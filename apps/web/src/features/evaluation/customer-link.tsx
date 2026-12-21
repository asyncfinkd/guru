import type { Schemas } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import { Button } from '../../components/ui';
import { lifecycleQuery } from '../analytics/customer-lifecycle-query';

type Lead = Schemas['BusinessLead'];
type Link = Schemas['CustomerLink'];
const field = 'rounded border border-line bg-surface px-2 py-1 text-sm';
const channels = [
  'yandex_search',
  'yandex_rsya',
  'yandex_organic',
  'google_search',
  'google_display',
  'google_organic',
  'youtube_content',
  'youtube_video',
  'meta_ads',
  'instagram_content',
  'facebook_content',
  'vk_ads',
  'vk_content',
  'telegram_ads',
  'telegram_seeding',
  'telegram_content',
  'email',
  'site',
  'pr',
  'articles_cases',
  'yandex_business',
  'google_business',
  'online_chat',
  'online_payment',
  'abandoned_cart',
  'review_collection',
  'referral',
  'loyalty',
] as const;

export function CustomerLinkEditor({
  projectId,
  productId,
  lead,
  pending,
  save,
}: {
  projectId: string;
  productId?: string;
  lead: Lead;
  pending: boolean;
  save: (lead: Lead) => void;
}) {
  const { t } = useTranslation();
  const query = useQuery(lifecycleQuery({ projectId, productId }));
  const link = lead.customer_link;
  const get = (form: FormData, name: string) =>
    String(form.get(name) ?? '').trim();
  if (!query.data?.segments.length) return null;
  return (
    <details className='rounded border border-line p-3'>
      <summary className='cursor-pointer font-medium'>
        {t('lifecycle.customer_link')}
        {link && ` · ${link.anonymous_id}`}
      </summary>
      <p className='mt-2 text-xs text-ink-muted'>
        {t('lifecycle.no_personal_data')}
      </p>
      <form
        className='mt-3 grid gap-2 sm:grid-cols-2'
        onSubmit={(event) => {
          event.preventDefault();
          const form = new FormData(event.currentTarget);
          const date = get(form, 'first_contact_at');
          const next: Link = {
            anonymous_id: get(form, 'anonymous_id'),
            jtbd_id: productId
              ? get(form, 'jtbd_id') || null
              : (link?.jtbd_id ?? null),
            first_contact_at: new Date(`${date}Z`).toISOString(),
            first_channel: get(form, 'first_channel') as Link['first_channel'],
            segment_id: get(form, 'segment_id'),
            source: get(form, 'source'),
            observed_through: get(form, 'observed_through') || null,
            contact_count: get(form, 'contact_count')
              ? Number(get(form, 'contact_count'))
              : null,
            acquisition_cost: get(form, 'acquisition_cost') || null,
            followup_cost: get(form, 'followup_cost') || null,
          };
          save({ ...lead, customer_link: next });
        }}
      >
        <label className='flex flex-col gap-1'>
          {t('lifecycle.anonymous_id')}
          <input
            name='anonymous_id'
            defaultValue={link?.anonymous_id}
            required
            maxLength={64}
            pattern='[A-Za-z0-9_.:\-]+'
            className={field}
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t('lifecycle.first_contact_at')}
          <input
            name='first_contact_at'
            type='datetime-local'
            defaultValue={link?.first_contact_at.slice(0, 16)}
            required
            className={field}
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t('lifecycle.first_channel')}
          <select
            name='first_channel'
            defaultValue={link?.first_channel}
            className={field}
          >
            {channels.map((channel) => (
              <option key={channel} value={channel}>
                {t(`evaluation.tools.${channel}.label`)}
              </option>
            ))}
          </select>
        </label>
        <label className='flex flex-col gap-1'>
          {t('lifecycle.segment')}
          <select
            name='segment_id'
            defaultValue={link?.segment_id}
            required
            className={field}
          >
            {query.data.segments.map((segment) => (
              <option key={segment.id} value={segment.id}>
                {segment.name}
              </option>
            ))}
          </select>
        </label>
        {productId && (
          <label className='flex flex-col gap-1'>
            {t('lifecycle.jtbd')}
            <select
              name='jtbd_id'
              defaultValue={link?.jtbd_id ?? ''}
              className={field}
            >
              <option value=''>{t('lifecycle.any_job')}</option>
              {query.data.jobs.map((job) => (
                <option key={job.id} value={job.id}>
                  {job.name}
                </option>
              ))}
            </select>
          </label>
        )}
        <label className='flex flex-col gap-1'>
          {t('lifecycle.source')}
          <input
            name='source'
            defaultValue={link?.source}
            required
            className={field}
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t('lifecycle.observed_through')}
          <input
            name='observed_through'
            type='date'
            defaultValue={link?.observed_through ?? ''}
            className={field}
          />
        </label>
        <label className='flex flex-col gap-1'>
          {t('lifecycle.contact_count')}
          <input
            name='contact_count'
            type='number'
            min='1'
            step='1'
            defaultValue={link?.contact_count ?? ''}
            className={field}
          />
        </label>
        {(['acquisition_cost', 'followup_cost'] as const).map((name) => (
          <label key={name} className='flex flex-col gap-1'>
            {t(`lifecycle.${name}`)}
            <input
              name={name}
              type='number'
              min='0'
              step='0.01'
              defaultValue={link?.[name] ?? ''}
              className={field}
            />
          </label>
        ))}
        <div className='flex gap-2 sm:col-span-2'>
          <Button type='submit' disabled={pending}>
            {t('lifecycle.save')}
          </Button>
          {link && (
            <Button
              type='button'
              disabled={pending}
              onClick={() => save({ ...lead, customer_link: null })}
            >
              {t('lifecycle.remove_link')}
            </Button>
          )}
        </div>
      </form>
    </details>
  );
}
