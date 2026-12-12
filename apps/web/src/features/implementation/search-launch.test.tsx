import type { ProductPaidTools, Schemas } from '@guru/api-client';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import type { SearchMutations } from './paid-tools-query';
import { SearchPlanStep } from './search-launch';

it('keeps the approved Search forecast visible and requires saved dates before reapproval', () => {
  const mutatePeriod = vi.fn();
  const mutateApproval = vi.fn();
  const mutations = {
    planPeriod: { mutate: mutatePeriod },
    approvePlan: { mutate: mutateApproval },
  } as unknown as SearchMutations;
  const forecast = {
    period_start: '2026-12-07',
    period_end: '2026-12-13',
    impressions: null,
    clicks: 120,
    spend: 1200,
    conversions: 6,
    missing: [],
  };
  const context = {
    currency: 'RUB',
    time_zone: 'Europe/Moscow',
    conversion_definition: 'Конверсии',
    attribution_model: 'Последний переход',
    vat_mode: 'С НДС',
    coverage: '',
  };
  const goal = {
    id: '456',
    name: 'Заказ',
    counter_id: '123',
    current_counter: true,
    conversion_confirmed: false,
  };
  const plan: Schemas['SearchPlanView'] = {
    proposal: forecast,
    context,
    goal,
    period: { start: forecast.period_start, end: forecast.period_end },
    time_zones: [context.time_zone],
    approval_missing: [],
    revision: 'updated-forecast',
    up_to_date: false,
    approved: {
      id: 'version-1',
      approved_at: '2026-12-05T10:00:00Z',
      snapshot: {
        product_id: 'product',
        landing_url: 'https://shop.example/simvol-2027-koza',
        placement: 'yandex_search',
        groups: [],
        forecast: { ...forecast, clicks: 100 },
        context,
        goal,
      },
    },
  };
  const data = { search: { plan } } as ProductPaidTools;
  render(<SearchPlanStep data={data} mutations={mutations} />);

  const clicks = screen.getByRole('row', { name: /Клики/ });
  expect(
    within(clicks)
      .getAllByRole('cell')
      .map((cell) => cell.textContent),
  ).toEqual(['Клики', '120', '100']);
  const impressions = screen.getByRole('row', { name: /Показы/ });
  expect(within(impressions).getAllByText('—')).toHaveLength(2);
  expect(
    screen.getAllByText(/Срабатывание ещё не подтверждено/)[0],
  ).toBeVisible();

  const approve = screen.getByRole('button', { name: 'Утвердить план' });
  fireEvent.click(approve);
  expect(mutateApproval).toHaveBeenCalledExactlyOnceWith({
    revision: 'updated-forecast',
    expected_latest: 'version-1',
  });

  fireEvent.change(screen.getByLabelText('Конец периода'), {
    target: { value: '2026-12-14' },
  });
  expect(approve).toBeDisabled();
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить период' }));
  expect(mutatePeriod).toHaveBeenCalledExactlyOnceWith({
    start: '2026-12-07',
    end: '2026-12-14',
  });
});
