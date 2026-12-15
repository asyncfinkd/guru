import type { EvalImportResult, SidebarGate } from '@guru/api-client';
import {
  QueryClient,
  QueryClientProvider,
  QueryObserver,
} from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';

import { navigatorQuery, sidebarQuery } from '../../lib/api';
import { aladdinQuery, forecastQuery } from '../forecasting/scope';
import { commitImport, evaluationDataQuery } from './import-api';
import { ImportFlow } from './import-dialog';

const projectId = 'project';
const product = { id: 'product', name: 'Product' };
const fileName = 'direct.csv';
const previewPath = '/api/projects/project/evaluation/imports/preview';
const importPath = '/api/projects/project/evaluation/imports';
const sidebar = sidebarQuery(projectId);
const navigator = navigatorQuery(projectId, product.id);
const forecast = forecastQuery({ projectId, product });
const sidebarData = (ready: boolean): SidebarGate[] => [
  {
    slug: 'evaluation',
    blocks: 6,
    progress: ready ? 17 : 0,
    steps: [{ key: 'setup', status: ready ? 'ready' : 'not_started' }],
  },
];
const evaluation = evaluationDataQuery(projectId, product.id);
const dependentKeys = [
  sidebar.queryKey,
  navigatorQuery(projectId, null).queryKey,
  navigatorQuery(projectId, product.id).queryKey,
  forecastQuery({ projectId, product: null }).queryKey,
  forecastQuery({ projectId, product }).queryKey,
  aladdinQuery({ projectId, product }).queryKey,
];
const unrelated = [
  sidebarQuery('other-project').queryKey,
  ['project', projectId, 'site-audit'],
];

function warmCache() {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: 30_000 } },
  });
  for (const key of [evaluation.queryKey, ...dependentKeys, ...unrelated]) {
    client.setQueryData(key, 'before');
  }
  client.setQueryData(sidebar.queryKey, sidebarData(false));
  return client;
}

afterEach(() => vi.restoreAllMocks());

it('refreshes project progress and forecast after a committed upload', async () => {
  const client = warmCache();
  let recorded = false;
  const fetch = vi
    .spyOn(globalThis, 'fetch')
    .mockImplementation(async (request) => {
      if (!(request instanceof Request)) throw new Error('Expected a Request');
      const path = new URL(request.url).pathname;
      if (path === previewPath) {
        return Response.json({
          structure: {
            campaign: { id: '42', name: 'Campaign' },
            counts: {
              rows: 1,
              groups: 1,
              ads: 1,
              phrases: 1,
              landings: 1,
              regions: 0,
            },
            file_name: fileName,
            unchanged: false,
            update: false,
          },
        });
      }
      if (path === importPath) {
        recorded = true;
        return Response.json({
          import_id: 'import',
          campaigns: 1,
          structure: { unchanged: false, changes: 1 },
        } satisfies EvalImportResult);
      }
      if (path === '/api/projects/project/sidebar')
        return Response.json(sidebarData(recorded));
      if (path === '/api/projects/project/navigator')
        return Response.json({ ready: recorded });
      if (path === '/api/projects/project/forecast/products/product')
        return Response.json({ baseline: recorded ? 'new' : 'old' });
      throw new Error(`Unexpected request ${path}`);
    });
  const sidebarView = new QueryObserver(client, sidebar);
  const unsubscribe = sidebarView.subscribe(() => {});
  try {
    expect(sidebarView.getCurrentResult().data).toEqual(sidebarData(false));
    const { container } = render(
      <QueryClientProvider client={client}>
        <ImportFlow
          projectId={projectId}
          entry={null}
          trigger={(pick) => (
            <button type='button' onClick={pick}>
              Choose a file
            </button>
          )}
        />
      </QueryClientProvider>,
    );
    const file = Object.assign(new File(['fixture'], fileName), {
      text: async () => 'Campaign ID,Clicks\n42,1',
    });
    fireEvent.change(container.querySelector('input[type="file"]')!, {
      target: { files: [file] },
    });
    const commit = await screen.findByRole('button', {
      name: 'Импортировать',
      exact: true,
    });
    expect(fetch).toHaveBeenCalledTimes(1);
    expect(client.getQueryState(dependentKeys[1]!)?.isInvalidated).toBe(false);
    fireEvent.click(commit);

    await waitFor(() => {
      expect(sidebarView.getCurrentResult().data).toEqual(sidebarData(true));
      for (const key of [evaluation.queryKey, ...dependentKeys.slice(1)]) {
        expect(client.getQueryState(key)?.isInvalidated).toBe(true);
      }
    });
    for (const key of unrelated)
      expect(client.getQueryState(key)?.isInvalidated).toBe(false);
    expect(await client.fetchQuery(navigator)).toMatchObject({ ready: true });
    expect(await client.fetchQuery(forecast)).toMatchObject({
      baseline: 'new',
    });
  } finally {
    unsubscribe();
    client.clear();
  }
});

it.each([
  {
    import_id: 'failed',
    campaigns: 0,
    failure: { parse: { kind: 'no_headers' } },
  },
  { campaigns: 0, outcome: { kind: 'skipped' } },
] satisfies EvalImportResult[])(
  'keeps dependent reads fresh when no new facts are recorded',
  async (result) => {
    const client = warmCache();
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(Response.json(result));

    await commitImport(client, projectId, {
      file_name: 'search.xlsx',
      sheets: [],
      search_kind: 'queries',
    });
    expect(client.getQueryState(evaluation.queryKey)?.isInvalidated).toBe(true);
    for (const key of dependentKeys) {
      expect(client.getQueryState(key)?.isInvalidated).toBe(false);
    }
    client.clear();
  },
);
