/**
 * The company archive as the live site shows it (docs/domain/01-gates-0-2.md «Ранее сохранённые разделы»):
 * the count in the summary, two section rows with their card totals, and the ten retired section headers.
 * Static content: nothing in it is stored or editable, so every status is «Не начато».
 */
export const RETIRED_COMPANY = {
  count: 16,
  sections: [
    { key: 'technical', total: 4 },
    { key: 'search', total: 6 },
  ],
  cards: [
    'platform',
    'trust',
    'measurement',
    'visibility',
    'local',
    'paid',
    'leads',
    'handoff',
    'feedback',
    'legal',
  ],
} as const;
