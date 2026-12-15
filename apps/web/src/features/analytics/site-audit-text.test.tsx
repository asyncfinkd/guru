import { fireEvent, render, screen } from '@testing-library/react';

import { Text } from './site-audit-parts';
import { ProductCtaChoices } from './site-audit-parts-model';
import { SiteCtaField } from './site-audit-site';

describe.each([
  { name: 'site-audit text', Field: Text },
  { name: 'site-audit CTA', Field: SiteCtaField },
])('$name', ({ Field }) => {
  it('keeps the active edit when the previous site audit save returns', () => {
    const save = vi.fn();
    const field = (value: string) => (
      <Field label='Цена' value={value} onSave={save} />
    );
    const { rerender } = render(field('5 000 ₽'));
    const input = screen.getByRole<HTMLInputElement>('textbox', {
      name: 'Цена',
    });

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
        <Field label='Цена' value={value} onSave={save} />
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
});

it('can save a CTA from the product offer picker', () => {
  const save = vi.fn();
  const field = (value: string) => (
    <ProductCtaChoices value={[{ role: 'primary', value: 'Оформить заказ' }]}>
      <SiteCtaField label='Текст основной кнопки' value={value} onSave={save} />
    </ProductCtaChoices>
  );
  const { rerender } = render(field('Купить'));
  fireEvent.click(screen.getByRole('textbox'));
  fireEvent.click(screen.getByRole('button', { name: /Оформить заказ/ }));
  expect(save).toHaveBeenLastCalledWith('Оформить заказ');
  rerender(field('Оформить заказ'));
  expect(screen.getByRole('textbox')).toHaveValue('Оформить заказ');
});
