import type { Schemas } from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Alert, Button } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { creativeQuery, approveCreative } from './creative-query';
import { messageQuery, type MessageScope } from './message-query';
import { planKey } from './content-plan-query';

const k = 'implementation.message.creative';
const field = 'rounded border border-line bg-surface px-2 py-1.5';
const empty: Schemas['CreativeContent'] = {
  headline: '',
  description: '',
  call_to_action: '',
  media_kind: 'photo',
  media_url: '',
  landing_url: '',
};

export function CreativeEditor({
  scope,
  data,
  legacy,
}: {
  scope: MessageScope;
  data: Schemas['CreativeView'];
  legacy: Schemas['MessageStageView'][];
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const [draft, setDraft] = useState(
    data.approved?.content ?? { ...empty, ...data.proposal },
  );
  const set = <K extends keyof Schemas['CreativeContent']>(
    key: K,
    value: Schemas['CreativeContent'][K],
  ) => setDraft((current) => ({ ...current, [key]: value }));
  const save = useMutation({
    mutationFn: () =>
      approveCreative(scope, {
        expected_version: data.approved?.id,
        source_revision: data.source_revision,
        content: draft,
      }),
    onSuccess: (next) => {
      qc.setQueryData(creativeQuery(scope).queryKey, next);
      void qc.invalidateQueries({ queryKey: messageQuery(scope).queryKey });
      void qc.invalidateQueries({ queryKey: planKey(scope) });
    },
  });
  const variants = legacy
    .flatMap((stage) =>
      stage.selected == null
        ? []
        : [{ stage: stage.stage, text: stage.variants[stage.selected]?.text }],
    )
    .filter((variant) => variant.text);
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        save.mutate();
      }}
      className='flex flex-col gap-3 rounded-lg border border-line p-4'
    >
      <h4 className='font-semibold'>{t(`${k}.title`)}</h4>
      <p className='text-ink-muted'>{t(`${k}.hypothesis`)}</p>
      {data.approved?.stale && (
        <p className='text-status-problem'>{t(`${k}.stale`)}</p>
      )}
      {variants.length > 0 && (
        <details>
          <summary className='cursor-pointer text-xs'>
            {t(`${k}.oldVariants`)}
          </summary>
          <div className='grid gap-1 mt-2'>
            {variants.map((variant) => (
              <Button
                key={variant.stage}
                type='button'
                variant='secondary'
                onClick={() => set('description', variant.text ?? '')}
              >
                {variant.text}
              </Button>
            ))}
          </div>
        </details>
      )}
      <label className='flex flex-col gap-1'>
        {t(`${k}.headline`)}
        <input
          className={field}
          required
          maxLength={240}
          value={draft.headline}
          onChange={(event) => set('headline', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.description`)}
        <textarea
          className={field}
          required
          maxLength={10000}
          rows={4}
          value={draft.description}
          onChange={(event) => set('description', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.cta`)}
        <input
          className={field}
          required
          maxLength={240}
          value={draft.call_to_action}
          onChange={(event) => set('call_to_action', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.mediaKind`)}
        <select
          className={field}
          value={draft.media_kind}
          onChange={(event) =>
            set(
              'media_kind',
              event.target.value as Schemas['CreativeMediaKind'],
            )
          }
        >
          <option value='photo'>{t(`${k}.photo`)}</option>
          <option value='video'>{t(`${k}.video`)}</option>
        </select>
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.media`)}
        <input
          className={field}
          type='url'
          required
          value={draft.media_url}
          onChange={(event) => set('media_url', event.target.value)}
        />
      </label>
      <label className='flex flex-col gap-1'>
        {t(`${k}.landing`)}
        <input
          className={field}
          type='url'
          required
          value={draft.landing_url}
          onChange={(event) => set('landing_url', event.target.value)}
        />
      </label>
      {draft.media_url && /^https?:/.test(draft.media_url) && (
        <a
          className='text-xs underline'
          href={draft.media_url}
          target='_blank'
          rel='noreferrer'
        >
          {t(`${k}.openMedia`)}
        </a>
      )}
      {data.approved && data.approved.content.media_kind === 'photo' && (
        <img
          src={data.approved.content.media_url}
          alt={data.approved.content.headline}
          loading='lazy'
          className='max-h-64 max-w-full self-start rounded object-contain'
        />
      )}
      {data.approved &&
        data.approved.content.media_kind === 'video' &&
        /\.(mp4|webm|mov)(\?|$)/i.test(data.approved.content.media_url) && (
          <video
            src={data.approved.content.media_url}
            controls
            preload='none'
            className='max-h-64 max-w-full self-start rounded'
          >
            <track kind='captions' />
          </video>
        )}
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
      <Button
        type='submit'
        className='self-start'
        disabled={
          save.isPending ||
          (!!data.approved &&
            !data.approved.stale &&
            JSON.stringify(draft) === JSON.stringify(data.approved.content))
        }
      >
        {t(`${k}.approve`)}
      </Button>
    </form>
  );
}
