import type { Schemas } from '@guru/api-client';
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { RsyaPlanForm } from './rsya-plan';

it('requires a user-entered period budget and displays the saved РСЯ version', () => {
  const approve = vi.fn();
  const source: Schemas['RsyaPlanSource'] = {
    product_id: 'product',
    placement: 'yandex_rsya',
    landing_url: 'https://shop.example/simvol-2027-koza',
    campaign: {
      name: 'Коза',
      geography: 'Москва',
      strategy: 'max_conversions',
      utm_template: '',
      excluded_placements: '',
      expected_cpa: '175',
    },
    groups: [{ id: 'group', name: 'Подарки', fixed: true }],
    counter_id: '105213127',
    goal: {
      id: '485607064',
      name: 'Покупка',
      counter_id: '105213127',
      current_counter: true,
      conversion_confirmed: false,
    },
    comparison: {
      coverage: 'API Директа, все кампании кабинета, Тип площадки = Сети',
      time_zone: 'Europe/Moscow',
      vat_mode: 'без НДС',
    },
  };
  const plan: Schemas['RsyaPlanView'] = {
    source,
    missing: [],
    revision: 'rsya-launch',
    approved: null,
  };
  const period = { start: '2026-12-07', end: '2026-12-16' };
  const { rerender } = render(
    <RsyaPlanForm
      plan={plan}
      startDate={period.start}
      pending={false}
      approve={approve}
    />,
  );

  const button = screen.getByRole('button', { name: 'Утвердить план' });
  fireEvent.change(screen.getByLabelText('Конец периода плана'), {
    target: { value: period.end },
  });
  expect(button).toBeDisabled();
  expect(
    screen.getByText(
      /Для сравнения в Gate 4.*Тип площадки = Сети.*Europe\/Moscow/,
    ),
  ).toBeVisible();
  fireEvent.change(
    screen.getByLabelText('Бюджет на весь период, ₽ (без НДС)'),
    { target: { value: '4800' } },
  );
  fireEvent.click(button);
  expect(approve).toHaveBeenCalledExactlyOnceWith({
    budget: '4800',
    period,
    revision: 'rsya-launch',
    expected_latest: null,
    comparison_confirmed: true,
  });

  rerender(
    <RsyaPlanForm
      key='approved'
      plan={{
        ...plan,
        approved: {
          id: 'version',
          approved_at: '2026-12-06T09:00:00Z',
          snapshot: {
            ...source,
            period,
            budget: '4800',
            currency: 'RUB',
            clicks: null,
            conversions: null,
          },
        },
      }}
      startDate={period.start}
      pending={false}
      approve={approve}
    />,
  );
  expect(
    screen.getByText(
      /Утверждённый бюджет .*07\.12\.2026.*16\.12\.2026.*4\s800.*₽/,
    ),
  ).toBeVisible();
  expect(
    screen.getByText(
      /Условия сравнения.*Тип площадки = Сети.*Europe\/Moscow.*без НДС/,
    ),
  ).toBeVisible();
  expect(
    screen.getByText('Прогноз кликов и конверсий для РСЯ отсутствует.'),
  ).toBeVisible();
});
