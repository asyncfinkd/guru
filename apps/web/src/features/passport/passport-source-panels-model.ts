import type { DirectImportStatus, YandexResource } from '@guru/api-client';

export const k = 'passportSources';

/** Legacy resource label: name · site · account · №id. */
export const resourceLabel = (
  r: Pick<YandexResource, 'id' | 'name' | 'owner' | 'site'>,
) =>
  [r.name, r.site, r.owner, r.id ? `№${r.id}` : ''].filter(Boolean).join(' · ');

/** «Последнее обновление»: the time of the newest API import and «данные по <дата>» (legacy `lastSuccess`,
 * `observedThrough`); null = «Не выполнялось». */
export function updatedText(
  s: DirectImportStatus | undefined,
  t: (key: string, o?: Record<string, unknown>) => string,
  language: string,
) {
  if (!s?.updated_at) return null;
  const at = new Date(s.updated_at).toLocaleString(language, {
    dateStyle: 'short',
    timeStyle: 'short',
  });
  return s.data_through
    ? t(`${k}.directImport.through`, { at, date: s.data_through })
    : at;
}
