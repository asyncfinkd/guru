import type { ProductFoundation } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import {
  Disclosure as RememberedDetails,
  useRememberedDisclosure,
} from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { errorMessage, productFoundationQuery } from '../../lib/api';
import { type Extra, Row, Step } from './company-foundation';
import { jump } from './company-foundation-model';

const filled = (items: Extra[]) => items.filter((x) => x.value);

/** «Стратегическая основа · Продукт/Услуга»: a read-only summary of the selected product's strategy. */
export function ProductFoundationPanel({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const query = useQuery(productFoundationQuery(projectId, productId));
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  if (!query.data) return <Skeleton className='h-24 w-full rounded-xl' />;
  return <Panel data={query.data} />;
}

function Panel({ data }: { data: ProductFoundation }) {
  const { t } = useTranslation();
  const [open, setOpen] = useRememberedDisclosure('product-foundation', false);
  const k = 'startingPoint.productFoundation';
  const src = (key: string) => t(`${k}.sources.${key}`);
  const firstSegment = data.segments[0]?.value;
  const preview = [
    [t(`${k}.preview.jtbd`), data.jtbd[0]?.text],
    [t(`${k}.preview.segment`), firstSegment],
    data.offer.value
      ? [t(`${k}.preview.offer`), data.offer.value]
      : [t(`${k}.preview.usp`), data.usp.value],
  ].filter((r): r is [string, string] => !!r[1]);
  const step = (key: string) => t(`${k}.steps.${key}`);

  return (
    <section
      id='gate0-product-foundation'
      className='flex flex-col gap-3 rounded-xl border border-line bg-surface px-5 py-4'
    >
      <div className='flex flex-wrap items-baseline justify-between gap-2'>
        <strong className='text-sm'>{t(`${k}.title`)}</strong>
        <small className='text-xs text-ink-muted'>{data.product_name}</small>
      </div>
      {preview.length > 0 && (
        <dl className='grid gap-2 sm:grid-cols-3'>
          {preview.map(([label, value]) => (
            <div key={label}>
              <dt className='text-xs text-ink-muted'>{label}</dt>
              <dd className='text-sm'>{value}</dd>
            </div>
          ))}
        </dl>
      )}
      <button
        type='button'
        aria-expanded={open}
        className='self-start text-xs font-medium text-brand hover:underline'
        onClick={() => setOpen(!open)}
      >
        {open
          ? t('startingPoint.foundation.hide')
          : t('startingPoint.foundation.show')}
      </button>
      {open && (
        <div className='flex flex-col gap-4'>
          <Step n={1} title={step('jtbd')}>
            {data.jtbd.length === 0 && (
              <p className='text-xs text-ink-muted'>
                {t(`${k}.choosePrimary`)}
              </p>
            )}
            {data.jtbd.map((j, i) => (
              <RememberedDetails
                preference={`jtbd:${j.id}`}
                key={j.id}
                className='rounded-lg border border-line px-3 py-2'
              >
                <summary className='flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1'>
                  <span className='text-xs text-ink-muted'>
                    {t(j.primary ? `${k}.jtbdPrimary` : `${k}.jtbdAdditional`, {
                      n: i + 1,
                    })}
                  </span>
                  <strong className='text-sm'>{j.text}</strong>
                  <span className='text-xs text-ink-muted'>
                    {t(`${k}.finalCount`, { count: j.final_count })}
                  </span>
                </summary>
                <button
                  type='button'
                  className='mt-2 text-xs font-medium text-brand hover:underline'
                  onClick={() => jump('product')}
                >
                  → {t(`${k}.openJtbd`)}
                </button>
              </RememberedDetails>
            ))}
            {data.jtbd.every((j) => j.final_count === 0) && (
              <p className='text-xs text-ink-muted'>{t(`${k}.noFinal`)}</p>
            )}
          </Step>
          <Step n={2}>
            {data.segments.length ? (
              data.segments.map((sg, i) => (
                <Row
                  key={sg.id}
                  segmentLabel={sg.label}
                  label={
                    data.segments.length === 1
                      ? step('segment')
                      : t(`${k}.segmentN`, { n: i + 1 })
                  }
                  value={sg.value}
                  status={sg.status}
                  extras={filled([
                    { label: t(`${k}.who`), value: sg.who },
                    { label: t(`${k}.need`), value: sg.need },
                  ])}
                  more={{
                    title: t(`${k}.more`),
                    items: filled([
                      { label: t(`${k}.geography`), value: sg.geography },
                      { label: t(`${k}.values`), value: sg.values },
                      { label: t(`${k}.behavior`), value: sg.behavior },
                    ]),
                  }}
                  target='segmentation'
                  source={src('segment')}
                />
              ))
            ) : (
              <Row
                label={step('segment')}
                value=''
                status='not_started'
                target='product'
                source={src('product')}
              />
            )}
          </Step>
          <Step n={3}>
            <Row
              label={step('intent')}
              value={data.intent.value}
              status={data.intent.status}
              extras={
                data.intent.secondary.length
                  ? [
                      {
                        label: t(`${k}.secondary`),
                        value: data.intent.secondary
                          .map((i) => t(`startingPoint.intent.names.${i}`))
                          .join(' · '),
                      },
                    ]
                  : undefined
              }
              target='marketing-system'
              source={src('platform')}
            />
          </Step>
          <Step n={4}>
            <Row
              label={step('usp')}
              value={data.usp.value}
              status={data.usp.status}
              target='product'
              source={src('product')}
            />
          </Step>
          <Step n={5}>
            <Row
              label={step('offer')}
              value={data.offer.value}
              emptyText={t('startingPoint.foundation.offerEmpty')}
              status={data.offer.status}
              ctas={filled([
                {
                  label: t('startingPoint.foundation.cta.primary'),
                  value: data.offer.cta_primary,
                },
                {
                  label: t('startingPoint.foundation.cta.secondary'),
                  value: data.offer.cta_secondary,
                },
                {
                  label: t('startingPoint.foundation.cta.alternative'),
                  value: data.offer.cta_alternative,
                },
              ])}
              target='product'
              source={src('product')}
            />
          </Step>
          <Step n={6}>
            <Row
              label={step('name')}
              value={data.name.value}
              status={data.name.status}
              target='basic-info'
              source={src('passport')}
            />
          </Step>
          <Step n={7}>
            <Row
              label={step('description')}
              value={data.description.value}
              status={data.description.status}
              target='product'
              source={src('description')}
            />
          </Step>
          <Step n={8}>
            <Row
              label={step('landing')}
              value={data.landing.value}
              status={data.landing.status}
              target='marketing-system'
              source={src('platform')}
            />
          </Step>
          <Step n={9}>
            <Row
              label={step('positioning')}
              value={data.positioning.value}
              status={data.positioning.status}
              target={data.positioning.inherited ? 'positioning' : 'product'}
              source={src(data.positioning.inherited ? 'company' : 'product')}
            />
          </Step>
        </div>
      )}
    </section>
  );
}
