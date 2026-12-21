import { Link } from '@tanstack/react-router';

import type { Target } from './targets';

export const linkCls =
  'text-sm font-medium text-brand underline-offset-2 hover:underline';

/** A link to a Gate 5 source: the passport or a gate page and anchor. */
export function TargetLink({
  projectId,
  target,
  label,
  className = linkCls,
}: {
  projectId: string;
  target: Target;
  label: string;
  className?: string;
}) {
  if (target === 'passport')
    return (
      <Link
        to='/projects/$projectId/passport'
        params={{ projectId }}
        className={className}
      >
        {label}
      </Link>
    );
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId, gateSlug: target.gateSlug }}
      hash={target.hash}
      className={className}
    >
      {label}
    </Link>
  );
}
