import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { CopySearchPhrases } from './search-copy-phrases';

const originalClipboard = Object.getOwnPropertyDescriptor(
  navigator,
  'clipboard',
);
const copyLabel = /Копировать все фразы группы/;
const errorText = 'Не удалось скопировать. Попробуйте ещё раз';

function setClipboard(
  value: { writeText: (text: string) => Promise<void> } | undefined,
) {
  Object.defineProperty(navigator, 'clipboard', { configurable: true, value });
}

afterEach(() => {
  vi.useRealTimers();
  if (originalClipboard)
    Object.defineProperty(navigator, 'clipboard', originalClipboard);
  else Reflect.deleteProperty(navigator, 'clipboard');
});

describe("copying the current Search group's phrases", () => {
  it('waits for the clipboard and copies phrases in order', async () => {
    let finish!: () => void;
    const writeText = vi.fn(
      () =>
        new Promise<void>((resolve) => {
          finish = resolve;
        }),
    );
    setClipboard({ writeText });
    render(<CopySearchPhrases phrases={['фраза 1', 'фраза 2']} />);

    const button = screen.getByRole('button', { name: copyLabel });
    fireEvent.click(button);
    expect(writeText).toHaveBeenCalledExactlyOnceWith('фраза 1\nфраза 2');
    expect(button).toBeDisabled();
    expect(screen.queryByText('Скопировано')).not.toBeInTheDocument();

    await act(async () => finish());
    expect(screen.getByRole('button', { name: 'Скопировано' })).toBeEnabled();
  });

  it('reports a rejected write and lets the user retry', async () => {
    const writeText = vi
      .fn<(text: string) => Promise<void>>()
      .mockRejectedValueOnce(
        new DOMException('Permission denied', 'NotAllowedError'),
      )
      .mockResolvedValueOnce(undefined);
    setClipboard({ writeText });
    render(<CopySearchPhrases phrases={['фраза']} />);

    const button = screen.getByRole('button', { name: copyLabel });
    const status = screen.getByRole('status');
    expect(status).toBeEmptyDOMElement();
    await act(async () => fireEvent.click(button));
    expect(screen.getByRole('status')).toBe(status);
    expect(status).toHaveTextContent(errorText);
    expect(button).toBeEnabled();
    expect(screen.queryByText('Скопировано')).not.toBeInTheDocument();

    fireEvent.click(button);
    expect(
      await screen.findByRole('button', { name: 'Скопировано' }),
    ).toBeEnabled();
    expect(status).toBeEmptyDOMElement();
  });

  it('reports an unavailable clipboard and never shows success', () => {
    setClipboard(undefined);
    render(<CopySearchPhrases phrases={['фраза']} />);

    const button = screen.getByRole('button', { name: copyLabel });
    fireEvent.click(button);
    expect(screen.getByRole('status')).toHaveTextContent(errorText);
    expect(button).toBeEnabled();
    expect(screen.queryByText('Скопировано')).not.toBeInTheDocument();
  });

  it('restores the phrase count two seconds after a successful copy', async () => {
    vi.useFakeTimers();
    setClipboard({ writeText: vi.fn().mockResolvedValue(undefined) });
    render(<CopySearchPhrases phrases={['фраза 1', 'фраза 2']} />);

    await act(async () =>
      fireEvent.click(screen.getByRole('button', { name: copyLabel })),
    );
    act(() => vi.advanceTimersByTime(1_999));
    expect(screen.getByRole('button', { name: 'Скопировано' })).toBeVisible();

    act(() => vi.advanceTimersByTime(1));
    expect(
      screen.getByRole('button', { name: 'Копировать все фразы группы · 2' }),
    ).toBeEnabled();
  });

  it('keeps a later copy pending or failed after the earlier success timer would expire', async () => {
    vi.useFakeTimers();
    let reject!: () => void;
    const writeText = vi
      .fn<(text: string) => Promise<void>>()
      .mockResolvedValueOnce(undefined)
      .mockImplementationOnce(
        () =>
          new Promise<void>((_, fail) => {
            reject = () =>
              fail(new DOMException('Permission denied', 'NotAllowedError'));
          }),
      );
    setClipboard({ writeText });
    render(<CopySearchPhrases phrases={['фраза']} />);

    await act(async () =>
      fireEvent.click(screen.getByRole('button', { name: copyLabel })),
    );
    act(() => vi.advanceTimersByTime(1_999));
    fireEvent.click(screen.getByRole('button', { name: 'Скопировано' }));

    act(() => vi.advanceTimersByTime(1));
    expect(screen.getByRole('button', { name: copyLabel })).toBeDisabled();

    await act(async () => reject());
    expect(screen.getByRole('status')).toHaveTextContent(errorText);
    expect(screen.getByRole('button', { name: copyLabel })).toBeEnabled();
  });

  it('cancels the reset on unmount', async () => {
    vi.useFakeTimers();
    setClipboard({ writeText: vi.fn().mockResolvedValue(undefined) });
    const { unmount } = render(<CopySearchPhrases phrases={['фраза']} />);

    await act(async () =>
      fireEvent.click(screen.getByRole('button', { name: copyLabel })),
    );
    expect(vi.getTimerCount()).toBe(1);

    unmount();
    expect(vi.getTimerCount()).toBe(0);
    act(() => vi.advanceTimersByTime(2_000));
  });
});
