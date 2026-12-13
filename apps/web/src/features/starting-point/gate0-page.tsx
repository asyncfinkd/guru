import type {
  BlockStatus,
  GateDefinition,
  Product,
  StartingPointStatus,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import {
  errorMessage,
  profileQuery,
  projectQuery,
  startingPointStatusQuery,
} from '../../lib/api';
import { LazyDetails } from './lazy-details';
import { BrandPurposeBlock } from './brand-purpose';
import { CompanyFoundationPanel } from './company-foundation';
import { blockAnchor } from './company-foundation-model';
import { KeywordFoundationBlock } from './keywords';
import { MarketingSystemBlock } from './marketing';
import { OffersBlock } from './offers';
import { PositioningBlock } from './positioning';
import { ProductBlock } from './product';
import { ProductFoundationPanel } from './product-foundation';
import { ProductGoalSection } from './product-goal';
import { ProductPicker } from './product-picker';
import { ProjectGoalBlock } from './project-goal';
import { SegmentationBlock } from './segmentation';
import { UspBlock } from './usp';
import {
  BasicInfoSkeleton,
  CompanyBlocksSkeleton,
  ProductPickerSkeleton,
} from './skeletons';
import { StatusPill } from './status-pill';
import { GateExports } from '../gates/gate-exports';

function Block({
  id,
  title,
  status,
  storageKey,
  children,
}: {
  id?: string;
  title: string;
  status: BlockStatus;
  storageKey: string;
  children: ReactNode;
}) {
  return (
    <LazyDetails
      id={id}
      storageKey={storageKey}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='border-t border-line px-5 py-4'
      summary={
        <summary className='flex cursor-pointer items-center justify-between gap-4 px-5 py-4'>
          <span className='text-sm font-medium'>{title}</span>
          <StatusPill status={status} />
        </summary>
      }
    >
      {children}
    </LazyDetails>
  );
}

export function Gate0Page({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const status = useQuery(startingPointStatusQuery(projectId));
  if (status.isError)
    return <Alert>{errorMessage(status.error, t('errors.generic'))}</Alert>;
  return (
    <div className='flex flex-col gap-10'>
      <header>
        <p className='text-sm font-medium text-ink-muted'>
          {t('gates.number', { n: gate.display_number })}
        </p>
        <h1 className='mt-1 text-2xl font-semibold'>{gate.title}</h1>
        <GateExports gate={gate} projectId={projectId} />
        {status.data ? (
          <p className='mt-2 text-sm text-ink-muted'>
            {t('startingPoint.gate.progress', {
              blocks: status.data.blocks.filter((b) => b.counted).length,
              progress: status.data.progress,
            })}
          </p>
        ) : (
          <Skeleton className='mt-2 h-5 w-72' />
        )}
      </header>
      {status.data ? (
        <>
          <CompanySection projectId={projectId} status={status.data} />
          <ProductSection
            key={projectId}
            projectId={projectId}
            status={status.data}
          />
        </>
      ) : (
        <>
          <section>
            <SectionHeader
              title={t('startingPoint.gate.company')}
              lead={t('startingPoint.gate.companyLead')}
            />
            <CompanyBlocksSkeleton />
          </section>
          <section>
            <SectionHeader
              title={t('startingPoint.gate.product')}
              lead={t('startingPoint.gate.productLead')}
            />
            <ProductPickerSkeleton />
          </section>
        </>
      )}
    </div>
  );
}

function SectionHeader({ title, lead }: { title: string; lead: string }) {
  return (
    <div className='mb-4'>
      <h2 className='text-lg font-semibold'>{title}</h2>
      <p className='mt-1 text-sm text-ink-muted'>{lead}</p>
    </div>
  );
}

function CompanySection({
  projectId,
  status,
}: {
  projectId: string;
  status: StartingPointStatus;
}) {
  const { t } = useTranslation();
  return (
    <section>
      <SectionHeader
        title={t('startingPoint.gate.company')}
        lead={t('startingPoint.gate.companyLead')}
      />
      <div className='flex flex-col gap-2'>
        <CompanyFoundationPanel projectId={projectId} />
        {status.blocks
          .filter((b) => b.scope === 'company')
          .map((b) => (
            <Block
              key={b.key}
              id={blockAnchor(b.key)}
              storageKey={`${projectId}:starting-point:${b.key}`}
              title={t(`startingPoint.blocks.${b.key}`)}
              status={b.status}
            >
              {b.key === 'basic-info' ? (
                <BasicInfo projectId={projectId} />
              ) : b.key === 'project-goal' ? (
                <ProjectGoalBlock projectId={projectId} />
              ) : b.key === 'brand-purpose' ? (
                <BrandPurposeBlock projectId={projectId} />
              ) : b.key === 'segmentation' ? (
                <SegmentationBlock projectId={projectId} />
              ) : b.key === 'positioning' ? (
                <PositioningBlock projectId={projectId} />
              ) : b.key === 'usp' ? (
                <UspBlock projectId={projectId} />
              ) : b.key === 'offer' ? (
                <OffersBlock projectId={projectId} />
              ) : b.key === 'keyword-foundation' ? (
                <KeywordFoundationBlock projectId={projectId} />
              ) : b.key === 'marketing-system' ? (
                <MarketingSystemBlock projectId={projectId} />
              ) : (
                <p className='text-sm text-ink-muted'>
                  {t('startingPoint.gate.notBuilt')}
                </p>
              )}
            </Block>
          ))}
      </div>
    </section>
  );
}

function BasicInfo({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const project = useQuery(projectQuery(projectId));
  const profile = useQuery(profileQuery(projectId));
  const rows: [string, string | null | undefined][] = [
    [t('startingPoint.passport.name'), project.data?.name],
    [t('startingPoint.passport.niche'), profile.data?.niche],
    [t('startingPoint.passport.website'), profile.data?.website],
    [t('startingPoint.passport.geography'), profile.data?.geography],
    [t('startingPoint.passport.description'), profile.data?.description],
  ];
  const error = project.error ?? profile.error;
  if (error) return <Alert>{errorMessage(error, t('errors.generic'))}</Alert>;
  return (
    <div className='flex flex-col gap-4'>
      {!project.data || !profile.data ? (
        <BasicInfoSkeleton labels={rows.map(([label]) => label)} />
      ) : (
        <dl className='grid grid-cols-1 gap-x-6 gap-y-3 text-sm sm:grid-cols-[12rem_1fr]'>
          {rows.map(([label, value]) => (
            <div key={label} className='contents'>
              <dt className='text-ink-muted'>{label}</dt>
              <dd className={value ? 'text-ink' : 'text-ink-faint'}>
                {value || t('startingPoint.gate.notSpecified')}
              </dd>
            </div>
          ))}
        </dl>
      )}
      <div>
        <Link
          to='/projects/$projectId/passport'
          params={{ projectId }}
          className='inline-flex h-9 items-center rounded-lg border border-line px-3 text-sm font-medium hover:bg-canvas'
        >
          {t('startingPoint.gate.openPassport')}
        </Link>
      </div>
    </div>
  );
}

function ProductSection({
  projectId,
  status,
}: {
  projectId: string;
  status: StartingPointStatus;
}) {
  const { t } = useTranslation();
  const productBlock = status.blocks.find((b) => b.key === 'product');
  const statusOf = (p: Product): BlockStatus =>
    status.products.find((s) => s.product_id === p.id)?.status ?? 'not_started';
  if (!productBlock) return null;
  return (
    <section>
      <SectionHeader
        title={t('startingPoint.gate.product')}
        lead={t('startingPoint.gate.productLead')}
      />
      <ProductPicker
        projectId={projectId}
        readiness={statusOf}
        suffix={(p) => {
          const s = statusOf(p);
          return s === 'ready'
            ? t('startingPoint.gate.productReady')
            : t(
                `startingPoint.status.${s === 'in_progress' ? 'in_progress' : 'not_started'}`,
              );
        }}
      >
        {(selected, products) => (
          <>
            {selected && (
              <div className='mt-2 flex flex-col gap-2'>
                <ProductGoalSection
                  key={`goal-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                />
                <ProductFoundationPanel
                  key={`foundation-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                />
              </div>
            )}
            <div className='mt-2'>
              <Block
                id={blockAnchor('product')}
                storageKey={`${projectId}:starting-point:product`}
                title={t('startingPoint.blocks.product')}
                status={selected ? statusOf(selected) : 'not_started'}
              >
                {selected ? (
                  <ProductBlock projectId={projectId} product={selected} />
                ) : (
                  <p className='text-sm text-ink-muted'>
                    {products.length
                      ? t('startingPoint.gate.pickProductFirst')
                      : t('startingPoint.gate.addProductFirst')}
                  </p>
                )}
              </Block>
            </div>
          </>
        )}
      </ProductPicker>
    </section>
  );
}
