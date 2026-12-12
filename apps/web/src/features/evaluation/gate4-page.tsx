import type { EvaluationTool, GateDefinition } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import {
  catalogQuery,
  errorMessage,
  productSelectionQuery,
  projectQuery,
} from '../../lib/api';
import {
  type ActiveView,
  resolveActive,
  sameView,
  useSavedActive,
} from './active-tool';
import { EvaluationPicker } from './evaluation-picker';
import { evaluationToolsQuery } from './import-api';
import { type Ctx, ToolGroups } from './tool-groups';
import { GateExports } from '../gates/gate-exports';

const k = 'evaluation';

/** Gate 4 «Оценка и оптимизация» (docs/domain/02-gates-3-5.md «Gate 4 · Live structure»): the company tool groups,
 * then the product section with «Для какого продукта / услуги оцениваем трафик?» and the product's tool groups. One
 * tool of either scope is active and shows its full card (02 «Active tool»). */
export function Gate4Page({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const project = useQuery(projectQuery(projectId));
  const catalog = useQuery(catalogQuery(projectId));
  const selection = useQuery(productSelectionQuery(projectId));
  const selectedProduct =
    catalog.data?.products.find((p) => p.id === selection.data?.product_id)
      ?.id ?? null;
  const tools = useQuery(evaluationToolsQuery(projectId, selectedProduct));
  const [saved, setSaved] = useSavedActive(projectId);
  // The active card is open until its header is clicked again (a click on another tool opens that one).
  const [closed, setClosed] = useState(false);
  const selectedId = selectedProduct;
  const active = tools.data
    ? resolveActive(saved, selectedId, tools.data.company, tools.data.product)
    : null;
  const ctxOf = (scope: Ctx['scope']): Ctx => {
    const productId = scope.kind === 'product' ? scope.id : '';
    const mine =
      active && active.scope === scope.kind && active.productId === productId
        ? active.tool
        : null;
    return {
      projectId,
      scope,
      active: mine,
      activeOpen: !closed,
      onSelect: (tool: EvaluationTool) => {
        const view: ActiveView = { scope: scope.kind, productId, tool };
        if (sameView(active, view) && !closed) return setClosed(true);
        setSaved(view);
        setClosed(false);
      },
    };
  };
  const body = (render: (data: NonNullable<typeof tools.data>) => ReactNode) =>
    tools.isError ? (
      <Alert>{errorMessage(tools.error, t('errors.generic'))}</Alert>
    ) : tools.data ? (
      render(tools.data)
    ) : (
      <Skeleton className='h-40' />
    );
  return (
    <div className='flex flex-col gap-10'>
      <header>
        <p className='text-sm font-medium text-ink-muted'>
          {t('gates.number', { n: gate.display_number })}
        </p>
        <h1 className='mt-1 text-2xl font-semibold'>{gate.title}</h1>
        <GateExports gate={gate} projectId={projectId} />
      </header>
      <section data-gate-scope='company'>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>{t(`${k}.company`)}</h2>
          <p className='mt-1 text-sm text-ink-muted'>{t(`${k}.companyLead`)}</p>
        </div>
        {body((data) => (
          <ToolGroups
            ctx={ctxOf({ kind: 'company', name: project.data?.name ?? '' })}
            catalog={data.company}
          />
        ))}
      </section>
      <section data-gate-scope='product'>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>{t(`${k}.product`)}</h2>
          <p className='mt-1 text-sm text-ink-muted'>{t(`${k}.productLead`)}</p>
        </div>
        <EvaluationPicker projectId={projectId}>
          {(selected) => (
            <div className='mt-4'>
              {selected ? (
                body((data) => (
                  <ToolGroups
                    key={selected.id}
                    ctx={ctxOf({
                      kind: 'product',
                      name: selected.name,
                      id: selected.id,
                    })}
                    catalog={data.product}
                  />
                ))
              ) : (
                <p className='text-sm text-ink-muted'>
                  {t(`${k}.picker.empty`)}
                </p>
              )}
            </div>
          )}
        </EvaluationPicker>
      </section>
    </div>
  );
}
