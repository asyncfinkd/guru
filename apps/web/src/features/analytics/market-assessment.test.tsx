import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { MarketAssessmentBlock } from './market-assessment';

const put = vi.hoisted(() => vi.fn());
vi.mock('../../lib/api', () => ({
  api: { PUT: put },
  errorMessage: () => 'error',
}));

it('saves explicit zero and unknown values separately in the selected product scope', async () => {
  const client = new QueryClient({
    defaultOptions: { queries: { staleTime: Infinity } },
  });
  client.setQueryData(['project', 'project', 'market-assessment', 'product'], {
    assessment: null,
  });
  put.mockImplementation(async (_endpoint, options) => ({
    data: { assessment: options.body },
    response: new Response(null, { status: 200 }),
  }));
  render(
    <QueryClientProvider client={client}>
      <MarketAssessmentBlock projectId='project' productId='product' />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByText('Объём рынка (TAM / SAM / SOM)'));
  for (const [label, value] of [
    ['Категория', 'Подарки'],
    ['Сегмент / JTBD', 'Праздник'],
    ['География', 'Регион'],
    ['Условия предложения и обслуживания', 'Доставка'],
    ['Начало периода', '2026-12-01'],
    ['Конец периода', '2026-12-31'],
  ] as const) {
    fireEvent.change(screen.getByLabelText(label), { target: { value } });
  }
  const sam = within(
    screen.getByRole('group', { name: 'SAM · доступный рынок' }),
  );
  for (const [label, value] of [
    ['Минимум', '0'],
    ['Максимум', '0'],
    ['Источник', 'Обследование'],
    ['Дата источника', '2026-12-01'],
    ['Метод оценки', 'Подсчёт'],
    ['Допущения', 'Нет пересечения'],
  ] as const) {
    fireEvent.change(sam.getByLabelText(label), { target: { value } });
  }
  fireEvent.change(sam.getByLabelText('Статус данных'), {
    target: { value: 'fact' },
  });
  fireEvent.change(sam.getByLabelText('Степень уверенности'), {
    target: { value: 'high' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Сохранить оценку' }));
  await waitFor(() => expect(put).toHaveBeenCalledTimes(1));
  expect(put).toHaveBeenCalledWith(
    '/api/projects/{id}/market-assessment',
    expect.objectContaining({
      params: { path: { id: 'project' }, query: { product_id: 'product' } },
      body: expect.objectContaining({
        tam: null,
        capacity: null,
        sam: expect.objectContaining({
          low: '0',
          high: '0',
          evidence: 'fact',
          confidence: 'high',
        }),
      }),
    }),
  );
  expect(await screen.findByText('Сохранено')).toBeVisible();
});
