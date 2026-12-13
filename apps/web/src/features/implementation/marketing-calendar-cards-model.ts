import { ApiError, type CalendarEventType } from '@guru/api-client';
import { kc } from './marketing-calendar-query';

export function calendarErrorMessage(
  err: unknown,
  t: (key: string) => string,
): string {
  if (err instanceof ApiError) {
    if (err.status === 409) return t(`${kc}.messages.conflict`);
    const field = (err.body?.error.details as { field?: string } | undefined)
      ?.field;
    if (
      field &&
      ['event', 'source', 'date_locked', 'owner_locked'].includes(field)
    )
      return t(`${kc}.messages.${field}`);
  }
  return t(`${kc}.messages.unconfirmed`);
}

export type Draft = {
  title: string;
  date: string;
  preparation: string;
  type: CalendarEventType;
  tool: string;
  format: string;
  product_ids: string[];
  yearly: boolean;
  details: string;
  source: string;
  checked: string;
  geography: string;
};

export const newDraft = (
  date: string,
  product?: string,
  type: CalendarEventType = 'internal',
): Draft => ({
  title: '',
  date,
  preparation: '',
  type,
  tool: '',
  format: '',
  product_ids: product ? [product] : [],
  yearly: false,
  details: '',
  source: '',
  checked: '',
  geography: '',
});
