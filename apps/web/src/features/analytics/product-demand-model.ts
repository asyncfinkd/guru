import { queryOptions } from '@tanstack/react-query';
import { unwrap } from '@guru/api-client';
import { api } from '../../lib/api';

export const productDemandQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-demand', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/demand', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

/** Open a page card of the product section (`product-card-block` / `service-page-block`) and bring it into view. */
export function openPage(id: string) {
  const el = document.getElementById(id);
  if (!el) return;
  const card = el.querySelector('details');
  if (card) card.open = true;
  el.scrollIntoView({ behavior: 'smooth', block: 'start' });
}
