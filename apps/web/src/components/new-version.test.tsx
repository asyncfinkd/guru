import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  act,
  fireEvent,
  render,
  renderHook,
  screen,
  waitFor,
} from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { VersionCheck } from '../lib/version';
import { NewVersionDialog, useNewVersion } from './new-version';

afterEach(() => {
  vi.useRealTimers();
  document.getElementById('root')?.remove();
});

/** docs/DEPLOY.md «Новая версия». */
describe('Новая версия: detection', () => {
  it('stays quiet while the deployed build is the same', async () => {
    const check = vi.fn(async (): Promise<VersionCheck> => 'same');
    const { result } = renderHook(() => useNewVersion(true, check));
    await waitFor(() => expect(check).toHaveBeenCalled());
    expect(result.current).toBe(false);
  });

  it('turns on when a deploy is found on return to the tab', async () => {
    let answer: VersionCheck = 'same';
    const check = vi.fn(async () => answer);
    const { result } = renderHook(() => useNewVersion(true, check));
    await waitFor(() => expect(check).toHaveBeenCalledTimes(1));
    answer = 'new';
    act(() => {
      document.dispatchEvent(new Event('visibilitychange'));
    });
    await waitFor(() => expect(result.current).toBe(true));
  });

  it('checks again on the interval', async () => {
    vi.useFakeTimers();
    let answer: VersionCheck = 'same';
    const check = vi.fn(async () => answer);
    const { result } = renderHook(() => useNewVersion(true, check));
    await act(async () => {});
    answer = 'new';
    await act(async () => {
      await vi.advanceTimersByTimeAsync(30_000);
    });
    expect(result.current).toBe(true);
  });

  it('treats a failed lazy chunk as a deploy', () => {
    const { result } = renderHook(() =>
      useNewVersion(true, async () => 'same'),
    );
    act(() => {
      window.dispatchEvent(
        new Event('vite:preloadError', { cancelable: true }),
      );
    });
    expect(result.current).toBe(true);
  });

  it('does nothing when disabled (dev builds)', async () => {
    const check = vi.fn(async (): Promise<VersionCheck> => 'new');
    const { result } = renderHook(() => useNewVersion(false, check));
    await act(async () => {});
    expect(check).not.toHaveBeenCalled();
    expect(result.current).toBe(false);
  });
});

describe('Новая версия: dialog', () => {
  const mount = (client = new QueryClient(), reload = vi.fn()) => {
    const root = document.createElement('div');
    root.id = 'root';
    document.body.appendChild(root);
    render(
      <QueryClientProvider client={client}>
        <NewVersionDialog reload={reload} />
      </QueryClientProvider>,
    );
    return { root, reload };
  };

  it('blocks the app and offers only «Обновить»', () => {
    const { root } = mount();
    expect(
      screen.getByRole('alertdialog', { name: 'Доступна новая версия GURU' }),
    ).toBeInTheDocument();
    expect(root).toHaveAttribute('inert');
    const button = screen.getByRole('button', { name: 'Обновить' });
    expect(button).toHaveFocus();
    expect(screen.getAllByRole('button')).toHaveLength(1);
    fireEvent.keyDown(button, { key: 'Escape' });
    expect(screen.getByRole('alertdialog')).toBeInTheDocument();
  });

  it('reloads after the click once no save is in flight', async () => {
    vi.useFakeTimers();
    const { reload } = mount();
    fireEvent.click(screen.getByRole('button', { name: 'Обновить' }));
    expect(screen.getByRole('button', { name: /Обновляем/ })).toBeDisabled();
    expect(reload).not.toHaveBeenCalled();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(700);
    });
    expect(reload).toHaveBeenCalledTimes(1);
  });

  it('waits for a save in flight before reloading', async () => {
    vi.useFakeTimers();
    const client = new QueryClient();
    let finish = () => {};
    const { reload } = mount(client);
    act(() => {
      void client
        .getMutationCache()
        .build(client, {
          mutationFn: () => new Promise<void>((r) => (finish = r)),
        })
        .execute(undefined);
    });
    fireEvent.click(screen.getByRole('button', { name: 'Обновить' }));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(2_000);
    });
    expect(
      screen.getByRole('button', { name: /Сохраняем изменения/ }),
    ).toBeInTheDocument();
    expect(reload).not.toHaveBeenCalled();
    await act(async () => {
      finish();
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(reload).toHaveBeenCalledTimes(1);
  });
});
