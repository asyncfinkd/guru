import { fireEvent, render, screen } from '@testing-library/react';
import type { MouseEventHandler, ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { RsyaCompetitorSites } from './rsya-competitor-sites';

const { openTarget } = vi.hoisted(() => ({ openTarget: vi.fn() }));

vi.mock('../navigator/use-open-target', () => ({
  useOpenTarget: () => openTarget,
}));
vi.mock('@tanstack/react-router', () => ({
  Link: ({
    children,
    onClick,
    hash,
  }: {
    children: ReactNode;
    onClick: MouseEventHandler;
    hash: string;
  }) => (
    <a href={`#${hash}`} onClick={onClick}>
      {children}
    </a>
  ),
}));

describe('РСЯ competitor recommendations', () => {
  it("shows only the domains from the currently selected product's launch", () => {
    const { rerender } = render(
      <RsyaCompetitorSites
        scope={{ projectId: 'p', productId: 'first' }}
        domains={['livemaster.ru', 'wildberries.ru']}
      />,
    );

    expect(
      screen.getAllByRole('listitem').map((item) => item.textContent),
    ).toEqual(['livemaster.ru', 'wildberries.ru']);
    expect(screen.queryByRole('link')).not.toBeInTheDocument();

    rerender(
      <RsyaCompetitorSites
        scope={{ projectId: 'p', productId: 'second' }}
        domains={['example.com']}
      />,
    );
    expect(
      screen.getAllByRole('listitem').map((item) => item.textContent),
    ).toEqual(['example.com']);
  });

  it('opens Gate 1 comparison for that product when there are no domains', () => {
    render(
      <RsyaCompetitorSites
        scope={{ projectId: 'p', productId: 'selected' }}
        domains={[]}
      />,
    );

    fireEvent.click(
      screen.getByRole('link', { name: 'Открыть сравнение проектов продукта' }),
    );
    expect(openTarget).toHaveBeenCalledExactlyOnceWith({
      page: { gate: 'analytics' },
      selector: '#product-comparison-block > details',
      productId: 'selected',
    });
  });

  it('opens the company comparison without selecting a product', () => {
    openTarget.mockClear();
    render(<RsyaCompetitorSites scope={{ projectId: 'p' }} domains={[]} />);

    fireEvent.click(
      screen.getByRole('link', { name: 'Открыть сравнение проектов компании' }),
    );
    expect(openTarget).toHaveBeenCalledExactlyOnceWith({
      page: { gate: 'analytics' },
      selector: '#analytics-company-comparison',
    });
  });
});
