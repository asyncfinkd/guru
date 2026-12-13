import type {
  EvalImportInput,
  EvalImportMeta,
  EvalImportMode,
  EvalImportPreview,
  EvalImportSheetInput,
  EvaluationTool,
} from '@guru/api-client';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { type ReactNode, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert } from '../../components/ui';
import { catalogQuery, errorMessage } from '../../lib/api';
import {
  commitImport,
  evaluationKey,
  evaluationToolsQuery,
  failureMessages,
  issueMessage,
  previewImport,
  readImportFile,
} from './import-api';

const k = 'evaluation.imports';
const btn =
  'self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';
const primary =
  'rounded-lg bg-ink px-3 py-1.5 text-xs text-surface disabled:opacity-50';
const field = 'flex flex-col gap-1 text-xs font-medium';
const input =
  'rounded-md border border-line bg-surface px-2 py-1.5 text-sm font-normal';
const note = 'text-xs text-ink-muted';

/** An import's result line: an error alert, else a polite status. */
export function Notice({
  tone,
  lines,
}: {
  tone: 'ok' | 'error';
  lines: string[];
}) {
  const body = lines.map((l) => (
    <span key={l} className='block'>
      {l}
    </span>
  ));
  return tone === 'error' ? (
    <Alert>{body}</Alert>
  ) : (
    <p
      role='status'
      className='rounded-lg border border-line px-3 py-2 text-sm'
      data-evaluation-notice
    >
      {body}
    </p>
  );
}

/** The tool card an import starts from; `null` = «Дополнительный импорт и история». */
export type ImportEntry = {
  tool: EvaluationTool;
  productId: string | null;
} | null;

type Pending = {
  fileName: string;
  sheets: EvalImportSheetInput[];
  preview: EvalImportPreview;
};
type Message = { tone: 'ok' | 'error'; lines: string[] };

/**
 * The import flow of a tool card or of «Дополнительный импорт и история» (docs/domain/02-gates-3-5.md «Import
 * pipeline»): the file is read and recognised, «Проверка источника и принадлежности» shows what was detected and lets
 * the user correct and confirm it, then the confirmed import is written. A refused file is kept in the history as
 * «Ошибка импорта».
 */
export function ImportFlow({
  projectId,
  entry,
  trigger,
}: {
  projectId: string;
  entry: ImportEntry;
  /** Renders the control that picks a file. */
  trigger: (
    pick: () => void,
    busy: boolean,
    fileName: string | null,
  ) => ReactNode;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const fileRef = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [meta, setMeta] = useState<EvalImportMeta | null>(null);
  const [mode, setMode] = useState<EvalImportMode>('skip');
  const [message, setMessage] = useState<Message | null>(null);
  const [fileName, setFileName] = useState<string | null>(null);
  const body = (
    p: Pending,
    extra: Partial<EvalImportInput> = {},
  ): EvalImportInput => ({
    file_name: p.fileName,
    sheets: p.sheets,
    entry: entry ? { tool: entry.tool, product_id: entry.productId } : null,
    meta,
    mode,
    ...extra,
  });
  const refresh = () =>
    qc.invalidateQueries({ queryKey: evaluationKey(projectId) });

  const commit = async (p: Pending, extra: Partial<EvalImportInput> = {}) => {
    setBusy(t(`${k}.saving`));
    try {
      const r = await commitImport(projectId, body(p, extra));
      if (r.failure) {
        setMessage({
          tone: 'error',
          lines: failureMessages(t, r.failure).map((m) =>
            t(`${k}.failed`, { file: p.fileName, message: m }),
          ),
        });
      } else if (r.structure) {
        setMessage({
          tone: 'ok',
          lines: [
            r.structure.unchanged
              ? t(`${k}.done.structureUnchanged`)
              : t(`${k}.done.structure`, { count: r.structure.changes }),
          ],
        });
      } else if (r.outcome) {
        setMessage({
          tone: 'ok',
          lines: [t(`${k}.done.${r.outcome.kind}`, { count: r.campaigns })],
        });
      }
      setPending(null);
      setMeta(null);
      await refresh();
    } catch (e) {
      setMessage({
        tone: 'error',
        lines: [errorMessage(e, t('errors.generic'))],
      });
    } finally {
      setBusy(null);
    }
  };

  const onFile = async (file: File) => {
    setMessage(null);
    setPending(null);
    setFileName(file.name);
    setBusy(t(`${k}.reading`));
    try {
      let sheets: EvalImportSheetInput[];
      try {
        sheets = await readImportFile(file);
      } catch {
        setMessage({ tone: 'error', lines: [t(`${k}.unreadable`)] });
        return;
      }
      const draft: EvalImportInput = {
        file_name: file.name,
        sheets,
        entry: entry ? { tool: entry.tool, product_id: entry.productId } : null,
      };
      const preview = await previewImport(projectId, draft);
      const p = { fileName: file.name, sheets, preview };
      if (preview.failure) {
        // Recorded in the history as «Ошибка импорта».
        setBusy(null);
        await commit(p, { meta: null });
        return;
      }
      setMeta(preview.report?.meta ?? null);
      setMode('skip');
      setPending(p);
    } catch (e) {
      setMessage({
        tone: 'error',
        lines: [errorMessage(e, t('errors.generic'))],
      });
    } finally {
      setBusy(null);
    }
  };

  const recheck = async () => {
    if (!pending) return;
    setBusy(t(`${k}.reading`));
    try {
      const preview = await previewImport(projectId, body(pending));
      setPending({ ...pending, preview });
    } catch (e) {
      setMessage({
        tone: 'error',
        lines: [errorMessage(e, t('errors.generic'))],
      });
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className='flex flex-col gap-2'>
      <input
        ref={fileRef}
        type='file'
        hidden
        accept='.xlsx,.xls,.csv,.tsv,.txt'
        data-evaluation-file
        onChange={(e) => {
          const file = e.target.files?.[0];
          e.target.value = '';
          if (file) void onFile(file);
        }}
      />
      {trigger(() => fileRef.current?.click(), busy !== null, fileName)}
      {busy && (
        <p role='status' className={note}>
          {busy}
        </p>
      )}
      {message && <Notice tone={message.tone} lines={message.lines} />}
      {pending?.preview.structure && (
        <section
          className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'
          data-evaluation-preview
        >
          <h5 className='text-sm font-semibold'>{t(`${k}.title`)}</h5>
          <p className='text-xs'>
            {t(`${k}.structure`, {
              name: pending.preview.structure.campaign.name,
              id: pending.preview.structure.campaign.id,
              ...pending.preview.structure.counts,
            })}
          </p>
          <p className={note}>
            {pending.preview.structure.unchanged
              ? t(`${k}.structureUnchanged`)
              : t(`${k}.structureUpdate`)}
          </p>
          <span className='flex gap-2'>
            <button
              type='button'
              className={primary}
              disabled={busy !== null}
              onClick={() => void commit(pending)}
            >
              {t(`${k}.import`)}
            </button>
            <button
              type='button'
              className={btn}
              onClick={() => setPending(null)}
            >
              {t(`${k}.cancel`)}
            </button>
          </span>
        </section>
      )}
      {pending?.preview.report && meta && (
        <ReportForm
          projectId={projectId}
          pending={pending}
          meta={meta}
          setMeta={setMeta}
          mode={mode}
          setMode={setMode}
          busy={busy !== null}
          onRecheck={() => void recheck()}
          onImport={() => void commit(pending)}
          onCancel={() => {
            setPending(null);
            setMeta(null);
          }}
        />
      )}
    </div>
  );
}

const CURRENCIES = ['RUB', 'USD', 'EUR', 'KZT', 'BYN'];

/** «Проверка источника и принадлежности»: the detected metadata, editable, with the issues and the first rows. */
function ReportForm({
  projectId,
  pending,
  meta,
  setMeta,
  mode,
  setMode,
  busy,
  onRecheck,
  onImport,
  onCancel,
}: {
  projectId: string;
  pending: Pending;
  meta: EvalImportMeta;
  setMeta: (m: EvalImportMeta) => void;
  mode: EvalImportMode;
  setMode: (m: EvalImportMode) => void;
  busy: boolean;
  onRecheck: () => void;
  onImport: () => void;
  onCancel: () => void;
}) {
  const { t } = useTranslation();
  const report = pending.preview.report;
  const tools = useQuery(evaluationToolsQuery(projectId, null));
  const catalog = useQuery(catalogQuery(projectId));
  if (!report) return null;
  const toolIds = tools.data
    ? [
        ...tools.data.company.groups.flatMap((g) =>
          g.categories.flatMap((c) =>
            [...c.direct, ...c.tools].map((v) => v.tool),
          ),
        ),
        ...tools.data.company.separate.map((v) => v.tool),
      ]
    : [];
  const set = <K extends keyof EvalImportMeta>(
    key: K,
    value: EvalImportMeta[K],
  ) => setMeta({ ...meta, [key]: value });
  const text = (
    key:
      | 'campaign_type'
      | 'account_id'
      | 'time_zone'
      | 'object_id'
      | 'conversion_definition'
      | 'coverage',
  ) => (
    <input
      className={input}
      value={meta[key]}
      onChange={(e) => set(key, e.target.value)}
    />
  );
  const issues = report.issues;
  return (
    <section
      className='flex flex-col gap-3 rounded-lg border border-line px-4 py-3'
      data-evaluation-preview
    >
      <h5 className='text-sm font-semibold'>{t(`${k}.title`)}</h5>
      <p className='text-xs'>
        {t(`${k}.recognized`, {
          type: t(`${k}.reportTypes.${report.report_type}`),
          rows: report.rows,
          campaigns: report.entity_ids.length,
        })}
      </p>
      {report.entry_notes.context_attribution && (
        <p className={note}>{t(`${k}.contextAttribution`)}</p>
      )}
      <ImportReportFields
        report={report}
        mode={mode}
        setMode={setMode}
        meta={meta}
        set={set}
        toolIds={toolIds}
        text={text}
        catalog={catalog}
      />
      <label className='flex items-start gap-2 text-xs'>
        <input
          type='checkbox'
          checked={meta.confirmed}
          onChange={(e) => set('confirmed', e.target.checked)}
        />
        {t(`${k}.fields.confirm`)}
      </label>
      {issues.length > 0 && (
        <ul
          className='flex list-disc flex-col gap-1 pl-5 text-xs text-status-problem'
          data-evaluation-issues
        >
          {issues.map((i, n) => (
            <li key={n}>{issueMessage(t, i)}</li>
          ))}
        </ul>
      )}
      <p className={note}>
        {t(`${k}.duplicates`, { count: report.duplicates })}
      </p>
      <RememberedDetails
        preference='import-dialog:ReportForm'
        className='rounded-md border border-line'
      >
        <summary className='cursor-pointer px-3 py-2 text-xs font-medium'>
          {t(`${k}.firstRows`)}
        </summary>
        <div className='overflow-x-auto border-t border-line'>
          <table className='w-full text-left text-xs'>
            <thead>
              <tr className='border-b border-line text-ink-muted'>
                {report.source_columns.map((c, n) => (
                  <th key={n} scope='col' className='px-2 py-1 font-medium'>
                    {c}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {report.first_rows.map((r, n) => (
                <tr key={n} className='border-b border-line last:border-0'>
                  {r.map((c, m) => (
                    <td key={m} className='px-2 py-1'>
                      {c}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </RememberedDetails>
      <span className='flex flex-wrap gap-2'>
        <button
          type='button'
          className={primary}
          disabled={busy || issues.length > 0}
          onClick={onImport}
        >
          {t(`${k}.import`)}
        </button>
        <button
          type='button'
          className={btn}
          disabled={busy}
          onClick={onRecheck}
        >
          {t(`${k}.continue`)}
        </button>
        <button type='button' className={btn} onClick={onCancel}>
          {t(`${k}.cancel`)}
        </button>
      </span>
    </section>
  );
}

function ImportReportFields({
  report,
  mode,
  setMode,
  meta,
  set,
  toolIds,
  text,
  catalog,
}: {
  report: import('@guru/api-client').EvalImportReportPreview;
  mode: EvalImportMode;
  setMode: (m: EvalImportMode) => void;
  meta: EvalImportMeta;
  set: <K extends keyof EvalImportMeta>(
    key: K,
    value: EvalImportMeta[K],
  ) => void;
  toolIds: NonNullable<EvalImportMeta['tool']>[];
  text: (
    key:
      | 'campaign_type'
      | 'account_id'
      | 'time_zone'
      | 'object_id'
      | 'conversion_definition'
      | 'coverage',
  ) => import('react').JSX.Element;
  catalog: { data: import('@guru/api-client').Catalog | undefined };
}) {
  const { t } = useTranslation();
  return (
    <div className='grid gap-2 sm:grid-cols-2'>
      {report.duplicates > 0 && (
        <label className={field}>
          {t(`${k}.fields.mode`)}
          <select
            className={input}
            value={mode}
            onChange={(e) => setMode(e.target.value as EvalImportMode)}
          >
            {(['skip', 'update'] as const).map((m) => (
              <option key={m} value={m}>
                {t(`${k}.modes.${m}`)}
              </option>
            ))}
          </select>
        </label>
      )}
      <label className={field}>
        {t(`${k}.fields.tool`)}
        <select
          className={input}
          value={meta.tool ?? ''}
          onChange={(e) =>
            set('tool', (e.target.value || null) as EvalImportMeta['tool'])
          }
        >
          <option value=''>{t(`${k}.fields.toolNone`)}</option>
          {toolIds.map((tool) => (
            <option key={tool} value={tool}>
              {t(`evaluation.tools.${tool}.label`)}
            </option>
          ))}
        </select>
      </label>
      <label className={field}>
        {t(`${k}.fields.campaignType`)}
        {text('campaign_type')}
      </label>
      <label className={field}>
        {t(`${k}.fields.account`)}
        {text('account_id')}
      </label>
      <label className={field}>
        {t(`${k}.fields.currency`)}
        <input
          className={input}
          list='g4-currencies'
          value={meta.currency}
          onChange={(e) => set('currency', e.target.value.toUpperCase())}
        />
        <datalist id='g4-currencies'>
          {CURRENCIES.map((c) => (
            <option key={c} value={c} />
          ))}
        </datalist>
      </label>
      <label className={field}>
        {t(`${k}.fields.timeZone`)}
        {text('time_zone')}
      </label>
      <label className={field}>
        {t(`${k}.fields.start`)}
        <input
          type='date'
          className={input}
          value={meta.period_start ?? ''}
          onChange={(e) => set('period_start', e.target.value || null)}
        />
      </label>
      <label className={field}>
        {t(`${k}.fields.end`)}
        <input
          type='date'
          className={input}
          value={meta.period_end ?? ''}
          onChange={(e) => set('period_end', e.target.value || null)}
        />
      </label>
      <label className={field}>
        {t(`${k}.fields.scope`)}
        <select
          className={input}
          value={meta.scope}
          onChange={(e) =>
            set('scope', e.target.value as EvalImportMeta['scope'])
          }
        >
          {(['company', 'product'] as const).map((s) => (
            <option key={s} value={s}>
              {t(`${k}.scopes.${s}`)}
            </option>
          ))}
        </select>
      </label>
      {meta.scope === 'product' && (
        <label className={field}>
          {t(`${k}.fields.product`)}
          <select
            className={input}
            value={meta.product_id}
            onChange={(e) => set('product_id', e.target.value)}
          >
            <option value=''>{t(`${k}.fields.productNone`)}</option>
            {catalog.data?.products.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
        </label>
      )}
      <label className={field}>
        {t(`${k}.fields.objectId`)}
        {text('object_id')}
      </label>
      <label className={field}>
        {t(`${k}.fields.conversion`)}
        {text('conversion_definition')}
      </label>
      <label className={field}>
        {t(`${k}.fields.conversionKind`)}
        <select
          className={input}
          value={meta.conversion_kind ?? ''}
          onChange={(e) =>
            set(
              'conversion_kind',
              (e.target.value || null) as EvalImportMeta['conversion_kind'],
            )
          }
        >
          <option value=''>{t(`${k}.conversionKinds.none`)}</option>
          {(['lead', 'other'] as const).map((c) => (
            <option key={c} value={c}>
              {t(`${k}.conversionKinds.${c}`)}
            </option>
          ))}
        </select>
      </label>
      <label className={field}>
        {t(`${k}.fields.sales`)}
        <select
          className={input}
          value={meta.sales_definition}
          onChange={(e) =>
            set(
              'sales_definition',
              e.target.value as EvalImportMeta['sales_definition'],
            )
          }
        >
          {(['orders', 'paid_sales'] as const).map((s) => (
            <option key={s} value={s}>
              {t(`${k}.sales.${s}`)}
            </option>
          ))}
        </select>
      </label>
      {report.direct && (
        <label className={field}>
          {t(`${k}.fields.coverage`)}
          {text('coverage')}
        </label>
      )}
    </div>
  );
}
