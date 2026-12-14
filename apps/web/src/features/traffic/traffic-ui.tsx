import type {
  TrafficServiceLink,
  TrafficServiceStatus,
} from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { groupProgress, groupStatus, stepAnchor } from './traffic-view';

const k = 'traffic';

const pillStyles: Record<TrafficServiceStatus, string> = {
  not_started: 'border-line text-ink-muted',
  in_progress: 'border-status-work/40 text-status-work',
  ready: 'border-status-ready/40 text-status-ready',
  problem: 'border-status-problem/40 text-status-problem',
  not_needed: 'border-line text-ink-faint',
  recheck: 'border-status-work/40 text-status-work',
};

export function Pill({
  status,
  label,
}: {
  status: TrafficServiceStatus;
  label?: string;
}) {
  const { t } = useTranslation();
  return (
    <span
      className={`shrink-0 rounded-full border px-2 py-0.5 text-xs font-medium ${pillStyles[status]}`}
    >
      {label ?? t(`${k}.status.${status}`)}
    </span>
  );
}

export function ReadinessGroupSummary({
  title,
  services,
  description,
}: {
  title: string;
  services: { status: TrafficServiceStatus }[];
  description?: string;
}) {
  const { t } = useTranslation();
  const { ready, total } = groupProgress(services);
  return (
    <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-2 px-5 py-4'>
      <span className='flex flex-col gap-0.5'>
        <span className='text-sm font-semibold'>{title}</span>
        {description && (
          <small className='text-xs text-ink-muted'>{description}</small>
        )}
      </span>
      <span className='flex flex-wrap items-center gap-2'>
        <Pill status={groupStatus(services)} />
        <small className='text-xs text-ink-muted'>
          {t('traffic.sectionReadiness', { done: ready, total })}
        </small>
      </span>
    </summary>
  );
}

export function GuideLink({
  link,
  serviceId,
  projectId,
}: {
  link: TrafficServiceLink;
  serviceId: string;
  projectId: string;
}) {
  const cls = 'text-xs font-medium underline underline-offset-2';
  if (link.href)
    return (
      <a
        href={link.href}
        target='_blank'
        rel='noopener noreferrer'
        className={cls}
      >
        {link.label} ↗
      </a>
    );
  if (link.gate0_marketing || link.gate0_platform)
    return (
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'starting-point' }}
        className={cls}
      >
        {link.label}
      </Link>
    );
  if (link.passport)
    return (
      <Link
        to='/projects/$projectId/passport'
        params={{ projectId }}
        className={cls}
      >
        {link.label}
      </Link>
    );
  const target = link.site_check
    ? 'g2-company-domain'
    : link.step
      ? stepAnchor(link.service ?? serviceId, link.step)
      : link.service
        ? `g2-${link.service}`
        : '';
  return (
    <button
      type='button'
      className={cls}
      onClick={() => {
        const el = document.getElementById(target);
        if (!el) return;
        // Open the service, the Google group and the step's guide before scrolling to it.
        for (let p = el.parentElement; p; p = p.parentElement)
          if (p instanceof HTMLDetailsElement) p.open = true;
        const guide = el.querySelector('details');
        if (guide) guide.open = true;
        el.scrollIntoView({ behavior: 'smooth', block: 'center' });
      }}
    >
      {link.label}
    </button>
  );
}
