import i18n from '../../i18n';
import type {
  WebmasterPageObservation,
  WebmasterService,
  WebmasterStep,
  YandexSourceView,
} from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import {
  connectionView,
  metrikaAuditFact,
  webmasterHistory,
  webmasterMarker,
  webmasterSettingUrl,
  webmasterStateKey,
  webmasterStepView,
} from './webmaster-view';

const k = 'traffic.webmaster';
const step = (over: Partial<WebmasterStep>): WebmasterStep => ({
  id: 's11',
  number: '1.1',
  manual: true,
  state: 'not_started',
  ...over,
});
const conn = (over: Partial<YandexSourceView> = {}) =>
  ({
    source: 'webmaster',
    state: 'not_connected',
    note: 'connect',
    advertiser: '',
    ...over,
  }) as YandexSourceView;
const service = (over: Partial<WebmasterService> = {}) =>
  ({
    site_target: true,
    https_confirmed: false,
    pages_current: false,
    connection: conn(),
    ...over,
  }) as WebmasterService;
const keys = (v: { facts: { key: string }[] }) => v.facts.map((f) => f.key);

const observation = (over: Partial<WebmasterPageObservation> = {}) =>
  ({
    pages: [
      {
        input: 'https://a.ru/',
        url: 'https://a.ru/',
        code: 200,
        issues: [],
        result: 'passed',
        rule: '',
      },
      {
        input: 'https://a.ru/x',
        url: 'https://a.ru/x',
        code: 404,
        issues: ['http_error'],
        result: 'failed',
        rule: '',
      },
    ],
    sitemap: {
      result: 'failed',
      files: [],
      issues: [],
      partial: false,
      total_locations: 0,
    },
    coverage: {
      total: 2,
      checked: 2,
      available: 1,
      problems: 1,
      unknown: 0,
      complete: true,
    },
    ...over,
  }) as WebmasterPageObservation;

describe('Яндекс Вебмастер · Компания', () => {
  it('asks for the observation until a step is confirmed', () => {
    const v = webmasterStepView(step({}), service());
    expect(v).toEqual({
      labelKey: 'traffic.status.not_started',
      facts: [{ key: `${k}.fact.connection` }],
      action: true,
      nextKey: `${k}.next.manual`,
      confirm: true,
      reset: false,
    });
    // Without a site the confirmation is not offered.
    expect(
      webmasterStepView(step({}), service({ site_target: false })).confirm,
    ).toBe(false);
    // A connected grant with a confirmed site says so.
    const connected = service({
      connection: conn({ state: 'connected', access: 'available' }),
    });
    expect(keys(webmasterStepView(step({}), connected))).toEqual([
      `${k}.fact.apiConnected`,
    ]);
  });

  it('shows a confirmed step with the domain check', () => {
    const v = webmasterStepView(
      step({ state: 'ready', result: 'done' }),
      service({ https_confirmed: true }),
    );
    expect(keys(v)).toEqual([`${k}.fact.confirmed`, `${k}.fact.https`]);
    expect([v.action, v.confirm, v.reset]).toEqual([false, false, true]);
    expect(
      keys(
        webmasterStepView(
          step({ id: 's12', state: 'ready' }),
          service({ https_confirmed: true }),
        ),
      ),
    ).toEqual([`${k}.fact.confirmed`]);
  });

  it('explains what the Webmaster API decided for 1.1 / 1.2', () => {
    const v = webmasterStepView(
      step({ id: 's12', state: 'ready', api: 'ready' }),
      service(),
    );
    expect(keys(v)).toEqual([`${k}.fact.apiReady.s12`]);
    expect(v.action).toBe(false);
    const api = (error: string) =>
      service({
        api: {
          error,
          status: 'unavailable',
          target: '',
          checked_at: '',
        } as WebmasterService['api'],
      });
    expect(
      keys(
        webmasterStepView(
          step({ state: 'problem', api: 'problem' }),
          api('host_not_found'),
        ),
      ),
    ).toEqual([`${k}.fact.apiError.host_not_found`]);
    expect(
      keys(
        webmasterStepView(
          step({ state: 'problem', api: 'problem' }),
          api('other'),
        ),
      ),
    ).toEqual([`${k}.fact.apiFallback`]);
    expect(
      keys(
        webmasterStepView(
          step({ state: 'needs_check', api: 'needs_check' }),
          service(),
        ),
      ),
    ).toEqual([`${k}.fact.apiHttps`]);
  });

  it('leaves the automatic checks waiting for the first run', () => {
    const v = webmasterStepView(step({ id: 's22', manual: false }), service());
    expect(v.labelKey).toBe(`${k}.actionNeeded`);
    expect(keys(v)).toEqual([`${k}.fact.notRun`]);
    expect(v.nextKey).toBe(`${k}.next.auto`);
    expect(
      keys(webmasterStepView(step({ state: 'not_needed' }), service())),
    ).toEqual([`${k}.fact.notNeeded`]);
    // A stale run asks for a new one.
    const stale = webmasterStepView(
      step({ id: 's21', manual: false }),
      service({ pages: observation() }),
    );
    expect(keys(stale)).toEqual([`${k}.fact.stale`]);
  });

  it('reports the crawl and the Sitemap problem of the API', () => {
    const s = service({
      pages: observation(),
      pages_current: true,
      api_sitemap: 'undiscovered',
    });
    const v34 = webmasterStepView(
      step({ id: 's34', manual: false, state: 'problem', crawl: 'failed' }),
      s,
    );
    expect(keys(v34)).toEqual([
      `${k}.fact.failed`,
      `${k}.fact.sitemapStep`,
      `${k}.fact.apiSitemapUndiscovered`,
    ]);
    expect(v34.primary).toEqual({
      url: 'https://a.ru/x',
      fact: { key: `${k}.issue.http_error`, params: { code: 404, rule: '' } },
    });
    expect(v34.nextKey).toBe(`${k}.next.issue`);
    const v21 = webmasterStepView(
      step({ id: 's21', manual: false, state: 'ready', crawl: 'passed' }),
      s,
    );
    expect(v21.facts).toEqual([
      { key: `${k}.fact.passed.s21`, params: { count: 2 } },
    ]);
    expect(v21.labelKey).toBe('traffic.status.ready');
    const v22 = webmasterStepView(
      step({
        id: 's22',
        manual: false,
        state: 'needs_check',
        crawl: 'unknown',
      }),
      s,
    );
    expect(v22.labelKey).toBe(`${k}.cantCheck`);
    expect(v22.primary).toBeUndefined();
  });

  it('labels the connection like live', () => {
    expect(connectionView(conn())).toMatchObject({
      label: `${k}.connection.label.not_connected`,
      connected: false,
    });
    expect(connectionView(conn({ state: 'connected' }))).toMatchObject({
      auth: `${k}.connection.auth.authorized`,
      site: `${k}.connection.site.available`,
      connected: true,
    });
    expect(
      connectionView(conn({ state: 'authorized', access: 'forbidden' })).label,
    ).toBe(`${k}.connection.label.forbidden`);
  });

  it('labels states and markers like live', () => {
    expect(webmasterStateKey('needs_check')).toBe('traffic.needsCheck');
    expect(webmasterStateKey('recheck')).toBe('traffic.status.recheck');
    expect(webmasterMarker('ready')).toBe('✓');
    expect(webmasterMarker('problem')).toBe('!');
    expect(webmasterMarker('in_progress')).toBe('');
  });

  it('prints the saved mark', () => {
    expect(webmasterHistory(step({}))).toBe('{}');
    expect(
      JSON.parse(
        webmasterHistory(
          step({ result: 'review', made_for: '["https://a.ru",""]' }),
        ),
      ),
    ).toEqual({
      result: 'pending',
      fingerprint: '["https://a.ru",""]',
    });
  });
});

describe('HTML counter result for company Metrika', () => {
  it('compares the Metrika counter with the published home page', () => {
    const a = 'traffic.yandex.audit';
    expect(metrikaAuditFact('', ['1']).key).toBe(`${a}.metrikaNoCounter`);
    expect(metrikaAuditFact('5', ['5'])).toEqual({
      key: `${a}.metrikaFound`,
      params: { id: '5' },
    });
    expect(metrikaAuditFact('5', ['6', '7'])).toEqual({
      key: `${a}.metrikaOther`,
      params: { ids: '6, 7' },
    });
    expect(metrikaAuditFact('5', []).key).toBe(`${a}.metrikaMissing`);
    expect(metrikaAuditFact('5', null).key).toBe(`${a}.metrikaUnchecked`);
  });
});

describe('webmasterSettingUrl', () => {
  it('opens «Файлы Sitemap» on 2.2 and «Переобход страниц» on 3.4, not a registrar help page', () => {
    expect(webmasterSettingUrl('s22')).toBe(
      'https://webmaster.yandex.ru/site/indexing/sitemap/',
    );
    expect(webmasterSettingUrl('s34')).toBe(
      'https://webmaster.yandex.ru/site/indexing/reindex/',
    );
  });

  it('falls back to the Вебмастер home for other steps', () => {
    expect(webmasterSettingUrl('s11')).toBe('https://webmaster.yandex.ru/');
  });
});

/** docs/domain/01-gates-0-2.md «Яндекс Вебмастер · Компания» 3.4, issue #27. */
describe('3.4 says what GURU checks', () => {
  const t = (key: string) => i18n.t(`traffic.webmaster.${key}`);

  it('describes the technical check and the Sitemap, not a Metrika crawl', () => {
    const what = t('step.s34.what');
    expect(what).toMatch(/техническую доступность/);
    expect(what).toMatch(/Sitemap/);
    expect(what).not.toMatch(/счётчик|Метрик/);
  });

  it('«Готово» describes technical readiness and points to the separate recrawl statuses', () => {
    expect(t('fact.passed.s34')).toBe(
      'Страницы и Sitemap технически готовы к индексации. Статусы запросов на переобход показаны в списке страниц компании.',
    );
  });

  it('keeps «Обход по счётчикам» as an optional hint that does not affect the state', () => {
    expect(t('how.metrikaCrawl')).toMatch(
      /не проверяет, и на статус шага она не влияет/,
    );
  });
});
