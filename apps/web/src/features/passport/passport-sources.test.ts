import type { YandexSourceView } from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import { resourceLabel } from './passport-source-panels-model';
import { cardLine } from './passport-sources-model';

const view = (over: Partial<YandexSourceView>): YandexSourceView => ({
  source: 'metrika',
  state: 'not_connected',
  account: null,
  resource: null,
  access: null,
  checked_at: null,
  error: null,
  note: 'needs_account',
  advertiser: '',
  ...over,
});

describe('passport sources (docs/integrations/yandex.md «Passport cards»)', () => {
  it('labels a resource as name · site · account · №id', () => {
    expect(
      resourceLabel({
        id: '98765432',
        name: 'Пиццерия',
        owner: 'owner',
        site: 'https://pizza.ru/',
      }),
    ).toBe('Пиццерия · https://pizza.ru/ · owner · №98765432');
    expect(resourceLabel({ id: '1', name: '', owner: '', site: '' })).toBe(
      '№1',
    );
    expect(
      resourceLabel({
        id: '316033729',
        name: '',
        owner: 'k-apple-ru',
        site: 'https://k-apple.ru/',
      }),
    ).toBe('https://k-apple.ru/ · k-apple-ru · №316033729');
  });

  it('shows the explicit feedback first, then the grant state, then the last error', () => {
    expect(
      cardLine(
        view({ error: 'rate_limit' }),
        { key: 'feedback.confirmed' },
        undefined,
      ),
    ).toEqual({
      f: { key: 'feedback.confirmed' },
      error: false,
    });
    expect(
      cardLine(view({ state: 'reauthorize' }), undefined, undefined)?.f,
    ).toEqual({
      code: 'authorization_revoked',
    });
    expect(
      cardLine(view({ state: 'not_configured' }), undefined, undefined),
    ).toEqual({
      f: { code: 'not_configured' },
      error: false,
    });
    expect(
      cardLine(
        view({ source: 'wordstat', state: 'not_configured' }),
        undefined,
        undefined,
      ),
    ).toBeNull();
    expect(
      cardLine(
        view({ state: 'authorized', error: 'host_not_found' }),
        undefined,
        undefined,
      ),
    ).toEqual({
      f: { code: 'host_not_found' },
      error: true,
    });
    expect(
      cardLine(
        view({ state: 'connected', error: 'rate_limit' }),
        undefined,
        undefined,
      ),
    ).toBeNull();
    const options = [
      {
        id: '1',
        name: '',
        owner: '',
        site: '',
        client_login: '',
        campaigns: [],
      },
    ];
    expect(
      cardLine(view({ state: 'authorized' }), undefined, {
        options,
        selected: '',
      })?.f,
    ).toEqual({
      key: 'feedback.choose',
    });
  });
});
