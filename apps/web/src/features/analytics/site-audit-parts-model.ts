import { createContext } from 'react';
import { type CtaChoice, type TildaBlock } from '@guru/api-client';

/** A page section: title, Tilda label, status (or a custom label). */
/** Saved Tilda codes of the block and how to save a block's rows (docs «Tilda codes»). */
export const TildaBlocks = createContext<{
  blocks: TildaBlock[];
  save: (
    block: string,
    rows: string[],
  ) => Promise<{ tilda: TildaBlock[] } | null>;
}>({
  blocks: [],
  save: async () => null,
});

/** An inline text of the page model; saves on blur when changed. */
/** CTAs of «Стратегическая основа · Компания» offered by every CTA and button field of the block. */
export const CtaChoices = createContext<CtaChoice[]>([]);

/** On a product page («Карточка товара»): that product's offer CTAs instead of the company's. */
export const ProductCtaChoices = createContext<CtaChoice[] | null>(null);

/** A page field that takes a CTA (legacy `guruStrategicCtaIsPageKeyV1`): its key names a CTA or a button. */
export function isCtaKey(key: string): boolean {
  return (
    /(?:cta|button)/i.test(key) &&
    !/(?:target|url|link|mode|status|present|implemented|flag|note|check|enabled|needed)/i.test(
      key,
    )
  );
}

export const ImageUpload = createContext<
  ((file: File) => Promise<string>) | null
>(null);
