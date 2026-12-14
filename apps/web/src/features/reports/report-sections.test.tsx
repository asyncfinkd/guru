import type { ProjectReport } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRouter,
} from '@tanstack/react-router';
import { render, screen } from '@testing-library/react';

import { ReportSections } from './report-sections';

const fresh: ProjectReport = {
  history: [
    {
      key: 'project_created:p1',
      at: '2026-12-05T16:06:25.328Z',
      kind: 'project_created',
      subject: '',
      before: null,
      after: null,
      source: {
        kind: 'passport',
        id: null,
        label: '',
        at: null,
        section: null,
      },
    },
  ],
  initial_goal: null,
  journal: { tasks: 0, done: 0, total: 0, linked: 0 },
  calendar: [],
  export: [['Раздел', 'Показатель или событие']],
};

const busy: ProjectReport = {
  ...fresh,
  history: [
    {
      key: 'e2',
      at: '2026-12-06T10:00:00Z',
      kind: 'task_status',
      subject: 'Запустить рекламу',
      before: { kind: 'task_status', value: 'not_started' },
      after: { kind: 'task_status', value: 'ready' },
      source: {
        kind: 'unavailable',
        id: 't1',
        label: '',
        at: null,
        section: null,
      },
    },
    {
      key: 'e1',
      at: '2026-12-06T09:00:00Z',
      kind: 'goal_field',
      subject: 'metric',
      before: null,
      after: { kind: 'goal_metric', value: 'leads' },
      source: {
        kind: 'goal',
        id: 'g1',
        label: '155 заявок',
        at: null,
        section: null,
      },
    },
    ...fresh.history,
  ],
  initial_goal: { description: '155 заявок', deadline: '2027-03-31' },
  journal: { tasks: 2, done: 1, total: 2, linked: 0 },
  calendar: [
    {
      event_id: 'c1',
      title: 'Распродажа',
      date: '2026-12-20',
      type: 'campaign',
      format: '',
      tool: '',
      status: 'planned',
      completed_at: null,
    },
  ],
};

const json = (body: unknown) =>
  new Response(JSON.stringify(body), {
    status: 200,
    headers: { 'Content-Type': 'application/json' },
  });

function renderSections(report: ProjectReport, productId?: string) {
  vi.spyOn(globalThis, 'fetch').mockImplementation(async (request) => {
    const url = request instanceof Request ? request.url : String(request);
    return json(url.includes('/evaluation/business') ? [] : report);
  });
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  const router = createRouter({
    routeTree: createRootRoute({
      component: () => (
        <ReportSections
          projectId='p1'
          productId={productId}
          gateLabel='6. Отчёты'
          journal={<p>Журнал</p>}
        />
      ),
    }),
    history: createMemoryHistory({ initialEntries: ['/'] }),
  });
  render(
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
}

describe('Report sections (docs/domain/03 «Report sections (live 2.3.526)»)', () => {
  afterEach(() => vi.restoreAllMocks());

  it('shows the live sections of a fresh project', async () => {
    renderSections(fresh);
    expect(await screen.findByText('1 событий')).toBeInTheDocument();
    expect(screen.getByText('Создание проекта')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Источник исторического события · Паспорт · Паспорт проекта',
      ),
    ).toBeInTheDocument();
    expect(screen.getByText('Нет сопоставимого среза')).toBeInTheDocument();
    expect(
      screen.getByText('Сопоставимых подтверждённых отчётов пока нет.'),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Исторический прогноз для этого уровня отсутствует.'),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Источник сопоставления · Источник не установлен'),
    ).toBeInTheDocument();
    expect(
      await screen.findByText('Нет подтверждённых данных'),
    ).toBeInTheDocument();
    expect(screen.getByText('0 задач')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Завершено 0 из 0 задач. Результат связан с отчётом у 0 завершённых задач.',
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByRole('button', { name: 'Отчёт PDF' }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole('button', { name: 'Отчёт CSV' }),
    ).toBeInTheDocument();
    expect(screen.getByText('Журнал')).toBeInTheDocument();
  });

  it('shows separate page metrics and changes only where a comparable result exists', async () => {
    const period = { start: '2026-12-08', end: '2026-12-14' };
    const scope = {
      account: null,
      campaign_id: null,
      page_key: 'fixed:catalog',
      page_name: 'Коллекции',
      page_url: 'https://shop.example/kollekcii',
      product_id: null,
    };
    const observation = {
      period,
      complete_through: period.end,
      checked_at: '2026-12-15T02:00:00Z',
      source_detail: 'shop.example',
    };
    renderSections({
      ...fresh,
      page_facts: [
        {
          ...observation,
          scope: {
            ...scope,
            source: 'webmaster',
            tool: 'yandex_organic',
            source_id: 'shop.example',
          },
          metrics: [
            {
              metric: 'organic_clicks',
              value: '40',
              unit: 'клики',
              previous: {
                value: '32',
                period: { start: '2026-12-01', end: '2026-12-07' },
                percent: '25',
              },
            },
          ],
        },
        {
          ...observation,
          scope: {
            ...scope,
            source: 'metrika',
            tool: 'yandex_metrika',
            source_id: '7',
          },
          metrics: [
            {
              metric: 'entry_visits',
              value: '35',
              unit: 'визиты',
              previous: null,
            },
          ],
        },
      ],
    });
    expect(await screen.findByText('Органические клики')).toBeInTheDocument();
    expect(screen.getByText('Входы на страницу')).toBeInTheDocument();
    expect(screen.getByText(/40.*клики/)).toBeInTheDocument();
    expect(screen.getByText(/35.*визиты/)).toBeInTheDocument();
    expect(screen.getByText(/\+25%/)).toBeInTheDocument();
    expect(
      screen.getByText('Нет сопоставимого предыдущего периода'),
    ).toBeInTheDocument();
    expect(screen.queryByText(/75.*визиты/)).not.toBeInTheDocument();
    expect(
      screen.getAllByRole('link', { name: 'Открыть источник в Gate 4 →' }),
    ).toHaveLength(2);
  });

  it('labels events, values and sources', async () => {
    renderSections(busy);
    expect(await screen.findByText('3 событий')).toBeInTheDocument();
    expect(
      screen.getByText('Статус задачи · Запустить рекламу'),
    ).toBeInTheDocument();
    expect(screen.getByText('Новая → Готово')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Источник исторического события · Источник недоступен · t1',
      ),
    ).toBeInTheDocument();
    expect(screen.getByText('Основной показатель')).toBeInTheDocument();
    expect(screen.getByText('Заявки')).toBeInTheDocument();
    expect(
      screen.getByText(
        'Источник исторического события · Gate 0 · Цель · 155 заявок',
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Исходная цель: 155 заявок · до 2027-03-31'),
    ).toBeInTheDocument();
    expect(screen.getByText('2 задачи')).toBeInTheDocument();
    expect(screen.getByText('Действия календаря')).toBeInTheDocument();
    expect(
      screen.getByText('2026-12-20 · Кампания · Запланировано'),
    ).toBeInTheDocument();
  });

  it("shows the product's empty journal readback", async () => {
    renderSections({ ...fresh, history: [] }, 'prod1');
    expect(
      await screen.findByText(
        'Для этого уровня пока нет подтверждённых датированных событий.',
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        'Для этого продукта пока нет задач с подтверждённой связью.',
      ),
    ).toBeInTheDocument();
    expect(screen.queryByText('Журнал')).not.toBeInTheDocument();
  });
});
