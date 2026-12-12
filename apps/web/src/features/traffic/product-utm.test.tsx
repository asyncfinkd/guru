import type { ProductTrafficReadiness } from '@guru/api-client';
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { ProductUtmControl } from './product-utm';

const url = 'https://shop.ru/item';
const check: NonNullable<
  ProductTrafficReadiness['yandex']['direct_utm_check']
> = {
  product_url: url,
  final_url: 'https://shop.ru/item/',
  http_status: 200,
  utm_preserved: false,
  result: 'failed',
  issues: ['utm_changed'],
  checked_at: '2026-01-01T10:00:00Z',
};

it('shows the technical outcome for the saved URL only', () => {
  const onCheck = vi.fn();
  const { rerender } = render(
    <ProductUtmControl
      url={url}
      check={check}
      pending={false}
      disabled={false}
      onCheck={onCheck}
    />,
  );

  expect(screen.getByText('https://shop.ru/item/')).toBeVisible();
  expect(screen.getByText('200')).toBeVisible();
  expect(screen.getByText('Потеряны или изменились')).toBeVisible();
  expect(
    screen.getByText(/Конечный адрес потерял или изменил тестовые UTM/),
  ).toBeVisible();
  fireEvent.click(
    screen.getByRole('button', { name: 'Повторить проверку URL с UTM' }),
  );
  expect(onCheck).toHaveBeenCalledOnce();

  rerender(
    <ProductUtmControl
      url='https://shop.ru/other'
      check={check}
      pending={false}
      disabled={false}
      onCheck={onCheck}
    />,
  );
  expect(screen.queryByText('https://shop.ru/item/')).not.toBeInTheDocument();
  expect(
    screen.getByRole('button', { name: 'Проверить URL с тестовыми UTM' }),
  ).toBeVisible();
});
