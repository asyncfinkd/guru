export const reportBaselineKey = (projectId: string, productId?: string) =>
  ['project', projectId, 'report', 'baseline', productId ?? 'company'] as const;

/** The DOM id of the section: history events of a checkpoint open it. */
export const baselineAnchor = (productId?: string) =>
  productId ? 'report-baseline-product' : 'report-baseline';
