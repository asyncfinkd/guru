import {
  type EvalImportFailure,
  type EvalImportInput,
  type EvalImportIssue,
  type EvalImportParseIssue,
  type EvalImportPreview,
  type EvalImportResult,
  type EvalImportSheetInput,
  type EvaluationDataView,
  unwrap,
} from '@guru/api-client';
import {
  type QueryClient,
  type QueryFilters,
  queryOptions,
} from '@tanstack/react-query';
import type { TFunction } from 'i18next';

import { api, spreadsheetSheets } from '../../lib/api';
import { csvRows } from '../starting-point/keyword-csv';

const k = 'evaluation.imports';

/** Everything Gate 4 keeps under one key: tools, data. */
export const evaluationKey = (projectId: string) =>
  ['project', projectId, 'evaluation'] as const;

/** The catalogues with their block statuses; the product card's facts are those of `productId`. */
export const evaluationToolsQuery = (
  projectId: string,
  productId: string | null,
) =>
  queryOptions({
    queryKey: [...evaluationKey(projectId), 'tools', productId ?? ''],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/evaluation/tools', {
          params: {
            path: { id: projectId },
            query: { product_id: productId ?? undefined },
          },
        }),
      ),
  });

export const evaluationDataQuery = (
  projectId: string,
  productId: string | null,
) =>
  queryOptions({
    queryKey: [...evaluationKey(projectId), 'data', productId ?? ''],
    queryFn: (): Promise<EvaluationDataView> =>
      unwrap(
        api.GET('/api/projects/{id}/evaluation/data', {
          params: {
            path: { id: projectId },
            query: { product_id: productId ?? undefined },
          },
        }),
      ),
  });

export const previewImport = (
  projectId: string,
  body: EvalImportInput,
): Promise<EvalImportPreview> =>
  unwrap(
    api.POST('/api/projects/{id}/evaluation/imports/preview', {
      params: { path: { id: projectId } },
      body,
    }),
  );

export async function commitImport(
  client: QueryClient,
  projectId: string,
  body: EvalImportInput,
): Promise<EvalImportResult> {
  const result = await unwrap(
    api.POST('/api/projects/{id}/evaluation/imports', {
      params: { path: { id: projectId } },
      body,
    }),
  );

  // A refused file changes the Evaluation history without changing progress.
  const filters: QueryFilters =
    result.import_id && !result.failure
      ? {
          queryKey: ['project', projectId],
          predicate: ({ queryKey: [, , feature] }) =>
            feature === 'evaluation' ||
            feature === 'sidebar' ||
            feature === 'navigator' ||
            feature === 'forecast',
        }
      : { queryKey: evaluationKey(projectId) };
  await client.cancelQueries(filters);
  await client.invalidateQueries(filters);
  return result;
}

export const deleteImport = async (
  projectId: string,
  importId: string,
): Promise<void> => {
  const { error } = await api.DELETE(
    '/api/projects/{id}/evaluation/imports/{import_id}',
    {
      params: { path: { id: projectId, import_id: importId } },
    },
  );
  if (error) throw error;
};

/** The sheets of an uploaded file: XLSX / XLS through the server, CSV / TSV / TXT in the browser. */
export async function readImportFile(
  file: File,
): Promise<EvalImportSheetInput[]> {
  if (/\.(xlsx|xls)$/i.test(file.name)) {
    return (await spreadsheetSheets(file)).map((s) => ({
      name: s.name,
      rows: s.rows,
    }));
  }
  const text = await file.text();
  const rows = /\.tsv$/i.test(file.name) ? csvRows(text, '\t') : csvRows(text);
  return [
    {
      name: file.name,
      rows: rows.filter((r) => r.some((c) => c.trim() !== '')),
    },
  ];
}

function fileIssue(t: TFunction, issue: EvalImportParseIssue): string {
  switch (issue.kind) {
    case 'row':
      return t(`${k}.file.row`, {
        row: issue.row,
        problem: t(`${k}.file.problems.${issue.problem.kind}`, {
          value: issue.problem.kind === 'not_number' ? issue.problem.value : '',
        }),
      });
    case 'multiple_values':
      return t(`${k}.file.multiple_values`, { field: issue.field });
    default:
      return t(`${k}.file.${issue.kind}`);
  }
}

/** The preview's issue line (legacy `g5EvalIssues` texts). */
export function issueMessage(t: TFunction, issue: EvalImportIssue): string {
  switch (issue.kind) {
    case 'file':
      return fileIssue(t, issue.issue);
    case 'row_without_id':
    case 'row_outside_period':
    case 'row_product_mismatch':
      return t(`${k}.issues.${issue.kind}`, { row: issue.row });
    default:
      return t(`${k}.issues.${issue.kind}`);
  }
}

/** Why a file was refused, as the alert shows it. */
export function failureMessages(
  t: TFunction,
  failure: EvalImportFailure,
): string[] {
  if (failure.too_many_rows) return [t(`${k}.tooManyRows`)];
  if (failure.structure_wrong_tool) return [t(`${k}.structureWrongTool`)];
  if (failure.placement_not_confirmed) return [t(`${k}.placementNotConfirmed`)];
  if (failure.parse) {
    const p = failure.parse;
    return [
      t(`${k}.parse.${p.kind}`, {
        value: p.kind === 'structure_technical_id' ? p.value : '',
      }),
    ];
  }
  if (failure.search) {
    const s = failure.search;
    if (s.kind === 'file') return s.issues.map((i) => fileIssue(t, i));
    if (s.kind === 'wrong_panel') {
      return [
        t(`${k}.search.wrong_panel`, {
          panel: t(`evaluation.search.panels.${s.panel}.title`),
        }),
      ];
    }
    return [t(`${k}.search.${s.kind}`)];
  }
  if (failure.commit) {
    const c = failure.commit;
    if (c.kind === 'issues') return c.issues.map((i) => issueMessage(t, i));
    return [t(`${k}.commit.${c.kind}`)];
  }
  return [t('errors.generic')];
}

/** A decimal from the API («1234.5») for display; unknown → «—». */
export function fmt(value: string | null | undefined, digits = 2): string {
  if (value === null || value === undefined || value === '') return '—';
  const n = Number(value);
  return Number.isFinite(n)
    ? n.toLocaleString('ru-RU', { maximumFractionDigits: digits })
    : value;
}

export const fmtDateTime = (iso: string): string =>
  new Date(iso).toLocaleString('ru-RU');

/** «2026-11-01» → «01.11.2026». */
export const fmtDate = (iso: string | null | undefined): string =>
  iso ? iso.split('-').reverse().join('.') : '—';
