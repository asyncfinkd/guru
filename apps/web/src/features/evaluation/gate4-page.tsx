import { useDisclosurePreference } from '../../components/disclosure';
import type { EvaluationTool, GateDefinition } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useLocation, useNavigate } from '@tanstack/react-router';
import { type ReactNode, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { catalogQuery, errorMessage, projectQuery } from '../../lib/api';
import { useSelectedProduct } from '../../lib/product-selection';
import {
  type ActiveView,
  directRegistryView,
  exactDirectReportTarget,
  reportFactHash,
  recommendationIterationId,
  reportFactView,
  resolveActive,
  sameView,
} from './active-tool';
import { revealTarget } from '../navigator/navigator-anchors';
import { EvaluationPicker } from './evaluation-picker';
import { evaluationToolsQuery } from './import-api';
import { type Ctx, ToolGroups } from './tool-groups';
import { GateExports } from '../gates/gate-exports';
import { exactDirectReportQuery } from './plan-api';
import { ExactDirectReportUnavailable } from './exact-direct-report';

const k = 'evaluation';

function useExactDirectSource(
  projectId: string,
  hash: string,
  savedProduct: string | null,
) {
  const navigate = useNavigate();
  const target = exactDirectReportTarget(hash);
  const query = useQuery(exactDirectReportQuery(projectId, target));
  const report =
    target && query.isSuccess && !query.isFetching ? query.data : null;
  const dismiss = () => {
    if (target)
      void navigate({
        to: '/projects/$projectId/gates/$gateSlug',
        params: { projectId, gateSlug: 'evaluation' },
        hash: '',
        replace: true,
      });
  };
  return {
    target,
    report,
    selectedProduct: report?.page.product_id ?? savedProduct,
    dismiss,
    pending: query.isPending || query.isFetching,
    unavailable: query.isError,
  };
}

function linkedView(
  exact: ReturnType<typeof useExactDirectSource>,
  temporary: ActiveView | null,
): ActiveView | null {
  if (exact.report && exact.target) return exact.target;
  return temporary?.scope === 'product' &&
    temporary.productId !== exact.selectedProduct
    ? null
    : temporary;
}

function ExactSourceNotice({
  projectId,
  exact,
  savedProduct,
}: {
  projectId: string;
  exact: ReturnType<typeof useExactDirectSource>;
  savedProduct: string | null;
}) {
  const { t } = useTranslation();
  if (!exact.target) return null;
  if (exact.pending)
    return (
      <p role='status' className='text-sm text-ink-muted'>
        {t('evaluation.exactReport.loading')}
      </p>
    );
  return exact.unavailable ? (
    <ExactDirectReportUnavailable
      projectId={projectId}
      target={exact.target}
      selectedProduct={savedProduct}
    />
  ) : null;
}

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
  const selection = useSelectedProduct(projectId);
  const hash = useLocation({ select: (location) => location.hash });
  const savedProduct =
    catalog.data?.products.find((p) => p.id === selection.data?.product_id)
      ?.id ?? null;
  const exact = useExactDirectSource(projectId, hash, savedProduct);
  const {
    target: exactTarget,
    report: exactReport,
    selectedProduct,
    dismiss: dismissExact,
  } = exact;
  const tools = useQuery(evaluationToolsQuery(projectId, selectedProduct));
  type ToolChoice = { view: ActiveView; closed: boolean };
  const [company, saveCompany] = useDisclosurePreference<ToolChoice>(
    'company-active-tool',
  );
  const [product, saveProduct] = useDisclosurePreference<ToolChoice>(
    `product-active-tool:${selectedProduct ?? 'none'}`,
  );
  const [scopeChoice, saveScope] =
    useDisclosurePreference<ActiveView['scope']>('active-tool-scope');
  const [temporary, setTemporary] = useState(() =>
    exactTarget ? null : (reportFactView(hash) ?? directRegistryView(hash)),
  );
  useEffect(() => {
    const source = reportFactView(hash);
    if (exactDirectReportTarget(hash) && !exactReport) return;
    if (
      !source ||
      (source.scope === 'product' && source.productId !== selectedProduct)
    )
      return;
    const parent = reportFactHash(source.tool, source.productId);
    const fragment = window.location.hash.slice(1);
    const iteration = recommendationIterationId(hash);
    revealTarget({
      selector: iteration
        ? `#${CSS.escape(`evaluation-iteration-${iteration}`)}`
        : `#${CSS.escape(fragment || hash)}, #${CSS.escape(hash)}`,
      parent: `#${CSS.escape(parent)}`,
    });
  }, [hash, selectedProduct, exactReport]);
  const choice =
    scopeChoice === 'product' && selectedProduct ? product : company;
  const target = linkedView(exact, temporary);
  const active = tools.data
    ? resolveActive(
        target ?? choice?.view ?? null,
        selectedProduct,
        tools.data.company,
        tools.data.product,
      )
    : null;
  const closed =
    target === null && !!choice?.closed && sameView(active, choice.view);
  const ctxOf = (scope: Ctx['scope']): Ctx => {
    const productId = scope.kind === 'product' ? scope.id : '';
    const viewOf = (tool: EvaluationTool): ActiveView => ({
      scope: scope.kind,
      productId,
      tool,
    });
    const mine =
      active && active.scope === scope.kind && active.productId === productId
        ? active.tool
        : null;
    return {
      projectId,
      scope,
      active: mine,
      activeOpen: !closed && (!exactTarget || !!exactReport),
      exactReport:
        exactReport &&
        (exactReport.page.product_id ?? null) ===
          (scope.kind === 'product' ? scope.id : null)
          ? exactReport
          : undefined,
      exactHash: exactReport ? hash : undefined,
      onSelect: (tool: EvaluationTool) => {
        const view = viewOf(tool);
        const next = {
          view,
          closed: !exactTarget && sameView(active, view) && !closed,
        };
        dismissExact();
        setTemporary(null);
        saveScope(scope.kind);
        if (scope.kind === 'company') saveCompany(next);
        else saveProduct(next);
      },
      onReveal: (tool: EvaluationTool) => setTemporary(viewOf(tool)),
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
      <ExactSourceNotice
        projectId={projectId}
        exact={exact}
        savedProduct={savedProduct}
      />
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
        <EvaluationPicker
          projectId={projectId}
          targetProductId={exactReport?.page.product_id ?? undefined}
          onChoose={dismissExact}
        >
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
