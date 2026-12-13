import type { ProductPaidTools } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { StatusPill } from '../starting-point/status-pill';
import { DirectLaunchStatus } from './direct-launch-status';
import type { ToolsScope } from './paid-tools-query';
import { Step } from './paid-tools-step';
import { RsyaGroupsStep } from './rsya-groups';
import { RsyaLaunchStep } from './rsya-launch';
import { rk, useRsyaMutations } from './rsya-query';

/**
 * «Яндекс Директ / РСЯ · Продукт/Услуга» (docs/domain/02-gates-3-5.md «Яндекс Директ / РСЯ · Продукт/Услуга»):
 * «1 JTBD и группы» and «2 Запуск». A click on the inner card can seed the first group;
 * restoring or revealing the card only changes what is displayed.
 */
export function RsyaCard({
  scope,
  data,
  subtitle,
}: {
  scope: ToolsScope;
  data: ProductPaidTools;
  subtitle: string;
}) {
  const { t } = useTranslation();
  const r = data.rsya;
  const mutations = useRsyaMutations(scope);
  const error = Object.values(mutations).find((m) => m.error)?.error;
  const seed = (open: boolean) => {
    if (open && r.groups.length === 0 && !mutations.addGroup.isPending)
      mutations.addGroup.mutate(r.available_jtbd[0]?.key ?? '');
  };
  return (
    <RememberedDetails
      id='g4-product-direct-rsya'
      className='rounded-lg border border-line'
      onManualToggle={(card) => seed(card.open)}
    >
      <summary className='flex cursor-pointer items-center justify-between gap-3 px-3 py-2'>
        <span className='flex flex-col'>
          <span className='font-medium'>
            {t('implementation.paidTools.cards.rsya.title')}
          </span>
          <span className='text-xs text-ink-muted'>{subtitle}</span>
        </span>
        <StatusPill status={r.status} label={t(`${rk}.status.${r.status}`)} />
      </summary>
      <div className='flex flex-col gap-4 border-t border-line px-3 py-3'>
        {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
        <Step
          number={1}
          title={t(`${rk}.steps.groups`)}
          meta={t(`${rk}.groupsMeta`, {
            groups: t(`${rk}.groupCount`, { count: r.groups.length }),
            ads: t(`${rk}.adCount`, { count: r.ad_count }),
          })}
          defaultOpen
        >
          <RsyaGroupsStep scope={scope} data={data} mutations={mutations} />
        </Step>
        <Step
          number={2}
          title={t(`${rk}.steps.launch`)}
          meta={t(`${rk}.launchMeta`, {
            ready: r.launch.count.ready,
            total: r.launch.count.total,
          })}
        >
          <DirectLaunchStatus
            scope={{ ...scope, placement: 'rsya' }}
            pageUrl={r.launch.landing_url}
          />
          <RsyaLaunchStep
            data={data}
            mutations={mutations}
            projectId={scope.projectId}
            productId={scope.productId}
          />
        </Step>
      </div>
    </RememberedDetails>
  );
}
