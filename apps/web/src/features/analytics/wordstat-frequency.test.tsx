import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { FrequencyReadout, WordstatEditor } from './wordstat-frequency';

it('requires explicit Wordstat metadata and preserves a confirmed zero', async () => {
  const save = vi.fn().mockResolvedValue(undefined);
  render(
    <>
      <FrequencyReadout />
      <WordstatEditor phraseKey='купить подарок' save={save} />
    </>,
  );
  expect(
    screen.getByText('Частота Wordstat не подтверждена'),
  ).toBeInTheDocument();
  fireEvent.click(
    screen.getByRole('button', { name: 'Внести данные Wordstat' }),
  );
  const values = {
    Частота: '0',
    'Регион отчёта': 'Москва',
    'Период с': '2026-11-01',
    'Период по': '2026-11-30',
    'Тип запроса и операторы': '"купить подарок"',
    'Дата получения': '2026-12-01',
  };
  for (const [label, value] of Object.entries(values))
    fireEvent.change(screen.getByLabelText(label), { target: { value } });
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить' }));
  await waitFor(() =>
    expect(save).toHaveBeenCalledExactlyOnceWith({
      source: 'wordstat',
      phrase_key: 'купить подарок',
      count: 0,
      region: 'Москва',
      period_start: '2026-11-01',
      period_end: '2026-11-30',
      query_type: '"купить подарок"',
      received_on: '2026-12-01',
    }),
  );
});
