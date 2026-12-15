import { createContext } from 'react';
import { type PageSemantics, type SemanticsPreview } from '@guru/api-client';

export type Mode = 'add' | 'replace';

/** «Семантика страницы» of every page and its writes (each answers with the whole block). */
export const PageSemanticsCtx = createContext<{
  projectId: string;
  pages: PageSemantics[];
  /** «Выбрать из «Семантики и спроса»» of a product's page. */
  pick: (page: string, key: string) => Promise<unknown>;
  /** «Не релевантна» of a product page's query (the mark lives in «Семантика и спрос»). */
  notRelevant: (page: string, key: string, value: boolean) => Promise<unknown>;
  save: (
    page: string,
    keywords: string[],
  ) => Promise<{ semantics: PageSemantics[] } | null>;
  analyze: (page: string) => Promise<unknown>;
  preview: (rows: string[][]) => Promise<SemanticsPreview | null>;
  apply: (page: string, mode: Mode, rows: string[][]) => Promise<unknown>;
}>({
  projectId: '',
  pages: [],
  pick: async () => null,
  notRelevant: async () => null,
  save: async () => null,
  analyze: async () => null,
  preview: async () => null,
  apply: async () => null,
});
