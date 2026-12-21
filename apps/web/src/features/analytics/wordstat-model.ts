import type { Schemas } from '@guru/api-client';

type Frequency = Schemas['FrequencyClassification'];

export type FrequencyFilter = Schemas['FrequencyBand'] | 'unknown' | 'all';
export type IntentFilter = Schemas['Intent'] | 'unknown' | 'all';

export function matchesFrequency(
  frequency: Frequency | null | undefined,
  band: FrequencyFilter,
): boolean {
  return (
    band === 'all' ||
    (band === 'unknown' ? !frequency : frequency?.band === band)
  );
}
