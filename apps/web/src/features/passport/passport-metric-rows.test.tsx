import type { PassportMetricRow, PassportScope } from '@guru/api-client';
import { render, screen } from '@testing-library/react';

import { Rows } from './passport-metric-rows';

const before = { start: '2026-03-01', end: '2026-03-09' };
const after = { start: '2026-03-11', end: '2026-03-19' };

const base: Omit<PassportMetricRow, 'metric' | 'provider' | 'kind'> = {
  phase: null,
  code: null,
  why: null,
  left: null,
  right: null,
  left_missing: false,
  right_missing: false,
  change: null,
  compare_why: null,
};

const fact = (
  value: number,
  period: typeof before,
  provider: 'metrika' | 'direct',
  currency = '',
) => ({
  value,
  period,
  provider,
  partial: false,
  currency,
  received_at: '2026-03-20T07:00:00Z',
});

const scope: PassportScope = {
  scope: '',
  settings: {
    change: '2026-03-10',
    duration: '28',
    custom: '42',
    from: '2026-02-10',
    after: '2026-03-11',
  },
  timing: {
    n: 28,
    elapsed: 9,
    remaining: 19,
    before: { start: '2026-02-10', end: '2026-03-09' },
    after: { start: '2026-03-11', end: '2026-04-07' },
    planned: true,
    status: 'preliminary',
    why: null,
  },
  status: 'preliminary',
  shifted: false,
  covered: 9,
  display_before: before,
  display_after: after,
  landing: null,
  rows: [
    {
      ...base,
      metric: 'traffic',
      provider: 'metrika',
      kind: 'count',
      left: fact(900, before, 'metrika'),
      right: fact(990, after, 'metrika'),
      change: {
        n: 9,
        change: 90,
        relative: 10,
        headline: 'percent',
        trend: 'rise',
        tone: 'neutral',
      },
      compare_why: 'volume',
    },
    {
      ...base,
      metric: 'cost',
      provider: 'direct',
      kind: 'money',
      right: fact(1234.5, after, 'direct', 'RUB'),
      phase: 'fetch_failed',
      code: 'rate_limit',
      why: 'fetch_failed',
    },
    {
      ...base,
      metric: 'organic_clicks',
      provider: 'webmaster',
      kind: 'count',
      phase: 'not_connected',
      why: 'not_connected',
    },
  ],
};

describe('passport metric rows (docs/domain/01 «Facts and dynamics»)', () => {
  it('shows the fetched slices, the change and why a row is not evaluated', () => {
    render(<Rows scope={scope} />);
    expect(screen.getAllByText('01.03.2026 - 09.03.2026 · 9 дн.')).toHaveLength(
      1,
    );
    const traffic = document.querySelector('[data-passport-metric="traffic"]')!;
    expect(traffic).toHaveTextContent('900');
    expect(traffic).toHaveTextContent('990');
    expect(traffic).toHaveTextContent('+10%');
    expect(traffic).toHaveTextContent('Рост · +90');
    expect(traffic).toHaveTextContent('Изменение объёма');
    expect(traffic).not.toHaveTextContent('Ожидаемый источник');
    const cost = document.querySelector('[data-passport-metric="cost"]')!;
    expect(cost).toHaveTextContent('1 234,5 ₽');
    expect(cost).toHaveTextContent('Ошибка получения');
    expect(cost).toHaveTextContent('Не оценено');
    const organic = document.querySelector(
      '[data-passport-metric="organic_clicks"]',
    )!;
    expect(organic).toHaveTextContent('Ожидаемый источник: Яндекс Вебмастер');
    expect(organic).toHaveTextContent('Источник не подключён');
  });
});
