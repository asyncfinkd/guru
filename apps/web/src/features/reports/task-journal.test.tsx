import type { Journal } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { TaskJournal } from './task-journal';

const journal: Journal = {
  today: '2026-12-06',
  stats: { total: 2, ready: 1, percent: 50 },
  sections: [
    {
      section: 'new',
      tasks: [
        {
          id: 't1',
          section: 'new',
          status: 'not_started',
          task: 'Позвонить поставщику',
          date: '2026-12-06',
          result: '',
          recurring: false,
          options: ['not_started', 'in_progress', 'ready'],
        },
      ],
    },
    { section: 'regular', tasks: [] },
    { section: 'work', tasks: [] },
    { section: 'done', tasks: [] },
  ],
  export: [],
};

function renderJournal() {
  // jsdom has no ResizeObserver (the row textareas grow with their text).
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  );
  vi.spyOn(globalThis, 'fetch').mockResolvedValue(
    new Response(JSON.stringify(journal), {
      status: 200,
      headers: { 'Content-Type': 'application/json' },
    }),
  );
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  render(
    <QueryClientProvider client={queryClient}>
      <TaskJournal projectId='p1' gateLabel='6. Отчёты и журнал выполнения' />
    </QueryClientProvider>,
  );
}

describe('«Все задачи проекта» (docs/domain/03 «Task journal»)', () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    localStorage.clear();
  });

  it('shows the toolbar and the four closed sections as on live', async () => {
    renderJournal();
    expect(
      await screen.findByText('2 задачи · готово 50%'),
    ).toBeInTheDocument();
    expect(
      screen.getByRole('button', { name: '+ Добавить задачу' }),
    ).toBeEnabled();
    expect(screen.getByText('Новые · Компания')).toBeInTheDocument();
    expect(
      screen.getByText('Регулярные задачи · Компания'),
    ).toBeInTheDocument();
    expect(screen.getByText('1 · Открыть ↓')).toBeInTheDocument();
    expect(screen.getAllByText('0 · Открыть ↓')).toHaveLength(3);
  });

  it('opens a section to its rows and an empty one to its empty text', async () => {
    renderJournal();
    const user = userEvent.setup();
    await user.click(await screen.findByText('Новые · Компания'));
    expect(
      await screen.findByDisplayValue('Позвонить поставщику'),
    ).toBeInTheDocument();
    expect(screen.getByText('1 · Свернуть ↑')).toBeInTheDocument();
    expect(
      screen.getByRole('combobox', { name: 'Переместить задачу в раздел' }),
    ).toHaveValue('not_started');
    await user.click(screen.getByText('Регулярные задачи · Компания'));
    expect(
      await screen.findByText('В разделе «Регулярные задачи» задач пока нет.'),
    ).toBeInTheDocument();
    expect(
      screen.getByRole('button', { name: '+ Добавить регулярную задачу' }),
    ).toBeInTheDocument();
  });
});
