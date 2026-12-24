// Shared fixture of the Gate 3 checks.

/** React blocks that the Leptos page does not have yet. */
export const UNPORTED = [
  '#g4-company-blog',
  'section:has(> #g4-company-direct-search)',
  '#g4-product-paid-tools',
  '#g4-company-visualization',
  '#g4-product-visualization',
  // Its anchor is only the heading.
  'div:has(> [data-calendar-embedded])',
].join(', ');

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
