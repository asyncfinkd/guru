import type { ProductGoal } from '@guru/api-client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { fireEvent, render, waitFor, within } from '@testing-library/react';

import { ProductGoalSection } from './product-goal';

const productId = 'product';
const projectId = 'project';
const savedPreview = 'Показать сохранённую версию';
const draftPreview = 'Показать мой черновик';
const saveDraft = 'Заменить сохранённую версию моим черновиком';
const discardDraft = 'Отбросить черновик';

function goal(version: number, description: string): ProductGoal {
  return {
    product_id: productId,
    version,
    metric: 'leads',
    mode: 'range',
    description,
    details: [{ metric: 'leads', description }],
    plan: {
      valid: false,
      has_plan: false,
      missing: [],
      errors: [],
      weekly_target: false,
      weeks: [],
      weeks_gap: false,
    },
  };
}

function setup() {
  let saved = goal(1, 'Initial goal');
  const writes: { version: string | null; description: string }[] = [];
  let releaseConflict: Promise<void> | undefined;
  vi.spyOn(globalThis, 'fetch').mockImplementation(async (request) => {
    if (!(request instanceof Request)) throw new Error('Expected a Request');
    if (request.method === 'GET') return Response.json(saved);
    const version = request.headers.get('If-Match');
    const { description } = (await request.json()) as { description: string };
    writes.push({ version, description });
    if (version !== String(saved.version)) {
      const current = saved;
      await releaseConflict;
      return Response.json(
        {
          error: {
            code: 'version_conflict',
            message: 'Conflict',
            details: { current },
          },
        },
        { status: 409 },
      );
    }
    saved = goal(saved.version + 1, description);
    return Response.json(saved);
  });

  function openTab() {
    // Separate query caches behave like separate browser tabs.
    const client = new QueryClient();
    const view = render(
      <QueryClientProvider client={client}>
        <ProductGoalSection projectId={projectId} productId={productId} />
      </QueryClientProvider>,
    );
    const tab = within(view.container);
    const description = () =>
      tab.getByRole('textbox', { name: 'Условия цели' });
    return {
      tab,
      description,
      edit: (value: string) => {
        const input = description();
        fireEvent.change(input, { target: { value } });
        fireEvent.blur(input);
      },
      click: (name: string) =>
        fireEvent.click(tab.getByRole('button', { name })),
    };
  }

  return {
    openTab,
    writes,
    lastSaved: () => saved,
    pauseConflicts: (until: Promise<void>) => {
      releaseConflict = until;
    },
  };
}

beforeEach(() => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  );
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

it('keeps the newest local draft, blocks queued writes, and lets the user compare both versions', async () => {
  const { openTab, writes, lastSaved, pauseConflicts } = setup();
  const first = openTab();
  const second = openTab();
  await waitFor(() => {
    expect(first.description()).toHaveValue('Initial goal');
    expect(second.description()).toHaveValue('Initial goal');
  });
  first.edit('First tab');
  await waitFor(() => expect(lastSaved().version).toBe(2));

  let release!: () => void;
  pauseConflicts(
    new Promise<void>((resolve) => {
      release = resolve;
    }),
  );
  second.edit('Second tab');
  await waitFor(() => expect(writes).toHaveLength(2));
  second.edit('Latest draft');
  release();
  await second.tab.findByRole('alert');

  expect(second.description()).toHaveValue('Latest draft');
  expect(second.description()).toBeDisabled();
  second.click(savedPreview);
  expect(second.description()).toHaveValue('First tab');
  second.click(draftPreview);
  expect(second.description()).toHaveValue('Latest draft');
  expect(lastSaved().description).toBe('First tab');
  expect(writes.map(({ version }) => version)).toEqual(['1', '1']);

  second.click(saveDraft);
  await waitFor(() => expect(lastSaved().description).toBe('Latest draft'));
  await waitFor(() => expect(second.tab.queryByRole('alert')).toBeNull());
  expect(writes.at(-1)).toEqual({ version: '2', description: 'Latest draft' });
});

it('keeps the draft again when another save wins, then lets the user discard it', async () => {
  const { openTab, writes, lastSaved } = setup();
  const first = openTab();
  const second = openTab();
  await waitFor(() => {
    expect(first.description()).toHaveValue('Initial goal');
    expect(second.description()).toHaveValue('Initial goal');
  });
  first.edit('First save');
  await waitFor(() => expect(lastSaved().version).toBe(2));
  second.edit('Local draft');
  await second.tab.findByRole('alert');

  first.edit('Newer save');
  await waitFor(() => expect(lastSaved().version).toBe(3));
  second.click(saveDraft);
  await waitFor(() => expect(writes).toHaveLength(4));
  await second.tab.findByRole('alert');
  expect(second.description()).toHaveValue('Local draft');
  expect(lastSaved().description).toBe('Newer save');
  expect(writes.at(-1)).toEqual({ version: '2', description: 'Local draft' });
  second.click(savedPreview);
  expect(second.description()).toHaveValue('Newer save');

  second.click(discardDraft);
  expect(second.tab.queryByRole('alert')).toBeNull();
  expect(second.description()).toBeEnabled();
  expect(second.description()).toHaveValue('Newer save');
  expect(writes).toHaveLength(4);

  second.edit('Continued edit');
  await waitFor(() => expect(lastSaved().description).toBe('Continued edit'));
  expect(writes.at(-1)).toEqual({
    version: '3',
    description: 'Continued edit',
  });
});
