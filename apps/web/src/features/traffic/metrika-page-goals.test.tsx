import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen } from '@testing-library/react';

import { MetrikaPageGoals } from './metrika-page-goals';

function show(visitTimeout: number | null) {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  client.setQueryData(['project', 'project', 'metrika-page-goals'], {
    counter: '42462754',
    target: 'https://shop.example/',
    read: true,
    write_scope: true,
    write_permission: true,
    visit_timeout_seconds: visitTimeout,
    goals: [],
    evidence: [
      {
        draft: { name: 'Посещение раздела', path: '/category' },
        expression: 'category',
        goal_id: '123',
        checked_at: '2026-12-21T18:00:00Z',
        status: 'waiting',
        negative: {
          id: 'control-id',
          url: 'https://shop.example/?guru_control_view=control-id',
          positive: false,
          hit_at: '2026-12-21T20:59:00',
          first_seen_at: '2026-12-21T18:00:00Z',
          reaches: null,
        },
      },
    ],
  });
  return render(
    <QueryClientProvider client={client}>
      <MetrikaPageGoals projectId='project' />
    </QueryClientProvider>,
  );
}

it('explains consent and the actual counter timeout without declaring the negative test finished', () => {
  show(21600);
  expect(screen.getByText(/разрешите аналитические cookie/)).toBeVisible();
  expect(
    screen.getByText('Тайм-аут визита текущего счётчика: 360 мин.'),
  ).toBeVisible();
  expect(screen.getByText(/22\.12\.2026, 00:00 UTC/)).toBeVisible();
  expect(screen.getByText(/дополнительную задержку обработки/)).toBeVisible();
  expect(
    screen.getByRole('button', { name: 'Проверить данные Метрики' }),
  ).toBeVisible();
  expect(screen.queryByText('Работает')).not.toBeInTheDocument();
});

it('does not present an unconfirmed timeout as a counter setting', () => {
  show(null);
  expect(
    screen.getByText('Метрика не подтвердила тайм-аут текущего счётчика.'),
  ).toBeVisible();
  expect(
    screen.queryByText(/Следующая окончательная проверка/),
  ).not.toBeInTheDocument();
  expect(
    screen.getByRole('button', { name: 'Проверить данные Метрики' }),
  ).toBeVisible();
});
