import {
  type Journal,
  type JournalField,
  type JournalSection,
  type JournalStatus,
  type JournalCreated,
  unwrap,
} from '@guru/api-client';
import {
  queryOptions,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';

import { api } from '../../lib/api';

export const journalKey = (projectId: string) =>
  ['project', projectId, 'journal'] as const;

/** The report sections («История развития», «Журнал и выводы») read the journal. */
const reportSectionsKey = (projectId: string) =>
  ['project', projectId, 'report', 'sections'] as const;

/** «Все задачи проекта» (docs/domain/03 «Task journal»). */
export const journalQuery = (projectId: string) =>
  queryOptions({
    queryKey: journalKey(projectId),
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/journal', {
          params: { path: { id: projectId } },
        }),
      ),
  });

const task = (projectId: string, taskId: string) => ({
  path: { id: projectId, task_id: taskId },
});

export type JournalChange =
  | { kind: 'field'; taskId: string; field: JournalField; value: string }
  | { kind: 'status'; taskId: string; status: JournalStatus }
  | { kind: 'position'; taskId: string; target: string; after: boolean }
  | { kind: 'delete'; taskId: string };

function send(projectId: string, c: JournalChange): Promise<Journal> {
  switch (c.kind) {
    case 'field':
      return unwrap(
        api.PUT('/api/projects/{id}/journal/tasks/{task_id}/field', {
          params: task(projectId, c.taskId),
          body: { field: c.field, value: c.value },
        }),
      );
    case 'status':
      return unwrap(
        api.PUT('/api/projects/{id}/journal/tasks/{task_id}/status', {
          params: task(projectId, c.taskId),
          body: { status: c.status },
        }),
      );
    case 'position':
      return unwrap(
        api.PUT('/api/projects/{id}/journal/tasks/{task_id}/position', {
          params: task(projectId, c.taskId),
          body: { target: c.target, after: c.after },
        }),
      );
    case 'delete':
      return unwrap(
        api.DELETE('/api/projects/{id}/journal/tasks/{task_id}', {
          params: task(projectId, c.taskId),
        }),
      );
  }
}

/** A row change; the journal the server returns replaces the cached one. */
export function useJournalChange(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (c: JournalChange) => send(projectId, c),
    onSuccess: (journal) => {
      queryClient.setQueryData(journalKey(projectId), journal);
      void queryClient.invalidateQueries({
        queryKey: reportSectionsKey(projectId),
      });
    },
  });
}

/** «+ Добавить задачу», «+ Добавить регулярную задачу», «+ Новая задача». */
export function useAddTask(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (body: {
      section: JournalSection;
      task: string;
    }): Promise<JournalCreated> =>
      unwrap(
        api.POST('/api/projects/{id}/journal/tasks', {
          params: { path: { id: projectId } },
          body,
        }),
      ),
    onSuccess: (created) => {
      queryClient.setQueryData(journalKey(projectId), created.journal);
      void queryClient.invalidateQueries({
        queryKey: reportSectionsKey(projectId),
      });
    },
  });
}

/** «CSV»: the server's file, saved under its name. */
export async function downloadJournalCsv(projectId: string) {
  const blob: Blob = await unwrap(
    api.GET('/api/projects/{id}/journal/export.csv', {
      params: { path: { id: projectId } },
      parseAs: 'blob',
    }),
  );
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'guru-tasks.csv';
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}
