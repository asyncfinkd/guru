// Shared fixture of the Gate 3 checks.

/** Every block of the page exists in Leptos. */
export const UNPORTED = ':not(*)';

const MEDIA = 'https://media.example.com/';
const PIXEL = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAIAAAB7QOjdAAAAD0lEQVR4nGOwqpgDRAwQCgAk2AU5Cw/z4wAAAABJRU5ErkJggg==',
  'base64',
);

/** The approved photo comes from here, never from the network. */
export const routeMedia = (page) =>
  page.route(MEDIA + '**', (route) =>
    route.request().url().endsWith('.svg')
      ? route.fulfill({
          contentType: 'image/svg+xml',
          body: '<svg xmlns="http://www.w3.org/2000/svg" width="320" height="180"><rect width="320" height="180" fill="#7a9e7e"/></svg>',
        })
      : route.fulfill({ contentType: 'image/png', body: PIXEL }),
  );

/** Gives each page a clipboard of its own: the browser has one for all its
 * pages, so React and Rust side by side would read each other's text. */
export const ownClipboard = (context) =>
  context.addInitScript(() => {
    // `about:blank` has none.
    if (!navigator.clipboard) return;
    let text = '';
    navigator.clipboard.writeText = async (value) => {
      text = value;
    };
    navigator.clipboard.readText = async () => text;
  });

export const creative = (change = {}) => ({
  headline: 'Платье по вашим меркам',
  description: 'Сошьём за три недели, две примерки включены.',
  call_to_action: 'Записаться на примерку',
  media_kind: 'photo',
  media_url: MEDIA + 'dress.svg',
  landing_url: 'https://atelier.example.com/wedding',
  ...change,
});

/** «Единый креатив» with an approved version. */
export const approved = (change = {}, stale = false) => ({
  approved: {
    id: '0198f000-0000-7000-8000-000000000001',
    approved_at: '2026-12-01T09:00:00Z',
    stale,
    content: creative(change),
  },
  proposal: {
    headline: '',
    description: '',
    call_to_action: '',
    landing_url: '',
  },
  source_revision: 'prepared',
});

/** Texts in the first stage and the last one, with their choices. */
export function filledMessage(data) {
  data.offer_ready = true;
  data.chosen = 2;
  data.label = 'chosen';
  const [discover, , last] = data.stages;
  const text = (value) => ({ text: value, excerpt: value });
  discover.variants[0] = text('Ателье «Нить» шьёт платья по меркам');
  discover.variants[2] = text('Для невест,\nкоторым важна посадка');
  discover.selected = 2;
  last.variants[1] = text('Подгоним платье и через год');
  last.selected = 1;
}

/** Every kind of a fact, a summary part and a verdict. */
export function filledLogic(data) {
  const [first, second, third, ...rest] = data.missing;
  const long = 'Невеста выбирает платье за полгода до свадьбы. '.repeat(8);
  Object.assign(first, {
    value: long,
    preview: long.slice(0, 140) + '…',
    full_text: true,
    status_label: 'Заполнено',
  });
  Object.assign(second, {
    value: 'Две примерки\nПодгонка по фигуре',
    preview: 'Две примерки\nПодгонка по фигуре',
    items: ['Две примерки', 'Подгонка по фигуре', 'Подгонка по фигуре'],
    status_label: 'Заполнено',
  });
  Object.assign(third, { gate: null, gate_number: null });
  data.sources = [first, second];
  data.missing = [third, ...rest];
  data.intent_line = 'Интент спроса: коммерческий';
  data.summary[0].parts = [
    { kind: 'text', text: long.slice(0, 90) + '…', full_text: long },
    { kind: 'plain', text: 'Сегмент: невесты' },
    { kind: 'muted', text: 'Не хватает доказательства' },
    { kind: 'link', text: '', fact: first },
    { kind: 'link', text: 'Уточнить', fact: second },
  ];
  data.formulation[0].entries = [
    { text: 'Невесты', status: 'Гипотеза' },
    { text: 'Мамы невест', status: 'Подтверждено' },
  ];
  ['ready', 'partial', 'conflict'].forEach((verdict, i) => {
    data.review[i].verdict = verdict;
  });
}

/** A final message for every stage and an approved creative; `scope` is the
 * root of the project or of one product. */
export async function seedMessage(call, scope) {
  const path = scope + '/implementation/message';
  for (const [stage, text] of [
    ['discover', 'Ателье «Нить» шьёт платья по меркам'],
    ['consider', 'Две примерки включены в цену'],
    ['return', 'Подгоним платье и через год'],
  ]) {
    await call(path + '/variant', 'PUT', { stage, variant: 0, text });
    await call(path + '/choice', 'PUT', { stage, variant: 0 });
  }
  const { source_revision } = await call(path + '/creative');
  await call(path + '/creative', 'PUT', {
    content: creative(),
    expected_version: null,
    source_revision,
  });
}

/** Planned activities of every kind, two of them with a day; returns their ids. */
export async function seedActivities(call, scope, rows) {
  const path = scope + '/implementation/plan/activities';
  const ids = {};
  for (const [row, topic, scheduled_date] of rows) {
    const { id } = await call(path, 'POST', { row, topic });
    ids[row] = id;
    if (scheduled_date)
      await call(`${path}/${id}`, 'PATCH', { scheduled_date });
  }
  return ids;
}

export const COMPANY_ACTIVITIES = [
  ['paid_reach', 'video_banner'],
  ['paid_search', 'search_ad', '2026-12-28'],
  ['pr', 'newsbreak', '2026-12-30'],
  ['cart', 'trigger_email'],
  ['email', 'useful_message'],
  ['loyalty', 'after_purchase_offer'],
];
export const PRODUCT_ACTIVITIES = [
  ['paid_search', 'network_ad', '2026-12-29'],
  ['paid_reach', 'video_banner'],
];

const SEGMENT = '0198f000-0000-7000-8000-0000000000a1';
const JOB = '0198f000-0000-7000-8000-0000000000b1';

/** A goal, segments and jobs that a stage can be recommended for. */
export function knownContext(data) {
  Object.assign(data.context_options, {
    goal: { metric: 'orders', target: '12' },
    segments: [
      { id: SEGMENT, name: 'Невесты' },
      { id: SEGMENT.replace('a1', 'a2'), name: 'Мамы невест' },
    ],
    jobs: [{ id: JOB, name: 'Найти платье к дате' }],
  });
}

/** Prepared versions of every kind; the creative must be approved. */
export function filledMaterials(data) {
  knownContext(data);
  const { id, content } = data.creative;
  const version = (n, change = {}, view = {}) => ({
    id: `0198f000-0000-7000-8000-00000000000${n}`,
    creative_id: id,
    date: `2026-12-2${n}`,
    status: 'planned',
    revision: '2026-12-20T10:00:00.123456Z',
    stale: false,
    content: { ...content, row: 'carousel', platform: 'vk', ...change },
    ...view,
  });
  data.materials = [
    version(1),
    version(
      2,
      {
        row: 'short_video',
        platform: 'vk_clips',
        media_kind: 'video',
        context: {
          segment_id: SEGMENT,
          jtbd_id: JOB,
          audience: 'new_audience',
          objective: 'learn',
        },
      },
      { status: 'done', recommended_stage: 'discover' },
    ),
    version(
      3,
      {
        row: 'paid_search',
        platform: 'yandex_search',
        stage: 'return',
        context: { segment_id: SEGMENT.replace('a1', 'ff') },
      },
      { stale: true, status: 'cancelled' },
    ),
    // A format that is no longer offered, and one of the calendar's tools.
    version(4, { row: 'pr', platform: 'unknown_place' }),
    version(5, { row: 'cart', platform: 'abandoned_cart' }),
  ];
}

/** The control in the label that starts with `name`: the text of a label also
 * holds the options of its select. */
export const control = (scope, name) =>
  scope
    .locator('label')
    .filter({ hasText: new RegExp('^' + name) })
    .locator('input, select, textarea')
    .first();

/** The dates of the current week in the plan's calendar. */
const currentWeek = async (call, scope) =>
  (await call(scope + '/implementation/plan/visualization')).days.map(
    (day) => day.date,
  );

/** Everything the week of the plan can show: activities of every kind in the
 * bank and on days, events of the calendar and an article. */
export async function seedWeek(call, root, products) {
  const product = `${root}/products/${products.first}`;
  await seedMessage(call, root);
  await seedMessage(call, product);
  const days = await currentWeek(call, root);
  await seedActivities(call, root, [
    ['paid_reach', 'video_banner', days[0]],
    ['pr', 'newsbreak', days[3]],
    ['cart', 'trigger_email'],
    ['email', 'useful_message', days[3]],
  ]);
  await seedActivities(call, product, [
    ['paid_search', 'network_ad', days[2]],
    ['paid_reach', 'video_banner'],
  ]);
  for (const [title, format, day] of [
    ['Показ коллекции', 'Карусель / подборка · ВКонтакте', 1],
    ['Старая запись', '', 1],
  ])
    await call(root + '/calendar/events', 'POST', {
      title,
      format,
      details: '',
      date: days[day],
      type: 'content',
    });
  return days;
}

/** Both Direct placements of a product with every kind of a line. */
export function filledPaid(viz) {
  const { start, end } = viz.week;
  viz.product_paid = {
    connection: 'connected',
    connection_error: null,
    placements: [
      {
        tool: 'yandex_search',
        approved: {
          amount: '125000.5',
          currency: 'RUB',
          vat_mode: 'с НДС',
          period: { start: '2026-12-01', end: '2027-01-31' },
          overlap: { start, end },
        },
        disabled: false,
        has_fact: true,
        launch_ready: false,
        launch_checks: [
          { kind: 'landing' },
          { kind: 'fixed_groups' },
          { kind: 'search_campaign', step: 1 },
          { kind: 'search_campaign', step: 99 },
          { kind: 'search_duplicates' },
          { kind: 'search_content' },
          { kind: 'search_group', number: 2 },
          { kind: 'search_group', number: 2 },
        ],
        rsya_campaign_issues: [],
      },
      {
        tool: 'yandex_rsya',
        approved: {
          amount: '300',
          currency: 'USD',
          vat_mode: null,
          period: { start: '2026-11-05', end: '2026-11-05' },
          overlap: null,
        },
        disabled: false,
        has_fact: false,
        launch_ready: true,
        launch_checks: [
          { kind: 'rsya_group', number: 1 },
          { kind: 'rsya_goal_check' },
          { kind: 'rsya_balance_check' },
        ],
        rsya_campaign_issues: [
          { kind: 'geography' },
          { kind: 'budget' },
          { kind: 'placement', index: 3 },
        ],
      },
    ],
  };
}

/** Two articles of the blog: a filled one with every kind of a block, and an
 * empty one. */
export async function seedBlog(call, root, products) {
  const articles = root + '/implementation/blog/articles';
  const { articles: first } = await call(articles, 'POST');
  const article = `${articles}/${first[0].id}`;
  const edit = (op, values) => call(article, 'PATCH', { op, ...values });
  for (const [field, value] of Object.entries({
    title: 'Как выбрать фасон',
    summary: 'Три вопроса перед первой примеркой.',
    introduction: 'Фасон зависит от ткани,\nпосадки и случая.',
    body: '## Ткань\nЛён держит форму, а [шёлк](https://example.com/silk) струится.\n\n### Посадка\nПроверьте плечо.',
    cover_url: MEDIA + 'cover.png',
    cover_alt: 'Платье на манекене',
    cover_caption: 'Летняя коллекция',
    cover_ratio: '4/3',
    author_name: 'Анна Нитко',
    author_role: 'Технолог',
    author_credentials: '12 лет в ателье',
    author_social_url: 'https://example.com/anna',
    publication_date: '2026-12-24',
    reading_minutes: '7',
    breadcrumbs: 'Главная / Блог',
    cta_text: 'Записаться на примерку',
    cta_url: 'https://example.com/fitting',
    seo_title: 'Фасон платья',
    public_url: 'https://example.com/blog/fason',
  }))
    await edit('field', { field, value });
  await edit('toc', { index: 0, value: 'Ткань' });
  await edit('add_toc');
  await edit('toc', { index: 1, value: 'Посадка' });
  await edit('faq', { index: 0, part: 'question', value: 'Сколько примерок?' });
  await edit('faq', { index: 0, part: 'answer', value: 'Обычно две.' });
  await edit('add_faq');
  let saved;
  for (const kind of ['h2', 'paragraph', 'image', 'h3'])
    saved = await edit('add_block', { kind });
  const { blocks } = saved.articles.find(({ id }) => id === first[0].id);
  for (const [at, field, value] of [
    [0, 'text', 'Что взять с собой'],
    [1, 'text', 'Туфли и бельё.'],
    [2, 'src', MEDIA + 'photo.png'],
    [2, 'alt', 'Булавки'],
    [2, 'caption', 'Набор портного'],
    [3, 'text', 'Время'],
  ])
    await edit('block', { block: blocks[at].id, field, value });
  await edit('product', { product: products.first, linked: true });
  await call(articles, 'POST');
}

/** The clock of the calendar stands still, so that two captures are equal. */
export const routeClock = (page) =>
  page.route('**/api/projects/*/calendar?*', async (route) => {
    const response = await route.fetch();
    if (!response.ok()) return route.fulfill({ response });
    const json = await response.json();
    json.time = '12:00';
    return route.fulfill({ response, json });
  });

/** Events of every kind around today, one with each status, and the plan of an
 * occasion for the company and a product. */
export async function seedCalendar(call, root, products) {
  const path = root + '/calendar';
  const read = () => call(path + '?scope=all&range=quarter');
  const { view } = await read();
  const day = (offset) => {
    const date = new Date(view.today + 'T00:00:00Z');
    date.setUTCDate(date.getUTCDate() + offset);
    return date.toISOString().slice(0, 10);
  };
  const ids = {};
  for (const [name, event] of Object.entries({
    launch: {
      title: 'Запуск коллекции',
      date: day(0),
      type: 'campaign',
      details: 'Письмо и показ.\nПроверить ссылки.',
      preparation: day(-3),
      tool: 'vk_ads',
      format: 'Показ',
    },
    story: {
      title: 'Рассказ о ткани',
      date: day(0),
      type: 'content',
      product_ids: [products.first],
      yearly: true,
    },
    fair: {
      title: 'Ярмарка тканей',
      date: day(2),
      type: 'external',
      source: 'https://example.com/fair',
      checked: day(-1),
      geography: 'Москва',
    },
    review: { title: 'Сверка заявок', date: day(-2), type: 'review' },
    meeting: { title: 'Планёрка', date: day(-1), type: 'internal' },
    later: {
      title: 'Весенний показ',
      date: day(5),
      preparation: day(0),
      type: 'internal',
    },
  }))
    ids[name] = (await call(path + '/events', 'POST', event)).id;
  const act = async (name, action, date) => {
    const calendar = await read();
    const cards = [...calendar.view.day, ...calendar.view.period];
    const { revision } = cards.find(
      ({ event }) => event?.id === ids[name],
    ).event;
    await call(`${path}/events/${ids[name]}/actions`, 'POST', {
      action,
      date,
      revision,
    });
  };
  await act('meeting', 'done', day(-1));
  await act('fair', 'working', day(2));
  const { view: seen } = await read();
  const occasion = [...seen.period, ...seen.undated].find(
    ({ template }) => template,
  );
  for (const product_id of [null, products.first])
    await call(path + '/plans', 'PUT', {
      key: occasion.template.key,
      product_id,
      decision: product_id ? 'question' : 'use',
      campaign: 'Скидка на примерку',
      preparation: product_id ? '' : 'Макет до пятницы',
    });
  return { ...ids, occasion: occasion.template.name, day };
}

/** The control whose label starts with `name`, wrapped by it or not. */
export const labelled = (scope, name) =>
  scope
    .getByLabel(new RegExp('^' + name))
    .and(scope.page().locator('input, select, textarea'))
    .first();

/** The calendar of the page shows the minute: both captures get the same. */
export const steadyClock = (page) =>
  page.route(/\/api\/projects\/[^/]+\/calendar\?/, async (route) => {
    const response = await route.fetch();
    const json = await response.json();
    json.time = '10:00';
    await route.fulfill({ response, json });
  });

/** Statuses of paid channels in Gate 0; the others stay without one. */
export async function setChannels(call, root, statuses) {
  const system = await call(root + '/marketing-system');
  const { categories, fixed, intents, legal, pages, products } =
    system.platform;
  await call(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        hub_name: system.platform.hub_name,
        categories,
        fixed,
        intents,
        legal,
        pages,
        products,
      },
      infra: system.infra.map(({ key }) => ({
        key,
        name: null,
        status: null,
        comment: null,
      })),
      channels: system.channels.map(({ key }) => ({
        key,
        status: statuses[key] ?? null,
      })),
    },
    system.version,
  );
}

const CREATIVE = '0198f000-0000-7000-8000-0000000000c1';

/** The VK workspace with every kind of a field, status, origin and card. */
export function filledVk(data) {
  const ws = data.workspace;
  Object.assign(data, { row_status: 'in_progress' });
  Object.assign(data.context, {
    product: 'Свадебное платье',
    segment: 'Невесты',
    offer: 'Платье по фигуре к вашей дате',
    action: 'Записаться на примерку',
    page: 'https://atelier.example.com/wedding',
  });
  ws.offers = [{ id: 'o1', value: 'Платье по фигуре к вашей дате' }];
  ws.cta = ['primary', 'secondary', 'alternative'].map((role, i) => ({
    id: 'c' + i,
    role,
    value: ['Записаться', 'Позвонить', 'Спросить'][i],
  }));
  ws.ideas = [{ id: 'i1', name: 'Примерка глазами невесты' }];
  Object.assign(ws, {
    ready_stages: 4,
    ctr: 1.2345,
    cpl: 350,
    can_ready: true,
    can_launch: false,
  });
  ws.facts = {
    ...ws.facts,
    planned: 5,
    ready: 2,
    launched: 1,
    spent: 12500.5,
    result: '14 заявок',
  };
  const statuses = ['ready', 'needs_attention', 'problem', 'on_moderation'];
  const origins = ['product', 'product_url', 'product_cta', 'campaign'];
  ws.stages.forEach((stage, i) => {
    stage.status = statuses[i % statuses.length];
    stage.fields.forEach((field, j) => {
      field.required = j % 2 === 0;
      field.invalid = i === 5 && j === 0;
      if (j === 0) field.origin = origins[i % origins.length];
      if (field.kind === 'source') {
        field.options = field.field === 'cta_ref' ? ws.cta : ws.offers;
        field.missing = field.field === 'usp_ref';
        field.value = field.missing ? 'gone' : field.options[0].id;
      }
    });
  });
  ws.stages[2].stage_override = 'needs_attention';
  Object.assign(ws.formats[0], {
    plan: 3,
    completed: 1,
    status: 'in_progress',
    angles: 'Скорость · Посадка',
  });
  const card = {
    id: CREATIVE,
    campaign_goal: '',
    goal_fallback: 'Охват',
    goal_origin: 'campaign',
    format: 'image',
    creative_angle: 'Скорость',
    offer_ref: '',
    offer_selected: 'o1',
    offer_missing: false,
    cta_ref: 'gone',
    cta_selected: 'gone',
    cta_missing: true,
    asset: '',
    text: 'Сошьём за три недели',
    headline: 'Платье к вашей дате',
    destination: '',
    destination_fallback: 'https://atelier.example.com/wedding',
    destination_origin: 'product_url',
    budget: '5000',
    spend: '1200',
    result: '',
    ready: true,
    status: 'ready',
  };
  ws.creatives = [
    card,
    {
      ...card,
      id: CREATIVE.replace('c1', 'c2'),
      headline: '',
      text: '',
      format: '',
      cta_ref: '',
      cta_selected: '',
      cta_missing: false,
      status: 'rejected',
    },
  ];
}

/** A campaign card with every value, a segment and its summary. */
export function filledCampaign(card) {
  Object.assign(card, {
    status: 'in_progress',
    label: 'status',
    decision: 'prepare',
    launch_status: 'ready',
    campaign_name: 'Свадьба · осень',
    objective: 'Дать охват\nи записать на примерку',
    landing_url: 'https://atelier.example.com/wedding',
    budget: '30 000 ₽',
    utm: 'utm_source=yandex',
    creative: 'Видео с примерки',
    notes: 'Согласовать баннер',
    segment_id: SEGMENT,
    segments: [
      { id: SEGMENT, name: 'Невесты' },
      { id: SEGMENT.replace('a1', 'a2'), name: '' },
    ],
    jtbd_key: 'primary',
    jtbd_options: [{ key: 'primary', text: 'Найти платье к дате' }],
    summary: {
      who: 'Женщины 25–35',
      need: '',
      jtbd: '',
      value: 'Готово за две недели',
    },
  });
  card.targeting[0].value = 'Москва и область';
}

export const PHRASES = [
  'свадебное платье на заказ',
  'сшить свадебное платье',
  'ателье свадебных платьев',
  'платье невесты цена',
  'пошив платья за неделю',
];

/** Two JTBD of a product and phrases with their forecast, one of them dear. */
export async function seedPhrases(call, root, product) {
  const own = `${root}/products/${product}`;
  const jobs = [];
  for (const parts of [
    { situation: 'дата близко', desired_action: 'сшить', result: 'спокойна' },
    { situation: 'всё мало', desired_action: 'подогнать', result: 'удобно' },
  ]) {
    const job = await call(own + '/jtbd', 'POST');
    await call(`${root}/jtbd/${job.id}`, 'PATCH', parts, job.version);
    jobs.push(job.id);
  }
  const put = (what, body) => call(`${own}/demand/${what}`, 'PUT', body);
  for (const [key, bucket, vol, clicks, budget] of [
    [PHRASES[0], 'primary', '12000', '300', '9000'],
    [PHRASES[1], 'primary', '4000', '120', '3600'],
    [PHRASES[2], 'primary', '900', '10', '2500.55'],
    [PHRASES[3], 'primary', '70', null, null],
    [PHRASES[4], `additional:${jobs[1]}`, '500', '40', '1200'],
  ]) {
    await call(own + '/demand/phrases', 'POST', { value: key });
    await put('assignment', { key, bucket });
    for (const [metric, value] of [
      ['vol', vol],
      ['forecast_clicks', clicks],
      ['forecast_budget', budget],
    ])
      if (value) await put('metric', { key, metric, value });
  }
  await put('relevance', { key: PHRASES[0], relevance: 'high' });
  await put('wordstat', {
    key: PHRASES[0],
    observation: {
      phrase_key: PHRASES[0],
      count: 12000,
      region: 'Москва',
      period_start: '2026-11-01',
      period_end: '2026-11-30',
      query_type: '"фраза"',
      received_on: '2026-12-01',
      source: 'wordstat',
    },
  });
  return jobs;
}

/** What GURU last read of two Direct groups, one of them unknown. */
export const directGroups = () => ({
  ads: [],
  candidates: [],
  reason: null,
  search_groups: [
    {
      campaign_id: '701',
      group_id: '14',
      checked_at: '2026-12-20T10:00:00Z',
      refresh_failed: false,
      gallery_target: 'product',
      facts: {
        campaign_id: '701',
        group_id: '14',
        group_name: 'Свадебные платья',
        keywords: [
          {
            id: '61',
            text: 'свадебное платье на заказ',
            state: 'ON',
            status: 'ACCEPTED',
          },
          { id: '62', text: '---autotargeting', state: 'ON', status: null },
        ],
        group_negatives: ['прокат', 'бу'],
        campaign_negatives: [],
        ads: [
          {
            id: '4',
            kind: 'RESPONSIVE_AD',
            state: 'ON',
            status: 'ACCEPTED',
            responsive: true,
            titles: ['Платье к дате', 'Платье к дате'],
            texts: ['Сошьём за три недели'],
            callouts: null,
            sitelinks: [
              { title: 'Примерка', href: 'https://atelier.example.com/try' },
            ],
            gallery: {
              image: true,
              price: false,
              price_note: 'от',
              href: 'https://atelier.example.com/wedding',
              href_matches: true,
              moderation_note: 'Проверено',
            },
          },
          {
            id: '5',
            kind: 'SHOPPING_AD',
            state: 'SUSPENDED',
            status: 'DRAFT',
            responsive: false,
            titles: [],
            texts: null,
            callouts: ['Две примерки'],
            sitelinks: [],
            gallery: {
              feed_id: '88',
              feed: {
                id: '88',
                status: 'DONE',
                updated_at: '2026-12-19T08:30:00Z',
              },
              feed_processing: 'PROCESSED',
              generate_offers: true,
              filter_configured: false,
            },
          },
          { id: '6', kind: 'TEXT_AD', responsive: false, gallery: {} },
        ],
      },
    },
    {
      campaign_id: '702',
      group_id: '15',
      checked_at: null,
      refresh_failed: true,
      gallery_target: null,
      facts: null,
    },
  ],
});

/** A Search group with every kind of a text, a phrase and a forecast. */
export function filledGroup(group) {
  Object.assign(group, {
    minus: 'прокат\nбу',
    launch_rank: 1,
    desired_leads: '20',
    desired_scenario: 'optimistic',
    ads: [
      {
        title: 'Платье к вашей дате',
        extra_title: 'Две примерки',
        text: 'Сошьём за три недели',
      },
      { title: '', extra_title: '', text: '' },
    ],
    callouts: ['Ручная работа', 'На заказ', 'Ручная работа'],
    sitelinks: [
      {
        title: 'Примерка',
        description: 'Запись на удобный день',
        url: 'https://atelier.example.com/try',
      },
    ],
  });
  Object.assign(group.readiness, { filled_callouts: 3, callout_length: 71 });
  const costs = ['overpay', 'normal', 'under', 'low_reach', 'zero'];
  const intents = ['commercial', 'transactional', null];
  group.phrases.forEach((phrase, i) => {
    phrase.intent = intents[i % intents.length];
    phrase.cost = { cpc: 30.125 + i, index: 1.5 - i / 4, status: costs[i % 5] };
  });
  Object.assign(group.phrases.at(-1), { slot: 'other', other_group: 2 });
  const scenario = (name, rate, conversions, cpa, comparison) => ({
    scenario: name,
    rate,
    conversions,
    cpa,
    comparison,
  });
  Object.assign(group.assessment, {
    overall: 'ready_to_test',
    average_cpc: 34.5678,
    average_cpc_status: 'reference',
    risk: { budget: 2500.55, share: 16.64, count: 1, low_click_count: 1 },
    risk_status: 'attention',
    cpa_status: 'cpa_exceeded',
    cpa_summary: { kind: 'no_data' },
    scenarios: [
      scenario('cautious', 3, 12.9, 1170.58, 'above'),
      scenario('base', 5, 21.5, 702.35, 'within'),
      scenario('optimistic', 8, null, null, 'insufficient'),
    ],
    desired_detail: {
      kind: 'enough',
      leads: 20,
      scenario: 'optimistic',
      budget: 8779,
      clicks: 430,
      required: 250,
    },
    desired_status: 'enough',
    errors: ['clicks_over_impressions', 'negative_desired_leads'],
  });
}

/** What Direct says of the campaigns of a page. */
export const launchStatus = () => ({
  status: 'available',
  gallery_target: 'product',
  approved: {
    version: '0198f000-0000-7000-8000-0000000000b1',
    approved_at: '2026-12-18T09:15:00Z',
    amount: '15100.50',
    currency: 'RUB',
    period: { from: '2027-01-04', to: '2027-02-02' },
    vat_mode: 'без НДС',
    strategy: 'max_conversions',
    strategy_text: null,
  },
  campaigns: [
    {
      id: '701',
      name: 'Платья · Поиск',
      state: 'on',
      stale: false,
      checked_at: '2026-12-20T10:00:00Z',
      campaign_type: 'UNIFIED_CAMPAIGN',
      impressions: { from: '2026-12-01', to: '2026-12-19' },
      search_placements: { search_results: true, product_gallery: false },
      strategy: {
        strategy: 'WB_MAXIMUM_CONVERSION_RATE',
        payment: 'clicks',
        scope: 'campaign',
        goal_id: '3001',
        limit: {
          amount: '3523.35',
          adaptive: true,
          scope: 'campaign',
          period: { kind: 'week' },
        },
      },
      strategy_currency: 'RUB',
      budget_comparison: { status: 'unknown', reason: 'period' },
    },
    {
      id: '702',
      name: '',
      state: 'suspended',
      stale: true,
      checked_at: '2026-12-10T08:00:00Z',
      campaign_type: null,
      impressions: null,
      search_placements: null,
      strategy: {
        strategy: 'NEW_STRATEGY',
        payment: null,
        scope: 'placement',
        goal_id: null,
        limit: {
          amount: '12000',
          adaptive: false,
          scope: 'placement',
          period: { kind: 'dates', start: '2027-01-04', end: '2027-02-02' },
        },
      },
      strategy_currency: 'RUB',
      budget_comparison: { status: 'differs', delta: '-3100.5' },
    },
    {
      id: '703',
      name: 'Архив',
      state: 'archived',
      stale: false,
      checked_at: null,
      campaign_type: null,
      impressions: null,
      search_placements: { search_results: null, product_gallery: true },
      strategy: null,
      strategy_currency: null,
      budget_comparison: { status: 'matches' },
    },
  ],
});

const REGISTRY = '0198f000-0000-7000-8000-0000000000c1';
/** Two ads of GURU, the first one linked and compared, and three of Direct. */
export const adLinks = () => {
  const candidate = (ad_id, group_id = '14') => ({
    registry_id: REGISTRY,
    group_id,
    ad_id,
    campaign_id: '701',
    campaign_name: 'Платья · Поиск',
  });
  const { campaign_id, campaign_name, ...linked } = candidate('4');
  const row = (field, status, local, direct, reason = null) => ({
    field,
    status,
    local,
    direct,
    reason,
  });
  return {
    reason: null,
    search_groups: [],
    candidates: [candidate('4'), candidate('5'), candidate('9', '15')],
    ads: [
      {
        id: 'ad-1',
        number: 1,
        title: 'Платье к вашей дате',
        outdated: false,
        linked,
        comparison: {
          ad_id: '4',
          local_revision: 'a1b2c3',
          observed_at: '2026-12-20T10:00:00Z',
          state: 'current',
          fields: [
            row('title', 'matches', 'Платье', 'Платье'),
            row('text', 'differs', 'Сошьём за три недели', 'Сошьём'),
            row(
              'destination',
              'unknown',
              'https://atelier.example.com/wedding',
              null,
              'source_missing',
            ),
            row('parameters', 'differs', '', 'utm_source=yandex'),
            row('button', 'unknown', 'go_to_site', null, 'source_missing'),
          ],
        },
      },
      {
        id: 'ad-2',
        number: 2,
        title: '',
        outdated: true,
        linked: null,
        comparison: null,
      },
    ],
  };
};

/** The Metrika goal of a product, chosen in Gate 2. */
export const planGoal = (change = {}) => ({
  id: '3001',
  name: 'Заявка',
  counter_id: '104200300',
  current_counter: true,
  conversion_confirmed: true,
  ...change,
});

/** An order limit whose sales goal has the period of the plan. */
export const orderEconomics = (product, change = {}) => ({
  product_id: product,
  model_version: 3,
  goal_version: 2,
  goal_metric: 'sales',
  goal_start: '2027-01-04',
  goal_end: '2027-02-02',
  goal_cost: '1500.5',
  goal_cpa_difference: '-300.25',
  limits: {
    allowed_cpa: 1800.75,
    break_even_cpa: 2500,
    costs_before_advertising: 9000,
    revenue: 15000,
    target_profit: 700,
    units: 1,
  },
  ...change,
});

/** A forecast that can be approved and the version approved before it. */
export function approvedSearch(search, product) {
  const { plan } = search;
  const period = { period_start: '2027-01-04', period_end: '2027-02-02' };
  Object.assign(plan, {
    period: { start: period.period_start, end: period.period_end },
    revision: 'r-2',
    up_to_date: false,
    approval_missing: [],
    goal: planGoal(),
    order_economics: orderEconomics(product),
  });
  Object.assign(plan.context, {
    currency: 'RUB',
    conversion_definition: 'Заявка',
    attribution_model: 'LSC',
    vat_mode: 'без НДС',
    coverage: '',
  });
  Object.assign(plan.proposal, period, {
    impressions: 16900.4,
    clicks: 430.25,
    spend: 15100.55,
    conversions: 21.51,
    missing: [],
  });
  plan.approved = {
    id: '0198f000-0000-7000-8000-0000000000b1',
    approved_at: '2026-12-18T09:15:00Z',
    snapshot: {
      product_id: product,
      placement: 'yandex_search',
      landing_url: 'https://atelier.example.com/wedding',
      goal: planGoal({ conversion_confirmed: false }),
      order_economics: orderEconomics(product, { model_version: 2 }),
      context: { ...plan.context, time_zone: 'Europe/Moscow' },
      forecast: { ...plan.proposal, clicks: 400, spend: null },
      groups: [
        {
          id: '0198f000-0000-7000-8000-0000000000d1',
          jtbd: 'primary',
          label: 'Главная задача',
          phrases: [],
          forecast: {},
        },
      ],
    },
  };
}

const picture = (id, change = {}) => ({
  id,
  link: true,
  mime: '',
  name: id + '.png',
  size: 0,
  url: `https://images.example.com/${id}.png`,
  width: 1920,
  height: 1080,
  ...change,
});

/** Everything a РСЯ group can show: three ads, one of them with every issue. */
export function filledRsya(rsya) {
  const [group] = rsya.groups;
  rsya.segment = 'Невесты';
  rsya.offer = 'Платье по фигуре к вашей дате';
  rsya.cta_category = 'sign_up';
  Object.assign(rsya.launch, {
    landing_url: 'https://atelier.example.com/wedding',
    final_url:
      'https://atelier.example.com/wedding?utm_source=yandex&utm_medium=cpc',
    competitor_domains: ['livemaster.ru', 'wildberries.ru'],
  });
  Object.assign(group, {
    name: 'Невесты за месяц до даты',
    jtbd: 'Когда дата близко, клиент хочет сшить, чтобы спокойна.',
    interests: 'свадьба\nплатья',
    phrase_count: 2,
    default_keywords: ['свадебное платье', 'пошив платья'],
    issues: ['name', 'segment', 'jtbd', 'offer', 'audience', 'too_many_ads'],
    audience: {
      autotargeting: true,
      keywords: 'свадебное платье\nпошив платья',
      segment: 'Невесты 25–35',
      include: 'помолвка',
      exclude: 'прокат',
      domains: 'livemaster.ru',
    },
  });
  const [plain] = group.ads;
  const issues = [
    { at: 'no_heading' },
    { at: 'no_text' },
    { at: 'no_image' },
    { at: 'heading', index: 2, issue: { kind: 'shorten', over: 3 } },
    { at: 'text', index: 1, issue: { kind: 'shorten_regular', over: 4 } },
    { at: 'text', index: 2, issue: { kind: 'narrow', over: 1 } },
    {
      at: 'heading',
      index: 1,
      issue: { kind: 'long_word', max: 22, word: 'Превосходительство' },
    },
    { at: 'landing', issue: { kind: 'shorten_url', over: 12 } },
    { at: 'landing', issue: { kind: 'url_invalid' } },
    { at: 'image', index: 2, issue: 'wide_too_small' },
    { at: 'too_many', what: 'sitelinks' },
    { at: 'callout', index: 1, issue: { kind: 'shorten_callout', over: 2 } },
    { at: 'callouts_desktop' },
    { at: 'callouts_mobile' },
    { at: 'sitelink', index: 1, issue: { kind: 'sitelink_chars' } },
    {
      at: 'sitelink',
      index: 2,
      issue: { kind: 'shorten_description', over: 5 },
    },
  ];
  const images = [
    picture('photo', { link: false, mime: 'image/png', size: 123456 }),
    picture('missing', { width: 0, height: 0 }),
    picture('square', { url: '', width: 400, height: 400 }),
  ];
  group.ads = [
    {
      ...plain,
      ad: {
        id: 'ad-1',
        cta: 'order',
        headings: ['Платье к вашей дате', 'Платье к вашей дате', ''],
        texts: ['Сошьём за три недели', ''],
        images,
        preview_image: 'photo',
        callouts: ['Ручная работа', 'На заказ', 'Ручная работа'],
        sitelinks: [
          {
            title: 'Примерка',
            url: 'https://atelier.example.com/try',
            description: 'Запись на удобный день',
          },
          {
            title: 'Цены',
            url: 'https://atelier.example.com/try',
            description: '',
          },
        ],
      },
      callout_length: 34,
      sitelink_duplicates: [2, 1],
      images: [
        { family: 'wide', issues: [] },
        { family: 'unknown', issues: ['unknown_size', 'page_link'] },
        { family: 'unsupported', issues: ['no_file', 'too_small', 'ratio'] },
      ],
      issues,
    },
    { ...plain, ad: { ...plain.ad, id: 'ad-2' }, ready: true, issues: [] },
    { ...plain, ad: { ...plain.ad, id: 'ad-3' } },
  ];
}

/** A РСЯ plan that can be approved and the version approved before it. */
export function approvedRsya(rsya, product) {
  const { plan } = rsya;
  const comparison = {
    coverage: 'Все кампании РСЯ',
    time_zone: 'Europe/Moscow',
    vat_mode: 'без НДС',
  };
  Object.assign(plan, { revision: 'r-2', missing: [] });
  Object.assign(plan.source, {
    comparison,
    goal: planGoal(),
    order_economics: orderEconomics(product),
  });
  plan.approved = {
    id: '0198f000-0000-7000-8000-0000000000b2',
    approved_at: '2026-12-18T09:15:00Z',
    snapshot: {
      ...plan.source,
      landing_url: 'https://atelier.example.com/wedding',
      order_economics: orderEconomics(product, { model_version: 2 }),
      budget: '15100.5',
      currency: 'RUB',
      period: { start: '2027-01-04', end: '2027-02-02' },
    },
  };
}

/** Everything the launch of РСЯ can show. */
export function filledLaunch(rsya) {
  const { launch } = rsya;
  filledRsya(rsya);
  Object.assign(launch, {
    campaign_name: 'Платья · РСЯ',
    campaign_issues: [
      ...['geography', 'volume', 'search', 'budget', 'counter', 'goal'],
      'price',
    ]
      .map((kind) => ({ kind }))
      .concat({ kind: 'placement', index: 2 }),
    checks: ['goal_green'],
    monday: true,
    counter: '104200300',
    domain: 'atelier.example.com',
    goal: '3001',
    geography: 'Москва и область',
    launch_date: '2027-01-04',
    utm_template: 'utm_source=yandex',
    placements: [
      ['p1', 'game.example.com', 'Детские игры', 'starter'],
      ['p2', 'news.example.com', '', 'own'],
      ['p3', '', '', null],
    ].map(([id, placement, reason, duplicate]) => ({
      placement: { id, placement, reason },
      duplicate,
    })),
  });
  rsya.plan.source.goal = planGoal();
  Object.assign(launch.panel, {
    budget: 15100.4,
    budget_status: 'enough',
    expected: 755.02,
    expected_ten: 7550.2,
    price: 1510.04,
    search_budget: 12600,
    monthly_base_leads: 16.69,
    strategy: 'click_optimization',
    has_search: false,
    missing: [
      { kind: 'no_groups' },
      { kind: 'no_phrases', group: 1 },
      { kind: 'budget', group: 2, known: 3, count: 5 },
      { kind: 'clicks', group: 3, known: 0, count: 2 },
      { kind: 'zero_budget' },
      { kind: 'zero_leads' },
    ],
  });
  Object.assign(launch.promotion, {
    kind: 'скидка',
    description: 'Скидка на примерку',
    discount: '10 %',
    code: 'NIT10',
    from: '2027-01-04',
    to: '2027-01-31',
    url: 'https://atelier.example.com/sale',
  });
  Object.assign(launch.volume, {
    tone: 'medium',
    message: { kind: 'confirmed', count: 14 },
  });
  Object.assign(launch.volume_check, {
    from: '2026-12-14',
    to: '2026-12-20',
    count: '14',
    evidence_url: 'https://metrika.yandex.ru/report',
  });
  const [group] = launch.groups;
  Object.assign(group, {
    name: 'Невесты',
    status: 'ready',
    keywords: 'свадебное платье\nпошив платья',
    audience: { ...rsya.groups[0].audience, segment: ' ' },
    sitelinks: ['Примерка', 'Цены'],
    callouts: ['Ручная работа'],
    ads: [
      {
        number: 1,
        cta: 'order',
        headings: ['Платье к вашей дате', 'Свадебное ателье'],
        texts: ['Сошьём за три недели'],
        images: ['photo.png'],
      },
      { number: 2, cta: 'none', headings: [], texts: [], images: [] },
    ],
  });
}

/** Phrases of the company: five to buy with, one without a relevance, a low one. */
export const COMPANY_PHRASES = [
  'купить свадебное платье',
  'заказать пошив платья',
  'купить платье с примеркой',
  'заказать платье к дате',
  'купить лекала',
  'свадебное платье цена',
  'как выбрать платье',
];

export async function seedCompanyPhrases(call, root) {
  await call(root + '/keywords/import', 'POST', {
    mode: 'add',
    entries: COMPANY_PHRASES.map((value) => ({
      value,
      source: 'manual',
      status: 'confirmed',
    })),
  });
  const demand = (what, body) =>
    call(`${root}/company-demand/${what}`, 'PUT', body);
  for (const [index, vol, clicks, budget] of [
    [0, '12000', '300', '9000'],
    [1, '4000', '120', '3600'],
    [2, '900', '10', '2500.55'],
    [3, '70', null, null],
  ]) {
    const key = COMPANY_PHRASES[index];
    for (const [metric, value] of [
      ['vol', vol],
      ['forecast_clicks', clicks],
      ['forecast_budget', budget],
    ])
      if (value) await demand('metric', { key, metric, value });
  }
  for (const [index, count] of [
    [0, 12000],
    [1, 4000],
    [2, 900],
  ]) {
    const key = COMPANY_PHRASES[index];
    await demand('wordstat', {
      key,
      observation: {
        phrase_key: key,
        count,
        region: 'Москва',
        period_start: '2026-11-01',
        period_end: '2026-11-30',
        query_type: '"фраза"',
        received_on: '2026-12-01',
        source: 'wordstat',
      },
    });
  }
  for (const [index, relevance] of [
    [0, 'high'],
    [1, 'high'],
    [2, 'medium'],
    [3, 'high'],
    [4, 'low'],
    [6, 'low'],
  ])
    await call(root + '/company-comparison/phrase', 'PUT', {
      key: COMPANY_PHRASES[index],
      relevance,
    });
}

/** Two segments, one with an offer of its own, a common offer and the pages. */
export async function seedCompanySources(call, root) {
  const segments = [];
  for (const name of ['Невесты', 'Мамы невест'])
    segments.push((await call(root + '/segments', 'POST', { name })).id);
  for (const offer of [
    { segment_id: segments[0], unified: 'Платье по фигуре к вашей дате' },
    { unified: 'Сошьём за три недели\nс двумя примерками' },
  ]) {
    const { id, version } = await call(root + '/offers', 'POST');
    await call(`${root}/offers/${id}`, 'PATCH', offer, version);
  }
  const profile = await call(root + '/profile');
  await call(
    root + '/profile',
    'PUT',
    {
      niche: 'Пошив одежды',
      website: 'https://atelier.example.com',
      geography: null,
      description: null,
      timezone: profile.timezone,
    },
    profile.version,
  );
  const system = await call(root + '/marketing-system');
  const bare = ({ key }) => ({ key, name: null, status: null, comment: null });
  await call(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        hub_name: null,
        fixed: { contacts: 'https://atelier.example.com/contacts' },
      },
      infra: system.infra.map(bare),
      channels: system.channels.map(({ key }) => ({ key, status: null })),
    },
    system.version,
  );
  return segments;
}

const PLAN_VERSION = '0198f000-0000-7000-8000-0000000000d';
const PERIOD = { start: '2027-01-04', end: '2027-02-02' };
/** The cabinet, the counter and the goal that a company chose in Gate 2. */
export function filledTracking(launch) {
  Object.assign(launch, {
    direct: {
      cabinet: 'confirmed',
      cabinet_id: 'atelier-direct',
      checked_at: '2026-12-20T10:00:00Z',
      personal: 'other_user',
      personal_role: null,
    },
    counter_id: '104200300',
    goal: { counter: '104200300', id: '3001', name: 'Заявка', state: null },
    goal_issue: 'goal_unconfirmed',
  });
}

/** The plan of a company's group; `versions` approved ones, newest first. */
export const companyPlan = (group, placement, versions = 0) => {
  const source = {
    goal: { counter: '104200300', id: '3001', name: 'Заявка', state: null },
    group_id: group,
    launch_version: 2,
    page: {
      key: 'fixed:home',
      name: 'Главная',
      url: 'https://atelier.example.com/',
    },
    period: PERIOD,
    placement,
    strategy: 'Максимум конверсий',
  };
  const budget = (at, name, period) => ({
    id: `${PLAN_VERSION}${at}`,
    approved_at: '2026-12-18T09:15:00Z',
    snapshot: {
      budget: '250000.50',
      campaign_key: `${PLAN_VERSION}f`,
      name,
      period,
      placement,
    },
  });
  const all = [
    {
      ...source,
      budget: '60000',
      clicks: 1200,
      conversions: 24.5,
      vat_mode: 'without_vat',
      shared_budget_id: `${PLAN_VERSION}a`,
    },
    {
      ...source,
      strategy: null,
      comparison: {
        coverage: 'campaign',
        time_zone: 'Europe/Moscow',
        vat_mode: 'без НДС',
      },
    },
    { ...source, strategy: '' },
  ];
  return {
    revision: `r${versions}`,
    draft_budget: '60000',
    missing: [],
    source,
    campaign_budgets: [
      budget('a', 'Платья · весна', PERIOD),
      budget('b', 'Другой период', { ...PERIOD, end: '2027-03-01' }),
    ],
    versions: all.slice(all.length - versions).map((snapshot, index) => ({
      id: `${PLAN_VERSION}${index + 1}`,
      approved_at: `2026-12-${20 - index}T10:00:00Z`,
      snapshot,
    })),
  };
};

/** What Gate 2 knows of the company's home page. */
export const pageTraffic = (change = {}) => ({
  page: {
    key: 'fixed:home',
    name: 'Главная',
    url: 'https://atelier.example.com/',
  },
  counter_id: '104200300',
  goal: { counter: '104200300', id: '3001', name: 'Заявка', state: null },
  counter_evidence: {
    source: 'control_view',
    checked_at: '2026-12-20T10:00:00Z',
  },
  action_evidence: null,
  url_check: {
    checked_at: '2026-12-20T10:00:00Z',
    error: null,
    final_url: 'https://atelier.example.com/?utm_source=yandex',
    http_status: 200,
    issues: ['utm_changed'],
    product_url: 'https://atelier.example.com/',
    result: 'failed',
    utm_preserved: false,
  },
  ...change,
});
