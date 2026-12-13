import type { Navigator, Product } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import i18n from '../../i18n';
import { gatesQuery } from '../../lib/api';
import { navTarget } from './navigator-anchors';
import { MissingDetails } from './navigator-missing';
import { type NavigatorState, type Quick, quickKey } from './navigator-store';
import { field, ghostBtn, linkBtn } from './ui';
import { unitTitle } from './unit-title';
import { useOpenTarget } from './use-open-target';
import { quickIndex } from './navigator-quick-model';

const k = 'navigator.quick';

/** «Компания целиком» / «Продукт или услуга целиком» (docs/domain/05 «Quick routes»). */
export function QuickRoute({
  projectId,
  scope,
  state,
  data,
  products,
  set,
}: {
  projectId: string;
  scope: Quick;
  state: NavigatorState;
  data: Navigator | undefined;
  products: Product[];
  set: (change: (s: NavigatorState) => NavigatorState) => void;
}) {
  const { t } = useTranslation();
  const gates = useQuery(gatesQuery);
  const open = useOpenTarget(projectId);
  const productId = scope === 'product' ? state.quickProductId : null;
  const product = products.find((p) => p.id === productId);
  const path =
    scope === 'company'
      ? data?.company_path
      : product
        ? data?.product_path
        : null;
  const qk = quickKey(scope, productId);
  const title = (
    gate: Parameters<typeof unitTitle>[2],
    key: string,
    own?: string | null,
  ) => unitTitle(t, (x) => i18n.exists(x), gate, key, own, scope === 'product');
  const gateLabel = (slug: string) => {
    const def = gates.data?.find((g) => g.slug === slug);
    return def
      ? t(`${k}.gateLabel`, { n: def.display_number, title: def.title })
      : slug;
  };
  const close = () => set((s) => ({ ...s, view: s.active ? 'route' : 'form' }));

  const header = (
    <div className='flex items-start justify-between gap-2'>
      <strong className='text-sm'>
        {scope === 'company'
          ? t('navigator.levels.company')
          : (product?.name ?? t(`${k}.product`))}
      </strong>
      <button type='button' className={linkBtn} onClick={close}>
        {t(`${k}.close`)}
      </button>
    </div>
  );
  const picker = scope === 'product' && (
    <label className='flex flex-col gap-1'>
      <span className='font-medium text-ink-muted'>
        {t('navigator.form.product')}
      </span>
      <select
        className={field}
        value={product ? product.id : ''}
        onChange={(e) =>
          set((s) => ({ ...s, quickProductId: e.target.value || null }))
        }
      >
        <option value=''>{t('navigator.form.chooseProduct')}</option>
        {products.map((p) => (
          <option key={p.id} value={p.id}>
            {p.name}
          </option>
        ))}
      </select>
    </label>
  );
  if (!path)
    return (
      <div className='flex flex-col gap-2 text-xs'>
        {header}
        {picker}
        <p className='text-ink-muted'>
          {scope === 'product' && !product ? t(`${k}.pickProduct`) : '…'}
        </p>
      </div>
    );

  const index = quickIndex(path, state.quick[qk]);
  const current = path.steps[index];
  const finished = path.total > 0 && path.done === path.total;
  const level = scope === 'product' ? 'product' : 'company';
  const go = (i: number) => {
    const s = path.steps[i];
    if (s)
      set((st) => ({
        ...st,
        quick: { ...st.quick, [qk]: `${s.gate}:${s.key}` },
      }));
  };
  const openStep = (i: number) => {
    const s = path.steps[i];
    const target = s && navTarget(s.gate, s.key, level, productId);
    go(i);
    if (target) void open(target);
  };
  const { next, currentTarget, missing } = quickRouteLinks(
    path,
    current,
    finished,
    scope,
    productId,
    data,
  );

  return (
    <div className='flex flex-col gap-2.5 text-xs'>
      {header}
      {picker}
      <QuickRouteProgress
        current={current}
        openStep={openStep}
        index={index}
        title={title}
        path={path}
        finished={finished}
        gateLabel={gateLabel}
        missing={missing}
        qk={qk}
        currentTarget={currentTarget}
        open={open}
      />
      <RememberedDetails
        preference='navigator-quick:QuickRoute'
        className='rounded-md border border-line bg-surface px-2 py-1.5'
      >
        <summary className='cursor-pointer font-medium'>
          {t('navigator.route.howCounted')}
        </summary>
        <p className='mt-1.5 text-ink-muted'>
          {t(`${k}.howCountedText`, { percent: path.launch_readiness })}
        </p>
      </RememberedDetails>
      <QuickRouteNavigation
        next={next}
        path={path}
        openStep={openStep}
        title={title}
        current={current}
        index={index}
        go={go}
        set={set}
        qk={qk}
        scope={scope}
        data={data}
        gateLabel={gateLabel}
      />
    </div>
  );
}

function quickRouteLinks(
  path: NonNullable<Navigator['company_path']>,
  current: NonNullable<Navigator['company_path']>['steps'][number] | undefined,
  finished: boolean,
  scope: Quick,
  productId: string | null,
  data: Navigator | undefined,
) {
  const level = scope === 'product' ? 'product' : 'company';
  const next = path.next != null ? path.steps[path.next] : null;
  const currentTarget = current
    ? navTarget(current.gate, current.key, level, productId)
    : null;
  const missing =
    current && !finished
      ? data?.missing.find(
          (m) =>
            m.gate === current.gate &&
            m.key === current.key &&
            m.product === (scope === 'product'),
        )
      : undefined;

  return { next, currentTarget, missing };
}

function QuickRouteNavigation({
  next,
  path,
  openStep,
  title,
  current,
  index,
  go,
  set,
  qk,
  scope,
  data,
  gateLabel,
}: {
  next:
    NonNullable<Navigator['company_path']>['steps'][number] | null | undefined;
  path: NonNullable<Navigator['company_path']>;
  openStep: (i: number) => void;
  title: (
    gate: Parameters<typeof unitTitle>[2],
    key: string,
    own?: string | null,
  ) => string;
  current: NonNullable<Navigator['company_path']>['steps'][number] | undefined;
  index: number;
  go: (i: number) => void;
  set: (change: (s: NavigatorState) => NavigatorState) => void;
  qk: string;
  scope: string;
  data: Navigator | undefined;
  gateLabel: (slug: string) => string;
}) {
  const { t } = useTranslation();
  return (
    <>
      {next && path.next != null && (
        <div className='flex flex-col gap-1'>
          <span className='text-ink-faint'>{t(`${k}.next`)}</span>
          <button
            type='button'
            className={linkBtn}
            onClick={() => openStep(path.next ?? 0)}
          >
            {title(next.gate, next.key, next.title)} →
          </button>
        </div>
      )}
      {current && (
        <div className='flex gap-1.5'>
          <button
            type='button'
            className={ghostBtn}
            disabled={index === 0}
            onClick={() => go(index - 1)}
          >
            {t('navigator.route.prev')}
          </button>
          <button
            type='button'
            className={ghostBtn}
            disabled={index + 1 >= path.steps.length}
            onClick={() => go(index + 1)}
          >
            {t('navigator.route.next')}
          </button>
          <button
            type='button'
            className={ghostBtn}
            onClick={() =>
              set((s) => ({ ...s, quick: { ...s.quick, [qk]: '' } }))
            }
          >
            {t('navigator.route.current')}
          </button>
        </div>
      )}
      {scope === 'company' && data && data.out_of_scope.length > 0 && (
        <RememberedDetails
          preference='navigator-quick:QuickRouteNavigation'
          className='rounded-md border border-line bg-surface px-2 py-1.5'
        >
          <summary className='cursor-pointer font-medium'>
            {t(`${k}.outOfScope`, { n: data.out_of_scope.length })}
          </summary>
          <p className='mt-1.5 text-ink-muted'>{t(`${k}.outOfScopeText`)}</p>
          <ul className='mt-1 flex list-disc flex-col gap-0.5 pl-4'>
            {data.out_of_scope.map((u) => (
              <li key={`${u.gate}:${u.key}`}>
                {gateLabel(u.gate)} · {title(u.gate, u.key)}
              </li>
            ))}
          </ul>
        </RememberedDetails>
      )}
    </>
  );
}

function QuickRouteProgress({
  current,
  openStep,
  index,
  title,
  path,
  finished,
  gateLabel,
  missing,
  qk,
  currentTarget,
  open,
}: {
  current: NonNullable<Navigator['company_path']>['steps'][number] | undefined;
  openStep: (i: number) => void;
  index: number;
  title: (
    gate: Parameters<typeof unitTitle>[2],
    key: string,
    own?: string | null,
  ) => string;
  path: NonNullable<Navigator['company_path']>;
  finished: boolean;
  gateLabel: (slug: string) => string;
  missing: Navigator['missing'][number] | undefined;
  qk: string;
  currentTarget: ReturnType<typeof navTarget>;
  open: ReturnType<typeof useOpenTarget>;
}) {
  const { t } = useTranslation();
  return (
    <>
      {current ? (
        <>
          <button
            type='button'
            className={`${linkBtn} text-sm font-semibold`}
            onClick={() => openStep(index)}
          >
            {title(current.gate, current.key, current.title)}
          </button>
          <div className='flex items-center justify-between gap-2 text-ink-muted'>
            <span>
              {t(`${k}.step`, { n: index + 1, total: path.steps.length })}
            </span>
            <span className='font-medium'>
              {t(`navigator.status.${current.status}`)}
            </span>
          </div>
        </>
      ) : (
        <p className='text-ink-muted'>{t(`${k}.empty`)}</p>
      )}
      <div className='flex flex-col gap-1'>
        <span className='text-ink-muted'>
          {t(`${k}.progress`, {
            done: path.done,
            total: path.total,
            percent: path.percent,
          })}
        </span>
        <div
          className='h-1 overflow-hidden rounded-full bg-line'
          role='progressbar'
          aria-valuenow={path.percent}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-label={t(`navigator.route.progress`, {
            done: path.done,
            total: path.total,
          })}
        >
          <span
            className='block h-full bg-brand'
            style={{ width: `${path.percent}%` }}
          />
        </div>
      </div>
      {finished ? (
        <strong role='status'>{t(`${k}.finished`)}</strong>
      ) : (
        current && (
          <span className='text-ink-faint'>{gateLabel(current.gate)}</span>
        )
      )}
      {missing && (
        <MissingDetails
          key={`${qk}:${missing.gate}:${missing.key}`}
          missing={missing}
          target={currentTarget}
          open={(target) => void open(target)}
        />
      )}
    </>
  );
}
