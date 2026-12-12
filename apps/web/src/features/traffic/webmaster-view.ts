import type {
  TrafficStepResult,
  TrafficStepState,
  WebmasterPageResult,
  WebmasterService,
  WebmasterStep,
  YandexSourceView,
} from '@guru/api-client';

const k = 'traffic.webmaster';

/** «Яндекс Вебмастер» home: the manual steps and the generic «Открыть Вебмастер» links. */
export const WEBMASTER_URL = 'https://webmaster.yandex.ru/';

/** Sections of «Яндекс Вебмастер» behind «Открыть настройку» of the automatic steps (2.2 «Файлы Sitemap», 3.4
 * «Переобход страниц»); Вебмастер asks which site when the link has no host. */
const SETTING_URLS: Record<string, string> = {
  s22: 'https://webmaster.yandex.ru/site/indexing/sitemap/',
  s34: 'https://webmaster.yandex.ru/site/indexing/reindex/',
};

/** Яндекс help on «Обход по счётчикам»: an optional setting in 3.4 «Как сделать», not a readiness condition (#27). */
export const METRIKA_CRAWL_HELP =
  'https://yandex.ru/support/webmaster/ru/indexing-options/link-metrica';

/** «Открыть настройку» of a step: its «Яндекс Вебмастер» section, else the Вебмастер home. */
export function webmasterSettingUrl(stepId: string): string {
  return SETTING_URLS[stepId] ?? WEBMASTER_URL;
}

/** i18n key of a step state (legacy `g2wmLabel`). */
export function webmasterStateKey(state: TrafficStepState): string {
  switch (state) {
    case 'needs_check':
    case 'review':
      return 'traffic.needsCheck';
    case 'ready':
      return 'traffic.status.ready';
    case 'problem':
      return 'traffic.status.problem';
    case 'not_needed':
      return 'traffic.status.not_needed';
    case 'recheck':
      return 'traffic.status.recheck';
    case 'in_progress':
      return 'traffic.status.in_progress';
    default:
      return 'traffic.status.not_started';
  }
}

/** The marker before a step title: ✓ ready, ! problem. */
export function webmasterMarker(state: TrafficStepState): string {
  return state === 'ready' ? '✓' : state === 'problem' ? '!' : '';
}

/** A sentence of «Результат: …»: an i18n key and its values. */
export type Fact = { key: string; params?: Record<string, unknown> };

export type WebmasterStepView = {
  /** «Текущее состояние: …» as an i18n key. */
  labelKey: string;
  /** «Результат: …», joined. */
  facts: Fact[];
  /** «Как сделать» with «Где нажать / Как проверить» (and «Следующее действие» unless not needed); otherwise only
   * the instruction. */
  action: boolean;
  /** «Следующее действие: …» as an i18n key. */
  nextKey: string;
  /** The first page problem: «{url}: {message}». */
  primary?: { url: string; fact: Fact };
  /** «Подтвердить успешную проверку в сервисе» with its «Критерий успеха». */
  confirm: boolean;
  /** «Снять подтверждение» is shown (enabled only for a confirmed step). */
  reset: boolean;
};

/** The message of a page problem (legacy `issue(code, message)`). */
export function issueFact(page: WebmasterPageResult, code: string): Fact {
  return {
    key: `${k}.issue.${code}`,
    params: { code: page.code ?? '', rule: page.rule },
  };
}

/**
 * What a step shows (legacy `g2wmDiagnosticStepHtml`): 1.1 / 1.2 from the Webmaster API read, else the user's
 * observation in the service; 2.1, 2.2, 3.4 from the public crawl, with the Sitemap problem the API reports.
 */
export function webmasterStepView(
  step: WebmasterStep,
  service: WebmasterService,
): WebmasterStepView {
  if (step.state === 'not_needed')
    return {
      labelKey: 'traffic.status.not_needed',
      facts: [{ key: `${k}.fact.notNeeded` }],
      action: true,
      nextKey: '',
      confirm: false,
      reset: false,
    };
  return step.manual ? manualView(step, service) : automaticView(step, service);
}

const API_ERRORS = [
  'host_not_found',
  'host_not_verified',
  'permission_missing',
];

function manualView(
  step: WebmasterStep,
  service: WebmasterService,
): WebmasterStepView {
  const ready = step.state === 'ready';
  const facts: Fact[] = [];
  if (step.api === 'ready')
    facts.push({ key: `${k}.fact.apiReady.${step.id}` });
  else if (step.api === 'needs_check')
    facts.push({ key: `${k}.fact.apiHttps` });
  else if (step.api === 'problem') {
    const e = service.api?.error ?? '';
    facts.push({
      key: API_ERRORS.includes(e)
        ? `${k}.fact.apiError.${e}`
        : `${k}.fact.apiFallback`,
    });
  } else if (ready) facts.push({ key: `${k}.fact.confirmed` });
  else if (siteConfirmed(service.connection))
    facts.push({ key: `${k}.fact.apiConnected` });
  else facts.push({ key: `${k}.fact.connection` });
  if (step.id === 's11' && service.https_confirmed)
    facts.push({ key: `${k}.fact.https` });
  return {
    labelKey: webmasterStateKey(step.state),
    facts,
    action: !ready,
    nextKey: `${k}.next.manual`,
    confirm: !ready && service.site_target,
    reset: !!step.result,
  };
}

/** The bound site was found and access confirmed (legacy `siteAccessStatus`). */
function siteConfirmed(c: YandexSourceView) {
  return c.state === 'connected' && c.access !== 'forbidden';
}

function automaticView(
  step: WebmasterStep,
  service: WebmasterService,
): WebmasterStepView {
  const o = service.pages;
  const current = service.pages_current && !!o;
  const facts: Fact[] = [];
  if (!o) facts.push({ key: `${k}.fact.notRun` });
  else if (!current) facts.push({ key: `${k}.fact.stale` });
  else if (step.crawl === 'passed')
    facts.push({
      key: `${k}.fact.passed.${step.id}`,
      params: { count: o.pages.length },
    });
  else
    facts.push({
      key: `${k}.fact.${step.crawl === 'failed' ? 'failed' : 'unknown'}`,
    });
  const mapIssue =
    current && step.id === 's34' && o.sitemap.result !== 'passed';
  if (mapIssue) facts.push({ key: `${k}.fact.sitemapStep` });
  if (step.id !== 's21' && service.api_sitemap)
    facts.push({
      key: `${k}.fact.${service.api_sitemap === 'errors' ? 'apiSitemapErrors' : 'apiSitemapUndiscovered'}`,
    });
  const page =
    current && step.id !== 's22'
      ? o.pages.find((p) => p.issues.length > 0)
      : undefined;
  const primary = page && {
    url: page.url,
    fact: issueFact(page, page.issues[0] ?? ''),
  };
  const label =
    step.state === 'ready'
      ? 'traffic.status.ready'
      : current && step.crawl === 'unknown'
        ? `${k}.cantCheck`
        : `${k}.actionNeeded`;
  return {
    labelKey: label,
    facts,
    action: !!primary || mapIssue || !current,
    nextKey: primary
      ? `${k}.next.issue`
      : mapIssue
        ? `${k}.next.sitemap`
        : `${k}.next.auto`,
    primary,
    confirm: false,
    reset: false,
  };
}

/** The saved mark as legacy shows it in «История и сохранённые пользовательские отметки». */
export function webmasterHistory(step: WebmasterStep): string {
  if (!step.result) return '{}';
  const result: Record<TrafficStepResult, string> = {
    done: 'passed',
    failed: 'failed',
    review: 'pending',
    not_needed: 'not_needed',
  };
  return JSON.stringify(
    { result: result[step.result], fingerprint: step.made_for ?? '' },
    null,
    2,
  );
}

/** «Подключение Яндекс Вебмастера» (legacy `g2wmOauthLabel` and the panel facts) as i18n keys. */
export function connectionView(c: YandexSourceView) {
  const c_ = `${k}.connection`;
  const forbidden = c.access === 'forbidden';
  const label = forbidden ? `${c_}.label.forbidden` : `${c_}.label.${c.state}`;
  const auth =
    c.state === 'reauthorize'
      ? `${c_}.auth.reauthorize`
      : c.state === 'authorized' || c.state === 'connected'
        ? `${c_}.auth.authorized`
        : `${c_}.authUnconfirmed`;
  const site = forbidden
    ? `${c_}.site.forbidden`
    : c.state === 'connected'
      ? `${c_}.site.available`
      : c.error === 'host_not_found' || c.error === 'host_not_verified'
        ? `${c_}.site.${c.error}`
        : `${c_}.accessUnchecked`;
  return {
    label,
    auth,
    site,
    connected: c.state === 'connected' && !forbidden,
  };
}

/** The Metrika line of «Проверить Яндекс» (legacy `g2yCompanyAuditHtml`): the counter against the IDs started in
 * the published home page HTML; `ids` is null before a current crawl read the home page. */
export function metrikaAuditFact(
  counter: string,
  ids: string[] | null | undefined,
): Fact {
  const a = 'traffic.yandex.audit';
  if (!counter) return { key: `${a}.metrikaNoCounter` };
  if (ids?.includes(counter))
    return { key: `${a}.metrikaFound`, params: { id: counter } };
  if (ids?.length)
    return { key: `${a}.metrikaOther`, params: { ids: ids.join(', ') } };
  return {
    key: Array.isArray(ids) ? `${a}.metrikaMissing` : `${a}.metrikaUnchecked`,
  };
}
