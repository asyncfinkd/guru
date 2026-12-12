import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';

import { api, catalogQuery, productSelectionQuery } from '../../lib/api';
import { type NavTarget, revealTarget } from './navigator-anchors';

/** Event the shared product selector listens to when the navigator chooses a product for it. */
export const PRODUCT_SELECTION_EVENT = 'guru:product-selection';
export type ProductSelectionDetail = {
  categoryId: string | null;
  productId: string;
};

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
  return async (target: NavTarget) => {
    if (target.productId) {
      const product = catalog.data?.products.find(
        (p) => p.id === target.productId,
      );
      if (product) {
        if ('gate' in target.page && target.page.gate === 'forecasting')
          forecastProduct = product.id;
        const categoryId = product.primary_category_id ?? null;
        const { data } = await api.PUT('/api/projects/{id}/product-selection', {
          params: { path: { id: projectId } },
          body: {
            category_id: categoryId,
            uncategorized: categoryId === null,
            product_id: product.id,
          },
        });
        if (data)
          queryClient.setQueryData(
            productSelectionQuery(projectId).queryKey,
            data,
          );
        window.dispatchEvent(
          new CustomEvent<ProductSelectionDetail>(PRODUCT_SELECTION_EVENT, {
            detail: { categoryId: categoryId ?? '', productId: product.id },
          }),
        );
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
      });
    revealTarget(target);
  };
}
