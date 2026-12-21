import type { Schemas } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import type { ReactNode } from 'react';
import { beforeEach, expect, it, vi } from 'vitest';

import { CompanyLaunchPanel, CompanyPreparationBadge } from './company-launch';
import { CompanyPaidPlan } from './company-paid-plan';

const { get, put, post } = vi.hoisted(() => ({
  get: vi.fn(),
  put: vi.fn(),
  post: vi.fn(),
}));
vi.mock('../../lib/api', async (original) => ({
  ...(await original<typeof import('../../lib/api')>()),
  api: { GET: get, PUT: put, POST: post },
}));
vi.mock('../navigator/use-open-target', () => ({
  useOpenTarget: () => vi.fn(),
}));
vi.mock('@tanstack/react-router', () => ({
  Link: ({ hash, children }: { hash: string; children: ReactNode }) => (
    <a href={`#${hash}`}>{children}</a>
  ),
}));

beforeEach(() => {
  get.mockReset();
  put.mockReset();
  post.mockReset();
});

it.each(['search', 'rsya'] as const)(
  'keeps one %s launch stage when the company has no groups',
  async (placement) => {
    get.mockImplementation(() => new Promise(() => {}));
    const client = new QueryClient();
    const panel = (groups: { id: string; name: string }[]) => (
      <QueryClientProvider client={client}>
        <CompanyLaunchPanel
          projectId='project'
          placement={placement}
          groups={groups}
        />
      </QueryClientProvider>
    );
    const { rerender } = render(panel([]));
    fireEvent.click(screen.getByText('2 Запуск'));
    expect(await screen.findByText('Сначала создайте группу')).toBeVisible();
    expect(screen.queryByRole('combobox')).not.toBeInTheDocument();
    expect(get).not.toHaveBeenCalled();
    expect(put).not.toHaveBeenCalled();

    rerender(
      panel([
        { id: 'group-one', name: 'Первая группа' },
        { id: 'group-two', name: 'Вторая группа' },
      ]),
    );
    expect(screen.getAllByText('2 Запуск')).toHaveLength(1);
    expect(screen.getByRole('combobox')).toHaveValue('');
    expect(get).not.toHaveBeenCalled();
    fireEvent.change(screen.getByRole('combobox'), {
      target: { value: 'group-two' },
    });
    await waitFor(() =>
      expect(get).toHaveBeenCalledExactlyOnceWith(
        '/api/projects/{id}/implementation/company-launch/{placement}/{group}',
        { params: { path: { id: 'project', placement, group: 'group-two' } } },
      ),
    );

    rerender(panel([]));
    expect(screen.getByText('Сначала создайте группу')).toBeVisible();
    expect(screen.queryByRole('combobox')).not.toBeInTheDocument();
    expect(get).toHaveBeenCalledTimes(1);
    expect(put).not.toHaveBeenCalled();
  },
);

it('derives each placement status from all of its groups and distinguishes failed data', async () => {
  const complete = {
    issues: [],
    final_url: 'https://shop.example/',
    goal_issue: null,
  };
  get.mockImplementation(async (_endpoint, options) => {
    const group = options.params.path.group;
    if (group === 'failed') throw new Error('No data');
    return {
      data:
        group === 'incomplete'
          ? { ...complete, issues: ['headline_missing'] }
          : complete,
      response: new Response(),
    };
  });
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  const panel = (searchGroups: { id: string }[]) => (
    <QueryClientProvider client={client}>
      <section aria-label='Поиск'>
        <CompanyPreparationBadge
          projectId='project'
          placement='search'
          groups={searchGroups}
        />
      </section>
      <section aria-label='РСЯ'>
        <CompanyPreparationBadge
          projectId='project'
          placement='rsya'
          groups={[]}
        />
      </section>
    </QueryClientProvider>
  );
  const { rerender } = render(
    panel([{ id: 'group-one' }, { id: 'incomplete' }]),
  );
  const search = within(screen.getByRole('region', { name: 'Поиск' }));
  const rsya = within(screen.getByRole('region', { name: 'РСЯ' }));
  expect(await search.findByText('В работе')).toBeVisible();
  expect(rsya.getByText('Не начато')).toBeVisible();

  act(() =>
    client.setQueryData(
      [
        'project',
        'project',
        'implementation',
        'company-launch',
        'search',
        'incomplete',
      ],
      complete,
    ),
  );
  expect(await search.findByText('Готово')).toBeVisible();
  expect(rsya.getByText('Не начато')).toBeVisible();

  rerender(panel([{ id: 'failed' }]));
  await waitFor(() =>
    expect(
      client.getQueryState([
        'project',
        'project',
        'implementation',
        'company-launch',
        'search',
        'failed',
      ])?.status,
    ).toBe('error'),
  );
  expect(search.getByText('Нет данных')).toBeVisible();
  expect(rsya.getByText('Не начато')).toBeVisible();
});

it("opens only the selected company's launch settings and keeps ad text when the tracking link changes", async () => {
  const page = {
    key: 'category:page',
    name: 'Коллекции',
    url: 'https://shop.example/kollekcii?set=1#offer',
  };
  const settings: Schemas['CompanyLaunchSettings'] = {
    headline: 'Коллекции',
    ad_text: 'Ручной текст\nВторая строка',
    strategy: '',
    budget: '',
    page_key: page.key,
    offer_id: 'offer',
    utm_template: 'utm_source=yandex',
  };
  const data: Schemas['CompanyLaunch'] = {
    version: 1,
    settings,
    pages: [page],
    page,
    offers: [{ id: 'offer', text: 'Авторские подарки' }],
    final_url: 'https://shop.example/kollekcii?set=1&utm_source=yandex#offer',
    recommended_utm: 'utm_source=yandex',
    direct: { cabinet: 'confirmed', personal: 'other_user', cabinet_id: '77' },
    counter_id: '476',
    goal_issue: 'wrong_counter',
    issues: [],
  };
  const campaignStatus: Schemas['DirectLaunchView'] = {
    status: 'available',
    campaigns: [
      {
        id: '77',
        name: '',
        state: 'suspended',
        stale: false,
        checked_at: '2026-12-10T12:00:00Z',
        strategy_currency: 'RUB',
        strategy: {
          strategy: 'HIGHEST_POSITION',
          payment: 'clicks',
          scope: 'campaign',
          limit: {
            amount: '1500',
            period: { kind: 'week' },
            scope: 'campaign',
            adaptive: false,
          },
        },
        budget_comparison: { status: 'unknown', reason: 'scope' },
      },
    ],
  };
  const plan: Schemas['CompanyPlanView'] = {
    missing: ['period'],
    revision: 'plan-draft',
    draft_budget: '',
    versions: [],
    campaign_budgets: [],
  };
  const pageChecks: Schemas['CompanyPageTrafficCheck'][] = [
    {
      page: {
        key: 'fixed:contacts',
        name: 'Контакты',
        url: 'https://shop.example/contacts',
      },
      counter_id: '476',
    },
    {
      page,
      counter_id: '476',
      url_check: {
        product_url: page.url,
        final_url: page.url,
        http_status: 200,
        result: 'passed',
        utm_preserved: true,
        issues: [],
        checked_at: '2026-12-10T12:00:00Z',
      },
    },
  ];
  get.mockImplementation(async (endpoint: string) => ({
    data: endpoint.endsWith('/direct-status')
      ? campaignStatus
      : endpoint.endsWith('/plan')
        ? plan
        : endpoint.endsWith('/company-direct-pages')
          ? pageChecks
          : endpoint.endsWith('/company-direct-pages/tracking')
            ? { state: 'no_campaign', campaigns: [], skipped: 0, omissions: [] }
            : data,
    response: new Response(),
  }));
  const client = new QueryClient();
  render(
    <QueryClientProvider client={client}>
      <CompanyLaunchPanel
        projectId='project'
        placement='search'
        groups={[
          { id: 'group', name: 'Коллекции', phrases: ['купить подарок'] },
        ]}
      />
    </QueryClientProvider>,
  );
  expect(get).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('2 Запуск'));
  const text = await screen.findByLabelText('Текст объявления');
  expect(screen.getByText('купить подарок')).toBeVisible();
  expect(text).toHaveValue(settings.ad_text);
  expect(
    screen.getByText('Сохранённая цель относится к другому счётчику.'),
  ).toBeVisible();
  expect(
    screen.getByRole('link', { name: 'Основная цель · Gate 2' }),
  ).toHaveAttribute('href', '#g2-company-yandex-metrika-section-3');
  expect(get).toHaveBeenCalledWith(
    '/api/projects/{id}/implementation/company-launch/{placement}/{group}',
    {
      params: { path: { id: 'project', placement: 'search', group: 'group' } },
    },
  );
  expect(await screen.findByText(/Кампания приостановлена/)).toBeVisible();
  expect(screen.getByText('Общий лимит кампании')).toBeVisible();
  expect(screen.getByText(/RUB без НДС · неделя/)).toBeVisible();
  expect(screen.queryByText(/Лимит совпадает/)).toBeNull();
  expect(get).toHaveBeenCalledWith(
    '/api/projects/{id}/implementation/company-launch/{placement}/{group}/direct-status',
    {
      params: { path: { id: 'project', placement: 'search', group: 'group' } },
    },
  );
  expect(
    await screen.findByRole('button', { name: 'Утвердить план' }),
  ).toBeDisabled();
  expect(get).toHaveBeenCalledWith(
    '/api/projects/{id}/implementation/company-launch/{placement}/{group}/plan',
    {
      params: { path: { id: 'project', placement: 'search', group: 'group' } },
    },
  );
  expect(
    await screen.findByText('Страница открывается, тестовые UTM сохранены.'),
  ).toBeVisible();
  expect(
    screen.getByRole('link', { name: 'Проверка страницы в Gate 2' }),
  ).toHaveAttribute('href', '#g2-company-page-traffic/category%3Apage');
  await waitFor(() =>
    expect(get).toHaveBeenCalledWith(
      '/api/projects/{id}/traffic-readiness/company-direct-pages/tracking',
      {
        params: {
          path: { id: 'project' },
          query: { page_key: page.key },
        },
        cache: 'no-store',
      },
    ),
  );
  expect(get).toHaveBeenCalledTimes(5);
  expect(put).not.toHaveBeenCalled();
  const saved = { ...settings, utm_template: 'utm_source=manual' };
  const final_url =
    'https://shop.example/kollekcii?set=1&utm_source=manual#offer';
  put.mockResolvedValue({
    data: { ...data, settings: saved, version: 2, final_url },
    response: new Response(),
  });
  fireEvent.change(screen.getByLabelText('UTM и дополнительные параметры'), {
    target: { value: saved.utm_template },
  });
  expect(
    screen.queryByLabelText('Итоговая ссылка для объявления'),
  ).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить параметры' }));
  await waitFor(() =>
    expect(put).toHaveBeenCalledExactlyOnceWith(
      '/api/projects/{id}/implementation/company-launch/{placement}/{group}',
      {
        params: {
          path: { id: 'project', placement: 'search', group: 'group' },
        },
        body: { version: 1, settings: saved },
      },
    ),
  );
  expect(
    await screen.findByLabelText('Итоговая ссылка для объявления'),
  ).toHaveValue(final_url);
  expect(text).toHaveValue(settings.ad_text);
});

it.each([
  ['search', 'without_vat', 'Без НДС'],
  ['rsya', 'with_vat', 'С НДС'],
  ['search', '', 'Режим НДС не указан'],
] as const)(
  'saves the %s approval with VAT mode %s and its saved strategy',
  async (placement, vat, label) => {
    const page = {
      key: 'fixed:catalog',
      name: 'Каталог',
      url: 'https://shop.example/catalog',
    };
    const goal = { id: '117', counter: '476', name: 'Заказ' };
    const source: Schemas['CompanyPlanSource'] = {
      group_id: 'group',
      placement: placement === 'search' ? 'yandex_search' : 'yandex_rsya',
      page,
      goal,
      launch_version: 2,
      period: { start: '2026-12-10', end: '2026-12-19' },
      strategy: 'Ручная стратегия',
    };
    const launch: Schemas['CompanyLaunch'] = {
      settings: {
        headline: 'Каталог',
        ad_text: 'Коллекции',
        strategy: 'Ручная стратегия',
        budget: '4800',
        page_key: page.key,
        utm_template: '',
      },
      version: 2,
      page,
      goal,
      pages: [page],
      offers: [],
      issues: [],
      recommended_utm: '',
      direct: { cabinet: 'confirmed', personal: 'confirmed' },
    };
    const plan: Schemas['CompanyPlanView'] = {
      source,
      revision: 'approval-revision',
      draft_budget: '4800',
      missing: [],
      versions: [],
      campaign_budgets: [],
    };
    get.mockResolvedValue({ data: plan, response: new Response() });
    post.mockResolvedValue({
      data: {
        ...plan,
        versions: [
          {
            id: 'approved',
            approved_at: '2026-12-10T09:00:00Z',
            snapshot: {
              ...source,
              budget: '4800',
              currency: 'RUB',
              vat_mode: vat || null,
            },
          },
        ],
      },
      response: new Response(),
    });
    const client = new QueryClient();
    render(
      <QueryClientProvider client={client}>
        <CompanyPaidPlan
          scope={{ projectId: 'project', group: 'group', placement }}
          launch={launch}
        />
      </QueryClientProvider>,
    );
    fireEvent.click(
      await screen.findByRole('button', { name: 'Утвердить план' }),
    );
    expect(screen.getByText('Стратегия: Ручная стратегия')).toBeVisible();
    expect(screen.getByLabelText('Режим НДС бюджета размещения')).toHaveValue(
      '',
    );
    fireEvent.change(screen.getByLabelText('Бюджет на это размещение, ₽'), {
      target: { value: '4800' },
    });
    fireEvent.change(screen.getByLabelText('Режим НДС бюджета размещения'), {
      target: { value: vat },
    });
    fireEvent.click(
      screen.getByRole('button', { name: 'Сохранить версию плана' }),
    );
    await waitFor(() =>
      expect(post).toHaveBeenCalledWith(
        '/api/projects/{id}/implementation/company-launch/{placement}/{group}/plan',
        expect.objectContaining({
          body: expect.objectContaining({
            revision: 'approval-revision',
            budget: '4800',
            vat_mode: vat || null,
            comparison_confirmed: vat === 'without_vat',
          }),
        }),
      ),
    );
    expect(
      await screen.findByText('Стратегия: Ручная стратегия'),
    ).toBeVisible();
    expect(await screen.findByText(label)).toBeVisible();
  },
);
