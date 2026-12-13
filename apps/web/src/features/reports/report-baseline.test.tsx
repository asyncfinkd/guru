import type {
  ReportBaseline as Baseline,
  ReportCapture,
} from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRouter,
} from '@tanstack/react-router';
import { act, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { ReportBaseline } from './report-baseline';
import { reportBaselineKey } from './report-baseline-model';

const empty: Baseline = {
  checkpoints: [],
  goal: {
    description: null,
    metric: null,
    target: null,
    deadline: null,
    budget: null,
    source: { state: 'unset', label: '' },
  },
};

const goal = {
  description: '155 заявок',
  metric: 'leads' as const,
  target: '155',
  deadline: '2027-03-31',
  budget: '300000',
  source: { state: 'goal' as const, label: '155 заявок' },
};

const recorded: Baseline = {
  checkpoints: [
    {
      id: 'c1',
      taken_at: '2026-12-06T10:00:00.123456Z',
      name: 'Кофейня',
      goal,
      readiness: [{ key: 'company-domain', status: 'not_started' }],
    },
  ],
  goal,
};

const json = (body: unknown) =>
  new Response(JSON.stringify(body), {
    status: 200,
    headers: { 'Content-Type': 'application/json' },
  });

function renderBaseline(responses: unknown[], productId?: string) {
  const fetch = vi.spyOn(globalThis, 'fetch');
  for (const r of responses) fetch.mockResolvedValueOnce(json(r));
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  const router = createRouter({
    routeTree: createRootRoute({
      component: () => <ReportBaseline projectId='p1' productId={productId} />,
    }),
    history: createMemoryHistory({ initialEntries: ['/'] }),
  });
  render(
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  return queryClient;
}

describe('«Точка отсчёта» (docs/domain/03 «Точка отсчёта (live 2.3.526)»)', () => {
  afterEach(() => vi.restoreAllMocks());

  it('shows the live empty state', async () => {
    renderBaseline([empty]);
    expect(await screen.findByText('Нет снимка')).toBeInTheDocument();
    expect(
      screen.getByText('Исходное состояние не зафиксировано.'),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Текущая цель: Нет данных · Период не указан'),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Текущий источник · Источник не установлен'),
    ).toBeInTheDocument();
    expect(
      screen.getByRole('link', { name: 'Показатели в Паспорте проекта →' }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole('button', { name: 'Зафиксировать точку отсчёта' }),
    ).toBeEnabled();
  });

  it('shows a checkpoint and refuses the same data', async () => {
    const unchanged: ReportCapture = {
      outcome: 'unchanged',
      baseline: recorded,
    };
    renderBaseline([recorded, unchanged]);
    expect(await screen.findByText('Зафиксировано')).toBeInTheDocument();
    expect(
      screen.getByText(/2026-12-06 10:00:00 UTC · Кофейня/),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/155 заявок · 155 Заявки · до 2027-03-31/),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Бюджет цели: 300 000 · валюта в цели не указана'),
    ).toBeInTheDocument();
    expect(screen.getByText('Источники · 2')).toBeInTheDocument();
    expect(
      screen.getByText('Домен и HTTPS · Компания · Не начато'),
    ).toBeInTheDocument();
    const user = userEvent.setup();
    await user.click(
      screen.getByRole('button', { name: 'Зафиксировать новую версию' }),
    );
    expect(
      await screen.findByText('Предыдущая версия содержит те же данные.'),
    ).toBeInTheDocument();
  });

  it('shows the saved product period, total and weekly minimum without changing checkpoints', async () => {
    const baseline: Baseline = {
      ...recorded,
      goal: { ...goal, description: 'Цель товара', target: '20' },
      goal_period: {
        start: '2026-12-07',
        end: '2026-12-20',
        weekly_minimum: '10',
      },
    };
    const client = renderBaseline([baseline], 'goat');
    expect(
      await screen.findByText(
        'Текущая цель: Цель товара · За 07.12.2026–20.12.2026 · 20 заявок · минимум 10 за каждые 7 дней',
      ),
    ).toBeVisible();
    expect(
      screen.getByText(/155 заявок · 155 Заявки · до 2027-03-31/),
    ).toBeVisible();

    act(() =>
      client.setQueryData(reportBaselineKey('p1', 'goat'), {
        ...baseline,
        goal: { ...baseline.goal, target: '7' },
        goal_period: { start: '2026-12-21', end: '2026-12-31' },
      }),
    );
    expect(
      await screen.findByText(
        'Текущая цель: Цель товара · За 21.12.2026–31.12.2026 · 7 заявок',
      ),
    ).toBeVisible();
    expect(screen.queryByText(/минимум 10/)).not.toBeInTheDocument();
  });

  it('links the missing company metric to Gate 0 and preserves the historical metric', async () => {
    const baseline: Baseline = {
      ...recorded,
      goal: { ...goal, description: 'Запросы на заказ', metric: null },
    };
    const client = renderBaseline([baseline]);
    expect(
      await screen.findByText(/Основной показатель не выбран/),
    ).toBeVisible();
    expect(
      screen.getByRole('link', { name: 'Выберите показатель' }),
    ).toHaveAttribute(
      'href',
      '/projects/p1/gates/starting-point#gate0-block-project-goal',
    );
    expect(
      screen.getByText(/155 заявок · 155 Заявки · до 2027-03-31/),
    ).toBeVisible();

    act(() =>
      client.setQueryData(reportBaselineKey('p1'), {
        ...baseline,
        goal: { ...baseline.goal, metric: 'sales' },
      }),
    );
    await waitFor(() =>
      expect(
        screen.getByText(
          /Текущая цель: Запросы на заказ · Период не указан · 155 продаж/,
        ),
      ).toBeVisible(),
    );
    expect(
      screen.queryByText(/Основной показатель не выбран/),
    ).not.toBeInTheDocument();
    expect(
      screen.getByText(/155 заявок · 155 Заявки · до 2027-03-31/),
    ).toBeVisible();
  });
});
