import type { BlockStatus } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

const pillStyles: Record<BlockStatus, string> = {
  not_started: 'border-line text-ink-muted',
  in_progress: 'border-status-work/40 text-status-work',
  ready: 'border-status-ready/40 text-status-ready',
  problem: 'border-status-problem/40 text-status-problem',
  not_required: 'border-line text-ink-faint',
};

export function StatusPill({
  status,
  label,
}: {
  status: BlockStatus;
  label?: string;
}) {
  const { t } = useTranslation();
  return (
    <span
      className={`shrink-0 rounded-full border px-2 py-0.5 text-xs font-medium ${pillStyles[status]}`}
    >
      {label ?? t(`startingPoint.status.${status}`)}
    </span>
  );
}
