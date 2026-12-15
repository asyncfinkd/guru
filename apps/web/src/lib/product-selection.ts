import { type ProductSelection, unwrap } from '@guru/api-client';
import {
  useMutation,
  useMutationState,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import { api, productSelectionQuery } from './api';

export const productSelectionMutationKey = (projectId: string) =>
  ['project', projectId, 'save-product-selection'] as const;

export function useSaveProductSelection(projectId: string) {
  const client = useQueryClient();
  const mutationKey = productSelectionMutationKey(projectId);
  const { queryKey } = productSelectionQuery(projectId);

  return useMutation({
    mutationKey,
    scope: { id: JSON.stringify(mutationKey) },
    mutationFn: (body: ProductSelection) =>
      unwrap(
        api.PUT('/api/projects/{id}/product-selection', {
          params: { path: { id: projectId } },
          body,
        }),
      ),
    onSuccess: async (selection) => {
      await client.cancelQueries({ queryKey, exact: true });
      client.setQueryData(queryKey, selection);
    },
  });
}

export function useSelectedProduct(projectId: string) {
  const saved = useQuery(productSelectionQuery(projectId));
  const pending = useMutationState({
    filters: {
      mutationKey: productSelectionMutationKey(projectId),
      exact: true,
      status: 'pending',
    },
    select: (mutation) => mutation.state.variables as ProductSelection,
  });

  // Scoped saves reach the server in order. All gates show the latest choice
  // immediately, even while an earlier save is still in flight.
  const latest = pending.at(-1);
  return { data: latest ?? saved.data, isPending: !latest && saved.isPending };
}
