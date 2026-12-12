import type {
  EvaluationCategory,
  EvaluationPlatform,
  EvaluationTool,
} from '@guru/api-client';
import type { TFunction } from 'i18next';

/** «Как выгрузить и импортировать отчёт» (docs/domain/02-gates-3-5.md «Tool catalogue · Export guide»): the reports a
 * tool's guide describes and the text of each. Read-only help; it neither owns reports nor imports anything. */

const k = 'evaluation';

/** Official service and help page of each source (legacy `G5_EVAL_EXPORT_SOURCES`). */
const SOURCES = {
  direct: [
    'https://direct.yandex.ru/',
    'https://yandex.ru/support/direct/ru/statistics/new-reports-wizard',
  ],
  directExport: [
    'https://direct.yandex.ru/',
    'https://b2b.yandex.ru/adv/news/master-otchetov-minus-frazy-csv',
  ],
  directGroups: [
    'https://direct.yandex.ru/',
    'https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/group-metrics',
  ],
  directLibrary: [
    'https://direct.yandex.ru/',
    'https://yandex.ru/support/direct/ru/statistics/library',
  ],
  directQueries: [
    'https://direct.yandex.ru/',
    'https://yandex.ru/support/direct/ru/statistics/library/search-queries',
  ],
  directSites: [
    'https://direct.yandex.ru/',
    'https://yandex.ru/support/direct/ru/statistics/library/platforms-report',
  ],
  webmaster: [
    'https://webmaster.yandex.ru/',
    'https://yandex.ru/support/webmaster/ru/service/queries-export',
  ],
  metrika: [
    'https://metrika.yandex.ru/',
    'https://yandex.ru/support/metrica/ru/reports/report-general',
  ],
  searchConsole: [
    'https://search.google.com/search-console/',
    'https://support.google.com/webmasters/answer/12919797',
  ],
  searchConsoleMetrics: [
    'https://search.google.com/search-console/',
    'https://support.google.com/webmasters/answer/7576553?hl=ru',
  ],
  analytics: [
    'https://analytics.google.com/',
    'https://support.google.com/analytics/answer/9317657?hl=ru',
  ],
  googleAds: [
    'https://ads.google.com/',
    'https://support.google.com/google-ads/answer/2404176',
  ],
  youtube: [
    'https://studio.youtube.com/',
    'https://support.google.com/youtube/answer/9717005?hl=ru',
  ],
  vkAds: ['https://ads.vk.ru/', 'https://ads.vk.ru/ru/help/statistics/report'],
  vkContent: ['https://vk.com/', 'https://dev.vk.com/ru/method/stats.get'],
  meta: [
    'https://business.facebook.com/',
    'https://www.facebook.com/business/help',
  ],
  telegramAds: [
    'https://ads.telegram.org/',
    'https://ads.telegram.org/getting-started',
  ],
  telegramContent: [
    'https://web.telegram.org/',
    'https://core.telegram.org/api/stats',
  ],
  email: [
    'https://cp.unisender.com/',
    'https://www.unisender.com/ru/support/reports/kak-skachat-otchet-po-svodnoj-analitike/',
  ],
  tilda: ['https://tilda.cc/', 'https://help-ru.tilda.cc/statistics'],
  googleBusiness: [
    'https://business.google.com/',
    'https://support.google.com/business/answer/9918094?hl=ru',
  ],
  yandexBusiness: [
    'https://business.yandex.ru/',
    'https://yandex.ru/support/business/ru/',
  ],
} as const;

type Source = keyof typeof SOURCES;
type Placement = 'search' | 'networks';

/** A report of a guide; its texts are `evaluation.reports.<id>`. */
type ReportDef = {
  id: string;
  source: Source | null;
  unverified?: boolean;
  placement?: Placement;
};

const DIRECT: readonly ReportDef[] = [
  { id: 'direct_campaigns', source: 'directLibrary' },
  { id: 'direct_queries', source: 'directQueries', placement: 'search' },
  { id: 'direct_targetings', source: 'directGroups', placement: 'search' },
  { id: 'direct_ads', source: 'direct' },
  { id: 'direct_sites', source: 'directSites', placement: 'networks' },
];

const VERIFIED: Partial<Record<EvaluationTool, readonly ReportDef[]>> = {
  yandex_organic: [{ id: 'seo', source: 'webmaster' }],
  yandex_metrika: [{ id: 'site_traffic', source: 'metrika' }],
  google_organic: [
    { id: 'gsc_queries', source: 'searchConsole' },
    { id: 'gsc_pages', source: 'searchConsoleMetrics' },
  ],
  google_analytics: [{ id: 'ga4', source: 'analytics' }],
  google_search: [{ id: 'search', source: 'googleAds' }],
  google_display: [{ id: 'display', source: 'googleAds' }],
  youtube_content: [{ id: 'video', source: 'youtube' }],
  youtube_video: [{ id: 'video_ads', source: 'googleAds' }],
  email: [{ id: 'mail_summary', source: 'email' }],
};

/** Tools without a confirmed export: one prepared file, `evaluation.reports.<tool>`. */
const UNVERIFIED: Partial<Record<EvaluationTool, Source | null>> = {
  vk_ads: 'vkAds',
  vk_content: 'vkContent',
  meta_ads: 'meta',
  instagram_content: 'meta',
  facebook_content: 'meta',
  telegram_ads: 'telegramAds',
  telegram_content: 'telegramContent',
  telegram_seeding: 'telegramContent',
  site: 'tilda',
  articles_cases: 'tilda',
  yandex_business: 'yandexBusiness',
  review_collection: 'yandexBusiness',
  google_business: 'googleBusiness',
  online_chat: null,
  online_payment: null,
  abandoned_cart: 'email',
  referral: null,
  loyalty: null,
  pr: null,
};

const isDirect = (tool: EvaluationTool) =>
  tool === 'yandex_search' || tool === 'yandex_rsya';

/** The reports of a tool: Поиск — every Директ report but «Площадки РСЯ»; РСЯ — campaigns, ads and placements. */
export function reportsOf(tool: EvaluationTool): readonly ReportDef[] {
  if (tool === 'yandex_search')
    return DIRECT.filter((r) => r.id !== 'direct_sites');
  if (tool === 'yandex_rsya')
    return DIRECT.filter((r) =>
      ['direct_sites', 'direct_campaigns', 'direct_ads'].includes(r.id),
    );
  const verified = VERIFIED[tool];
  if (verified) return verified;
  return [{ id: tool, source: UNVERIFIED[tool] ?? null, unverified: true }];
}

/** The line under the tool name: none for Поиск, РСЯ and Вебмастер; the title of an unconfirmed export, else the
 * purpose of the first report. */
export function toolPurpose(t: TFunction, tool: EvaluationTool): string | null {
  if (
    tool === 'yandex_search' ||
    tool === 'yandex_rsya' ||
    tool === 'yandex_organic'
  )
    return null;
  const first = reportsOf(tool)[0];
  if (!first) return null;
  return t(
    `${k}.reports.${first.id}.${first.unverified ? 'title' : 'purpose'}`,
  );
}

/** Where the card is: its platform and category (none for the Yandex tools listed on their own). */
export type GuidePlace = {
  platform: EvaluationPlatform;
  category: EvaluationCategory | null;
};

/** Whose guide: the company (by project name) or a product. */
export type GuideScope =
  | { kind: 'company'; name: string }
  | { kind: 'product'; name: string; id: string };

export type GuideReport = {
  id: string;
  title: string;
  what: string[];
  /** The service link above the steps; `null` — no confirmed service. */
  service: string | null;
  steps: string[];
  help: { url: string; label: string }[];
  checks: string[];
};

export type Guide = { context: string; reports: GuideReport[] };

const optional = (t: TFunction, key: string): string[] => {
  const text = t(key, { defaultValue: '' });
  return text ? [text] : [];
};

/** The guide of a tool, with no campaign, cabinet or period chosen (Gate 4 filters are not ported). */
export function exportGuide(
  t: TFunction,
  tool: EvaluationTool,
  place: GuidePlace,
  scope: GuideScope,
): Guide {
  const g = `${k}.guide`;
  const label = t(`${k}.tools.${tool}.label`);
  const platform = t(`${k}.platforms.${place.platform}`);
  const period = t(`${g}.periodNone`);
  const path = isDirect(tool)
    ? [platform, t(`${k}.categories.ads`), t(`${k}.directFamily`), label]
    : place.category === null
      ? [label]
      : [platform, t(`${k}.categories.${place.category}`), label];
  const context = t(`${g}.context`, {
    platform,
    tool: t(`${k}.tools.${tool}.name`),
    scope:
      scope.kind === 'company'
        ? t(`${g}.scopeCompany`, { name: scope.name })
        : t(`${g}.scopeProduct`, { name: scope.name, id: scope.id }),
    campaign: t(`${g}.campaignNone`),
    account: t(`${g}.accountNone`),
    period,
  });
  const reports = reportsOf(tool).map((report): GuideReport => {
    const r = `${k}.reports.${report.id}`;
    const title = t(`${r}.title`);
    const columns = (
      t(`${r}.columns`, { returnObjects: true }) as string[]
    ).join(', ');
    const source = report.source ? SOURCES[report.source] : null;
    const placement =
      report.placement ?? (tool === 'yandex_search' ? 'search' : 'networks');
    const steps: string[] = [];
    if (source) steps.push(t(`${g}.steps.account`));
    if (isDirect(tool))
      steps.push(
        t(`${r}.path`),
        t(`${g}.steps.directCampaign`, { period }),
        t(`${g}.steps.directGroups`, { group: t(`${r}.group`) }),
        t(`${g}.steps.directPlacement`, {
          placement: t(`${k}.placements.${placement}`),
        }),
        t(`${g}.steps.directSettings`),
        t(`${g}.steps.directDownload`),
      );
    else if (!report.unverified)
      steps.push(...(t(`${r}.steps`, { returnObjects: true }) as string[]));
    if (report.unverified) steps.push(t(`${g}.steps.unverified`));
    steps.push(
      t(`${g}.steps.downloads`),
      t(`${g}.steps.columns`, { columns }),
      ...optional(t, `${r}.mapping`),
      t(`${g}.steps.sheets`),
      t(`${g}.steps.back`, {
        scope: t(`${g}.scopePath.${scope.kind}`),
        path: path.join(' → '),
      }),
      t(`${g}.steps.button`),
      t(`${g}.steps.preview`, { period }),
      scope.kind === 'product'
        ? t(`${g}.steps.ownerProduct`, { id: scope.id })
        : t(`${g}.steps.ownerCompany`),
      t(`${g}.steps.repeat`),
      t(`${g}.steps.confirm`),
      t(`${g}.steps.results`),
    );
    const helpSources: Source[] = [
      ...(report.source ? [report.source] : []),
      ...(isDirect(tool) ? ['directExport' as const] : []),
    ];
    return {
      id: report.id,
      title: report.unverified
        ? `${title}${t(`${g}.unverifiedSuffix`)}`
        : title,
      what: [
        report.unverified ? t(`${g}.unverifiedPurpose`) : t(`${r}.purpose`),
        t(report.unverified ? `${g}.needUnverified` : `${g}.need`, {
          title,
          columns,
        }),
      ],
      service: source ? source[0] : null,
      steps,
      help: helpSources.map((s) => ({
        url: SOURCES[s][1],
        label: t(report.unverified ? `${g}.helpUnverified` : `${g}.help`),
      })),
      checks: [
        ...optional(t, `${r}.limit`),
        t(`${g}.checks.headers`, { columns }),
        t(`${g}.checks.units`),
        t(`${g}.checks.unrecognised`),
        t(`${g}.checks.loaded`),
        t(`${g}.checks.duplicate`),
        t(`${g}.checks.done`),
      ],
    };
  });
  return { context, reports };
}
