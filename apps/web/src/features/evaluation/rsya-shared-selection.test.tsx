import type { Schemas } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { AnalysisBlocks, type AnalysisData } from './analysis-blocks';
import { periodKey } from './business-selection';

const { get } = vi.hoisted(() => ({ get: vi.fn() }));
vi.mock('../../lib/api', () => ({
  api: { GET: get },
  catalogQuery: () => ({
    queryKey: ['catalog'],
    queryFn: async () => ({ products: [] }),
  }),
  errorMessage: () => 'Ошибка запроса',
}));
vi.mock('../analytics/customer-lifecycle', () => ({
  LifecycleSummary: () => null,
}));

const analysis: AnalysisData = {
  blocks: [
    { block: 'bridge', status: 'ready', counted: true },
    { block: 'finance', status: 'ready', counted: true },
  ],
  finance_checks: [],
  gate3_sources: [],
};
function fixture(
  report: string,
  spend: string,
  product: string | null,
  campaign: string,
  records: boolean,
) {
  const target = {
    campaign_id: campaign,
    placement: 'yandex_rsya' as const,
    report_id: report,
    page_key: product ? `product:${product}` : 'fixed:catalog',
  };
  const period: Schemas['BusinessPeriod'] = {
    context: {
      target,
      account_id: 'demo',
      attribution: 'last-significant',
      campaign: 'Подарки',
      coverage: 'detailed',
      currency: 'RUB',
      external_campaign_id:
        campaign === 'campaign-a' ? '715158040' : '717673822',
      page_url: `https://example.test/${product ?? 'catalog'}`,
      period_start: '2026-12-05',
      period_end: '2026-12-18',
      product_id: product,
      time_zone: 'Europe/Moscow',
      vat: report === 'api' ? 'excluded' : 'included',
    },
    accepts_new: true,
    spend,
    metrics: { excluded_leads: 0, unverified_leads: records ? 1 : 0 },
    records: records
      ? [
          {
            target,
            version: 1,
            confirmed_at: '2026-12-19T10:00:00Z',
            lead: {
              source: 'crm',
              lead_id: 'demo-lead',
              date: '2026-12-10',
              qualification: 'unverified',
              orders: [],
            },
          },
        ]
      : [],
    sold_products: {},
  };
  return {
    ...period,
    report_source: report === 'api' ? 'api' : 'file',
    report_status: 'imported',
  };
}
const api = fixture('api', '111', null, 'campaign-a', true);
const file = fixture('file', '222', null, 'campaign-a', false);
const child = fixture('product-report', '333', 'goat', 'campaign-b', false);
const response = (data: unknown) => ({
  response: new Response(null, { status: 200 }),
  data,
});
function setup(
  exactReport?: React.ComponentProps<typeof AnalysisBlocks>['exactReport'],
) {
  get.mockImplementation(
    async (
      _endpoint: string,
      options?: { params?: { query?: { product_id?: string } } },
    ) => response(options?.params?.query?.product_id ? [child] : [api, file]),
  );
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: Infinity } },
  });
  const page = (productId: string | null) => (
    <QueryClientProvider client={client}>
      <AnalysisBlocks
        data={analysis}
        direct
        view={undefined}
        scope={productId ? 'product' : 'company'}
        showSharedHeading={false}
        projectId='project'
        productId={productId}
        exactReport={exactReport}
      />
    </QueryClientProvider>
  );
  const rendered = render(page(null));
  for (const detail of rendered.container.querySelectorAll<HTMLDetailsElement>(
    'details[data-evaluation-block]',
  ))
    detail.open = true;
  return { ...rendered, page };
}
const selector = () =>
  screen.getByRole('combobox', {
    name: 'Кампания, посадочная страница и период заявок',
  });
const sections = (container: HTMLElement) => [
  ...container.querySelectorAll('[data-business-report-id]'),
];
afterEach(() => {
  vi.restoreAllMocks();
  get.mockReset();
  window.history.replaceState(null, '', window.location.pathname);
});

it('uses one selected report for both RSYA sections, preserves its VAT and shows empty facts without fallback', async () => {
  const { container } = setup();
  await screen.findByRole('combobox', {
    name: 'Кампания, посадочная страница и период заявок',
  });
  expect(
    screen.getAllByRole('combobox', {
      name: 'Кампания, посадочная страница и период заявок',
    }),
  ).toHaveLength(1);
  expect(
    sections(container).map((s) => s.getAttribute('data-business-report-id')),
  ).toEqual(['api', 'api']);
  const finance = container.querySelector(
    '[data-evaluation-block="finance"]',
  ) as HTMLElement;
  expect(within(finance).getByText(/111 RUB/)).toBeVisible();
  expect(within(finance).queryByText('Заявки на проверке')).toBeNull();
  fireEvent.change(selector(), { target: { value: periodKey(file) } });
  expect(
    sections(container).map((s) => s.getAttribute('data-business-report-id')),
  ).toEqual(['file', 'file']);
  expect(within(finance).getByText(/222 RUB/)).toBeVisible();
  expect(within(finance).queryByText(/111 RUB/)).toBeNull();
  expect(within(finance).getByText(/НДС — included/)).toBeVisible();
  expect(
    within(finance).getByRole('link', { name: 'К заявкам' }),
  ).toHaveAttribute('href', expect.stringContaining('/file'));
});

it('cancelling a period change preserves an unsaved lead field and both selected sections', async () => {
  const { container } = setup();
  await screen.findByRole('combobox', {
    name: 'Кампания, посадочная страница и период заявок',
  });
  fireEvent.click(screen.getByText('Подтвердить заявку или операцию'));
  const input = screen.getByRole('textbox', { name: 'ID в источнике' });
  fireEvent.change(input, { target: { value: 'unsaved-demo' } });
  const confirm = vi.spyOn(window, 'confirm').mockReturnValue(false);
  fireEvent.change(selector(), { target: { value: periodKey(file) } });
  expect(confirm).toHaveBeenCalledOnce();
  expect(selector()).toHaveValue(periodKey(api));
  expect(input).toHaveValue('unsaved-demo');
  expect(
    sections(container).map((s) => s.getAttribute('data-business-report-id')),
  ).toEqual(['api', 'api']);
  confirm.mockReturnValue(true);
  fireEvent.change(selector(), { target: { value: periodKey(file) } });
  expect(
    sections(container).map((s) => s.getAttribute('data-business-report-id')),
  ).toEqual(['file', 'file']);
});

it('does not replace an unavailable exact report with a different period', async () => {
  const { container } = setup({
    campaign_id: 'campaign-a',
    report_id: 'missing',
    placement: 'yandex_rsya',
    page: { key: 'fixed:catalog' },
    result: { period_start: '2026-12-05', period_end: '2026-12-18' },
  });
  await screen.findAllByText(
    /Для точно выбранного отчёта бизнес-связка недоступна/,
  );
  expect(sections(container)).toHaveLength(0);
  expect(screen.queryByText(/111 RUB|222 RUB/)).toBeNull();
});

it('resets the selected report when switching from company to product scope', async () => {
  const { container, rerender, page } = setup();
  await screen.findByRole('combobox', {
    name: 'Кампания, посадочная страница и период заявок',
  });
  fireEvent.change(selector(), { target: { value: periodKey(file) } });
  rerender(page('goat'));
  await screen.findByText(/333 RUB/);
  expect(
    sections(container).map((s) => s.getAttribute('data-business-campaign-id')),
  ).toEqual(['campaign-b', 'campaign-b']);
  expect(
    sections(container).map((s) => s.getAttribute('data-business-report-id')),
  ).toEqual(['product-report', 'product-report']);
});
