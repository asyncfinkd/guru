const amountFormatter = new Intl.NumberFormat('ru-RU', {
  maximumFractionDigits: 2,
});

import type { AdjustedChange, AdjustedUnit } from '@guru/api-client';

const number = (v: number) => amountFormatter.format(v);

/** A value of «После корректировок» as legacy `gsfV14Format` shows it: up to two decimals, «%» or « ₽»; `none`
 * when there is no number. */
export function formatValue(
  value: number | null | undefined,
  unit: AdjustedUnit,
  none: string,
): string {
  if (typeof value !== 'number' || !Number.isFinite(value)) return none;
  return (
    number(value) + (unit === 'percent' ? '%' : unit === 'rub' ? ' ₽' : '')
  );
}

/** «Изменение» (legacy `gsfV14Delta`): «—», «Без изменений» or the signed difference, percentages in «п. п.». */
export function formatChange(
  change: AdjustedChange,
  unit: AdjustedUnit,
  texts: { unknown: string; same: string; points: string },
): string {
  if (change.kind === 'unknown') return texts.unknown;
  if (change.kind === 'same') return texts.same;
  const sign = change.value > 0 ? '+' : '';
  if (unit === 'percent')
    return `${sign}${number(change.value)} ${texts.points}`;
  return sign + formatValue(change.value, unit, texts.unknown);
}
