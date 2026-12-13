import type { JournalSection } from '@guru/api-client';
import { useCallback, useSyncExternalStore } from 'react';
import { useProjectDisclosureIdentity } from '../../components/disclosure';

/**
 * Which journal sections are open, per project; closed by default and remembered (as on live, where the open
 * sections are kept with the project). The sidebar «+ Новая задача» opens «Новые» from any page.
 */
const storageKey = (projectId: string) => `guru.journal.open.${projectId}`;
const listeners = new Set<() => void>();

function read(projectId: string): string {
  try {
    return localStorage.getItem(storageKey(projectId)) ?? '';
  } catch {
    return '';
  }
}

export function setSectionOpen(
  projectId: string,
  section: JournalSection,
  open: boolean,
) {
  const current = new Set(read(projectId).split(',').filter(Boolean));
  if (open) current.add(section);
  else current.delete(section);
  try {
    localStorage.setItem(storageKey(projectId), [...current].sort().join(','));
  } catch {
    // Storage unavailable: the state lives until reload.
  }
  listeners.forEach((l) => l());
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** The open sections of a project and a setter. */
export function useOpenSections(projectId: string) {
  const identity = useProjectDisclosureIdentity() ?? projectId;
  const raw = useSyncExternalStore(subscribe, () => read(identity));
  const open = new Set(raw.split(',').filter(Boolean));
  const set = useCallback(
    (section: JournalSection, value: boolean) =>
      setSectionOpen(identity, section, value),
    [identity],
  );
  return [open, set] as const;
}
