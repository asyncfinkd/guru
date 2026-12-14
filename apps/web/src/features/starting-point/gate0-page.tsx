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
import { WorkflowGroup } from '../gates/workflow-group';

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

const COMPANY_BLOCKS = {
  'basic-info': BasicInfo,
  'project-goal': ProjectGoalBlock,
  'brand-purpose': BrandPurposeBlock,
  segmentation: SegmentationBlock,
  positioning: PositioningBlock,
  usp: UspBlock,
  offer: OffersBlock,
  'keyword-foundation': KeywordFoundationBlock,
  'marketing-system': MarketingSystemBlock,
};

const COMPANY_GROUPS = [
  { title: 'baseline', keys: ['basic-info', 'project-goal', 'brand-purpose'] },
  {
    title: 'audienceOffer',
    keys: ['segmentation', 'positioning', 'usp', 'offer', 'keyword-foundation'],
  },
  { title: 'infrastructure', keys: ['marketing-system'] },
];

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
      <div className='flex min-w-0 flex-col gap-4'>
        {COMPANY_GROUPS.map(({ title, keys }) => (
          <WorkflowGroup
            key={title}
            title={t(`gates.workflow.${title}`)}
            scope='company'
          >
            {title === 'audienceOffer' && (
              <CompanyFoundationPanel projectId={projectId} />
            )}
            {status.blocks
              .filter(
                (block) =>
                  block.scope === 'company' && keys.includes(block.key),
              )
              .map((block) => {
                const Content =
                  COMPANY_BLOCKS[block.key as keyof typeof COMPANY_BLOCKS];
                return (
                  <Block
                    key={block.key}
                    id={blockAnchor(block.key)}
                    storageKey={`${projectId}:starting-point:${block.key}`}
                    title={t(`startingPoint.blocks.${block.key}`)}
                    status={block.status}
                  >
                    <Content projectId={projectId} />
                  </Block>
                );
              })}
          </WorkflowGroup>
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
          <div className='mt-2 flex min-w-0 flex-col gap-4'>
            <WorkflowGroup title={t('gates.workflow.baseline')} scope='product'>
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
              {selected && (
                <ProductGoalSection
                  key={selected.id}
                  projectId={projectId}
                  productId={selected.id}
                />
              )}
            </WorkflowGroup>
            {selected && (
              <WorkflowGroup
                title={t('gates.workflow.audienceOffer')}
                scope='product'
              >
                <ProductFoundationPanel
                  key={selected.id}
                  projectId={projectId}
                  productId={selected.id}
                />
              </WorkflowGroup>
            )}
          </div>
        )}
      </ProductPicker>
    </section>
  );
}
