import type { GateDefinition } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { Card } from '../../components/ui';
import { CompanyFoundationPanel } from '../starting-point/company-foundation';
import {
  blockAnchor,
  jump,
  setJumpFallback,
} from '../starting-point/company-foundation-model';
import { LazyDetails } from '../starting-point/lazy-details';
import { ProductFoundationPanel } from '../starting-point/product-foundation';
import { ProductPicker } from '../starting-point/product-picker';
import { StatusPill } from '../starting-point/status-pill';
import { CompanyComparisonBlock } from './company-comparison';
import { companyComparisonQuery } from './company-comparison-model';
import { CompanyDemandBlock } from './company-demand';
import { companyDemandQuery } from './company-demand-model';
import { AuditPill, SiteAuditBlock } from './site-audit';
import { siteAuditQuery } from './site-audit-model';
import { ProductCardBlock } from './site-audit-product';
import { ServicePageBlock } from './site-audit-service';
import { ProductComparisonBlock } from './product-comparison';
import { ProductDemandBlock } from './product-demand';
import { AUDIENCE_ANCHOR, TargetAudienceBlock } from './target-audience';
import { targetAudienceQuery } from './target-audience-model';
import { UnitEconomicsBlock } from './unit-economics';
import { GateExports } from '../gates/gate-exports';

/** Gate 1 «Аналитика» (docs/domain/01-gates-0-2.md «Gate 1»), blocks in live order. */
export function Gate1Page({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const navigate = useNavigate();

  // «→ Gate 0 · …» links of the foundation panel open that block on the Gate 0 page.
  useEffect(
    () =>
      setJumpFallback((key) => {
        void navigate({
          to: '/projects/$projectId/gates/$gateSlug',
          params: { projectId, gateSlug: 'starting-point' },
        }).then(() => {
          const until = Date.now() + 5000;
          const tick = () => {
            // Wait for the page to settle (router scroll reset, blocks above loading) before scrolling.
            if (document.getElementById(blockAnchor(key)))
              setTimeout(() => jump(key), 400);
            else if (Date.now() < until) requestAnimationFrame(tick);
          };
          tick();
        });
      }),
    [navigate, projectId],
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
      <section>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>
            {t('analytics.gate.company')}
          </h2>
          <p className='mt-1 text-sm text-ink-muted'>
            {t('analytics.gate.companyLead')}
          </p>
        </div>
        <div className='flex flex-col gap-2'>
          <CompanyFoundationPanel projectId={projectId} />
          <DemandBlock projectId={projectId} />
          <ComparisonBlock projectId={projectId} />
          <AudienceBlock projectId={projectId} />
          <AuditBlock projectId={projectId} />
        </div>
      </section>
      <section>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>
            {t('analytics.gate.product')}
          </h2>
          <p className='mt-1 text-sm text-ink-muted'>
            {t('analytics.gate.productLead')}
          </p>
        </div>
        <ProductPicker
          projectId={projectId}
          readiness={() => 'not_started'}
          suffix={() => t('startingPoint.gate.productMissing')}
        >
          {(selected) =>
            selected && (
              <div className='mt-2 flex flex-col gap-2'>
                <ProductFoundationPanel
                  key={selected.id}
                  projectId={projectId}
                  productId={selected.id}
                />
                <ServicePageBlock
                  key={`service-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                  name={selected.name}
                />
                <ProductCardBlock
                  key={`card-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                  name={selected.name}
                />
                <ProductDemandBlock
                  key={`demand-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                />
                <ProductComparisonBlock
                  key={`comparison-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                />
                <UnitEconomicsBlock
                  key={`unit-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                />
                <Card className='px-6 py-6'>
                  <p className='text-sm text-ink-muted'>
                    {t('analytics.gate.notBuilt')}
                  </p>
                </Card>
              </div>
            )
          }
        </ProductPicker>
      </section>
    </div>
  );
}

function DemandBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const demand = useQuery(companyDemandQuery(projectId));
  return (
    <LazyDetails
      id='analytics-company-demand'
      storageKey={`${projectId}:analytics:company-demand`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='border-t border-line px-5 py-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='flex flex-col'>
            <span className='text-sm font-medium'>
              {t('analytics.blocks.company-demand')}
            </span>
            {demand.data && (
              <small className='text-xs text-ink-muted'>
                {demand.data.progress}
              </small>
            )}
          </span>
          {demand.data && <StatusPill status={demand.data.status} />}
        </summary>
      }
    >
      <CompanyDemandBlock projectId={projectId} />
    </LazyDetails>
  );
}

function ComparisonBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const comparison = useQuery(companyComparisonQuery(projectId));
  const data = comparison.data;
  const k = 'analytics.comparison';
  return (
    <LazyDetails
      id='analytics-company-comparison'
      storageKey={`${projectId}:analytics:company-comparison`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='border-t border-line px-5 py-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='flex flex-col gap-0.5'>
            <span className='text-sm font-medium'>
              {t('analytics.blocks.company-comparison')}
            </span>
            {data && (
              <small className='text-xs text-ink-muted'>
                {t(`${k}.scope`, { name: data.own.name })}
              </small>
            )}
            <small className='text-xs text-ink-muted'>{t(`${k}.hint`)}</small>
            {data && (
              <small className='text-xs text-ink-muted'>
                {data.total > 0 &&
                  t(`${k}.answers`, { filled: data.filled, total: data.total })}
                {t(`${k}.columnsCount`, { count: data.competitors.length })}
              </small>
            )}
          </span>
          {data && data.total > 0 && <StatusPill status={data.status} />}
        </summary>
      }
    >
      <CompanyComparisonBlock projectId={projectId} />
    </LazyDetails>
  );
}

function AudienceBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const audience = useQuery(targetAudienceQuery(projectId));
  const data = audience.data;
  return (
    <LazyDetails
      id={AUDIENCE_ANCHOR}
      storageKey={`${projectId}:analytics:target-audience`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='border-t border-line px-5 py-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='flex flex-col gap-0.5'>
            <span className='text-sm font-medium'>
              {t('analytics.blocks.target-audience')}
            </span>
            <small className='text-xs text-ink-muted'>
              {t('analytics.audience.lead')}
            </small>
          </span>
          {data && (
            <span className='flex items-center gap-2'>
              <StatusPill status={data.status} />
              <small className='text-xs text-ink-muted'>
                {data.filled}/{data.total}
              </small>
            </span>
          )}
        </summary>
      }
    >
      <TargetAudienceBlock projectId={projectId} />
    </LazyDetails>
  );
}

function AuditBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const audit = useQuery(siteAuditQuery(projectId));
  const data = audit.data;
  const k = 'analytics.siteAudit';
  return (
    <LazyDetails
      id='site-audit'
      storageKey={`${projectId}:analytics:site-audit`}
      anchor='site-audit'
      className='rounded-xl border border-line bg-surface'
      bodyClassName='border-t border-line px-5 py-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='flex flex-col gap-0.5'>
            <span className='text-sm font-medium'>
              {t('analytics.blocks.site-audit')}
            </span>
            {data && (
              <small className='text-xs text-ink-muted'>
                {t(`${k}.progress`, {
                  ready: data.ready,
                  included: data.included,
                })}
                {data.excluded > 0 &&
                  t(`${k}.excluded`, { excluded: data.excluded })}
              </small>
            )}
          </span>
          {data && <AuditPill status={data.status} />}
        </summary>
      }
    >
      <SiteAuditBlock projectId={projectId} />
    </LazyDetails>
  );
}
