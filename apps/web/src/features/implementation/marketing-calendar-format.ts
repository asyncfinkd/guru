import type { CalendarTemplateDate } from '@guru/api-client';
import type { TFunction } from 'i18next';

/** Calendar days are plain `YYYY-MM-DD`; they are formatted in UTC so the browser zone never shifts them. */
const utc = (iso: string) => new Date(`${iso}T00:00:00Z`);

const longDay = new Intl.DateTimeFormat('ru', {
  weekday: 'long',
  day: 'numeric',
  month: 'long',
  year: 'numeric',
  timeZone: 'UTC',
});
const monthName = new Intl.DateTimeFormat('ru', {
  month: 'long',
  timeZone: 'UTC',
});
const dayMonth = new Intl.DateTimeFormat('ru', {
  day: 'numeric',
  month: 'long',
  timeZone: 'UTC',
});

/** «четверг, 1 октября 2026 г.» */
export const formatLongDay = (iso: string) => longDay.format(utc(iso));

/** «октябрь» */
export const formatMonth = (iso: string) => monthName.format(utc(iso));

const pad = (n: number) => String(n).padStart(2, '0');

/** The days of a month laid out Monday first: `null` fills the days before the 1st. */
export function monthCells(first: string): (string | null)[] {
  const start = utc(first);
  const year = start.getUTCFullYear();
  const month = start.getUTCMonth();
  const length = new Date(Date.UTC(year, month + 1, 0)).getUTCDate();
  const offset = (start.getUTCDay() + 6) % 7;
  const cells: (string | null)[] = Array.from({ length: offset }, () => null);
  for (let d = 1; d <= length; d += 1)
    cells.push(`${year}-${pad(month + 1)}-${pad(d)}`);
  return cells;
}

/** «4 ноября», «13–14 сентября», «октябрь», «подвижная дата»: the catalogue date of an undated occasion. */
export function templateDateLabel(
  date: CalendarTemplateDate,
  t: TFunction,
): string {
  const day = (month: number, d: number) => `2026-${pad(month)}-${pad(d)}`;
  switch (date.kind) {
    case 'day':
      return dayMonth.format(utc(day(date.month, date.day)));
    case 'days':
      return `${date.from}–${dayMonth.format(utc(day(date.month, date.to)))}`;
    case 'month':
      return monthName.format(utc(day(date.month, 1)));
    default:
      return t('calendar.occasion.movable');
  }
}

/** «Выполнено 2026-12-06 16:38:00 UTC» (legacy `g7ReportTime` of an ISO stamp). */
export const formatStamp = (iso: string) =>
  `${iso.slice(0, 10)} ${iso.slice(11, 19)} UTC`;
