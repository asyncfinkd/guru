import { describe, expect, it } from 'vitest';

import { toggleVisibility, visibleIds } from './segment-visibility';

const all = ['a', 'b', 'c'];

describe('Сегментация · Компания: segment chips', () => {
  it('from «Все» shows only the clicked segment, then adds and removes', () => {
    const one = toggleVisibility({ mode: 'all' }, 'b', all);
    expect(one).toEqual({ mode: 'selected', ids: ['b'] });
    const two = toggleVisibility(one, 'c', all);
    expect(two).toEqual({ mode: 'selected', ids: ['b', 'c'] });
    expect(toggleVisibility(two, 'b', all)).toEqual({
      mode: 'selected',
      ids: ['c'],
    });
  });

  it('never becomes empty and turns into «Все» when everything is selected', () => {
    expect(
      toggleVisibility({ mode: 'selected', ids: ['a'] }, 'a', all),
    ).toEqual({ mode: 'selected', ids: ['a'] });
    expect(
      toggleVisibility({ mode: 'selected', ids: ['a', 'b'] }, 'c', all),
    ).toEqual({ mode: 'all' });
    expect(
      toggleVisibility({ mode: 'selected', ids: ['a'] }, null, all),
    ).toEqual({ mode: 'all' });
  });

  it('ignores ids of removed segments', () => {
    expect(visibleIds({ mode: 'selected', ids: ['gone'] }, all)).toEqual(
      new Set(all),
    );
  });
});
