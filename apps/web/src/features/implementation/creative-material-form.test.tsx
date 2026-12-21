import type { Schemas } from '@guru/api-client';
import { fireEvent, render, screen, within } from '@testing-library/react';

import { MaterialForm } from './creative-material-form';

const video: Schemas['MaterialOption'] = {
  row: 'short_video',
  platform: 'rutube_shorts',
  stage: 'discover',
};
const article: Schemas['MaterialOption'] = {
  row: 'article',
  platform: 'tilda_blog',
  stage: 'consider',
};
const articleDzen: Schemas['MaterialOption'] = {
  ...article,
  platform: 'dzen',
};

it('limits historical binding to its recorded platforms and preserves the scheduled date', () => {
  const save = vi.fn();
  const creative: Schemas['ApprovedCreative'] = {
    id: 'creative',
    content: {
      headline: 'Новый креатив',
      description: 'Подтверждённое сообщение',
      call_to_action: 'Выбрать',
      media_kind: 'photo',
      media_url: 'https://shop.example/photo.jpg',
      landing_url: 'https://shop.example/',
    },
    approved_at: '2026-12-21T00:00:00Z',
    stale: false,
  };
  const existing: Schemas['HistoricalMaterial'] = {
    id: 'article-event',
    title: 'Старая статья',
    details: 'Ранее сохранённый текст',
    format: 'Блог / SEO-статья · Tilda Потоки / Дзен',
    date: '2026-12-14',
    revision: '2026-12-15T00:00:00Z',
    options: [article, articleDzen],
  };
  render(
    <MaterialForm
      scope={{ projectId: 'company', productId: 'product' }}
      creative={creative}
      options={[video, article, articleDzen]}
      historical={[existing, { ...existing, id: 'unknown', options: [] }]}
      pending={false}
      save={save}
    />,
  );
  const choose = screen.getByLabelText('Связать существующее событие');
  expect(
    within(choose).getByRole('option', { name: /Уточните формат/ }),
  ).toBeDisabled();
  fireEvent.change(choose, { target: { value: existing.id } });
  const format = screen.getByLabelText('Формат и площадка');
  expect(format).toHaveValue('article:tilda_blog');
  expect(within(format).getAllByRole('option')).toHaveLength(2);
  expect(screen.getByLabelText('Дата планирования')).toBeDisabled();
  expect(screen.getByLabelText('Дата планирования')).toHaveValue(existing.date);
  fireEvent.change(format, { target: { value: 'article:dzen' } });
  fireEvent.click(
    screen.getByRole('button', { name: 'Связать существующий материал' }),
  );
  expect(save).toHaveBeenCalledWith(
    expect.objectContaining({
      id: existing.id,
      creative_id: creative.id,
      revision: existing.revision,
      bind_existing: true,
      date: existing.date,
      content: expect.objectContaining({
        row: 'article',
        platform: 'dzen',
        headline: existing.title,
        description: existing.details,
      }),
    }),
  );
});
