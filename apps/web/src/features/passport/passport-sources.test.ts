import type { YandexSourceView } from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import { resourceLabel } from './passport-source-panels-model';
import {
  actionText,
  cardLine,
  needsMetrikaAccountChoice,
} from './passport-sources-model';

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

  it('offers choosing a Metrika account and distinguishes API denial from missing OAuth scope', () => {
    const denied = view({
      state: 'authorized',
      error: 'permission_missing',
      metrika_read_scope: true,
    });
    expect(needsMetrikaAccountChoice(denied)).toBe(true);
    expect(
      needsMetrikaAccountChoice(
        view({ state: 'authorized', metrika_read_scope: false }),
      ),
    ).toBe(true);
    expect(
      needsMetrikaAccountChoice(
        view({
          state: 'authorized',
          error: 'binding_mismatch',
          metrika_read_scope: true,
        }),
      ),
    ).toBe(false);
    expect(
      needsMetrikaAccountChoice(
        view({
          source: 'direct',
          state: 'authorized',
          error: 'permission_missing',
        }),
      ),
    ).toBe(false);
    const t = (key: string) => key;
    expect(actionText(t, 'permission_missing', 'metrika', true)).toBe(
      'passportSources.feedback.metrikaResourceDenied',
    );
    expect(actionText(t, 'permission_missing', 'metrika', false)).toContain(
      'passportSources.feedback.metrikaScope',
    );
    expect(
      actionText(t, 'metrika_write_scope_unavailable', 'metrika', true),
    ).toBe('passportSources.actions.metrika_write_scope_unavailable');
    expect(
      actionText(t, 'metrika_write_permission_missing', 'metrika', true),
    ).toBe('passportSources.actions.metrika_write_permission_missing');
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
