import type { PageSemantics } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from '@testing-library/react';
import { useState } from 'react';

import { PageSemanticsCtx } from './site-audit-semantics-model';
import { PageSemanticsSection } from './site-audit-semantics';

const page = 'home';
const initial = 'Initial query';
const response = (value: string): { semantics: PageSemantics[] } => ({
  semantics: [
    {
      page,
      keywords: [{ value, key: value.toLowerCase(), not_relevant: false }],
    },
  ],
});

type Save = (
  page: string,
  values: string[],
) => Promise<ReturnType<typeof response> | null>;

function Fixture({ request }: { request: Save }) {
  const [pages, setPages] = useState(response(initial).semantics);
  return (
    <PageSemanticsCtx
      value={{
        projectId: 'project',
        pages,
        save: async (page, values) => {
          const result = await request(page, values);
          if (result) setPages(result.semantics);
          return result;
        },
        pick: async () => null,
        notRelevant: async () => null,
        analyze: async () => null,
        preview: async () => null,
        apply: async () => null,
      }}
    >
      <PageSemanticsSection page={page} name='Home' />
    </PageSemanticsCtx>
  );
}

function setup(request: Save) {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <Fixture request={request} />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByText('Семантика страницы'));
}

const query = () => screen.getByRole('textbox', { name: 'Поисковый запрос 1' });

function edit(value: string) {
  const input = query();
  fireEvent.focus(input);
  fireEvent.change(input, { target: { value } });
  fireEvent.blur(input);
}

it('keeps a failed draft and retries the same input without further edits', async () => {
  const request = vi
    .fn<Save>()
    .mockResolvedValueOnce(null)
    .mockResolvedValueOnce(response('Updated query'));
  setup(request);
  edit(' Updated query ');

  const retry = await screen.findByRole('button', {
    name: 'Повторить сохранение',
  });
  expect(query()).toHaveValue(' Updated query ');
  fireEvent.click(retry);
  await waitFor(() => expect(query()).toHaveValue('Updated query'));
  expect(request.mock.calls).toEqual([
    [page, [' Updated query ']],
    [page, [' Updated query ']],
  ]);
  expect(screen.queryByRole('alert')).toBeNull();

  fireEvent.blur(query());
  expect(request).toHaveBeenCalledTimes(2);
});

it('deduplicates an in-flight save and keeps a later revert visible through the old response', async () => {
  let finishFirst!: (result: ReturnType<typeof response>) => void;
  let finishSecond!: (result: ReturnType<typeof response>) => void;
  const first = new Promise<ReturnType<typeof response>>((resolve) => {
    finishFirst = resolve;
  });
  const second = new Promise<ReturnType<typeof response>>((resolve) => {
    finishSecond = resolve;
  });
  const request = vi
    .fn<Save>()
    .mockReturnValueOnce(first)
    .mockImplementationOnce(() => first.then(() => second));
  setup(request);
  edit('First changed query');
  fireEvent.focus(query());
  fireEvent.blur(query());
  expect(request).toHaveBeenCalledTimes(1);

  edit(initial);
  expect(request.mock.calls).toEqual([
    [page, ['First changed query']],
    [page, [initial]],
  ]);
  await act(async () => finishFirst(response('First changed query')));
  expect(query()).toHaveValue(initial);

  await act(async () => finishSecond(response(initial)));
  expect(query()).toHaveValue(initial);
  expect(screen.queryByRole('alert')).toBeNull();
});
