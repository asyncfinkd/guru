import type { Schemas } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Alert, Button, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { materialQuery, saveMaterial } from './creative-material-query';
import { kp, type PlanScope, planKey, planAnchor } from './content-plan-query';
import { MaterialForm } from './creative-material-form';

const k = 'implementation.message.creative';
export function CreativeMaterials({ scope }: { scope: PlanScope }) {
  const { t } = useTranslation();
  const query = useQuery(materialQuery(scope));
  if (query.isPending) return <Skeleton className='h-20' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  return (
    <MaterialList
      key={scope.productId ?? 'company'}
      scope={scope}
      data={query.data}
    />
  );
}

function MaterialList({
  scope,
  data,
}: {
  scope: PlanScope;
  data: Schemas['MaterialPlan'];
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const [adding, setAdding] = useState(false);
  const save = useMutation({
    mutationFn: (body: Schemas['MaterialInput']) => saveMaterial(scope, body),
    onSuccess: (next) => {
      qc.setQueryData(materialQuery(scope).queryKey, next);
      void qc.invalidateQueries({ queryKey: planKey(scope) });
      void qc.invalidateQueries({
        queryKey: ['project', scope.projectId, 'calendar'],
      });
      setAdding(false);
    },
  });
  const creative = data.creative;
  const ready = creative && !creative.stale && data.options.length > 0;
  return (
    <section
      id={`${planAnchor(scope)}-materials`}
      className='flex flex-col gap-3'
    >
      <h4 className='font-semibold'>{t(`${k}.materials`)}</h4>
      {!ready && <p className='text-ink-muted'>{t(`${k}.approveFirst`)}</p>}
      {ready && (
        <Button
          className='self-start'
          type='button'
          onClick={() => setAdding(!adding)}
        >
          {t(`${k}.addMaterial`)}
        </Button>
      )}
      {ready && adding && (
        <MaterialForm
          key={creative.id}
          scope={scope}
          creative={creative}
          options={data.options}
          contextOptions={data.context_options}
          historical={data.historical}
          pending={save.isPending}
          save={save.mutate}
        />
      )}
      {data.materials.map((material) => (
        <details
          key={material.id}
          id={`creative-material-${material.id}`}
          className='rounded-lg border border-line p-3'
        >
          <summary className='cursor-pointer'>
            <strong>{material.content.headline}</strong> ·{' '}
            {t(`${kp}.rows.${material.content.row}.label`)} ·{' '}
            {t(`${kp}.platforms.${material.content.platform}`, {
              defaultValue: t(`calendar.tools.${material.content.platform}`, {
                defaultValue: material.content.platform,
              }),
            })}{' '}
            · {material.date} · {t(`calendar.status.${material.status}`)}
            {(material.content.stage ?? material.recommended_stage) && (
              <>
                {' '}
                ·{' '}
                {t(
                  `implementation.message.stages.${material.content.stage ?? material.recommended_stage}.title`,
                )}
              </>
            )}
            {material.stale && (
              <span className='text-status-problem'> · {t(`${k}.stale`)}</span>
            )}
          </summary>
          <div className='mt-3 flex flex-col gap-2'>
            {ready && (
              <MaterialForm
                key={`${material.revision}:${creative.id}`}
                material={material}
                scope={scope}
                creative={creative}
                options={data.options}
                contextOptions={data.context_options}
                historical={[]}
                pending={save.isPending}
                save={save.mutate}
              />
            )}
            {!ready && (
              <>
                <p className='whitespace-pre-wrap'>
                  {material.content.description}
                </p>
                <p>{material.content.call_to_action}</p>
                <a
                  href={material.content.media_url}
                  target='_blank'
                  rel='noreferrer'
                  className='underline'
                >
                  {t(`${k}.openMedia`)}
                </a>
              </>
            )}
          </div>
        </details>
      ))}
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
    </section>
  );
}
