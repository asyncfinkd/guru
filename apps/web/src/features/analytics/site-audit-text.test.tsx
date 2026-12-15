import { fireEvent, render, screen } from '@testing-library/react';

import { Text } from './site-audit-parts';

it('keeps the active edit when the previous site audit save returns', () => {
  const save = vi.fn();
  const field = (value: string) => (
    <Text label='Цена' value={value} onSave={save} />
  );
  const { rerender } = render(field('5 000 ₽'));
  const input = screen.getByRole<HTMLInputElement>('textbox', { name: 'Цена' });

  fireEvent.change(input, { target: { value: '6 000 ₽' } });
  fireEvent.blur(input);
  expect(save).toHaveBeenLastCalledWith('6 000 ₽');

  input.focus();
  fireEvent.change(input, { target: { value: '7 000 ₽' } });
  rerender(field('6 000 ₽'));
  expect(input).toHaveFocus();
  expect(input).toHaveValue('7 000 ₽');

  fireEvent.blur(input);
  expect(save).toHaveBeenLastCalledWith('7 000 ₽');
  rerender(field('7 000 ₽'));
  rerender(field('8 000 ₽'));
  expect(input).toHaveValue('8 000 ₽');
});

it.each(['5 000 ₽', '7 000 ₽'])(
  'keeps a second submitted value (%s) while the first save is confirmed',
  (next) => {
    const save = vi.fn();
    const field = (value: string) => (
      <Text label='Цена' value={value} onSave={save} />
    );
    const { rerender } = render(field('5 000 ₽'));
    const input = screen.getByRole('textbox', { name: 'Цена' });

    fireEvent.change(input, { target: { value: '6 000 ₽' } });
    fireEvent.blur(input);
    fireEvent.change(input, { target: { value: next } });
    fireEvent.blur(input);
    expect(save.mock.calls).toEqual([['6 000 ₽'], [next]]);

    rerender(field('6 000 ₽'));
    expect(input).toHaveValue(next);
    rerender(field(next));
    rerender(field('8 000 ₽'));
    expect(input).toHaveValue('8 000 ₽');
  },
);
