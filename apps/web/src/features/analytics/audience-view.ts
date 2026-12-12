/**
 * Row projections for «Целевая аудитория · Компания» (docs/domain/01-gates-0-2.md «Целевая аудитория · Компания»
 * → «Zones and rows», «Approving the offer and CTAs»). Pure, no IO.
 */
import type { OfferVersion, OfferWording } from '@guru/api-client';

/** Items of a text: split by line breaks and «;»; «Хотят» items are de-duplicated. */
export function items(value: string, field: string): string[] {
  const seen = new Set<string>();
  return value
    .split(/\r?\n|;\s*/u)
    .map((part) => part.trim())
    .filter((part) => {
      if (!part) return false;
      if (field !== 'jtbd') return true;
      const key = part.replace(/\s+/gu, ' ').toLocaleLowerCase('ru');
      if (seen.has(key)) return false;
      seen.add(key);
      return true;
    });
}

/** What the collapsed row shows and what is left for «· ещё N». */
export function preview(
  list: string[],
  field: string,
): { text: string; rest: string[] } {
  const shown = field === 'criteria' ? 3 : 1;
  return {
    text: field === 'criteria' ? list.slice(0, 3).join(' · ') : (list[0] ?? ''),
    rest: list.slice(shown),
  };
}

export type HistoryEntry = OfferVersion & { current: boolean; before?: string };

/** Versions of one wording, newest first, each with the value it replaced. */
export function history(
  versions: OfferVersion[],
  field: OfferWording,
): HistoryEntry[] {
  const own = versions.filter((v) => v.field === field);
  return own
    .map((v, i) => ({
      ...v,
      current: i === own.length - 1,
      before: i > 0 ? own[i - 1]!.value : undefined,
    }))
    .reverse();
}
