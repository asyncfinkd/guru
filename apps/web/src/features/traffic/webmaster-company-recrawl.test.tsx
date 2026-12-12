import type { WebmasterService } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { CompanyWebmasterRecrawl } from './webmaster-company-recrawl';

const { send } = vi.hoisted(() => ({ send: vi.fn() }));

vi.mock('../../lib/api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../lib/api')>();
  return { ...actual, api: { ...actual.api, POST: send } };
});

it('selects individually or in bulk and keeps an outcome for each company URL', async () => {
  const pages = ['Каталог', 'О нас', 'Доставка', 'Контакты'].map((name, i) => ({
    name,
    url: `https://site.ru/page-${i}`,
  }));
  const service: WebmasterService = {
    address: 'https://site.ru/',
    connection: {
      source: 'webmaster',
      state: 'connected',
      note: 'confirmed',
      advertiser: '',
      resource: {
        id: 'host',
        name: '',
        owner: '77',
        site: 'https://site.ru/',
        client_login: '',
        campaigns: [],
      },
    },
    done: 0,
    https_confirmed: true,
    pages_current: true,
    sections: [],
    site_target: true,
    status: 'ready',
    total: 5,
    unpublished: [],
    recrawl: { pages, unchecked: 0, batch_size: 3 },
  };
  send.mockImplementation((_path, request: { body: { urls: string[] } }) =>
    Promise.resolve({
      response: new Response(null, { status: 200 }),
      data: {
        results: request.body.urls.map((url) =>
          url === 'https://site.ru/page-0'
            ? {
                url,
                task: { status: 'queued', task_id: 'task' },
                reused: false,
              }
            : { url, error: 'recrawl_quota_exceeded', reused: false },
        ),
      },
    }),
  );
  render(
    <QueryClientProvider client={new QueryClient()}>
      <CompanyWebmasterRecrawl projectId='p' service={service} busy={false} />
    </QueryClientProvider>,
  );
  expect(send).not.toHaveBeenCalled();
  const submit = screen.getByRole('button', { name: 'Отправить на переобход' });
  expect(submit).toBeDisabled();
  fireEvent.click(screen.getByRole('checkbox', { name: 'Каталог' }));
  expect(submit).toBeEnabled();
  fireEvent.click(
    screen.getByRole('checkbox', { name: 'Выбрать все страницы' }),
  );
  fireEvent.click(submit);
  await waitFor(() => expect(send).toHaveBeenCalledTimes(2));
  expect(send.mock.calls.map(([, request]) => request.body)).toEqual([
    { action: 'send', urls: pages.slice(0, 3).map((page) => page.url) },
    { action: 'send', urls: pages.slice(3).map((page) => page.url) },
  ]);
  expect(await screen.findByText('В очереди')).toBeInTheDocument();
  await waitFor(() =>
    expect(screen.getAllByText(/Суточная квота переобхода/)).toHaveLength(3),
  );
});
