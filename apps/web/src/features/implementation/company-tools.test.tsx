import type { CompanyTools } from '@guru/api-client';
import {
  QueryClient,
  QueryClientProvider,
  useQuery,
} from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';

import { ToolGroup } from './company-tools';
import { companyToolsQuery } from './company-tools-model';

const projectId = 'project';
const path = `/api/projects/${projectId}/implementation/tools/service`;

function tools(service: string | null): CompanyTools {
  return {
    groups: [
      {
        group: 'pr',
        tools: [
          {
            tool: 'pr_publications',
            stage: 'aware',
            status: 'not_started',
            choose_service: true,
            service,
          },
        ],
      },
    ],
  };
}

function Fixture() {
  const { data } = useQuery(companyToolsQuery(projectId));
  const group = data?.groups[0];
  return group && <ToolGroup group={group} projectId={projectId} open />;
}

function setup(waitForFirst?: Promise<void>) {
  let saved = tools('Previous provider');
  const writes: { path: string; tool: string; service: string | null }[] = [];
  vi.spyOn(globalThis, 'fetch').mockImplementation(async (request) => {
    if (!(request instanceof Request)) throw new Error('Expected a Request');
    if (request.method === 'GET') return Response.json(saved);
    const body = (await request.json()) as Omit<
      (typeof writes)[number],
      'path'
    >;
    writes.push({ path: new URL(request.url).pathname, ...body });
    if (writes.length === 1) await waitForFirst;
    saved = tools(body.service);
    return Response.json(saved);
  });
  const client = new QueryClient();
  function open() {
    return render(
      <QueryClientProvider client={client}>
        <Fixture />
      </QueryClientProvider>,
    );
  }
  return { client, writes, open };
}

const input = () => screen.getByRole('textbox', { name: 'Сервис' });
const edit = (value: string) =>
  fireEvent.change(input(), { target: { value } });

beforeEach(() => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  );
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it('sends only the newest pending name when leaving the card', async () => {
  const { client, writes, open } = setup();
  const view = open();
  await screen.findByRole('textbox', { name: 'Сервис' });
  edit('Temporary name');
  edit('Final provider');
  expect(client.isMutating()).toBe(0);

  view.unmount();
  expect(client.isMutating()).toBe(1);
  await waitFor(() => {
    expect(client.getQueryData(companyToolsQuery(projectId).queryKey)).toEqual(
      tools('Final provider'),
    );
  });
  expect(writes).toEqual([
    { path, tool: 'pr_publications', service: 'Final provider' },
  ]);
});

it('queues clearing the service behind an ongoing save and avoids resending it on exit', async () => {
  let finishFirst!: () => void;
  const first = new Promise<void>((resolve) => {
    finishFirst = resolve;
  });
  const { client, writes, open } = setup(first);
  const view = open();
  await screen.findByRole('textbox', { name: 'Сервис' });
  edit('New provider');
  await waitFor(() => expect(writes).toHaveLength(1));

  edit(' ');
  await waitFor(() => expect(client.isMutating()).toBe(2));
  expect(writes).toHaveLength(1);
  finishFirst();
  await waitFor(() => {
    expect(client.isMutating()).toBe(0);
    expect(input()).toHaveValue('');
  });
  view.unmount();
  expect(client.isMutating()).toBe(0);
  expect(writes).toEqual([
    { path, tool: 'pr_publications', service: 'New provider' },
    { path, tool: 'pr_publications', service: null },
  ]);
});
