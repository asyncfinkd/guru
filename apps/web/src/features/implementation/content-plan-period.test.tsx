import type { ContentPlan } from '@guru/api-client';
import {
  QueryClient,
  QueryClientProvider,
  useQuery,
} from '@tanstack/react-query';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';

import { ContentPlanPeriod } from './content-plan-period';
import {
  contentPlanQuery,
  type PlanScope,
  usePlanMutations,
} from './content-plan-query';

type Period = Pick<ContentPlan['period'], 'count' | 'unit'>;
const initial: Period = { count: 2, unit: 'week' };
const company = { projectId: 'company' };
const product = { ...company, productId: 'product' };
const companyPath = '/api/projects/company/implementation/plan';
const productPath =
  '/api/projects/company/products/product/implementation/plan';

function Fixture({ scope }: { scope: PlanScope }) {
  const plan = useQuery(contentPlanQuery(scope, 'base'));
  const { period } = usePlanMutations(scope);
  if (!plan.data) return null;
  return (
    <ContentPlanPeriod
      period={plan.data.period}
      save={period.mutate}
      disabled={false}
    />
  );
}

function setup(scope: PlanScope, delayFirst?: Promise<void>) {
  const requests: { path: string; period: Period }[] = [];
  const saved = new Map<string, Period>();
  vi.spyOn(globalThis, 'fetch').mockImplementation(async (request) => {
    if (!(request instanceof Request)) throw new Error('Expected a Request');
    const path = new URL(request.url).pathname;
    if (request.method === 'PUT') {
      const period = (await request.json()) as Period;
      requests.push({ path, period });
      if (requests.length === 1) await delayFirst;
      saved.set(path.replace(/\/period$/, ''), period);
      return new Response(null, { status: 204 });
    }
    return Response.json({
      period: {
        ...(saved.get(path) ?? initial),
        start: '2026-12-14',
        end: '2026-12-27',
      },
    });
  });
  const client = new QueryClient();
  const view = render(
    <QueryClientProvider client={client}>
      <Fixture scope={scope} />
    </QueryClientProvider>,
  );
  return { ...view, client, requests, saved };
}

const input = () => screen.getByRole('spinbutton');
const select = () => screen.getByRole('combobox');
const setCount = (value: string) =>
  fireEvent.change(input(), { target: { value } });
const setUnit = (value: string) =>
  fireEvent.change(select(), { target: { value } });

afterEach(() => vi.restoreAllMocks());

it.each(['count-first', 'unit-first'])(
  'saves a single coherent period when editing %s',
  async (order) => {
    const { requests, saved } = setup(company);
    await screen.findByRole('spinbutton');
    if (order === 'count-first') {
      setCount('3');
      setUnit('month');
    } else {
      setUnit('month');
      setCount('3');
    }

    expect(input()).toHaveValue(3);
    expect(select()).toHaveValue('month');
    await waitFor(() => {
      expect(saved.get(companyPath)).toEqual({ count: 3, unit: 'month' });
    });
    expect(requests).toEqual([
      { path: `${companyPath}/period`, period: { count: 3, unit: 'month' } },
    ]);
  },
);

it('flushes the pending product period when leaving the form', async () => {
  const { requests, saved, unmount } = setup(product);
  await screen.findByRole('spinbutton');
  setCount('5');
  setUnit('quarter');
  expect(requests).toHaveLength(0);

  unmount();
  await waitFor(() => {
    expect(saved.get(productPath)).toEqual({ count: 5, unit: 'quarter' });
  });
  expect(requests).toHaveLength(1);
});

it('keeps the later edit when the preceding save is still running', async () => {
  let finishFirst!: () => void;
  const first = new Promise<void>((resolve) => {
    finishFirst = resolve;
  });
  const { client, requests, saved } = setup(company, first);
  await screen.findByRole('spinbutton');
  setCount('3');
  await waitFor(() => expect(requests).toHaveLength(1));

  setCount('5');
  setUnit('year');
  await waitFor(() => expect(client.isMutating()).toBe(2));
  expect(requests).toHaveLength(1);

  finishFirst();
  await waitFor(() => {
    expect(saved.get(companyPath)).toEqual({ count: 5, unit: 'year' });
    expect(client.isMutating()).toBe(0);
  });
  expect(requests.map(({ period }) => period)).toEqual([
    { count: 3, unit: 'week' },
    { count: 5, unit: 'year' },
  ]);
  expect(input()).toHaveValue(5);
  expect(select()).toHaveValue('year');
});

it('cancels a pending save when the count is cleared', async () => {
  const { client, unmount } = setup(company);
  await screen.findByRole('spinbutton');
  setCount('3');
  setCount('');
  setUnit('month');
  unmount();
  expect(client.isMutating()).toBe(0);
});
