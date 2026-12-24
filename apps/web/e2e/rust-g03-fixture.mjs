// Shared fixture of the Gate 3 checks.

/** React blocks that the Leptos page does not have yet. */
export const UNPORTED = [
  '#g4-company-plan',
  '#g4-company-visualization',
  '#g4-product-plan',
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

/** The control in the label that starts with `name`: the text of a label also
 * holds the options of its select. */
export const control = (scope, name) =>
  scope
    .locator('label')
    .filter({ hasText: new RegExp('^' + name) })
    .locator('input, select, textarea')
    .first();
