import {
  MutationCache,
  QueryClient,
  QueryClientProvider,
} from '@tanstack/react-query';
import { RouterProvider } from '@tanstack/react-router';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { NewVersionGate } from './components/new-version';
import './i18n';
import './styles.css';
import { makeRouter } from './router';

const queryClient: QueryClient = new QueryClient({
  // Any saved change may move a block status: the sidebar gate list («K блоков, прогресс X%») is read again.
  mutationCache: new MutationCache({
    onSuccess: () =>
      queryClient.invalidateQueries({
        predicate: (q) => q.queryKey[2] === 'sidebar',
      }),
  }),
  defaultOptions: {
    queries: { staleTime: 30_000, refetchOnWindowFocus: true },
  },
});
const router = makeRouter(queryClient);

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
      <NewVersionGate />
    </QueryClientProvider>
  </StrictMode>,
);
