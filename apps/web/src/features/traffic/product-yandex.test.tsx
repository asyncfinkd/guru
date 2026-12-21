import {
  ApiError,
  type MetrikaGoalList,
  type ProductTrafficReadiness,
} from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { Sources, WebmasterRecrawlControl } from './product-yandex';

const data = (url: string, indexed: 'yes' | 'no' | null) =>
  ({
    url,
    yandex: { indexed, checked_note: '', counter_id: '105213127' },
  }) as unknown as ProductTrafficReadiness;

const webmaster = (d: ProductTrafficReadiness) =>
  render(
    <Sources
      projectId='p'
      productId='koza'
      service='product-yandex-webmaster'
      step='indexing'
      data={d}
      webmasterPending={false}
      onWebmasterCheck={() => {}}
      disabled={false}
      onValues={() => {}}
    />,
  );

/** docs/domain/01-gates-0-2.md «Яндекс · Продукт/Услуга», issue #15. */
describe('Яндекс Вебмастер · Продукт/Услуга: the selected product only', () => {
  it('shows the product URL and its own result, no company status line', () => {
    webmaster(data('https://k-apple.ru/simvol-2027-koza', 'yes'));
    expect(
      screen.getByRole('link', {
        name: /^https:\/\/k-apple\.ru\/simvol-2027-koza/,
      }),
    ).toBeInTheDocument();
    expect(screen.getByRole('combobox')).toHaveValue('yes');
    expect(screen.queryByText(/Проверки сайта/)).not.toBeInTheDocument();
    expect(screen.queryByText(/компания/i)).not.toBeInTheDocument();
    expect(
      document.querySelector('a[href="#g2-company-yandex-metrika"]'),
    ).toBeNull();
  });

  it("shows another product's own URL and result", () => {
    webmaster(data('https://k-apple.ru/shapka-koza', null));
    expect(
      screen.getByRole('link', { name: /^https:\/\/k-apple\.ru\/shapka-koza/ }),
    ).toBeInTheDocument();
    expect(screen.getByRole('combobox')).toHaveValue('');
  });
  it('keeps the manual index field separate from valid technical evidence', () => {
    const d = data('https://k-apple.ru/simvol-2027-koza', 'no');
    d.yandex.webmaster_technical = {
      input: d.url,
      url: d.url,
      code: 200,
      available: true,
      name: '',
      issues: [],
      rule: '',
      canonical: '',
      result: 'passed',
    };
    webmaster(d);
    expect(screen.getByRole('combobox')).toHaveValue('no');
    expect(
      screen.getByText(/Страница доступна для индексирования/),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole('button', { name: 'Проверить URL продукта' }),
    ).not.toBeInTheDocument();
  });

  it('displays the dated Webmaster evidence and keeps the manual note after an inconclusive refresh', () => {
    const d = data('https://k-apple.ru/koza-yolka', 'yes');
    d.yandex.checked_note = 'Ручная проверка от 12 декабря';
    d.yandex.webmaster_index = {
      state: 'unconfirmed',
      evidence: {
        indexed: 'no',
        source: 'important_pages',
        checked_at: '2026-12-12T10:00:00Z',
        exclusion_reason: 'LOW_QUALITY',
      },
    };
    webmaster(d);
    expect(screen.getByText('Нет', { exact: true })).toBeInTheDocument();
    expect(
      screen.getByText(/Мониторинг важных страниц · Яндекс Вебмастер/),
    ).toBeInTheDocument();
    expect(
      screen.getByText('Малоценная или маловостребованная страница.'),
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        'Обновление не подтвердило состояние страницы в поиске.',
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByDisplayValue('Ручная проверка от 12 декабря'),
    ).toBeInTheDocument();
  });
});

describe('product Webmaster recrawl', () => {
  const url = 'https://k-apple.ru/simvol-2027-koza';

  it('waits for an explicit send or refresh action', () => {
    const onAction = vi.fn();
    const props = {
      url,
      pending: false,
      disabled: false,
      error: null,
      onAction,
    };
    const { rerender } = render(
      <WebmasterRecrawlControl {...props} task={null} />,
    );
    expect(onAction).not.toHaveBeenCalled();
    fireEvent.click(
      screen.getByRole('button', { name: 'Отправить на переобход' }),
    );
    expect(onAction).toHaveBeenCalledWith('send');

    rerender(
      <WebmasterRecrawlControl
        {...props}
        task={{ url, status: 'queued', task_id: 'task-1' }}
      />,
    );
    expect(screen.getByRole('status')).toHaveTextContent('В очереди');
    expect(
      screen.queryByRole('button', { name: 'Отправить на переобход' }),
    ).not.toBeInTheDocument();
    expect(onAction).toHaveBeenCalledTimes(1);
    fireEvent.click(
      screen.getByRole('button', { name: 'Обновить статус переобхода' }),
    );
    expect(onAction).toHaveBeenLastCalledWith('refresh');

    rerender(
      <WebmasterRecrawlControl
        {...props}
        url='https://k-apple.ru/shapka-koza'
        task={null}
      />,
    );
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
  });

  it('disables sending without a URL and explains a blocked page', async () => {
    const props = {
      pending: false,
      disabled: false,
      task: null,
      onAction: vi.fn(),
    };
    const { rerender } = render(
      <WebmasterRecrawlControl {...props} url='' error={null} />,
    );
    expect(
      screen.getByText('Укажите URL продукта в Платформе Gate 0.'),
    ).toBeInTheDocument();
    expect(
      screen.getByRole('button', { name: 'Отправить на переобход' }),
    ).toBeDisabled();

    const response = Response.json(
      {
        error: {
          code: 'recrawl_page_blocked',
          message: '',
          details: {
            page: {
              issues: ['robots_blocked'],
              code: 200,
              rule: 'Disallow: /',
            },
          },
        },
      },
      { status: 422 },
    );
    const error = new ApiError(response.status, await response.json());
    rerender(<WebmasterRecrawlControl {...props} url={url} error={error} />);
    expect(screen.getByRole('alert')).toHaveTextContent(
      'robots.txt запрещает обход: Disallow: /',
    );
    expect(screen.queryByRole('status')).not.toBeInTheDocument();
  });
});

vi.mock('@tanstack/react-router', () => ({
  Link: ({ children }: { children: ReactNode }) => (
    <a href='/passport'>{children}</a>
  ),
}));

const { fetchGoals } = vi.hoisted(() => ({
  fetchGoals:
    vi.fn<() => Promise<{ data: MetrikaGoalList; response: Response }>>(),
}));

vi.mock('../../lib/api', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../lib/api')>();
  return { ...actual, api: { ...actual.api, GET: fetchGoals } };
});

afterEach(() => {
  fetchGoals.mockReset();
});

const savedGoal = { id: '101', name: 'Форма', counter: '10' };
const returnedGoal = { id: '101', name: 'Форма', kind: 'action', criteria: {} };

function goalStep(counterId = '10') {
  const queryClient = new QueryClient();
  const readiness = {
    ...data('https://example.com/product', null),
    yandex: { goal: savedGoal, counter_id: counterId },
  } as unknown as ProductTrafficReadiness;
  return render(
    <QueryClientProvider client={queryClient}>
      <Sources
        projectId='p'
        productId='product'
        service='product-yandex-metrika'
        step='goal'
        data={readiness}
        webmasterPending={false}
        onWebmasterCheck={() => {}}
        disabled={false}
        onValues={() => {}}
      />
    </QueryClientProvider>,
  );
}

describe('product Metrika goal list outcomes', () => {
  function expectNoDetails() {
    expect(screen.queryByText('Тип цели')).not.toBeInTheDocument();
    expect(screen.queryByText('Нет данных от Метрики')).not.toBeInTheDocument();
    expect(
      screen.queryByRole('link', { name: /Открыть цели в Метрике/ }),
    ).not.toBeInTheDocument();
  }

  it.each([
    [409, /Метрика не подключена в паспорте/],
    [503, /Не удалось загрузить цели счётчика/],
  ] as const)(
    'shows the existing error for HTTP %s without goal details',
    async (status, error) => {
      fetchGoals.mockRejectedValueOnce(new ApiError(status, undefined));
      goalStep();

      expect(await screen.findByText(error)).toBeInTheDocument();
      expectNoDetails();
    },
  );

  it.each([
    { counter: '20', goals: [returnedGoal] },
    { counter: '10', goals: [{ ...returnedGoal, id: '102' }] },
  ])('omits details for an unlisted goal on counter $counter', async (list) => {
    fetchGoals.mockResolvedValueOnce({ data: list, response: new Response() });
    goalStep(list.counter);

    expect(
      await screen.findByText(/не найдена среди активных целей/),
    ).toBeInTheDocument();
    expectNoDetails();
  });

  it('omits details when the configured counter changes before the goals cache', async () => {
    fetchGoals.mockResolvedValueOnce({
      data: { counter: '10', goals: [returnedGoal] },
      response: new Response(),
    });
    goalStep('20');

    expect(
      await screen.findByRole('option', { name: /Форма · ID 101/ }),
    ).toBeInTheDocument();
    expectNoDetails();
  });

  it('links to the loaded counter and reports missing criteria for a listed goal', async () => {
    fetchGoals.mockResolvedValueOnce({
      data: { counter: '10', goals: [returnedGoal] },
      response: new Response(),
    });
    goalStep();

    expect(await screen.findByText('JavaScript-событие')).toBeInTheDocument();
    expect(screen.getByText('Нет данных от Метрики')).toBeInTheDocument();
    expect(
      screen.getByRole('link', { name: /Открыть цели в Метрике/ }),
    ).toHaveAttribute('href', 'https://metrika.yandex.ru/goals?id=10');
  });
});

describe('product Metrika conversion evidence', () => {
  it.each([
    {
      status: 'ready',
      fromLead: false,
      text: /Цель подтверждена отдельной ручной сверкой Метрики/,
    },
    {
      status: 'ready',
      fromLead: true,
      text: /Цель подтверждена сквозным тестом заявки/,
    },
    {
      status: 'recheck',
      fromLead: false,
      text: /Нет действующего подтверждения достижения выбранной цели/,
    },
    {
      status: 'in_progress',
      fromLead: false,
      text: /Нет действующего подтверждения достижения выбранной цели/,
    },
  ])(
    'shows the effective $status review and its scope',
    ({ status, fromLead, text }) => {
      const client = new QueryClient({
        defaultOptions: { queries: { staleTime: Infinity } },
      });
      client.setQueryData(['project', 'p', 'ecommerce-item', 'koza'], {
        counter_id: '10',
        item_id: null,
      });
      const readiness = {
        url: 'https://example.com/koza',
        yandex: {
          counter_id: '10',
          goal: savedGoal,
          lead_passed: true,
          lead_metrika: { goal_reached: fromLead },
          services: [
            {
              id: 'product-yandex-metrika',
              steps: [
                {
                  id: 'conversion',
                  status,
                  review:
                    status === 'in_progress'
                      ? null
                      : {
                          current: status === 'ready',
                          result: 'passed',
                          checked_at: '2026-12-12T15:56:25Z',
                          from_lead_test: fromLead,
                        },
                },
              ],
            },
          ],
        },
      } as unknown as ProductTrafficReadiness;
      render(
        <QueryClientProvider client={client}>
          <Sources
            projectId='p'
            productId='koza'
            productName='Коза'
            service='product-yandex-metrika'
            step='conversion'
            data={readiness}
            webmasterPending={false}
            onWebmasterCheck={() => {}}
            disabled={false}
            onValues={() => {}}
          />
        </QueryClientProvider>,
      );
      expect(screen.getByText(text)).toBeInTheDocument();
      expect(screen.getByText('Коза', { exact: true })).toBeInTheDocument();
      expect(
        screen.getByRole('link', { name: /https:\/\/example.com\/koza/ }),
      ).toBeInTheDocument();
      if (status === 'ready' && !fromLead) {
        expect(
          screen.getByText(
            /Подтверждение выбранной цели в этом тесте отсутствует/,
          ),
        ).toBeInTheDocument();
      }
    },
  );
});
