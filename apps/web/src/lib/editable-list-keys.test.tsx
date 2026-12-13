import { renderHook } from '@testing-library/react';
import { expect, it } from 'vitest';

import { useEditableListRows } from './editable-list-keys';

it('keeps the editor mounted when its saved value changes', () => {
  const { result, rerender } = renderHook(useEditableListRows<string>, {
    initialProps: ['First', 'Second'],
  });
  const original = result.current;

  rerender(['Updated first', 'Second']);

  expect(result.current).toEqual([
    { item: 'Updated first', id: original[0]?.id },
    original[1],
  ]);
});

it('preserves the identity of rows that move or survive removal', () => {
  const { result, rerender } = renderHook(useEditableListRows<string>, {
    initialProps: ['First', 'Second', 'Third'],
  });
  const original = result.current;

  rerender(['Third', 'First', 'Second']);
  expect(result.current).toEqual([original[2], original[0], original[1]]);

  rerender(['Third', 'Second']);
  expect(result.current).toEqual([original[2], original[1]]);
});
