import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';

import { catalogQuery } from '../../lib/api';
import {
  productSelectionMutationKey,
  useSaveProductSelection,
} from '../../lib/product-selection';
import { type NavTarget, revealTarget } from './navigator-anchors';

export const PRODUCT_SELECTION_EVENT = 'guru:product-selection';

/** The product the navigator opened Gate 5 «Объект анализа» with: its page keeps its own scope, so it takes this
 * when it mounts (and on `PRODUCT_SELECTION_EVENT` while mounted). */
let forecastProduct: string | null = null;
export const peekNavigatorForecastProduct = () => forecastProduct;
export function takeNavigatorForecastProduct(): string | null {
  const id = forecastProduct;
  forecastProduct = null;
  return id;
}

/** Opens a navigator target with the native means: the shared «категория → позиция» selection (for a product
 * block), the gate route, then the block itself (opened, scrolled to, focused). Saves nothing else. */
export function useOpenTarget(projectId: string) {
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const catalog = useQuery(catalogQuery(projectId));
  const saveSelection = useSaveProductSelection(projectId);
  return async (target: NavTarget) => {
    if (target.productId) {
      const product = catalog.data?.products.find(
        (p) => p.id === target.productId,
      );
      if (product) {
        const categoryId = product.primary_category_id ?? null;
        await saveSelection
          .mutateAsync({
            category_id: categoryId,
            uncategorized: categoryId === null,
            product_id: product.id,
          })
          .catch(() => {
            // The route can still be opened when saving the selection fails.
          });
        if (
          queryClient.isMutating({
            mutationKey: productSelectionMutationKey(projectId),
            exact: true,
          })
        )
          return;
        if ('gate' in target.page && target.page.gate === 'forecasting') {
          forecastProduct = product.id;
          window.dispatchEvent(new Event(PRODUCT_SELECTION_EVENT));
        }
        void queryClient.invalidateQueries({
          queryKey: ['project', projectId, 'sidebar'],
        });
      }
    }
    if ('passport' in target.page)
      await navigate({
        to: '/projects/$projectId/passport',
        params: { projectId },
      });
    else
      await navigate({
        to: '/projects/$projectId/gates/$gateSlug',
        params: { projectId, gateSlug: target.page.gate },
        hash: target.hash,
      });
    revealTarget(target);
  };
}
