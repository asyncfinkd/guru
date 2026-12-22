import type { Schemas } from '@guru/api-client';
import { useTranslation } from 'react-i18next';
import { useOpenTarget } from '../navigator/use-open-target';
import { reportFactHash, type ExactDirectReportTarget } from './active-tool';
import { fmt, fmtDate, fmtDateTime } from './import-api';

const k = 'evaluation.exactReport';

function ReportHistoryLink({
  projectId,
  tool,
  productId,
}: {
  projectId: string;
  tool: 'yandex_search' | 'yandex_rsya';
  productId: string | null;
}) {
  const { t } = useTranslation();
  const open = useOpenTarget(projectId);
  const hash = reportFactHash(tool, productId, 'history');
  return (
    <button
      type='button'
      className='self-start text-sm font-medium underline underline-offset-2'
      onClick={() =>
        void open({
          page: { gate: 'evaluation' },
          hash,
          selector: `#${CSS.escape(hash)}`,
          parent: `#${CSS.escape(reportFactHash(tool, productId))}`,
          productId: productId ?? undefined,
        })
      }
    >
      {t(`${k}.history`)}
    </button>
  );
}

export function ExactDirectReportCard({
  projectId,
  hash,
  report,
}: {
  projectId: string;
  hash: string;
  report: Schemas['EvalExactDirectReport'];
}) {
  const { t } = useTranslation();
  const result = report.result;
  return (
    <section
      id={hash}
      className='flex min-w-0 flex-col gap-3 rounded-lg border border-line p-4 text-sm'
      data-exact-direct-report={report.report_id}
      data-exact-campaign-id={report.campaign_id}
      data-exact-period-start={report.result.period_start}
      data-exact-period-end={report.result.period_end}
    >
      <header className='flex min-w-0 flex-col gap-1'>
        <h4 className='font-semibold'>{t(`${k}.title`)}</h4>
        <p className='break-words font-medium'>
          {report.campaign_name || report.external_id} · № {report.external_id}{' '}
          · {fmtDate(result.period_start)} — {fmtDate(result.period_end)}
        </p>
        <p className='break-all text-xs text-ink-muted'>
          {report.page.name && `${report.page.name} · `}
          {report.page.url}
        </p>
        <p className='break-words text-xs text-ink-muted'>
          {report.account_id} ·{' '}
          {t(`evaluation.tools.${report.placement}.label`)} ·{' '}
          {report.vat || '—'} · {report.time_zone}
        </p>
        <p className='break-all text-xs'>
          {report.from_api ? t(`${k}.api`) : t(`${k}.file`)} · {result.source} ·{' '}
          {fmtDateTime(report.created_at)}
          {report.historical && ` · ${t(`${k}.historical`)}`}
        </p>
        <p className='break-all text-xs text-ink-muted'>
          ID: {report.report_id}
        </p>
      </header>
      {!report.complete_scope && (
        <p className='text-xs text-status-work'>{t(`${k}.partialScope`)}</p>
      )}
      <table className='w-full text-left text-xs'>
        <tbody>
          {(['impressions', 'clicks', 'spend', 'conversions'] as const).map(
            (metric) => (
              <tr key={metric} className='border-b border-line last:border-0'>
                <th scope='row' className='py-1.5 font-normal text-ink-muted'>
                  {t(`evaluation.search.metricNames.${metric}`)}
                </th>
                <td className='py-1.5 text-right font-medium tabular-nums'>
                  {fmt(result[metric])}
                  {metric === 'spend' &&
                    result.spend != null &&
                    ` ${result.currency}`}
                </td>
              </tr>
            ),
          )}
        </tbody>
      </table>
      <ReportHistoryLink
        projectId={projectId}
        tool={report.placement as 'yandex_search' | 'yandex_rsya'}
        productId={report.page.product_id ?? null}
      />
    </section>
  );
}

export function ExactDirectReportUnavailable({
  projectId,
  target,
  selectedProduct,
}: {
  projectId: string;
  target: ExactDirectReportTarget;
  selectedProduct: string | null;
}) {
  const { t } = useTranslation();
  return (
    <section
      role='status'
      className='flex min-w-0 flex-col gap-2 rounded-lg border border-line p-4 text-sm'
    >
      <p className='font-medium'>{t(`${k}.unavailable`)}</p>
      <p className='break-words text-xs text-ink-muted'>
        {fmtDate(target.periodStart)} — {fmtDate(target.periodEnd)}
      </p>
      <ReportHistoryLink
        projectId={projectId}
        tool={target.tool}
        productId={target.scope === 'company' ? null : selectedProduct}
      />
    </section>
  );
}
