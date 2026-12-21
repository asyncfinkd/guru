import type { Schemas } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, expect, it, vi } from 'vitest';

import { ProjectDisclosureScope } from '../../components/disclosure';
import { DirectAdLinks } from './direct-ad-links';

const { get, openTarget } = vi.hoisted(() => ({
  get: vi.fn(),
  openTarget: vi.fn(),
}));

vi.mock('../../lib/api', () => ({
  api: { GET: get },
  errorMessage: () => 'Ошибка соединения',
}));
vi.mock('../navigator/use-open-target', () => ({
  useOpenTarget: () => openTarget,
}));
vi.mock('@tanstack/react-router', () => ({
  Link: ({ children }: { children: ReactNode }) => <span>{children}</span>,
}));

const current: Schemas['DirectAdLinkView'] = {
  candidates: [],
  ads: [
    {
      id: 'local',
      number: 1,
      title: 'Коза',
      outdated: false,
      linked: { registry_id: 'campaign', group_id: '10', ad_id: '20' },
      comparison: {
        ad_id: '20',
        local_revision: 'current',
        observed_at: '2026-12-13T10:00:00Z',
        state: 'current',
        fields: [
          { field: 'title', status: 'matches', local: 'Коза', direct: 'Коза' },
        ],
      },
    },
  ],
};

afterEach(() => {
  cleanup();
  get.mockReset();
  openTarget.mockReset();
});

it('withdraws a current Direct comparison after transport failure until a successful refresh', async () => {
  let failing = false;
  get.mockImplementation(
    async (
      _endpoint: string,
      request: { params: { query: { from_direct?: boolean } } },
    ) => {
      if (failing && request.params.query.from_direct) {
        throw new TypeError('Network request failed');
      }
      return { response: new Response(null, { status: 200 }), data: current };
    },
  );
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  render(
    <QueryClientProvider client={client}>
      <ProjectDisclosureScope userId='journey-user' projectId='journey-project'>
        <DirectAdLinks
          scope={{
            projectId: 'journey-project',
            productId: 'goat',
            placement: 'search',
            group: 'search-group',
          }}
          context='test'
        />
      </ProjectDisclosureScope>
    </QueryClientProvider>,
  );
  const editor = screen.getByRole('button', {
    name: 'Связь с объявлением Директа',
  });
  fireEvent.click(editor);
  fireEvent.click(screen.getByRole('button', { name: 'Сверка страницы' }));
  expect(openTarget).toHaveBeenCalledWith(
    expect.objectContaining({
      productId: 'goat',
      selector: '#g2-product-content-comparison',
    }),
  );
  fireEvent.click(await screen.findByText('Сверка с объявлением № 20'));
  expect(await screen.findByText('Совпадает')).toBeVisible();

  failing = true;
  fireEvent.click(
    screen.getByRole('button', { name: 'Прочитать объявления из Директа' }),
  );
  expect(
    await screen.findByText(
      'Сверку не удалось обновить. Предыдущий результат устарел.',
    ),
  ).toBeVisible();
  expect(screen.queryByText('Совпадает')).not.toBeInTheDocument();

  fireEvent.click(editor);
  fireEvent.click(editor);
  fireEvent.click(await screen.findByText('Сверка с объявлением № 20'));
  expect(
    await screen.findByText(
      'Сверку не удалось обновить. Предыдущий результат устарел.',
    ),
  ).toBeVisible();

  failing = false;
  fireEvent.click(
    screen.getByRole('button', { name: 'Прочитать объявления из Директа' }),
  );
  expect(await screen.findByText('Совпадает')).toBeVisible();
});
