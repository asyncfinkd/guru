import type { Schemas } from '@guru/api-client';
import { fireEvent, render, screen, within } from '@testing-library/react';

import { MaterialForm } from './creative-material-form';

const video: Schemas['MaterialOption'] = {
  row: 'short_video',
  platform: 'rutube_shorts',
};
const article: Schemas['MaterialOption'] = {
  row: 'article',
  platform: 'tilda_blog',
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
      contextOptions={{
        segments: [],
        jobs: [],
        requires_job: true,
        suggestions: [],
      }}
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

it('recommends a stage only for the selected audience and objective, and saves an independent override', () => {
  const save = vi.fn();
  const creative: Schemas['ApprovedCreative'] = {
    id: 'creative',
    content: {
      headline: 'Пушинка',
      description: 'Белая коза',
      call_to_action: 'Выбрать',
      media_kind: 'video',
      media_url: 'https://shop.example/video.mp4',
      landing_url: 'https://shop.example/pushinka',
    },
    approved_at: '2026-12-21T00:00:00Z',
    stale: false,
  };
  const options: Schemas['MaterialContextOptions'] = {
    segments: [{ id: 'segment', name: 'Покупатели подарков' }],
    jobs: [{ id: 'job', name: 'Выбрать подарок' }],
    goal: { metric: 'sales', target: '10' },
    requires_job: true,
    suggestions: [
      { audience: 'new_audience', objective: 'learn', stage: 'discover' },
      {
        audience: 'viewed_without_order',
        objective: 'order',
        stage: 'consider',
      },
    ],
  };
  render(
    <MaterialForm
      scope={{ projectId: 'company', productId: 'product' }}
      creative={creative}
      options={[video]}
      contextOptions={options}
      historical={[]}
      pending={false}
      save={save}
    />,
  );
  expect(
    screen.getByText(/Недостаточно однозначного контекста/),
  ).toBeInTheDocument();
  fireEvent.change(screen.getByLabelText('Целевой сегмент'), {
    target: { value: 'segment' },
  });
  fireEvent.change(screen.getByLabelText('Задача клиента (JTBD)'), {
    target: { value: 'job' },
  });
  const audience = screen.getByLabelText('Условие целевой аудитории материала');
  const objective = screen.getByLabelText('Цель версии материала');
  fireEvent.change(audience, { target: { value: 'new_audience' } });
  fireEvent.change(objective, { target: { value: 'learn' } });
  expect(screen.getByText(/Рекомендация: Знакомство/)).toBeInTheDocument();
  fireEvent.change(audience, { target: { value: 'viewed_without_order' } });
  fireEvent.change(objective, { target: { value: 'order' } });
  expect(screen.getByText(/Рекомендация: Выбор/)).toBeInTheDocument();
  fireEvent.change(audience, { target: { value: 'mixed' } });
  expect(
    screen.getByText(/Недостаточно однозначного контекста/),
  ).toBeInTheDocument();
  fireEvent.change(audience, { target: { value: 'viewed_without_order' } });
  fireEvent.change(screen.getByLabelText('Этап этой версии'), {
    target: { value: 'return' },
  });
  fireEvent.change(screen.getByLabelText('Дата планирования'), {
    target: { value: '2026-12-22' },
  });
  fireEvent.click(
    screen.getByRole('button', { name: 'Сохранить версию и дату' }),
  );
  expect(save).toHaveBeenCalledWith(
    expect.objectContaining({
      content: expect.objectContaining({
        stage: 'return',
        context: {
          segment_id: 'segment',
          jtbd_id: 'job',
          audience: 'viewed_without_order',
          objective: 'order',
        },
      }),
    }),
  );
});
