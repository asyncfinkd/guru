import {
  type GateDefinition,
  type SidebarGate,
  type SidebarStep,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link, Outlet, useLocation, useParams } from '@tanstack/react-router';
import { type ReactNode, useId, useState } from 'react';
import { useTranslation } from 'react-i18next';

import {
  DisclosureScope,
  ProjectDisclosureScope,
  useDisclosurePreference,
} from '../components/disclosure';
import { Alert } from '../components/ui';
import {
  reveal,
  stepAnchor,
  stepTitle,
} from '../features/gates/sidebar-anchors';
import { NavigatorPanel } from '../features/navigator/navigator-panel';
import { rememberCompanyStep } from '../features/navigator/navigator-store';
import {
  type ProductSidebar,
  useProductSidebar,
} from '../features/navigator/product-sidebar';
import { unitTitle } from '../features/navigator/unit-title';
import { QuickTask } from '../features/reports/quick-task';
import {
  errorMessage,
  gatesQuery,
  meQuery,
  projectQuery,
  sidebarQuery,
} from '../lib/api';
import { AppHeader } from './app-header';

// The navigator was hidden for a while and is shown again (product owner, 2026-12-06); the flag stays for a quick toggle.
const SHOW_NAVIGATOR = true;

export function ProjectLayout() {
  const { t } = useTranslation();
  const { projectId } = useParams({ from: '/authed/projects/$projectId' });
  const project = useQuery(projectQuery(projectId));
  const gates = useQuery(gatesQuery);
  const navGates = gates.data?.filter((g) => g.in_navigation) ?? [];
  const sidebar = useQuery(sidebarQuery(projectId));
  const productSidebar = useProductSidebar(projectId, SHOW_NAVIGATOR);
  const me = useQuery(meQuery);
  const pathname = useLocation({ select: (location) => location.pathname });
  return (
    <ProjectDisclosureScope userId={me.data?.id} projectId={projectId}>
      <div className='flex min-h-screen flex-col'>
        <AppHeader />
        <div className='flex min-w-0 flex-1 flex-col lg:flex-row'>
          <DisclosureScope name='sidebar'>
            <ProjectNavigationFrame>
              <Link
                to='/'
                className='mb-4 block px-2 text-xs text-ink-muted hover:text-ink'
              >
                ← {t('projects.back')}
              </Link>
              <p className='mb-4 truncate px-2 text-lg font-semibold'>
                {project.data?.name ?? ' '}
              </p>
              <QuickTask projectId={projectId} />
              <Link
                to='/projects/$projectId/passport'
                params={{ projectId }}
                className='mb-6 block rounded-lg px-2 py-2 text-sm text-ink-muted hover:bg-canvas hover:text-ink'
                activeProps={{
                  className: 'bg-brand-soft !text-brand font-medium',
                  'aria-current': 'page',
                }}
              >
                {t('startingPoint.passport.nav')}
              </Link>
              {SHOW_NAVIGATOR && <NavigatorPanel projectId={projectId} />}
              <p className='mb-2 px-2 text-xs font-medium tracking-wide text-ink-faint uppercase'>
                {t('gates.navTitle')}
              </p>
              <nav aria-label={t('gates.navTitle')}>
                <ul className='flex flex-col gap-0.5'>
                  {navGates.map((g) => (
                    <GateLink
                      key={g.slug}
                      gate={g}
                      projectId={projectId}
                      list={sidebar.data?.find((x) => x.slug === g.slug)}
                      product={productSidebar}
                    />
                  ))}
                </ul>
              </nav>
            </ProjectNavigationFrame>
          </DisclosureScope>
          <main className='min-w-0 flex-1 px-4 py-6 sm:px-6 lg:px-10 lg:py-8'>
            {project.isError ? (
              <Alert>{errorMessage(project.error, t('errors.notFound'))}</Alert>
            ) : (
              <DisclosureScope name={pathname}>
                <Outlet />
              </DisclosureScope>
            )}
          </main>
        </div>
      </div>
    </ProjectDisclosureScope>
  );
}

function ProjectNavigationFrame({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  const id = useId();
  const [open, setOpen] = useState(false);
  return (
    <aside className='min-w-0 shrink-0 border-b border-line bg-surface lg:w-72 lg:border-r lg:border-b-0'>
      <button
        type='button'
        className='flex w-full items-center justify-between gap-3 px-4 py-3 text-left text-sm font-medium lg:hidden'
        aria-expanded={open}
        aria-controls={id}
        onClick={() => setOpen(!open)}
      >
        {t('gates.navTitle')}
        <span aria-hidden='true'>{open ? '−' : '+'}</span>
      </button>
      <div
        id={id}
        className={`${open ? 'block' : 'hidden'} max-h-[50svh] overflow-y-auto px-4 py-4 lg:sticky lg:top-0 lg:block lg:max-h-screen lg:py-6`}
      >
        {children}
      </div>
    </aside>
  );
}

/** One line of a gate's block list; `status` `null`: a link without a status dot. */
type SidebarItem = {
  key: string;
  title: string;
  status: SidebarStep['status'] | null;
  onClick: () => void;
};

/** «N. Название · K блоков, прогресс X%» with a disclosure listing the gate's company blocks, or the product's steps
 * while the navigator shows «Продукт или услуга целиком» (docs/domain/00 «Sidebar block lists»). */
function GateLink({
  gate,
  projectId,
  list,
  product,
}: {
  gate: GateDefinition;
  projectId: string;
  list: SidebarGate | undefined;
  product: ProductSidebar | null;
}) {
  const { t, i18n } = useTranslation();
  const name = `${gate.display_number}. ${gate.title}`;
  const company: SidebarItem[] = (list?.steps ?? []).map((step) => {
    const anchor = stepAnchor(gate.slug, step.key);
    return {
      key: step.key,
      title: stepTitle(t, gate.slug, step),
      status: step.status,
      onClick: () => {
        // A sidebar step becomes the navigator's current step (docs/domain/00 «Sidebar block lists»).
        if (SHOW_NAVIGATOR) rememberCompanyStep(projectId, gate.slug, step.key);
        if (anchor) reveal(anchor);
      },
    };
  });
  // Gate 3 also links «Визуализация идей контент-плана · Компания», without a status (as live).
  if (gate.slug === 'implementation' && company.length > 0)
    company.push({
      key: 'visualization',
      title: t('gates.sidebar.visualization'),
      status: null,
      onClick: () => reveal({ id: 'g4-company-visualization' }),
    });
  const [expanded, setExpanded] = useDisclosurePreference<boolean>(
    `gate:${gate.slug}:${product?.productId ?? 'company'}`,
  );
  const steps: SidebarItem[] = product
    ? product.steps
        .filter((s) => s.gate === gate.slug)
        .map((s) => ({
          key: s.key,
          title: unitTitle(
            t,
            (x) => i18n.exists(x),
            s.gate,
            s.key,
            s.title,
            true,
          ),
          status: s.status,
          onClick: () => product.open(s),
        }))
    : company;
  const listId = `sidebar-blocks-${gate.slug}`;
  const showProgress =
    list?.blocks != null &&
    list.progress != null &&
    (gate.slug !== 'reports' || list.blocks > 0);
  const toggleLabel = t(
    expanded ? 'gates.sidebar.hide' : 'gates.sidebar.show',
    { gate: name },
  );
  return (
    <li>
      <div className='relative'>
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId, gateSlug: gate.slug }}
          className='flex items-center gap-3 rounded-lg py-2 pr-10 pl-2 text-sm text-ink-muted hover:bg-canvas hover:text-ink'
          activeProps={{
            className: 'bg-brand-soft !text-brand font-medium',
            'aria-current': 'page',
          }}
        >
          <span className='flex h-6 w-6 shrink-0 items-center justify-center rounded-md border border-line bg-surface text-xs font-semibold tabular-nums'>
            {gate.display_number}
          </span>
          <span className='flex flex-col leading-snug'>
            <span>{gate.title}</span>
            {showProgress && (
              <span className='text-xs font-normal text-ink-faint'>
                {t('startingPoint.gate.progress', {
                  blocks: list.blocks,
                  progress: list.progress,
                })}
              </span>
            )}
          </span>
        </Link>
        {steps.length > 0 && (
          <button
            type='button'
            className='absolute inset-y-0 right-1 my-auto flex h-8 w-8 items-center justify-center rounded-md text-ink-faint hover:bg-canvas hover:text-ink'
            aria-expanded={!!expanded}
            aria-controls={listId}
            aria-label={toggleLabel}
            title={toggleLabel}
            onClick={() => setExpanded(!expanded)}
          >
            <svg
              viewBox='0 0 24 24'
              width='16'
              height='16'
              fill='none'
              stroke='currentColor'
              strokeWidth='2'
              strokeLinecap='round'
              strokeLinejoin='round'
              aria-hidden='true'
              className={`transition-transform motion-reduce:transition-none ${expanded ? 'rotate-90' : ''}`}
            >
              <path d='m9 5 7 7-7 7' />
            </svg>
          </button>
        )}
      </div>
      {steps.length > 0 && (
        <ul
          id={listId}
          hidden={!expanded}
          aria-label={t('gates.sidebar.blocks', { gate: name })}
          className='mt-0.5 mb-1 ml-4 flex flex-col gap-0.5 border-l border-line pl-2'
        >
          {steps.map((step) => {
            const done =
              step.status === 'ready' || step.status === 'not_required';
            return (
              <li key={step.key}>
                <Link
                  to='/projects/$projectId/gates/$gateSlug'
                  params={{ projectId, gateSlug: gate.slug }}
                  onClick={(e) => {
                    // A product step opens through the navigator (the product is selected first).
                    if (product) e.preventDefault();
                    step.onClick();
                  }}
                  title={step.title}
                  className='flex items-start gap-2 rounded-md px-1.5 py-1.5 text-xs leading-snug text-ink-muted hover:bg-canvas hover:text-ink'
                >
                  {step.status === null ? (
                    <span
                      aria-hidden='true'
                      className='mt-0.5 h-2 w-2 shrink-0'
                    />
                  ) : (
                    <span
                      aria-hidden='true'
                      className={`mt-0.5 h-2 w-2 shrink-0 rounded-full border ${
                        done
                          ? 'border-status-ready bg-status-ready'
                          : 'border-ink-faint'
                      }`}
                    />
                  )}
                  <span>
                    {step.title}
                    {step.status !== null && (
                      <span className='sr-only'>
                        {' '}
                        · {t(`startingPoint.status.${step.status}`)}
                      </span>
                    )}
                  </span>
                </Link>
              </li>
            );
          })}
        </ul>
      )}
    </li>
  );
}
