import {
  Disclosure,
  DisclosureScope,
  useDisclosurePreference,
} from '../../components/disclosure';
import type { GateDefinition, Product } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useLocation } from '@tanstack/react-router';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { catalogQuery, errorMessage } from '../../lib/api';
import { useSaveProductSelection } from '../../lib/product-selection';
import { CompanyCommand } from './company-command';
import { MarketForecastBoundary } from '../analytics/market-assessment';
import { CompanyFunnel } from './company-funnel';
import { ForecastOverview } from './forecast-overview';
import { ForecastHistory, ForecastSources } from './forecast-sources';
import { LearningLoop } from './learning-loop';
import type { ForecastScope } from './scope';
import { GateExports } from '../gates/gate-exports';
import { reveal } from '../gates/sidebar-anchors';
import { WorkflowGroup } from '../gates/workflow-group';
import {
  PRODUCT_SELECTION_EVENT,
  peekNavigatorForecastProduct,
  takeNavigatorForecastProduct,
} from '../navigator/use-open-target';

const k = 'forecasting';

/** The category a product is listed under in «Объект анализа»: its primary one, else «Без категории». */
const categoryOf = (p: Product) => p.primary_category_id ?? '';

/** Gate 5 «Стратегия и прогнозирование» (docs/domain/02-gates-3-5.md «Gate 5»): «Объект анализа», the command panel,
 * «Маркетинговая воронка 5A», «Цикл обучения», «Прогноз и факт» and «Источники» of the company or one product. */
export function Gate5Page({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const [rememberedProduct, rememberProduct] = useDisclosurePreference<
    string | null
  >('forecast-object');
  const [targetProduct, setTargetProduct] = useState<string | null>(
    peekNavigatorForecastProduct,
  );
  useEffect(() => {
    takeNavigatorForecastProduct();
    // The navigator opens a product step of Gate 5 while the page is shown.
    const take = () => {
      const id = takeNavigatorForecastProduct();
      if (id) setTargetProduct(id);
    };
    window.addEventListener(PRODUCT_SELECTION_EVENT, take);
    return () => window.removeEventListener(PRODUCT_SELECTION_EVENT, take);
  }, []);
  const hash = useLocation({ select: (location) => location.hash });
  const catalog = useQuery(catalogQuery(projectId));
  const saveSelection = useSaveProductSelection(projectId);
  const products = catalog.data?.products ?? [];
  const productId = targetProduct ?? rememberedProduct;
  const product = products.find((p) => p.id === productId) ?? null;
  const level = product ? 'product' : 'company';
  useEffect(() => {
    if (hash && !catalog.isPending) reveal({ id: hash });
  }, [hash, product?.id, catalog.isPending]);
  const scope: ForecastScope = {
    projectId,
    product: product && { id: product.id, name: product.name },
  };

  const choose = (value: string) => {
    const next = products.find((p) => p.id === value) ?? null;
    setTargetProduct(null);
    rememberProduct(next?.id ?? null);
    if (!next) return;
    // The product is also the shared selection of the other gates, so «Источник» opens its blocks.
    const category = categoryOf(next);
    saveSelection.mutate({
      category_id: category || null,
      uncategorized: category === '',
      product_id: next.id,
    });
  };

  const groups = [
    ...(catalog.data?.categories ?? []).map((c) => ({
      id: c.id,
      name: c.name,
    })),
    { id: '', name: t('startingPoint.catalog.noCategory') },
  ]
    .map((g) => ({
      ...g,
      products: products.filter((p) => categoryOf(p) === g.id),
    }))
    .filter((g) => g.products.length > 0);

  return (
    <div className='flex min-w-0 flex-col gap-4'>
      <header className='flex flex-wrap items-end justify-between gap-3'>
        <div>
          <p className='text-sm font-medium text-ink-muted'>
            {t('gates.number', { n: gate.display_number })}
          </p>
          <h1 className='mt-1 text-xl font-semibold sm:text-2xl'>
            {gate.title}
          </h1>
        </div>
        <label className='flex flex-col gap-1 text-sm'>
          <span className='text-ink-muted'>{t(`${k}.scope.label`)}</span>
          <select
            aria-label={t(`${k}.scope.label`)}
            className='rounded-lg border border-line bg-surface px-3 py-2 text-sm'
            value={product?.id ?? ''}
            disabled={!catalog.data}
            onChange={(e) => choose(e.target.value)}
          >
            <option value=''>{t(`${k}.company`)}</option>
            {groups.map((g) => (
              <optgroup key={g.id || 'none'} label={g.name}>
                {g.products.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                  </option>
                ))}
              </optgroup>
            ))}
          </select>
        </label>
      </header>
      {catalog.isError && (
        <Alert>{errorMessage(catalog.error, t('errors.generic'))}</Alert>
      )}
      {catalog.isPending ? (
        <Skeleton className='h-48' />
      ) : (
        <DisclosureScope name={product ? `product:${product.id}` : null}>
          <section
            key={product?.id ?? 'company'}
            className='flex min-w-0 flex-col gap-3'
          >
            <ForecastOverview scope={scope} />
            <GateExports gate={gate} projectId={projectId} />
            <WorkflowGroup
              title={t('gates.workflow.forecastInputs')}
              scope={level}
            >
              <Disclosure
                id='forecast-details-inputs'
                scopeChildren={false}
                className='rounded-xl border border-line bg-surface'
              >
                <summary className='cursor-pointer px-4 py-3 text-sm font-semibold'>
                  {t(`${k}.command`)}
                </summary>
                <div className='border-t border-line'>
                  <CompanyCommand scope={scope} />
                  <MarketForecastBoundary
                    projectId={projectId}
                    productId={product?.id}
                  />
                </div>
              </Disclosure>
              <Disclosure
                id='forecast-details-funnel'
                scopeChildren={false}
                className='rounded-xl border border-line bg-surface'
              >
                <summary className='cursor-pointer px-4 py-3 text-sm font-semibold'>
                  {t(`${k}.funnel.title`)}
                </summary>
                <div className='border-t border-line p-3'>
                  <CompanyFunnel scope={scope} />
                </div>
              </Disclosure>
            </WorkflowGroup>
            <WorkflowGroup
              title={t('gates.workflow.forecastDecisions')}
              scope={level}
            >
              <Disclosure
                id='forecast-details-decisions'
                scopeChildren={false}
                className='rounded-xl border border-line bg-surface'
              >
                <summary className='cursor-pointer px-4 py-3 text-sm font-semibold'>
                  {t(`${k}.overview.history`)}
                </summary>
                <div className='flex min-w-0 flex-col gap-3 border-t border-line p-3'>
                  <LearningLoop scope={scope} />
                  <ForecastHistory scope={scope} />
                  <ForecastSources scope={scope} />
                </div>
              </Disclosure>
            </WorkflowGroup>
          </section>
        </DisclosureScope>
      )}
    </div>
  );
}
