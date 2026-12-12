import type {
  LearningBand,
  LearningLink,
  LearningValueKind,
} from '@guru/api-client';

/** The chain links in order with their unit and 5A stage (legacy `GLL_LINKS`). */
export const LINKS: {
  link: LearningLink;
  kind: LearningValueKind;
  stage: 'aware' | 'appeal' | 'act' | null;
}[] = [
  { link: 'budget', kind: 'money', stage: null },
  { link: 'impressions', kind: 'count', stage: 'aware' },
  { link: 'ctr', kind: 'rate', stage: 'appeal' },
  { link: 'site_conversion', kind: 'rate', stage: 'act' },
  { link: 'sale_conversion', kind: 'rate', stage: 'act' },
  { link: 'average_check', kind: 'money', stage: 'act' },
];

export const kindOf = (link: LearningLink): LearningValueKind =>
  LINKS.find((l) => l.link === link)?.kind ?? 'count';

const isNum = (v: number | null | undefined): v is number =>
  typeof v === 'number' && Number.isFinite(v);
const number = (v: number, digits: number) =>
  new Intl.NumberFormat('ru-RU', { maximumFractionDigits: digits }).format(v);

/** A value as legacy `gllFmt` shows it: a rate in % (two decimals under 1 %), money in whole ₽, a count with two
 * decimals under 10; `none` when there is no number. */
export function fmt(
  value: number | null | undefined,
  kind: LearningValueKind,
  none: string,
): string {
  if (!isNum(value)) return none;
  if (kind === 'rate')
    return `${number(value * 100, value * 100 < 1 ? 2 : 1)}%`;
  if (kind === 'money') return `${number(value, 0)} ₽`;
  return number(value, value < 10 ? 2 : 0);
}

/** «P10 – P50 – P90», else «P50 (диапазон: недостаточно данных)», else `none` (legacy `gllRangeText`). */
export function rangeText(
  band: LearningBand | null | undefined,
  kind: LearningValueKind,
  none: string,
  noRange: (p50: string) => string,
): string {
  if (!band || !isNum(band.p50)) return none;
  return isNum(band.p10) && isNum(band.p90)
    ? `${fmt(band.p10, kind, none)} – ${fmt(band.p50, kind, none)} – ${fmt(band.p90, kind, none)}`
    : noRange(fmt(band.p50, kind, none));
}

/** `YYYY-MM-DD` (or an ISO time) → `DD.MM.YYYY`; `none` otherwise. */
export function date(value: string | null | undefined, none: string): string {
  const day = value?.slice(0, 10);
  return day && /^\d{4}-\d{2}-\d{2}$/.test(day)
    ? day.split('-').reverse().join('.')
    : none;
}
