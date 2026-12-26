// Shared fixture of the Gate 4 checks.
import { xlsx } from './xlsx-fixture.mjs';

const tool = '[data-evaluation-tool]';
/** React blocks that the Leptos page does not have yet. */
export const UNPORTED = [
  // The Search workspace.
  '[data-evaluation-tool=yandex_search] > div > *',
  // «Аналитические разделы».
  `${tool} section > div[role=group]`,
  // «Фактические результаты», «План и прогноз» and «План, факт и отклонение».
  `${tool} > div > section:has(> h4)`,
].join(', ');

/** Marks the named tools of an answer as loaded. */
export const loaded =
  (...names) =>
  (data) => {
    for (const { groups, separate } of [data.company, data.product])
      for (const own of [
        ...groups.flatMap((group) =>
          group.categories.flatMap((row) => [...row.direct, ...row.tools]),
        ),
        ...separate,
      ])
        if (names.includes(own.tool)) own.status = 'loaded';
  };

/** Locators of one scope of the page: `company` or `product`. */
export const scopeOf = (page, name) => {
  const scope = page.locator(`[data-gate-scope=${name}]`);
  const header = (attribute) => (value) =>
    scope.locator(`[data-evaluation-${attribute}=${value}] > summary`);
  const [platform, family, card] = ['platform', 'family', 'tool'].map(header);
  return {
    scope,
    platform,
    direct: family('yandex_direct'),
    tool: card,
    card: (value) => scope.locator(`[data-evaluation-tool=${value}]`),
  };
};

const HEAD = [
  '№ Кампании',
  'Кампания',
  '№ Группы',
  '№ Объявления',
  'Тип площадки',
  'Показы',
  'Клики',
  'CTR, %',
  'Расход, ₽',
  'Конверсии',
  'CPA',
];
/** A report of «Мастер отчётов» for one РСЯ campaign, as the browser reads it. */
export const reportFile = (spend = '3000', change = {}) => {
  const { head = [], place = 'Сети', name = 'rsya.csv', more = [] } = change;
  const row = (impressions) =>
    [impressions, '60', '5', spend, '3', '1000'].map(String);
  const rows = [
    ['Отчёт: Статистика по кампании · Сети'],
    ['Клиент: ООО Лавка (synthetic-shop)'],
    ['Период: 01.11.2026 - 14.11.2026'],
    ['Часовой пояс: Europe/Moscow'],
    ['Атрибуция: Последний значимый переход'],
    ['Цель: Заявка'],
    ['НДС: без НДС'],
    ['Фильтры отчёта: Тип площадки = Сети'],
    ...head,
    HEAD,
    ['7123457', 'Платья в сетях', '551', '9001', place, ...row(1200)],
    ...more,
  ];
  return {
    name,
    mimeType: 'text/csv',
    buffer: Buffer.from(
      '\uFEFF' + rows.map((cells) => cells.join(';')).join('\r\n'),
    ),
  };
};
export const unknownFile = {
  name: 'notes.txt',
  mimeType: 'text/plain',
  buffer: Buffer.from('нет;данных'),
};
/** What the server reads from a structure of «Директ». */
export const structureSheets = {
  rows: [],
  sheets: [
    {
      name: 'Тексты',
      rows: [
        ['Номер заказа', '7123457'],
        ['Тип кампании', 'ЕПК'],
        ['Валюта', 'RUB'],
        [
          'Название кампании',
          'ID группы',
          'Название группы',
          'ID фразы',
          'Фраза (с минус-словами)',
          'ID объявления',
          'Заголовок 1',
          'Текст объявления',
          'Ссылка',
          'Регион',
        ],
        ...[1, 2].map((n) => [
          'Платья в сетях',
          '551',
          'Свадебные',
          '80' + n,
          'свадебное платье ' + n,
          '9001',
          'Платья на заказ',
          'Примерка в ателье',
          'https://atelier.example.com/',
          'Казань',
        ]),
      ],
    },
  ],
};
export const structureFile = {
  name: 'campaign.xlsx',
  mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  buffer: xlsx(
    structureSheets.sheets.map(({ rows }) => rows),
    structureSheets.sheets.map(({ name }) => name),
  ),
};
/** Picks a file in the import of a card, or in the shared one. */
export const pickFile = (card, file, shared = false) =>
  card
    .locator(
      shared
        ? '[data-evaluation-extra-import] [data-evaluation-file]'
        : 'div:has(> [data-evaluation-import]) > [data-evaluation-file]',
    )
    .setInputFiles(file);

/** Search performance export whose filter needs human confirmation. */
export function searchXlsx(spend, name = 'search.XLSX') {
  const rows = [
    ['Отчёт: Статистика по кампании · Размещение в поиске'],
    ['Клиент: ООО Кофейня (coffee-shop)'],
    ['Период: 01.11.2026 - 14.11.2026'],
    ['Часовой пояс: Europe/Moscow'],
    ['Атрибуция: Последний значимый переход'],
    ['Цель: Заявка'],
    ['НДС: без НДС'],
    [
      '№ Кампании',
      'Кампания',
      '№ Группы',
      '№ Объявления',
      'Показы',
      'Клики',
      'CTR, %',
      'Расход, ₽',
      'Конверсии',
      'CPA',
    ],
    [
      '7123456',
      'Кофе зерно',
      '551',
      '9001',
      '1200',
      '60',
      '5',
      spend,
      '3',
      '1000',
    ],
  ];
  return {
    name,
    mimeType:
      'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    buffer: xlsx([rows], ['Отчёт']),
  };
}

/** Search registry choices from a shared multi-campaign API report. */
export const searchCampaignIds = [
  '0198f000-0000-7000-8000-000000000001',
  '0198f000-0000-7000-8000-000000000002',
  '0198f000-0000-7000-8000-000000000003',
];
export const searchCampaignSources = (report = {}) =>
  searchCampaignIds.map((id, index) => ({
    id: '0198f000-0000-7000-8000-000000000004',
    created_at: '2026-12-01T08:30:00Z',
    file_name: 'API Директа',
    period_start: '2026-11-01',
    period_end: '2026-11-14',
    requested_period_end: '2026-11-14',
    ...report,
    account_id: 'coffee-shop',
    campaign_id: String(701 + index),
    campaign_name: index === 1 ? '' : `Кампания ${index + 1}`,
    from_api: true,
    registry_campaign_id: id,
    superseded: index === 2,
  }));
