import type { NavigatorPathStep } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';

import { navigatorQuery } from '../../lib/api';
import { navTarget } from './navigator-anchors';
import { rememberProductStep, useNavigatorState } from './navigator-store';
import { useOpenTarget } from './use-open-target';

export type ProductSidebar = {
  productId: string;
  /** The steps of «Продукт или услуга целиком» (the product's units). */
  steps: NavigatorPathStep[];
  /** A step click: it becomes the route's current step and its block opens for the product. */
  open: (step: NavigatorPathStep) => void;
};

/** The product-scope sidebar lists (docs/domain/00 «Sidebar block lists»): while the navigator shows «Продукт или
 * услуга целиком» for a product, each gate lists that product's steps instead of the company blocks. `null`: the
 * company lists. */
export function useProductSidebar(
  projectId: string,
  enabled: boolean,
): ProductSidebar | null {
  const state = useNavigatorState(projectId);
  const productId =
    enabled && state.view === 'product' ? state.quickProductId : null;
  const query = useQuery({
    ...navigatorQuery(projectId, productId),
    enabled: productId !== null,
  });
  const open = useOpenTarget(projectId);
  const steps = query.data?.product_path?.steps;
  if (!productId || !steps) return null;
  return {
    productId,
    steps,
    open: (step) => {
      rememberProductStep(projectId, productId, step.gate, step.key);
      const target = navTarget(step.gate, step.key, 'product', productId);
      if (target) void open(target);
    },
  };
}
