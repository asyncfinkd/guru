import type { Schemas } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import type { ReactNode } from 'react';
import { expect, it, vi } from 'vitest';

import { CompanyRsyaCard } from './company-rsya';
import { emptyRsyaAudience } from './rsya-audience-model';
import { companyRsyaQuery } from './company-rsya-model';

const { get, post } = vi.hoisted(() => ({ get: vi.fn(), post: vi.fn() }));
vi.mock('../../lib/api', async (original) => ({
  ...(await original<typeof import('../../lib/api')>()),
  api: { GET: get, POST: post },
}));
vi.mock('../navigator/use-open-target', () => ({
  useOpenTarget: () => vi.fn(),
}));
vi.mock('@tanstack/react-router', () => ({
  Link: ({ hash, children }: { hash: string; children: ReactNode }) => (
    <a href={`#${hash}`}>{children}</a>
  ),
}));

it('keeps live company competitor recommendations separate from the saved audience interests', async () => {
  const projectId = 'project';
  const key = companyRsyaQuery(projectId).queryKey;
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  const sources: Schemas['CompanyRsya'] = {
    groups: [],
    segments: [{ id: 'segment', name: 'Частные покупатели' }],
    pages: [
      {
        key: 'category:page',
        name: 'Коллекции',
        url: 'https://k-apple.ru/kollekcii',
      },
    ],
    offers: [
      {
        id: 'offer',
        segment_id: 'segment',
        text: 'Авторские подарки ручной работы',
      },
    ],
    competitor_domains: [
      'chudesnoeryadom.ru',
      'berryhills-shop.com',
      'barndecor.ru',
    ],
  };
  let workspace = sources;
  get.mockImplementation(async (endpoint: string) => ({
    data: endpoint.includes('/company-launch/')
      ? { issues: ['headline_missing'], final_url: null }
      : workspace,
    response: new Response(),
  }));
  client.setQueryData(key, sources);
  render(
    <QueryClientProvider client={client}>
      <CompanyRsyaCard projectId={projectId} />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByText('Яндекс Директ / РСЯ · Компания'));
  fireEvent.click(screen.getByRole('button', { name: /Добавить группу/ }));
  fireEvent.change(screen.getByLabelText('Сегмент аудитории компании'), {
    target: { value: 'segment' },
  });
  fireEvent.change(screen.getByLabelText('Посадочная страница компании'), {
    target: { value: 'category:page' },
  });
  expect(screen.getByText('Авторские подарки ручной работы')).toBeVisible();
  for (const domain of sources.competitor_domains)
    expect(screen.getByText(domain)).toBeVisible();
  const interests = screen.getByLabelText('Интересы и привычки');
  expect(interests).toHaveValue('');
  fireEvent.change(interests, {
    target: { value: 'Ручной список\nДомашний декор' },
  });
  fireEvent.click(
    screen.getByRole('button', { name: 'Не использовать фразы' }),
  );
  fireEvent.change(screen.getByLabelText('Домены конкурентов'), {
    target: { value: 'chosen-shop.example' },
  });
  const draft: Schemas['CompanyRsyaDraft'] = {
    name: '',
    segment_id: 'segment',
    page_key: 'category:page',
    interests: 'Ручной список\nДомашний декор',
    audience: {
      ...emptyRsyaAudience,
      keywords: '',
      domains: 'chosen-shop.example',
    },
  };
  const saved = { ...sources, groups: [{ id: 'group', version: 1, ...draft }] };
  post.mockResolvedValue({ data: saved, response: new Response() });
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить черновик' }));
  await waitFor(() =>
    expect(post).toHaveBeenCalledExactlyOnceWith(
      '/api/projects/{id}/implementation/company-rsya/groups',
      { params: { path: { id: projectId } }, body: draft },
    ),
  );
  workspace = { ...saved, competitor_domains: [] };
  fireEvent.click(await screen.findByRole('button', { name: 'Редактировать' }));
  expect(screen.getByLabelText('Сегмент аудитории компании')).toHaveValue(
    'segment',
  );
  expect(screen.getByLabelText('Посадочная страница компании')).toHaveValue(
    'category:page',
  );
  expect(
    await screen.findByRole('link', {
      name: 'Открыть сравнение проектов компании',
    }),
  ).toHaveAttribute('href', '#analytics-company-comparison');
  expect(screen.getByLabelText('Интересы и привычки')).toHaveValue(
    draft.interests,
  );
  expect(screen.getByLabelText('Домены конкурентов')).toHaveValue(
    'chosen-shop.example',
  );
  expect(screen.getByText('Фразы отключены для этой группы')).toBeVisible();
});
