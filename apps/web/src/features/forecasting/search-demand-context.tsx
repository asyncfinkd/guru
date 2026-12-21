import type { Schemas } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import { companyDemandQuery } from '../analytics/company-demand-model';
import { productDemandQuery } from '../analytics/product-demand-model';
import { FrequencyReadout } from '../analytics/wordstat-frequency';
import type { ForecastScope } from './scope';
import { TargetLink } from './target-link';

const k = 'forecasting.priority';
type Phrase = Pick<
  Schemas['DemandRow'],
  'phrase' | 'key' | 'frequency' | 'intent' | 'relevance'
>;

export function SearchDemandContext({ scope }: { scope: ForecastScope }) {
  const company = useQuery({
    ...companyDemandQuery(scope.projectId),
    enabled: !scope.product,
  });
  const product = useQuery({
    ...productDemandQuery(scope.projectId, scope.product?.id ?? ''),
    enabled: !!scope.product,
  });
  const { t } = useTranslation();
  const rows: Phrase[] = scope.product
    ? (product.data?.phrases ?? []).filter((row) => !row.not_relevant)
    : (company.data?.rows ?? []);
  const observations = rows
    .filter(
      (row) =>
        row.frequency &&
        ['high', 'medium'].some((rating) => rating === row.relevance),
    )
    .slice(0, 3);
  return (
    <section className='mt-3 space-y-2'>
      <h4 className='font-medium'>{t(`${k}.searchDemand`)}</h4>
      {!observations.length && <p>{t(`${k}.searchDemandUnknown`)}</p>}
      {observations.map((row) => (
        <div key={row.key} className='rounded border border-line p-2'>
          <p className='font-medium'>{row.phrase}</p>
          <FrequencyReadout
            frequency={row.frequency}
            intent={row.intent}
            relevance={row.relevance}
          />
        </div>
      ))}
      <p className='text-ink-muted'>{t(`${k}.searchDemandHint`)}</p>
      <TargetLink
        projectId={scope.projectId}
        target={{
          gateSlug: 'analytics',
          hash: scope.product
            ? 'product-demand-block'
            : 'analytics-company-demand',
        }}
        label={t('forecasting.funnel.sourceLink')}
      />
    </section>
  );
}
