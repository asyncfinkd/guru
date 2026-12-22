import type { EvaluationCatalog, EvaluationTool } from '@guru/api-client';

/**
 * The active tool of Gate 4 (docs/domain/02-gates-3-5.md «Active tool»): one tool at a time shows its full card.
 * Clicking a tool's header makes it the active one. It is a view preference (legacy `ui.g5EvalToolView`), kept per
 * project in this browser, never project data.
 */
export type ActiveView = {
  scope: 'company' | 'product';
  productId: string;
  tool: EvaluationTool;
};

const registryPrefix = 'g4-direct-ad-registry-';

export function directRegistryHash(
  productId?: string | null,
  placement?: 'search' | 'rsya',
) {
  return (
    registryPrefix +
    (productId || 'company') +
    (placement === 'search' ? ':search' : '')
  );
}

export function directRegistryView(hash: string): ActiveView | null {
  if (!hash.startsWith(registryPrefix)) return null;
  const target = hash.slice(registryPrefix.length).replace(/:search$/, '');
  if (!target) return null;
  const tool = hash.endsWith(':search') ? 'yandex_search' : 'yandex_rsya';
  return target === 'company'
    ? { scope: 'company', productId: '', tool }
    : { scope: 'product', productId: target, tool };
}

const reportFactPrefix = 'g4-report-fact/';
const reportFactTools: EvaluationTool[] = [
  'yandex_search',
  'yandex_rsya',
  'yandex_metrika',
  'yandex_organic',
];

export function reportFactHash(
  tool: EvaluationTool,
  productId?: string | null,
  pageKey?: string,
) {
  const base = `${reportFactPrefix}${tool}/${productId || 'company'}`;
  return pageKey ? `${base}/${encodeURIComponent(pageKey)}` : base;
}

export type ExactDirectReportTarget = ActiveView & {
  tool: 'yandex_search' | 'yandex_rsya';
  campaignId: string;
  pageKey: string;
  reportId: string;
  periodStart: string;
  periodEnd: string;
};

export function directReportHash(
  tool: EvaluationTool,
  productId: string | null | undefined,
  campaignId: string,
  pageKey: string,
  reportId: string,
  period: { start: string; end: string },
) {
  return `${reportFactHash(tool, productId)}/report/${[campaignId, pageKey, reportId, period.start, period.end].map(encodeURIComponent).join('/')}`;
}

export function exactDirectReportTarget(
  hash: string,
): ExactDirectReportTarget | null {
  const view = reportFactView(hash);
  if (!view || (view.tool !== 'yandex_search' && view.tool !== 'yandex_rsya'))
    return null;
  const parts = hash.slice(reportFactPrefix.length).split('/');
  if (parts.length !== 8 || parts[2] !== 'report') return null;
  try {
    const [campaignId, pageKey, reportId, periodStart, periodEnd] = parts
      .slice(3)
      .map(decodeURIComponent);
    if (!campaignId || !pageKey || !reportId || !periodStart || !periodEnd)
      return null;
    return {
      ...view,
      tool: view.tool,
      campaignId,
      pageKey,
      reportId,
      periodStart,
      periodEnd,
    };
  } catch {
    return null;
  }
}

export function businessFactHash(
  tool: EvaluationTool,
  productId: string | null | undefined,
  campaignId: string,
  pageKey: string,
  reportId?: string,
) {
  return `${reportFactHash(tool, productId)}/business/${encodeURIComponent(campaignId)}/${encodeURIComponent(pageKey)}/${encodeURIComponent(reportId ?? '')}`;
}

export function businessFactTarget(hash: string) {
  const view = reportFactView(hash);
  if (!view || !['yandex_search', 'yandex_rsya'].includes(view.tool))
    return null;
  const [, , name, campaign, page, report] = hash
    .slice(reportFactPrefix.length)
    .split('/');
  if (name !== 'business' || !campaign || !page) return null;
  try {
    return {
      ...view,
      campaignId: decodeURIComponent(campaign),
      pageKey: decodeURIComponent(page),
      reportId: report ? decodeURIComponent(report) : null,
    };
  } catch {
    return null;
  }
}

export function webmasterQueryHash(
  productId: string | null | undefined,
  pageKey: string,
  query: string,
) {
  return `${reportFactHash('yandex_organic', productId, pageKey)}/${encodeURIComponent(query)}`;
}

export function recommendationIterationHash(
  tool: EvaluationTool,
  productId: string | null | undefined,
  iterationId: string,
) {
  return `${reportFactHash(tool, productId)}/iteration/${encodeURIComponent(iterationId)}`;
}

export function recommendationIterationId(hash: string): string | null {
  if (!hash.startsWith(reportFactPrefix)) return null;
  const [, , name, id] = hash.slice(reportFactPrefix.length).split('/');
  return name === 'iteration' && id ? id : null;
}

export function reportFactView(hash: string): ActiveView | null {
  if (!hash.startsWith(reportFactPrefix)) return null;
  const [toolKey, product] = hash.slice(reportFactPrefix.length).split('/');
  const tool = reportFactTools.find((tool) => tool === toolKey);
  if (!tool || !product) return null;
  return product === 'company'
    ? { scope: 'company', productId: '', tool }
    : { scope: 'product', productId: product, tool };
}

/** Every tool a scope lists (groups, «Яндекс Директ» placements and the separate Yandex tools). */
export function catalogTools(c: EvaluationCatalog): EvaluationTool[] {
  return [
    ...c.groups.flatMap((g) =>
      g.categories.flatMap((cat) =>
        [...cat.direct, ...cat.tools].map((x) => x.tool),
      ),
    ),
    ...c.separate.map((x) => x.tool),
  ];
}

/**
 * Which tool is active: the saved choice when its scope still matches (company, or the selected product) and the
 * tool is still listed; else «Яндекс Директ → Поиск» of the selected product, then of the company; else the first
 * tool of the selected product, then of the company (legacy `renderGate5Integrated`).
 */
export function resolveActive(
  saved: ActiveView | null,
  productId: string | null,
  company: EvaluationCatalog,
  product: EvaluationCatalog,
): ActiveView | null {
  const valid = (v: ActiveView) =>
    v.scope === 'company'
      ? v.productId === '' && catalogTools(company).includes(v.tool)
      : !!productId &&
        v.productId === productId &&
        catalogTools(product).includes(v.tool);
  const candidates: ActiveView[] = [
    ...(saved ? [saved] : []),
    ...(productId
      ? [
          {
            scope: 'product' as const,
            productId,
            tool: 'yandex_search' as const,
          },
        ]
      : []),
    { scope: 'company', productId: '', tool: 'yandex_search' },
  ];
  const found = candidates.find(valid);
  if (found) return found;
  if (productId && product.first_tool)
    return { scope: 'product', productId, tool: product.first_tool };
  return company.first_tool
    ? { scope: 'company', productId: '', tool: company.first_tool }
    : null;
}

export const sameView = (a: ActiveView | null, b: ActiveView) =>
  !!a &&
  a.scope === b.scope &&
  a.productId === b.productId &&
  a.tool === b.tool;
