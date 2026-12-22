import type { Schemas } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useRef, useState, useSyncExternalStore } from 'react';
import { useTranslation } from 'react-i18next';
import { businessFactHash, businessFactTarget } from './active-tool';
import { businessQuery } from './business-api';

const k = 'evaluation.business';
export type Period = Schemas['BusinessPeriod'] & {
  report_source?: string | null;
  report_status?: string | null;
  read_only_variant?: boolean | null;
};
export function periodKey(period: Period) {
  const { target } = period.context;
  return [
    target.campaign_id,
    target.placement,
    target.report_id,
    target.page_key,
  ].join(':');
}

export type Placement = 'yandex_search' | 'yandex_rsya';
export type ExactBusinessReport = {
  campaign_id: string;
  report_id: string;
  placement: string;
  page: { key: string; product_id?: string | null };
  result: { period_start: string; period_end: string };
};

type SelectionOptions = {
  projectId: string;
  productId: string | null;
  placement?: Placement;
  campaignId?: string | null;
  hash?: string;
  exactReport?: ExactBusinessReport | null;
  enabled?: boolean;
  variants?: boolean;
  editable?: boolean;
};

function subscribeHash(listener: () => void) {
  window.addEventListener('hashchange', listener);
  window.addEventListener('popstate', listener);
  return () => {
    window.removeEventListener('hashchange', listener);
    window.removeEventListener('popstate', listener);
  };
}
const windowHash = () => window.location.hash.slice(1);

function requestedPeriod(
  { productId, placement, campaignId, exactReport }: SelectionOptions,
  hash: string,
) {
  if (exactReport) {
    if (
      exactReport.placement !== placement ||
      (productId && exactReport.page.product_id !== productId) ||
      (campaignId && exactReport.campaign_id !== campaignId)
    )
      return null;
    return {
      campaignId: exactReport.campaign_id,
      pageKey: exactReport.page.key,
      reportId: exactReport.report_id,
      start: exactReport.result.period_start,
      end: exactReport.result.period_end,
    };
  }
  const legacy = businessFactTarget(hash.replace(/^#/, ''));
  if (
    !legacy ||
    legacy.tool !== placement ||
    legacy.productId !== (productId ?? '') ||
    (campaignId && legacy.campaignId !== campaignId)
  )
    return null;
  return {
    campaignId: legacy.campaignId,
    pageKey: legacy.pageKey,
    reportId: legacy.reportId,
    start: undefined,
    end: undefined,
  };
}

type Requested = ReturnType<typeof requestedPeriod>;
function matchPeriod(period: Period, requested: NonNullable<Requested>) {
  const c = period.context;
  return (
    c.target.campaign_id === requested.campaignId &&
    c.target.page_key === requested.pageKey &&
    (!requested.reportId || c.target.report_id === requested.reportId) &&
    (!requested.start || c.period_start === requested.start) &&
    (!requested.end || c.period_end === requested.end)
  );
}
function resolveSelection(
  all: Period[],
  options: SelectionOptions,
  requested: Requested,
  selectedKey: string | null,
) {
  const {
    productId,
    placement,
    campaignId,
    exactReport,
    editable = true,
  } = options;
  const locked = !!exactReport;
  const eligible = all.filter(
    (p) =>
      (!placement || p.context.target.placement === placement) &&
      (!campaignId || p.context.target.campaign_id === campaignId) &&
      (editable || p.records.length > 0),
  );
  const matches = requested
    ? eligible.filter((p) => matchPeriod(p, requested))
    : [];
  const periods = locked ? matches : eligible;
  const acquisition = productId
    ? periods.filter((p) => p.context.product_id === productId)
    : periods;
  const defaults = acquisition.length ? acquisition : periods;
  const current =
    selectedKey != null
      ? periods.find((p) => periodKey(p) === selectedKey)
      : requested
        ? matches.length === 1
          ? matches[0]
          : undefined
        : (defaults.find((p) => p.records.length > 0) ?? defaults[0]);
  const targetId = current
    ? businessFactHash(
        current.context.target.placement,
        productId,
        current.context.target.campaign_id,
        current.context.target.page_key,
        current.context.target.report_id,
      )
    : requested && placement
      ? businessFactHash(
          placement,
          productId,
          requested.campaignId,
          requested.pageKey,
          requested.reportId ?? undefined,
        )
      : undefined;
  return {
    current,
    periods,
    targetId,
    locked,
    unavailable: !!(locked || requested || selectedKey) && !current,
  };
}

function useDraftGuard() {
  const { t } = useTranslation();
  const dirty = useRef(new Set<HTMLElement>());
  const manuallyDirty = useRef(false);
  const saving = useRef(0);
  const markSaving = () => {
    saving.current += 1;
  };
  const finishSaving = () => {
    saving.current = Math.max(0, saving.current - 1);
  };
  const markDirty = (form?: HTMLElement) => {
    if (form) dirty.current.add(form);
    else manuallyDirty.current = true;
  };
  const clearDirty = (form?: HTMLElement) => {
    if (form) dirty.current.delete(form);
    else {
      dirty.current.clear();
      manuallyDirty.current = false;
    }
  };
  const confirmDraft = () => {
    if (saving.current) {
      window.alert(t(`${k}.savePending`));
      return false;
    }
    const pending =
      manuallyDirty.current ||
      [...dirty.current].some((form) => form.isConnected);
    if (pending && !window.confirm(t(`${k}.discardPeriodChanges`)))
      return false;
    clearDirty();
    return true;
  };
  return { markSaving, finishSaving, markDirty, clearDirty, confirmDraft };
}
/** The active cohort is shared by the editor and its financial read-only view. */
export function useBusinessSelection(options: SelectionOptions) {
  const {
    projectId,
    productId,
    placement,
    campaignId,
    hash,
    exactReport,
    enabled = true,
    variants = true,
  } = options;
  const locationHash = useSyncExternalStore(
    subscribeHash,
    windowHash,
    () => '',
  );
  const result = useQuery({
    ...businessQuery(projectId, productId, variants),
    enabled,
  });
  const requested = requestedPeriod(options, hash ?? locationHash);
  const scope = JSON.stringify([
    projectId,
    productId,
    placement,
    campaignId,
    requested,
  ]);
  const [picked, setPicked] = useState<{ scope: string; key: string } | null>(
    null,
  );
  const guard = useDraftGuard();
  const selectedKey =
    !exactReport && picked?.scope === scope ? picked.key : null;
  const view = resolveSelection(
    result.data ?? [],
    options,
    requested,
    selectedKey,
  );
  const confirmChange = () => {
    if (!guard.confirmDraft()) return false;
    setPicked(null);
    return true;
  };
  const selectPeriod = (key: string) => {
    if (
      view.locked ||
      key === (view.current ? periodKey(view.current) : '') ||
      !view.periods.some((p) => periodKey(p) === key) ||
      !confirmChange()
    )
      return false;
    setPicked({ scope, key });
    return true;
  };
  return {
    ...view,
    result,
    hasCampaign: !!campaignId,
    selectPeriod,
    confirmChange,
    markDirty: guard.markDirty,
    clearDirty: guard.clearDirty,
    markSaving: guard.markSaving,
    finishSaving: guard.finishSaving,
  };
}
export type BusinessSelection = ReturnType<typeof useBusinessSelection>;
