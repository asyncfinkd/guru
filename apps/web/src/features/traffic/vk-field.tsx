import { type VkField as Field, type VkFields, unwrap } from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { api, errorMessage } from '../../lib/api';
import { trafficReadinessQuery } from './traffic-query';

const k = 'traffic.vkField';

function useSaveVk(projectId: string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (next: VkFields) =>
      unwrap(
        api.PUT('/api/projects/{id}/traffic-readiness/vk', {
          params: { path: { id: projectId } },
          body: next,
        }),
      ),
    onSuccess: (next) =>
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });
}

/** A text value saved on blur; a changed value makes the confirmations made for the old one «Требует повторной
 * проверки». */
function TextValue({
  label,
  value,
  placeholder,
  multiline,
  disabled,
  onSave,
}: {
  label: string;
  value: string;
  placeholder?: string;
  multiline?: boolean;
  disabled: boolean;
  onSave: (next: string) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  const props = {
    className:
      'w-full max-w-md rounded-lg border border-line bg-surface px-2 py-1 text-sm',
    value: draft ?? value,
    placeholder,
    disabled,
    onChange: (e: { target: { value: string } }) => setDraft(e.target.value),
    onBlur: (e: { currentTarget: { value: string } }) => {
      const next = e.currentTarget.value;
      if (next.trim() !== value) onSave(next);
      setDraft(null);
    },
  };
  return (
    <label className='flex flex-col gap-1 text-xs'>
      <span className='text-ink-muted'>{label}</span>
      {multiline ? (
        <textarea rows={3} {...props} />
      ) : (
        <input type='text' {...props} />
      )}
    </label>
  );
}

/** The value a «VK» step saves (legacy `g2wFieldHtml`: «Название или ID кабинета», «ID пикселя / Top.Mail.ru»,
 * «Результат проверки каталога»). */
export function VkField({
  projectId,
  field,
  values,
  disabled,
}: {
  projectId: string;
  field: Field;
  values: VkFields;
  disabled: boolean;
}) {
  const { t } = useTranslation();
  const save = useSaveVk(projectId);
  const value = values[field] ?? '';
  return (
    <div className='flex flex-col gap-1'>
      <TextValue
        label={t(`${k}.${field}`)}
        value={value}
        placeholder={
          field === 'catalog_evidence'
            ? t(`${k}.evidencePlaceholder`)
            : undefined
        }
        multiline={field === 'catalog_evidence'}
        disabled={disabled || save.isPending}
        onSave={(next) => save.mutate({ ...values, [field]: next })}
      />
      {field === 'catalog_evidence' && (
        <small className='text-xs text-ink-muted'>
          {t(`${k}.evidenceNote`)}
        </small>
      )}
      {save.isError && (
        <span className='text-xs text-status-problem'>
          {errorMessage(save.error, t('errors.generic'))}
        </span>
      )}
    </div>
  );
}

/** «Каталог Tilda → VK нужен?» and «Причина «Не требуется»» above section 5 (legacy `g2VkCatalogFieldsHtml`). */
export function VkCatalogFields({
  projectId,
  values,
  disabled,
}: {
  projectId: string;
  values: VkFields;
  disabled: boolean;
}) {
  const { t } = useTranslation();
  const save = useSaveVk(projectId);
  const busy = disabled || save.isPending;
  return (
    <div className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'>
      <label className='flex flex-col gap-1 text-xs'>
        <span className='text-ink-muted'>{t(`${k}.catalogUse`)}</span>
        <select
          className='w-64 rounded-lg border border-line bg-surface px-2 py-1 text-sm'
          value={values.catalog_use ?? ''}
          disabled={busy}
          onChange={(e) =>
            save.mutate({
              ...values,
              catalog_use: (e.target.value || null) as VkFields['catalog_use'],
            })
          }
        >
          <option value=''>{t(`${k}.catalog.undecided`)}</option>
          <option value='yes'>{t(`${k}.catalog.yes`)}</option>
          <option value='no'>{t(`${k}.catalog.no`)}</option>
        </select>
      </label>
      <TextValue
        label={t(`${k}.catalogReason`)}
        value={values.catalog_reason ?? ''}
        placeholder={t(`${k}.reasonPlaceholder`)}
        disabled={busy}
        onSave={(next) => save.mutate({ ...values, catalog_reason: next })}
      />
      <small className='text-xs text-ink-muted'>{t(`${k}.catalogNote`)}</small>
      {save.isError && (
        <span className='text-xs text-status-problem'>
          {errorMessage(save.error, t('errors.generic'))}
        </span>
      )}
    </div>
  );
}
