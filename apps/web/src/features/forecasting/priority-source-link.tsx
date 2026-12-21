import type { GateSlug } from '@guru/api-client';
import { useOpenTarget } from '../navigator/use-open-target';
import type { ForecastScope } from './scope';
import { TargetLink, linkCls } from './target-link';
import type { Target } from './targets';

/** Gate 5 has an independent object selector. Set that object's product before opening its saved source. */
export function PrioritySourceLink({
  scope,
  target,
  label,
  className = linkCls,
}: {
  scope: ForecastScope;
  target: Target;
  label: string;
  className?: string;
}) {
  if (
    !scope.product ||
    target === 'passport' ||
    !target.hash ||
    target.gateSlug === 'forecasting' ||
    target.gateSlug === 'evaluation'
  )
    return (
      <TargetLink
        projectId={scope.projectId}
        target={target}
        label={label}
        className={className}
      />
    );
  return (
    <ScopedProductLink
      scope={scope}
      gateSlug={target.gateSlug}
      hash={target.hash}
      label={label}
      className={className}
    />
  );
}

function ScopedProductLink({
  scope,
  gateSlug,
  hash,
  label,
  className,
}: {
  scope: ForecastScope;
  gateSlug: Exclude<Target, 'passport'>['gateSlug'];
  hash: string;
  label: string;
  className: string;
}) {
  const open = useOpenTarget(scope.projectId);
  return (
    <button
      type='button'
      className={className}
      onClick={() =>
        void open({
          page: { gate: gateSlug as GateSlug },
          hash,
          selector: `#${CSS.escape(hash)}`,
          productId: scope.product?.id,
        })
      }
    >
      {label}
    </button>
  );
}
