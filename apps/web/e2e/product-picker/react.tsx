import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { createRoot } from 'react-dom/client';
import { ProjectDisclosureScope } from '../../src/components/disclosure';
import { ProductPicker } from '../../src/features/starting-point/product-picker';
import '../../src/i18n';
import '../../src/styles.css';

const params = new URLSearchParams(location.search);
const projectId = params.get('project')!;
const userId = params.get('user')!;
const client = new QueryClient({
  defaultOptions: {
    queries: { staleTime: 30_000, refetchOnWindowFocus: true },
  },
});
createRoot(document.getElementById('root')!).render(
  <QueryClientProvider client={client}>
    <main className='mx-auto max-w-3xl px-6 py-10' id='picker-fixture'>
      <ProjectDisclosureScope userId={userId} projectId={projectId}>
        <ProductPicker
          projectId={projectId}
          readiness={(product) =>
            product.name === 'A' ? 'ready' : 'not_started'
          }
          suffix={(product) => (product.name === 'A' ? 'Заполнен' : '')}
        >
          {(selected) => <output id='selected'>{selected?.name ?? ''}</output>}
        </ProductPicker>
      </ProjectDisclosureScope>
    </main>
  </QueryClientProvider>,
);
