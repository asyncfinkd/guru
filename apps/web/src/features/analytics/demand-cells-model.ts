import type { DemandMetric } from '@guru/api-client';
import { METRIC_FIELDS } from './product-demand-view';

/**
 * Cells shared by the «Спрос, ценность, позиционирование» table and «Кандидаты из карточки» (one structure, docs
 * «Спрос, ценность, позиционирование · Продукт/Услуга»): the six metrics, ⧉ and «Релевантность».
 */
export const pk = 'analytics.productDemand';

export const METRICS = METRIC_FIELDS as DemandMetric[];

/** Keyword, six metrics, ⧉, «Релевантность», «Источник», the last action. */
export const DEMAND_GRID =
  'grid grid-cols-[minmax(14rem,2.5fr)_repeat(6,minmax(6rem,1fr))_2rem_minmax(8rem,1fr)_minmax(11rem,1.4fr)_1.75rem] items-start gap-2';
