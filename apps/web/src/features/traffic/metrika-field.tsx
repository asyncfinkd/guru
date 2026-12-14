import {
  type MetrikaField as Field,
  type MetrikaFields,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api, errorMessage } from '../../lib/api';
import { MetrikaControlView } from './metrika-control-view';
import {
  companyPageTrafficQuery,
  trafficReadinessQuery,
} from './traffic-query';

const k = 'traffic.metrikaField';

const options: Record<
  Exclude<Field, 'counter_id' | 'counter_check'>,
  string[]
> = {
  automatic_goals: ['yes', 'no'],
  webvisor: ['yes', 'no'],
  filter_mode: ['ip', 'cookie', 'off'],
};

/** The value a «Яндекс Метрика · Компания» step saves (legacy `g2muFields`: «ID счётчика», «Автоматические цели»,
 * «Вебвизор», «Фактический режим в Метрике»). A changed value makes the confirmations made for the old one
 * «Требует повторной проверки». */
export function MetrikaField({
  projectId,
  field,
  values,
  disabled,
}: {
  projectId: string;
  field: Field;
  values: MetrikaFields;
  disabled: boolean;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const save = useMutation({
    mutationFn: (next: MetrikaFields) =>
      unwrap(
        api.PUT('/api/projects/{id}/traffic-readiness/metrika', {
          params: { path: { id: projectId } },
          body: next,
        }),
      ),
    onSuccess: (next) => {
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next);
      if (field === 'counter_id')
        void qc.invalidateQueries({
          queryKey: companyPageTrafficQuery(projectId).queryKey,
        });
    },
  });
  const [draft, setDraft] = useState<string | null>(null);
  const label = t(`${k}.${field}`);
  if (field === 'counter_check')
    return (
      <>
        <p className='text-xs text-ink-muted'>
          {label}:{' '}
          <strong className='text-ink'>
            {t(`${k}.check.${values.counter_check ?? 'none'}`)}
          </strong>
        </p>
        {!disabled && (
          <MetrikaControlView
            projectId={projectId}
            counterId={values.counter_id}
          />
        )}
      </>
    );
  const cls = 'w-64 rounded-lg border border-line bg-surface px-2 py-1 text-sm';

  return (
    <label className='flex flex-col gap-1 text-xs'>
      <span className='text-ink-muted'>{label}</span>
      {field === 'counter_id' ? (
        <input
          type='text'
          className={cls}
          value={draft ?? values.counter_id ?? ''}
          disabled={disabled || save.isPending}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={(e) => {
            const next = e.currentTarget.value;
            if (next.trim() !== (values.counter_id ?? ''))
              save.mutate({ ...values, counter_id: next });
            setDraft(null);
          }}
        />
      ) : (
        <select
          className={cls}
          value={values[field] ?? ''}
          disabled={disabled || save.isPending}
          onChange={(e) =>
            save.mutate({ ...values, [field]: e.target.value || null })
          }
        >
          <option value=''>{t(`${k}.unset`)}</option>
          {options[field].map((o) => (
            <option key={o} value={o}>
              {t(`${k}.options.${o}`)}
            </option>
          ))}
        </select>
      )}
      {save.isError && (
        <span className='text-status-problem'>
          {errorMessage(save.error, t('errors.generic'))}
        </span>
      )}
    </label>
  );
}
