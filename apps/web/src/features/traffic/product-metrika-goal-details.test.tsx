import type { MetrikaGoalList } from '@guru/api-client';
import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import { ProductMetrikaGoalDetails } from './product-metrika-goal-details';

type Goal = MetrikaGoalList['goals'][number];

const lead: Goal = {
  id: '101',
  name: 'Форма',
  kind: 'action',
  criteria: { conditions: [{ type: 'exact', url: 'form_sent' }] },
};
const purchase: Goal = {
  id: '102',
  name: 'Ecommerce: покупка',
  kind: 'ecommerce',
  criteria: {},
};

describe('product Metrika goal details', () => {
  it('shows conditions returned for the selected goal and drops them when the goal changes', () => {
    const { rerender } = render(
      <ProductMetrikaGoalDetails goal={lead} counter='10' />,
    );

    expect(screen.getByText('JavaScript-событие')).toBeInTheDocument();
    expect(screen.getByText('Совпадает')).toBeInTheDocument();
    expect(screen.getByText('form_sent')).toBeInTheDocument();

    rerender(<ProductMetrikaGoalDetails goal={purchase} counter='20' />);
    expect(screen.queryByText('form_sent')).not.toBeInTheDocument();
    expect(screen.getByText('ecommerce')).toBeInTheDocument();
    expect(screen.getByText('Нет данных от Метрики')).toBeInTheDocument();
    expect(screen.getByRole('link')).toHaveAttribute(
      'href',
      'https://metrika.yandex.ru/goals?id=20',
    );
  });
});
