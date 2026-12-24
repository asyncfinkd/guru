// Shared fixture of the Gate 2 checks.

const SERVICES = '/traffic-readiness/services/';

/** `call(path, method, data)` is a signed-in API request. */
export async function seedProject(call, name) {
  const project = await call('/projects', 'POST', { name });
  return { root: `/projects/${project.id}` };
}

/** Marks of every kind; the first two steps of each service. */
export async function seedMarks(call, { root }) {
  const { services } = await call(root + '/traffic-readiness');
  const steps = (id) =>
    services
      .find((service) => service.id === id)
      .sections.flatMap((section) => section.steps.map((step) => step.id));
  for (const [service, results] of Object.entries({
    'company-telegram-ads': ['done', 'done'],
    'company-yandex-business': ['done'],
    'company-ga4': ['done', 'done'],
    'company-gsc': ['done', 'done'],
    'company-yandex-direct': ['done', 'failed'],
    'company-yandex-metrika': ['done', 'failed'],
    'company-vk': ['done'],
    'company-leads': ['done', 'done'],
  }))
    for (const [i, result] of results.entries())
      await call(
        `${root}${SERVICES}${service}/steps/${steps(service)[i]}`,
        'PUT',
        { result },
      );
}

/** «Изменить» of GA4 saved: a changed step, a step with every kind of field and
 * an added step, with values. `leads` keeps one of its groups empty. */
export async function seedLayouts(call, { root }) {
  const { services } = await call(root + '/traffic-readiness');
  const layoutOf = (id) => services.find((s) => s.id === id).layout;
  const save = (id, layout) =>
    call(`${root}${SERVICES}${id}/layout`, 'PUT', { layout, restore: null });
  const edit = {
    what: 'Создайте ресурс для сайта ателье',
    where: 'Администратор → Создать → Ресурс',
    check: 'Ресурс виден в списке',
    troubleshooting: 'Проверьте права на аккаунт',
    reconciliation: 'Название совпадает с проектом',
    source_url: 'https://support.google.com/analytics/answer/9304153',
    fields: ['text', 'digits', 'url'].map((kind, i) => ({
      id: 'field_' + String(i + 1).repeat(32),
      kind,
      label: ['Название ресурса', 'Номер потока', 'Адрес отчёта'][i],
    })),
  };
  const added = 'custom_' + 'a'.repeat(32);
  const ga4 = layoutOf('company-ga4');
  const [first] = ga4.groups[0].steps;
  ga4.groups[0].steps.push(added);
  ga4.added.push(added);
  ga4.edits = {
    [first]: edit,
    [added]: {
      ...edit,
      what: 'Передайте доступ подрядчику',
      where: '',
      check: '',
      troubleshooting: '',
      reconciliation: '',
      source_url: '',
      fields: [],
    },
  };
  await save('company-ga4', ga4);
  for (const [i, value] of ['Ателье «Нить»', '42'].entries())
    await call(
      `${root}${SERVICES}company-ga4/steps/${first}/fields/${edit.fields[i].id}`,
      'PUT',
      { value },
    );
  const leads = layoutOf('company-leads');
  leads.groups[1].steps = [];
  await save('company-leads', leads);
}

/** Open the group and the service, with every guide when `guides`. */
export async function openService(page, id, { guides = false } = {}) {
  const service = page.locator(`#g2-${id}`);
  const parent = {
    'company-webmaster': '#g2-group-yandex',
    'company-yandex-metrika': '#g2-group-yandex',
    'company-yandex-business': '#g2-group-yandex',
    'company-yandex-direct': '#g2-group-yandex',
    'company-vk': '#g2-group-vk',
    'company-vk-ads': '#g2-group-vk',
    'company-ga4': '#g2-group-google',
    'company-gsc': '#g2-group-google',
    'company-google-ads': '#g2-group-google',
  }[id];
  const show = async (details) => {
    if (!(await details.evaluate((node) => node.open)))
      await details.locator(':scope > summary > span').first().click();
  };
  if (parent) await show(page.locator(parent));
  await service.waitFor();
  await show(service);
  if (guides)
    await service.evaluate((node) => {
      for (const details of node.querySelectorAll('li details'))
        details.open = true;
    });
  return service;
}

const CERTIFICATE = {
  valid: true,
  match: true,
  trust: true,
  valid_from: '2026-10-02T00:00:00Z',
  // Far enough for «N дн.» not to change between two captures.
  valid_to: '2027-12-31T20:59:59Z',
  days: 372,
  fingerprint: 'AB:CD:EF:01:23:45:67:89',
  issuer: "Let's Encrypt",
  subject: 'atelier.example.com',
  san: 'DNS:atelier.example.com, DNS:www.atelier.example.com',
  authorized: true,
  error: '',
  protocol: 'TLSv1.3',
};
const ISSUE = {
  code: 'redirect_wrong',
  message: 'HTTP-версия сайта не переадресует на HTTPS.',
  url: 'http://atelier.example.com/',
};

/** A site check as the API sends it; `failed` has issues and a broken chain. */
function siteCheck(failed, checked_at) {
  const url = 'https://atelier.example.com/';
  const hop = (url, code, location, error = null) => ({
    url,
    code,
    location,
    certificate: url.startsWith('https') ? CERTIFICATE : null,
    ip: '93.184.216.34',
    error,
  });
  return {
    version: 1,
    policy: 'g2-site-v1',
    target: url,
    checked_at,
    completed_at: checked_at,
    result: failed ? 'failed' : 'passed',
    https: 'passed',
    redirects: failed ? 'failed' : 'passed',
    certificate: failed
      ? { ...CERTIFICATE, trust: null, valid_to: null }
      : CERTIFICATE,
    certificates: [{ url, ...CERTIFICATE }],
    http_code: failed ? null : 200,
    chains: [
      {
        start: 'http://atelier.example.com/',
        hops: failed
          ? [hop('http://atelier.example.com/', null, '', 'timeout')]
          : [hop('http://atelier.example.com/', 301, url), hop(url, 200, '')],
        result: failed ? 'failed' : 'passed',
        final_url: failed ? null : url,
        code: failed ? null : 200,
        error: failed ? ISSUE : null,
      },
      {
        start: url,
        hops: [hop(url, 200, '')],
        result: 'passed',
        final_url: url,
        code: 200,
        error: null,
      },
    ],
    issues: failed ? [ISSUE, { ...ISSUE, url }] : [],
    requests: 3,
    duration_ms: 842,
    limits: { total_ms: 20000, max_requests: 20, max_hops: 5 },
    note: 'Проверка выполнена с сервера GURU.',
  };
}

/** The domain block with the last check and one before it. */
export function checkedDomain(failed, current = true) {
  const latest = siteCheck(failed, '2026-12-22T09:30:00.125Z');
  const id = (n) => `00000000-0000-4000-8000-00000000000${n}`;
  return {
    status: failed ? 'problem' : 'ready',
    address: 'https://atelier.example.com/',
    latest,
    current,
    history_count: 2,
    history: [
      { id: id(1), observation: latest },
      { id: id(2), observation: siteCheck(!failed, '2026-12-20T18:05:00Z') },
    ],
  };
}

/** Every state of a legal document, one per page step. */
export function checkedPages(legal) {
  const check = (available, code) => ({
    checked_at: '2026-12-22T09:30:00Z',
    available,
    code,
  });
  const states = [
    { state: 'ready', check: check(true, 200), all: true },
    { state: 'incomplete', check: check(true, 200) },
    { state: 'unavailable', check: check(false, 404) },
    { state: 'no_answer', check: check(false, null) },
    { state: 'ready', manual: true, service_contract: true, all: true },
    { state: 'manual_review', check: check(true, 200), can_confirm: true },
    { state: 'other_host', can_confirm: true, same_host: false },
  ];
  let i = 0;
  for (const section of legal.sections)
    for (const step of section.steps) {
      if (step.kind !== 'page') continue;
      const { all, ...state } = states[i++];
      const { markers } = step.page;
      const found = all ? markers : markers.slice(0, 1);
      Object.assign(step.page, {
        url: `https://atelier.example.com/${step.page.page}`,
        same_host: true,
        found,
        missing: markers.filter((m) => !found.includes(m)),
        ...state,
      });
      step.state = state.state === 'ready' ? 'ready' : 'problem';
    }
  Object.assign(legal, {
    can_check: true,
    site_https: true,
    checked_at: '2026-12-22T09:30:00Z',
    privacy_url: 'https://atelier.example.com/privacy',
    policy_missing: false,
    hidden: ['Доставка', 'Возврат'],
  });
}

/** «Сверка страницы» of the catalog with every verdict. */
export function comparison(checked) {
  const row = (section, key, verdict, critical, expected, observed) => ({
    section,
    key,
    verdict: checked || !expected ? verdict : 'not_checked',
    critical,
    expected,
    observed: checked ? observed : null,
    confirmed_at: expected ? '2026-12-21T10:00:00Z' : null,
    reason: null,
  });
  return {
    url: 'https://atelier.example.com/catalog',
    fields: [
      row('seo', 'title', 'match', true, 'Каталог', 'Каталог'),
      row(
        'seo',
        'description',
        'different',
        true,
        'Платья на заказ',
        'Каталог',
      ),
      row('seo', 'h1', 'different', false, 'Каталог ателье', 'Каталог'),
      row('seo', 'unknown_field', 'unverifiable', false, 'Текст', null),
      row('hero', 'text', 'not_confirmed', false, null, null),
      row('hero', 'image', 'stale', false, 'Фото', 'Фото'),
    ],
    latest: checked
      ? {
          requested_url: 'https://atelier.example.com/catalog',
          final_url: 'https://atelier.example.com/catalog/',
          canonical: ['https://atelier.example.com/catalog/'],
          http_status: 200,
          checked_at: '2026-12-22T09:30:00Z',
          error: 'html_truncated',
          fields: [],
        }
      : null,
  };
}

const SITE = 'https://atelier.example.com/';
const TASK = '00000000-0000-4000-8000-0000000000';

/** A Webmaster connection of the passport. */
export const webmasterConnection = (change = {}) => ({
  source: 'webmaster',
  state: 'connected',
  account: { id: '77', login: 'atelier', representative: '', role: '' },
  resource: {
    id: 'https:atelier.example.com:443',
    name: '',
    owner: '77',
    site: SITE,
    client_login: '',
    campaigns: [],
  },
  access: 'available',
  checked_at: '2026-12-22T09:30:00Z',
  error: null,
  note: 'confirmed',
  advertiser: '',
  ...change,
});

/** The crawl: a passed page, failed pages, pages without a result and pages
 * that were not started; `historic` lost the reason of the last ones. */
export function crawl(historic = false) {
  const page = (path, code, result, issues = [], not_started = null) => ({
    input: SITE + path,
    url: SITE + path,
    name: path || 'Главная',
    code,
    available: code === 200,
    canonical: '',
    rule: issues.includes('robots_blocked') ? 'Disallow: /cart' : '',
    issues,
    result,
    not_started,
  });
  const map = (name, entries, error) => ({
    input: SITE + name,
    url: SITE + name,
    kind: 'xml',
    code: 200,
    entries,
    error,
    result: error ? 'failed' : 'passed',
  });
  return {
    policy: 'g2-webmaster-v1',
    settings: '',
    target: SITE,
    checked_at: '2026-12-22T09:30:00Z',
    robots_readable: true,
    metrika_ids: null,
    coverage: {
      total: 11,
      checked: 6,
      available: 3,
      problems: 3,
      unknown: 5,
      complete: false,
    },
    pages: [
      page('', 200, 'passed'),
      page('catalog', 404, 'failed', ['http_error']),
      page('cart', 200, 'failed', ['robots_blocked', 'noindex']),
      page('about', null, 'failed', ['tls_invalid']),
      page('blog', null, 'unknown', ['timeout', 'new_reason']),
      page('news', null, 'unknown'),
      page('delivery', null, 'unknown', [], 'timeout'),
      page('contacts', null, 'unknown', [], 'network'),
    ],
    pending: {
      known_not_started: !historic,
      urls: [SITE + 'sale', SITE + 'offer'],
    },
    sitemap: {
      result: 'failed',
      partial: false,
      total_locations: 12,
      files: [
        map('sitemap.xml', 12, ''),
        map('sitemap-2.xml', 0, 'xml_format'),
        map('sitemap-3.xml', 0, 'new_error'),
      ],
      issues: [
        // Already told by its file.
        { code: 'xml_format', url: SITE + 'sitemap-2.xml', result: 'failed' },
        { code: 'url_missing', url: SITE + 'about', result: 'failed' },
        { code: 'maps_unchecked', url: '', result: 'unknown' },
      ],
    },
  };
}

/** The Webmaster API read with its diagnostics and Sitemap files. */
export const webmasterApi = (error = '') => ({
  status: error ? 'unavailable' : 'connected',
  error,
  target: SITE,
  checked_at: '2026-12-22T09:31:00Z',
  reports: error
    ? null
    : {
        diagnostics: {
          status: 'data',
          error: '',
          incomplete: true,
          issues: [
            { code: 'NO_SITEMAPS', severity: 'POSSIBLE_PROBLEM' },
            { code: 'NEW_ALERT', severity: '' },
          ],
        },
        sitemaps: {
          status: 'data',
          error: '',
          incomplete: true,
          files: [
            {
              url: SITE + 'sitemap.xml',
              checked_at: '2026-12-21T08:00:00Z',
              errors: 2,
            },
            { url: SITE + 'old.xml', checked_at: null, errors: null },
          ],
        },
      },
});

/** The company pages of the recrawl list with every task status. */
export const recrawlPages = () =>
  [
    ['', 'Главная', 'queued'],
    ['catalog', 'Каталог', 'done'],
    ['about', '', 'failed'],
    ['blog', 'Блог', 'expired'],
    ['contacts', 'Контакты', null],
  ].map(([path, name, status], i) => ({
    url: SITE + path,
    name,
    task: status && { status, task_id: TASK + '1' + i },
  }));

/** Changes the fields of the steps by id. */
export function setSteps(webmaster, changes) {
  for (const section of webmaster.sections)
    for (const step of section.steps)
      Object.assign(step, changes[step.id] ?? {});
}

/** «Яндекс Вебмастер» after a full check with every kind of problem. */
export function checkedWebmaster(webmaster) {
  Object.assign(webmaster, {
    status: 'problem',
    done: 1,
    https_confirmed: true,
    connection: webmasterConnection(),
    api: webmasterApi(),
    api_sitemap: 'errors',
    pages: crawl(),
    pages_current: true,
    recrawl: { pages: recrawlPages(), unchecked: 2, batch_size: 3 },
  });
  setSteps(webmaster, {
    s11: { state: 'ready', api: 'ready' },
    s12: { state: 'needs_check', api: 'needs_check', result: 'review' },
    s21: { state: 'problem', crawl: 'failed' },
    s22: { state: 'problem', crawl: 'failed' },
    s34: { state: 'problem', crawl: 'failed' },
  });
}

const AT = '2026-12-20T10:00:00Z';
const PRODUCT_URL = 'https://atelier.example.com/wedding';

/** The saved Metrika values of the checklist. */
export const metrikaFields = (change = {}) => ({
  counter_id: '104200300',
  automatic_goals: 'yes',
  webvisor: 'no',
  filter_mode: 'cookie',
  counter_check: 'found',
  primary_goal: null,
  ...change,
});

export const primaryGoal = (state = null, change = {}) => ({
  counter: '104200300',
  id: '3001',
  name: 'Заявка',
  state,
  ...change,
});

export const metrikaGoals = () => ({
  counter: '104200300',
  goals: [
    { id: '3001', name: 'Заявка', kind: 'action', criteria: {} },
    { id: '3002', name: '', kind: 'url', criteria: { b: [1.5], a: 'x' } },
    { id: '3003', name: 'Оплата', kind: 'payment', criteria: {} },
  ],
});

/** A control view in `status`; before the first link it has no test. */
export const controlView = (status, change = {}) => {
  const test = ['waiting', 'missing', 'unavailable', 'confirmed', 'expired'];
  const known = test.includes(status);
  return {
    status,
    counter_id: status === 'counter_missing' ? null : '104200300',
    test_id: known ? '00000000-0000-4000-8000-0000000000c1' : null,
    test_url: known ? 'https://atelier.example.com/?guru_test=c1' : null,
    hit_at: status === 'confirmed' ? '2026-12-20T13:05:00' : null,
    checked_at: known ? AT : null,
    ...change,
  };
};

const pageGoalTest = (positive, change = {}) => ({
  id: `00000000-0000-4000-8000-0000000000d${positive ? 1 : 2}`,
  positive,
  url: `https://atelier.example.com/${positive ? 'catalog' : 'about'}?guru_test=d`,
  started_at: AT,
  checked_at: null,
  first_seen_at: null,
  hit_at: null,
  reaches: null,
  error: null,
  ...change,
});

export const pageGoal = (path, change = {}) => ({
  counter: '104200300',
  target: 'https://atelier.example.com/',
  grant_id: '00000000-0000-4000-8000-0000000000e1',
  draft: { name: 'Каталог', path },
  expression: 'https://atelier.example.com' + path,
  condition_type: null,
  condition_url: null,
  goal_id: null,
  goal_name: null,
  pending_goal_id: null,
  status: 'preview',
  error: null,
  checked_at: AT,
  positive: null,
  negative: null,
  ...change,
});

/** The goals of the counter; `evidence` are those of this project. */
export const pageGoals = (evidence = [], change = {}) => ({
  counter: '104200300',
  target: 'https://atelier.example.com/',
  read: true,
  write_scope: true,
  write_permission: true,
  visit_timeout_seconds: 1830,
  goals: metrikaGoals().goals,
  evidence,
  ...change,
});

/** Goals of the project in every state of their tests. */
export const testedPageGoals = () => [
  pageGoal('/catalog', {
    status: 'waiting',
    goal_id: '3002',
    goal_name: 'Каталог сайта',
    condition_type: 'exact',
    condition_url: 'https://atelier.example.com/catalog',
    positive: pageGoalTest(true, {
      checked_at: AT,
      first_seen_at: AT,
      hit_at: '2026-12-20T13:05:00',
      reaches: 1,
    }),
    negative: pageGoalTest(false, { first_seen_at: AT, error: 'expired' }),
  }),
  pageGoal('/cart', {
    draft: { name: 'Корзина', path: '/cart' },
    status: 'error',
    error: 'goal_conflict',
  }),
];

/** Two company pages: a checked one and one nothing is known about. */
export const companyPages = (change = {}) => [
  {
    page: {
      key: 'home',
      name: 'Главная',
      url: 'https://atelier.example.com/',
    },
    counter_id: '104200300',
    goal: primaryGoal('works'),
    counter_evidence: { checked_at: AT, source: 'control_view' },
    action_evidence: { checked_at: AT, source: 'manual' },
    url_check: {
      product_url: 'https://atelier.example.com/',
      checked_at: AT,
      result: 'passed',
      final_url: 'https://atelier.example.com/?utm_source=guru',
      http_status: 200,
      utm_preserved: true,
      issues: [],
      error: null,
    },
    ...change,
  },
  {
    page: {
      key: 'каталог/1',
      name: 'Каталог',
      url: 'https://atelier.example.com/catalog',
    },
    counter_id: null,
    goal: null,
    counter_evidence: null,
    action_evidence: null,
    url_check: null,
  },
];

export const failedUrl = () => ({
  ...companyPages()[0].url_check,
  result: 'failed',
  final_url: null,
  http_status: null,
  utm_preserved: null,
  issues: ['http_status', 'utm_changed'],
  error: 'redirect_target',
});

export const directTracking = () => ({
  state: 'checked',
  skipped: 0,
  campaigns: [
    {
      campaign_id: '7301',
      counter: { expected: '104200300', actual: ['104200300'], state: 'match' },
      goal: { expected: '3001', actual: ['3002', '3003'], state: 'mismatch' },
    },
    {
      campaign_id: '7302',
      counter: { expected: null, actual: [], state: 'manual' },
      goal: { expected: null, actual: null, state: 'manual' },
    },
  ],
  omissions: [
    { campaign_id: '7303', reason: 'missing_from_passport' },
    { campaign_id: '7303', reason: 'missing_from_passport' },
    { campaign_id: '7304', reason: 'different_account' },
  ],
});

/** A selected product among two, both in one category. */
export async function seedProducts(call, root) {
  const category = await call(root + '/categories', 'POST', { name: 'Платья' });
  const product = (name) =>
    call(root + '/products', 'POST', {
      name,
      primary_category_id: category.id,
    });
  const first = await product('Свадебное платье');
  const second = await product('Вечернее платье');
  await call(root + '/product-selection', 'PUT', {
    category_id: category.id,
    product_id: first.id,
    uncategorized: false,
  });
  return { first: first.id, second: second.id };
}

/** What Metrika must show of the lead test. */
export const leadMetrika = (change = {}) => ({
  binding: 'b1',
  goal_reached: false,
  pageview: false,
  ...change,
});

const productService = (data, id) =>
  data.services.find((service) => service.id === id);

/** Every value and state that the product services can show. */
export function filledProduct(data) {
  Object.assign(data, {
    url: 'https://atelier.example.com/wedding',
    pixel_id: '3301',
    vk_event: 'purchase',
    vk_account: 'Кабинет ателье',
    site: 'https://atelier.example.com/',
    crm: 'Битрикс24',
    ready: 1,
  });
  Object.assign(data.yandex, {
    counter_id: '104200300',
    main_action: 'Заявка на примерку',
    goal: { counter: '104200300', id: '3001', name: 'Заявка' },
    lead_metrika: leadMetrika(),
  });
  const landing = productService(data, 'product-landing');
  const steps = landing.sections.flatMap((section) => section.steps);
  Object.assign(steps[0], { marked: true, ready: true });
  Object.assign(steps[1], { marked: true, stale: true });
  Object.assign(steps[2], { marked: true, source_url: 'https://example.com/' });
  steps.find((step) => step.id === 'action').ready = true;
  Object.assign(landing, { status: 'in_progress', done: 2 });
  for (const id of ['product-lead', 'product-vk']) {
    const service = productService(data, id);
    for (const step of service.sections.flatMap((section) => section.steps))
      Object.assign(step, { marked: true, ready: true });
    const at = '2026-12-20T10:00:00Z';
    Object.assign(service, {
      status: 'ready',
      complete: true,
      done: service.total,
      outcome: { outcome: 'passed', current: true, at },
    });
  }
}

/** Gate 0 «Платформа» with these product pages, and the receiving system. */
export async function setProductPages(call, root, products) {
  const system = await call(root + '/marketing-system');
  await call(
    root + '/marketing-system',
    'PUT',
    {
      platform: { hub_name: null, products },
      infra: system.infra.map(({ key }) => ({
        key,
        name: null,
        status: null,
        comment: key === 'crm' ? 'Битрикс24' : null,
      })),
      channels: system.channels.map(({ key }) => ({ key, status: null })),
    },
    system.version,
  );
}

/** Goals of the counter whose conditions have every kind of value. */
export const productGoals = () => ({
  counter: '104200300',
  goals: [
    {
      id: '3001',
      name: 'Заявка',
      kind: 'step',
      criteria: {
        steps: [
          {
            name: 'Каталог',
            type: 'url',
            conditions: [{ operator: 'contain', url: '/catalog' }],
          },
          { name: 'Форма', type: 'custom', conditions: [] },
        ],
        depth: 3,
        duration: 1.5,
        answered: true,
        platform: null,
        value: '',
        other: {},
      },
    },
    { id: '3002', name: '', kind: 'payment', criteria: {} },
    { id: '3003', name: 'Оплата', kind: '', criteria: { depth: 2 } },
  ],
});

/** A saved item with its source, an older one and one of another domain. */
export const ecommerceItems = (change = {}) => ({
  counter_id: '104200300',
  item_id: null,
  confirmed_at: null,
  items: [
    ecommerceItem('dress-1', { observed_names: ['Платье', 'Платье белое'] }),
    ecommerceItem('dress-2', { source_start: null, source_end: null }),
    ecommerceItem('dress-3', { current: false }),
  ],
  ...change,
});

export const ecommerceItem = (item_id, change = {}) => ({
  item_id,
  observed_names: [],
  source_host: 'atelier.example.com',
  source_start: '2026-09-01',
  source_end: '2026-11-30',
  current: true,
  confirmed_at: AT,
  ...change,
});

export const ecommerceFound = (change = {}) => ({
  counter_id: '104200300',
  host: 'atelier.example.com',
  start: '2026-09-01',
  end: '2026-11-30',
  candidates: [
    { item_id: 'dress-4', names: ['Платье', 'Платье «Нить»'], observed: true },
    { item_id: 'dress-5', names: [], observed: true },
    { item_id: 'dress-6', names: [], observed: false },
  ],
  ...change,
});

export const productPage = (result, issues = []) => ({
  input: PRODUCT_URL,
  url: PRODUCT_URL,
  name: '',
  code: issues.length ? 404 : 200,
  available: !issues.length,
  canonical: '',
  rule: issues.length ? 'Disallow: /wedding' : '',
  issues,
  result,
  not_started: null,
});

export const productUtm = (change = {}) => ({
  ...companyPages()[0].url_check,
  product_url: PRODUCT_URL,
  final_url: PRODUCT_URL + '?utm_source=guru',
  ...change,
});

export const recrawlTask = (status) => ({
  status,
  task_id: '00000000-0000-4000-8000-0000000000f1',
  url: PRODUCT_URL,
});

const yandexSteps = (data) =>
  data.yandex.services.flatMap((service) => service.steps);
export const yandexService = (data, id) =>
  data.yandex.services.find((service) => service.id === 'product-yandex-' + id);

/** «Яндекс · Продукт/Услуга» with everything confirmed. */
export function confirmedYandex(data) {
  data.url = PRODUCT_URL;
  Object.assign(data.yandex, {
    ready: 3,
    counter_id: '104200300',
    main_action: 'Заявка на примерку',
    goal: { counter: '104200300', id: '3001', name: 'Заявка' },
    lead_passed: true,
    lead_metrika: leadMetrika({ goal_reached: true }),
    direct_account: 'ready',
    checked_note: '20 декабря, проверка страницы',
    webmaster_technical: productPage('passed'),
    webmaster_recrawl: recrawlTask('done'),
    webmaster_index: {
      state: 'confirmed',
      evidence: {
        indexed: 'yes',
        source: 'search_list',
        checked_at: AT,
        exclusion_reason: null,
      },
    },
    direct_utm_check: productUtm(),
  });
  for (const service of data.yandex.services)
    Object.assign(service, { status: 'ready', done: service.total });
  for (const step of yandexSteps(data))
    Object.assign(step, {
      status: 'ready',
      can_confirm: true,
      missing: [],
      review: {
        result: 'passed',
        current: true,
        checked_at: AT,
        from_lead_test: step.id === 'conversion',
      },
    });
}

/** The same with a problem or an outdated proof everywhere. */
export function brokenYandex(data) {
  confirmedYandex(data);
  Object.assign(data.yandex, {
    ready: 0,
    goal: { counter: '104200300', id: '3999', name: '' },
    lead_metrika: null,
    direct_account: 'unknown',
    webmaster_technical: productPage('failed', [
      'http_error',
      'robots_blocked',
      'different_product_url',
      'other',
    ]),
    webmaster_recrawl: recrawlTask('failed'),
    webmaster_index: {
      state: 'unconfirmed',
      evidence: {
        indexed: 'no',
        source: 'important_pages',
        checked_at: AT,
        exclusion_reason: 'NEW_REASON',
      },
    },
    direct_utm_check: productUtm({
      result: 'failed',
      final_url: null,
      http_status: null,
      utm_preserved: null,
      issues: ['http_status', 'landing_changed', 'utm_changed'],
      error: 'redirect_target',
    }),
  });
  for (const service of data.yandex.services)
    Object.assign(service, { status: 'recheck', done: 0 });
  for (const [i, step] of yandexSteps(data).entries())
    Object.assign(step, {
      status: i % 2 ? 'problem' : 'recheck',
      can_confirm: false,
      missing: i
        ? ['url', 'counter_check', 'main_action', 'goal_counter', 'lead_check']
        : [],
      review: {
        result: i % 2 ? 'failed' : 'passed',
        current: i % 2 === 1,
        checked_at: AT,
        from_lead_test: null,
      },
    });
}
