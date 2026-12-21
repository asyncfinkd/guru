import type {
  CompanyAladdin,
  CompanyForecast,
  Schemas,
} from '@guru/api-client';
import { render, screen, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { expect, it, vi } from 'vitest';
import { ForecastOverviewCard } from './forecast-overview';
import { matchingPriority } from './forecast-overview-model';

vi.mock('../navigator/use-open-target', () => ({
  useOpenTarget: () => vi.fn(),
}));
vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    params,
    hash,
  }: {
    children: ReactNode;
    params: { gateSlug: string };
    hash?: string;
  }) => (
    <a href={`/gates/${params.gateSlug}${hash ? `#${hash}` : ''}`}>
      {children}
    </a>
  ),
}));
const scope = { projectId: 'company', product: { id: 'goat', name: 'Коза' } };
const current = (
  gap: string | null,
  projected: string | null,
  bottleneck: string,
) =>
  ({
    schedule: {
      metric: 'leads',
      version: 1,
      period: { start: '2026-12-01', end: '2026-12-07' },
    },
    campaign: { external_id: '123', name: 'Кампания' },
    plan_version: 'plan',
    page_key: 'product:goat',
    tool: 'yandex_search',
    report_ids: ['r1'],
    checked_at: '2026-12-05T00:00:00Z',
    missed_intervals: 0,
    estimate: {
      actual: '4',
      target: '10',
      projected,
      gap,
      bottleneck,
      complete_through: '2026-12-04',
    },
  }) as unknown as Schemas['CurrentForecast'];
const data = (c: Schemas['CurrentForecast'] | null) =>
  ({
    goal: {
      valid: true,
      metric: 'leads',
      target: '10',
      deadline: '2026-12-07',
    },
    plan_context: { current: c },
  }) as unknown as CompanyForecast;
const priority = (kind: string) =>
  ({
    id: 'priority-1',
    choice: { kind, review_on: '2026-12-07' },
  }) as unknown as Schemas['PriorityAction'];

it.each([
  ['-1', '11', 'none', 'Цель достижима', 'observe'],
  ['3', '7', 'pace', 'Отставание от цели', 'check_cause'],
  [null, null, 'missing_budget', 'Недостаточно данных', 'verify_budget'],
  ['-1', '11', 'economics', 'Превышен экономический предел', 'review_cost'],
] as const)(
  'presents the authoritative current result and a single action (%s)',
  (gap, projected, bottleneck, label, action) => {
    const { container } = render(
      <ForecastOverviewCard
        scope={scope}
        data={data(current(gap, projected, bottleneck))}
        priority={priority(action)}
      />,
    );
    expect(screen.getByText(label)).toBeVisible();
    const metrics = within(container.querySelector('dl')!);
    expect(metrics.getByText('4')).toBeVisible();
    expect(metrics.getByText('10')).toBeVisible();
    expect(metrics.getByText(projected ?? '—')).toBeVisible();
    expect(
      screen.queryAllByRole('link').length +
        screen.queryAllByRole('button').length,
    ).toBe(1);
  },
);

it('keeps known target visible and opens Gate 0 when a goal is incomplete', () => {
  const d = data(null);
  d.goal.valid = false;
  d.goal.metric = null;
  render(<ForecastOverviewCard scope={scope} data={d} />);
  expect(screen.getByText('10')).toBeVisible();
  expect(screen.getAllByText('—')).toHaveLength(2);
  expect(screen.getByRole('button', { name: 'Открыть цель' })).toBeVisible();
});

it('shows the specific disabled selected tool even without an available forecast period', () => {
  const d = data(null);
  d.goal.valid = false;
  const p = priority('review_tool');
  p.choice.decisive = 0;
  p.choice.evidence = [
    {
      kind: 'tool_unavailable',
      source: 'marketing',
      certainty: 'confirmed',
      items: [],
      field: 'yandex_search',
    },
  ];
  render(<ForecastOverviewCard scope={scope} data={d} priority={p} />);
  expect(screen.getByText('Инструмент недоступен')).toBeVisible();
  expect(
    screen.getByRole('button', { name: 'Открыть источник' }),
  ).toBeVisible();
});

it('marks a format preparation choice as a hypothesis and shows its specific scheduling reason', () => {
  const p = priority('prepare_article');
  p.choice.formats = [
    {
      row: 'article',
      available_resource: true,
      certainty: 'hypothesis',
      reason: 'earlier_planned_publication',
      scheduled_on: '2026-12-06',
      selected: true,
    },
  ];
  render(
    <ForecastOverviewCard
      scope={scope}
      data={data(current('3', '7', 'pace'))}
      priority={p}
    />,
  );
  expect(
    screen.getByText(/Гипотеза · Ближайшая из подтверждённых плановых дат/),
  ).toBeVisible();
});

it('does not present a priority evaluated for an old fact or another campaign', () => {
  const c = current('3', '7', 'pace');
  const p = priority('check_cause');
  const f = { current: c, priority: p } as CompanyAladdin['forecast'];
  expect(matchingPriority(c, f)).toBe(p);
  expect(matchingPriority({ ...c, report_ids: ['r2'] }, f)).toBeUndefined();
  expect(
    matchingPriority(
      { ...c, campaign: { ...c.campaign, external_id: '456' } },
      f,
    ),
  ).toBeUndefined();
  expect(
    matchingPriority({ ...c, estimate: { ...c.estimate, projected: '8' } }, f),
  ).toBeUndefined();
});
