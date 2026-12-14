import type {
  EvalIterationInput,
  EvalIterationLevel,
  EvalIterationMetric,
  EvalIterationStatus,
  EvalIterationView,
  EvaluationDataView,
} from '@guru/api-client';
import { useQueryClient } from '@tanstack/react-query';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { errorMessage } from '../../lib/api';
import { evaluationKey, fmtDate, fmtDateTime } from './import-api';
import { addIteration, deleteIteration, updateIteration } from './plan-api';

const k = 'evaluation.blocks.journal';
const f = `${k}.form`;
const note = 'text-xs text-ink-muted';
const cell = 'px-2 py-1.5 align-top';
const input = 'rounded-md border border-line bg-surface px-2 py-1.5 text-sm';
const btn =
  'self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';
const LEVELS: EvalIterationLevel[] = [
  'campaign',
  'group',
  'ad',
  'keyword',
  'placement',
  'bid',
  'budget',
  'strategy',
  'landing',
  'offer',
];
const STATUSES: EvalIterationStatus[] = [
  'planned',
  'applied',
  'checking',
  'worked',
  'not_worked',
  'rollback',
  'fixed',
];
const METRICS: EvalIterationMetric[] = [
  'cpa',
  'cpl',
  'ctr',
  'cr',
  'leads',
  'spend',
  'roas',
];

/** Today in the browser, «YYYY-MM-DD». */
const today = () => {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
};

type Draft = Omit<EvalIterationInput, 'product_id'>;

const blank = (): Draft => ({
  campaign_id: null,
  change_date: today(),
  level: 'campaign',
  before: '',
  after: '',
  reason: '',
  hypothesis: '',
  target_metric: null,
  check_date: null,
  status: 'planned',
  outcome: '',
});

const draftOf = (
  i: EvalIterationView,
  j: { before: string; after: string },
): Draft => ({
  campaign_id: i.campaign_id ?? null,
  change_date: i.change_date,
  level: i.level,
  before: j.before,
  after: j.after,
  reason: i.reason,
  hypothesis: i.hypothesis,
  target_metric: i.target_metric ?? null,
  check_date: i.check_date ?? null,
  status: i.status,
  outcome: i.outcome,
});

/**
 * «6. Журнал изменений» (docs/domain/02-gates-3-5.md «Change journal»): the structure events of imports and the
 * recorded changes — Дата события · Кампания · Тип · Уровень · Было · Стало · Событие · Источник · Метрика · Проверка ·
 * Статус · Итог — with «Добавить изменение» and editing of the recorded ones.
 */
export function JournalBody({
  view,
  projectId,
  productId,
}: {
  view: EvaluationDataView | undefined;
  projectId: string;
  productId: string | null;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const [editing, setEditing] = useState<string | 'new' | null>(null);
  const heads = [
    ...(t(`${k}.columns`, { returnObjects: true }) as string[]),
    t(`${k}.action`),
  ];
  const rows = view?.journal ?? [];
  const campaigns = (view?.registry ?? []).filter((r) => r.id);
  const remove = async (id: string, after: string) => {
    if (!window.confirm(t(`${f}.deleteConfirm`, { after }))) return;
    await deleteIteration(projectId, id);
    await qc.invalidateQueries({ queryKey: evaluationKey(projectId) });
  };
  const dash = (v: string | null | undefined) => v || '—';
  return (
    <>
      <p className={note}>{t(`${k}.note`)}</p>
      <p className={note}>{t(`${k}.manual`)}</p>
      {editing === 'new' ? (
        <IterationForm
          projectId={projectId}
          productId={productId}
          campaigns={campaigns}
          initial={blank()}
          onDone={() => setEditing(null)}
        />
      ) : (
        <button
          type='button'
          className={btn}
          onClick={() => setEditing('new')}
          data-evaluation-iteration-add
        >
          {t(`${k}.add`)}
        </button>
      )}
      <div className='overflow-x-auto'>
        <table className='w-full text-left text-xs'>
          <thead>
            <tr className='border-b border-line text-ink-muted uppercase'>
              {heads.map((h) => (
                <th key={h} scope='col' className={`${cell} font-medium`}>
                  {h}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {rows.length === 0 && (
              <tr>
                <td colSpan={heads.length} className={`${cell} text-ink-muted`}>
                  {t(`${k}.empty`)}
                </td>
              </tr>
            )}
            {rows.map((j, n) => {
              const i = j.iteration;
              if (i && editing === i.id) {
                return (
                  <tr key={n}>
                    <td colSpan={heads.length} className={cell}>
                      <IterationForm
                        projectId={projectId}
                        productId={i.product_id ?? null}
                        campaigns={campaigns}
                        initial={draftOf(i, j)}
                        id={i.id}
                        onDone={() => setEditing(null)}
                      />
                    </td>
                  </tr>
                );
              }
              const cells: ReactNode[] = i
                ? [
                    fmtDate(i.change_date),
                    j.campaign || t(`${f}.noCampaign`),
                    dash(j.campaign_type),
                    t(`${k}.iterationLevels.${i.level}`),
                    dash(j.before),
                    dash(j.after),
                    dash(i.reason),
                    dash(i.hypothesis),
                    i.target_metric
                      ? t(`${k}.targetMetrics.${i.target_metric}`)
                      : '—',
                    i.check_date ? fmtDate(i.check_date) : '—',
                    t(`${k}.iterationStatuses.${i.status}`),
                    dash(i.outcome),
                    <span key='a' className='flex flex-col gap-1'>
                      <button
                        type='button'
                        className='text-left underline'
                        onClick={() => setEditing(i.id)}
                      >
                        {t(`${f}.edit`)}
                      </button>
                      <button
                        type='button'
                        className='text-left underline'
                        onClick={() => void remove(i.id, j.after)}
                      >
                        {t(`${f}.delete`)}
                      </button>
                    </span>,
                  ]
                : [
                    fmtDateTime(j.created_at),
                    j.campaign,
                    dash(j.campaign_type),
                    j.level ? t(`${k}.levels.${j.level}`) : '—',
                    dash(j.before),
                    dash(j.after),
                    j.change ? t(`${k}.changes.${j.change}`) : '—',
                    dash(j.source),
                    '—',
                    '—',
                    t(`${k}.fixed`),
                    t(`${k}.importOutcome`),
                    '',
                  ];
              return (
                <tr
                  key={n}
                  className='border-b border-line last:border-0'
                  id={i ? `evaluation-iteration-${i.id}` : undefined}
                  data-evaluation-journal={i ? 'iteration' : 'event'}
                >
                  {cells.map((c, m) => (
                    <td key={m} className={cell}>
                      {c}
                    </td>
                  ))}
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </>
  );
}

function IterationForm({
  projectId,
  productId,
  campaigns,
  initial,
  id,
  onDone,
}: {
  projectId: string;
  productId: string | null;
  campaigns: EvaluationDataView['registry'];
  initial: Draft;
  id?: string;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const [d, setD] = useState<Draft>(initial);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const set = <K extends keyof Draft>(key: K, value: Draft[K]) =>
    setD({ ...d, [key]: value });
  const save = async () => {
    setBusy(true);
    setError(null);
    try {
      const body: EvalIterationInput = { ...d, product_id: productId };
      if (id) await updateIteration(projectId, id, body);
      else await addIteration(projectId, body);
      await qc.invalidateQueries({ queryKey: evaluationKey(projectId) });
      onDone();
    } catch (e) {
      setError(errorMessage(e, t('errors.generic')));
    } finally {
      setBusy(false);
    }
  };
  const field = (label: string, control: ReactNode) => (
    <label className='flex flex-col gap-1 text-xs font-medium'>
      {t(`${f}.${label}`)}
      {control}
    </label>
  );
  const text = (
    key: 'before' | 'after' | 'reason' | 'hypothesis' | 'outcome',
  ) =>
    field(
      key,
      <textarea
        aria-label={t(`${f}.${key}`)}
        className={input}
        rows={2}
        value={d[key]}
        onChange={(e) => set(key, e.target.value)}
      />,
    );
  return (
    <section
      className='flex flex-col gap-2 rounded-md border border-line px-3 py-2'
      aria-label={t(`${f}.title`)}
      data-evaluation-iteration-form
    >
      <div className='grid gap-2 sm:grid-cols-3'>
        {field(
          'campaign',
          <select
            aria-label={t(`${f}.campaign`)}
            className={input}
            value={d.campaign_id ?? ''}
            onChange={(e) => set('campaign_id', e.target.value || null)}
          >
            <option value=''>{t(`${f}.noCampaign`)}</option>
            {campaigns.map((c) => (
              <option key={c.id} value={c.id ?? ''}>
                {`${c.name || '—'} · ${c.external_id}`}
              </option>
            ))}
          </select>,
        )}
        {field(
          'changeDate',
          <input
            aria-label={t(`${f}.changeDate`)}
            type='date'
            className={input}
            value={d.change_date}
            onChange={(e) => set('change_date', e.target.value)}
          />,
        )}
        {field(
          'level',
          <select
            aria-label={t(`${f}.level`)}
            className={input}
            value={d.level}
            onChange={(e) => set('level', e.target.value as EvalIterationLevel)}
          >
            {LEVELS.map((l) => (
              <option key={l} value={l}>
                {t(`${k}.iterationLevels.${l}`)}
              </option>
            ))}
          </select>,
        )}
      </div>
      <div className='grid gap-2 sm:grid-cols-2'>
        {text('before')}
        {text('after')}
        {text('reason')}
        {text('hypothesis')}
      </div>
      <div className='grid gap-2 sm:grid-cols-3'>
        {field(
          'metric',
          <select
            aria-label={t(`${f}.metric`)}
            className={input}
            value={d.target_metric ?? ''}
            onChange={(e) =>
              set(
                'target_metric',
                (e.target.value || null) as EvalIterationMetric | null,
              )
            }
          >
            <option value=''>{t(`${f}.noMetric`)}</option>
            {METRICS.map((m) => (
              <option key={m} value={m}>
                {t(`${k}.targetMetrics.${m}`)}
              </option>
            ))}
          </select>,
        )}
        {field(
          'checkDate',
          <input
            aria-label={t(`${f}.checkDate`)}
            type='date'
            className={input}
            value={d.check_date ?? ''}
            onChange={(e) => set('check_date', e.target.value || null)}
          />,
        )}
        {field(
          'status',
          <select
            aria-label={t(`${f}.status`)}
            className={input}
            value={d.status}
            onChange={(e) =>
              set('status', e.target.value as EvalIterationStatus)
            }
          >
            {STATUSES.map((s) => (
              <option key={s} value={s}>
                {t(`${k}.iterationStatuses.${s}`)}
              </option>
            ))}
          </select>,
        )}
      </div>
      {text('outcome')}
      {error && (
        <p role='alert' className='text-xs text-danger'>
          {error}
        </p>
      )}
      <span className='flex gap-2'>
        <button
          type='button'
          className='rounded-lg bg-ink px-3 py-1.5 text-xs text-surface disabled:opacity-50'
          disabled={busy || !d.after.trim() || !d.change_date}
          onClick={() => void save()}
        >
          {busy ? t(`${f}.saving`) : t(`${f}.save`)}
        </button>
        <button type='button' className={btn} onClick={onDone}>
          {t(`${f}.cancel`)}
        </button>
      </span>
    </section>
  );
}
