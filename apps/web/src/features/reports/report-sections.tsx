import {
  type ProjectReport,
  type ReportCalendarAction,
  type ReportEventValue,
  type ReportHistoryEvent,
  unwrap,
} from '@guru/api-client';
import type { TFunction } from 'i18next';
import { queryOptions, useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Button, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { businessQuery } from '../evaluation/business-api';
import { ConfirmedBusiness } from '../evaluation/confirmed-business';
import { CALENDAR_ANCHOR } from '../implementation/marketing-calendar-query';
import { reveal, stepAnchor } from '../gates/sidebar-anchors';
import { StatusPill } from '../starting-point/status-pill';
import { WorkflowGroup } from '../gates/workflow-group';
import { openPrintable, printableTable } from './print';
import { baselineAnchor } from './report-baseline-model';
import { ReportPageFacts } from './report-page-facts';
import { ReportPlanForecast } from './report-plan-forecast';

const k = 'reports.sections';
const linkCls =
  'text-sm font-medium text-brand underline-offset-2 hover:underline';

/** How many events «История развития» lists before «Более ранние события · N». */
const SHOWN = 10;

const projectReportQuery = (projectId: string, productId?: string) =>
  queryOptions({
    queryKey: [
      'project',
      projectId,
      'report',
      'sections',
      productId ?? 'company',
    ],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/report', {
          params: { path: { id: projectId }, query: { product: productId } },
        }),
      ),
  });

/** `2026-12-06T10:00:00.123Z` → `2026-12-06 10:00:00 UTC` (legacy `g7ReportTime`). */
const stamp = (iso: string) => `${iso.slice(0, 10)} ${iso.slice(11, 19)} UTC`;

/** One section disclosure: «<Название>», its status and its lead (legacy `g7ReportSection`). */
function Section({
  id,
  title,
  status,
  ready,
  lead,
  open,
  children,
}: {
  id: string;
  title: string;
  status?: string;
  ready: boolean;
  lead: string;
  open?: boolean;
  children: ReactNode;
}) {
  return (
    <RememberedDetails
      id={id}
      open={open}
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='cursor-pointer px-5 py-4'>
        <span className='inline-flex flex-col gap-0.5 align-top'>
          <span className='flex flex-wrap items-center gap-2'>
            <strong className='text-sm font-semibold'>{title}</strong>
            {status && (
              <StatusPill
                status={ready ? 'ready' : 'not_started'}
                label={status}
              />
            )}
          </span>
          <span className='text-xs text-ink-muted'>{lead}</span>
        </span>
      </summary>
      <div className='flex flex-col items-start gap-3 border-t border-line px-5 py-4 text-sm'>
        {children}
      </div>
    </RememberedDetails>
  );
}

function ComparisonSection({
  id,
  projectId,
  data,
}: {
  id: string;
  projectId: string;
  data: ProjectReport;
}) {
  const { t } = useTranslation();
  return (
    <Section
      id={id}
      title={t(`${k}.comparison.title`)}
      ready={false}
      lead={t(`${k}.comparison.lead`)}
    >
      {data.initial_goal && (
        <p>
          {t(`${k}.comparison.initialGoal`, {
            description: data.initial_goal.description,
          })}
          {data.initial_goal.deadline &&
            ` · ${t('reports.baseline.until', { date: data.initial_goal.deadline })}`}
        </p>
      )}
      <ReportPlanForecast
        projectId={projectId}
        rows={data.campaign_comparisons ?? []}
      />
    </Section>
  );
}

function EfficiencySection({
  id,
  projectId,
  productId,
}: {
  id: string;
  projectId: string;
  productId: string | null;
}) {
  const { t } = useTranslation();
  const business = useQuery(businessQuery(projectId, productId));
  const hasBusiness =
    business.data?.some((period) => period.records.length > 0) ?? false;
  return (
    <Section
      id={id}
      title={t(`${k}.efficiency.title`)}
      status={
        business.isSuccess
          ? t(`${k}.efficiency.${hasBusiness ? 'confirmed' : 'status'}`)
          : undefined
      }
      ready={hasBusiness}
      lead={t(`${k}.efficiency.lead`)}
    >
      {(['timing', 'hypotheses', 'causality', 'next'] as const).map((part) => (
        <p key={part}>
          <strong>{t(`${k}.efficiency.${part}.label`)}</strong>{' '}
          {t(`${k}.efficiency.${part}.text`)}
        </p>
      ))}
      <p>{t(`${k}.efficiency.caveat`)}</p>
      <ConfirmedBusiness projectId={projectId} productId={productId} />
    </Section>
  );
}

/**
 * The report sections after «Точка отсчёта» (docs/domain/03-calendar-reports-tools.md «Report sections (live
 * 2.3.526)»): «История развития», «Динамика результатов», «План, прогноз и факт», «Эффективность и факторы» and
 * «Журнал и выводы» with «Отчёт PDF» / «Отчёт CSV». `journal` is the company's «Все задачи проекта»; a product shows
 * the tasks linked to it instead (none: the journal is company-level).
 */
export function ReportSections({
  projectId,
  productId,
  gateLabel,
  journal,
}: {
  projectId: string;
  productId?: string;
  gateLabel: string;
  journal?: ReactNode;
}) {
  const { t } = useTranslation();
  const query = useQuery(projectReportQuery(projectId, productId));
  const [problem, setProblem] = useState<string | null>(null);
  if (query.isPending) return <Skeleton className='h-60' />;
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  const data: ProjectReport = query.data;
  const scope = productId ? 'product' : 'company';
  const anchor = (key: string) => `report-${scope}-${key}`;

  const printPdf = () => {
    const [header = [], ...rows] = data.export;
    const html = printableTable(
      t(`${k}.journal.pdf.title`, { gate: gateLabel }),
      t(`${k}.journal.pdf.heading`, { gate: gateLabel }),
      header,
      rows,
    );
    setProblem(openPrintable(html) ? null : t('reports.journal.popupBlocked'));
  };
  const csv = () => {
    setProblem(null);
    downloadReportCsv(projectId, productId).catch((e: unknown) =>
      setProblem(errorMessage(e, t('errors.generic'))),
    );
  };

  const { history, journal: counts } = data;
  const facts = data.page_facts ?? [];
  return (
    <>
      <WorkflowGroup title={t('gates.workflow.reportResults')} scope={scope}>
        <Section
          id={anchor('history')}
          title={t(`${k}.history.title`)}
          status={t(`${k}.history.status`, { count: history.length })}
          ready={false}
          lead={t(`${k}.history.lead`)}
        >
          {history.length === 0 ? (
            <p>{t(`${k}.history.empty`)}</p>
          ) : (
            <>
              <EventList
                projectId={projectId}
                productId={productId}
                events={history.slice(0, SHOWN)}
              />
              {history.length > SHOWN && (
                <RememberedDetails
                  preference='report-sections:ReportSections'
                  className='w-full'
                >
                  <summary className='cursor-pointer font-medium'>
                    {t(`${k}.history.earlier`, {
                      count: history.length - SHOWN,
                    })}
                  </summary>
                  <EventList
                    projectId={projectId}
                    productId={productId}
                    events={history.slice(SHOWN)}
                    start={11}
                  />
                </RememberedDetails>
              )}
            </>
          )}
        </Section>

        <Section
          id={anchor('dynamics')}
          title={t(`${k}.dynamics.title`)}
          status={t(`${k}.dynamics.${facts.length ? 'confirmed' : 'status'}`)}
          ready={facts.length > 0}
          lead={t(`${k}.dynamics.lead`)}
        >
          {facts.length > 0 ? (
            <ReportPageFacts projectId={projectId} facts={facts} />
          ) : (
            <>
              <p>{t(`${k}.dynamics.empty`)}</p>
              <Link
                to='/projects/$projectId/gates/$gateSlug'
                params={{ projectId, gateSlug: 'evaluation' }}
                className={linkCls}
              >
                {t(`${k}.dynamics.open`)}
              </Link>
            </>
          )}
        </Section>

        <ComparisonSection
          id={anchor('comparison')}
          projectId={projectId}
          data={data}
        />

        <EfficiencySection
          id={anchor('efficiency')}
          projectId={projectId}
          productId={productId ?? null}
        />
      </WorkflowGroup>

      <WorkflowGroup title={t('gates.workflow.reportActions')} scope={scope}>
        <Section
          id={anchor('journal')}
          title={t(`${k}.journal.title`)}
          status={t(`${k}.journal.status`, { count: counts.tasks })}
          ready={counts.tasks > 0}
          lead={t(`${k}.journal.lead`)}
          open
        >
          <p>
            {t(`${k}.journal.summary`, {
              done: counts.done,
              total: counts.total,
              linked: counts.linked,
            })}
          </p>
          <div className='flex flex-wrap gap-2'>
            <Button variant='secondary' onClick={printPdf}>
              {t(`${k}.journal.pdf.button`)}
            </Button>
            <Button variant='secondary' onClick={csv}>
              {t(`${k}.journal.csv`)}
            </Button>
          </div>
          {problem && <Alert>{problem}</Alert>}
          {data.calendar.length > 0 && (
            <CalendarActions
              projectId={projectId}
              productId={productId}
              items={data.calendar}
            />
          )}
          {productId ? (
            <p>{t(`${k}.journal.productEmpty`)}</p>
          ) : (
            <div className='w-full'>{journal}</div>
          )}
        </Section>
      </WorkflowGroup>
    </>
  );
}

/** «Отчёт CSV»: the server's file, saved under its name. */
async function downloadReportCsv(projectId: string, productId?: string) {
  const blob: Blob = await unwrap(
    api.GET('/api/projects/{id}/report/export.csv', {
      params: { path: { id: projectId }, query: { product: productId } },
      parseAs: 'blob',
    }),
  );
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'guru-report.csv';
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

/** A value of «<до> → <после>»: user text as is, the others by their label. */
function valueText(
  t: TFunction,
  v: ReportEventValue | null | undefined,
): string {
  if (!v) return '';
  switch (v.kind) {
    case 'task_status':
      return t(`reports.journal.exportStatus.${v.value}`);
    case 'goal_metric':
      return t(`startingPoint.goal.metrics.${v.value}`);
    case 'note':
      return t(`${k}.history.notes.${v.value}`);
    default:
      return v.value;
  }
}

/** The event's title (legacy labels). */
function eventLabel(t: TFunction, e: ReportHistoryEvent): string {
  switch (e.kind) {
    case 'goal_field':
      return t(`startingPoint.goal.fields.${e.subject}`);
    case 'task_status':
      return t(`${k}.history.kinds.task_status`, {
        title: e.subject || t(`${k}.history.untitled`),
      });
    default:
      return t(`${k}.history.kinds.${e.kind}`);
  }
}

function EventList({
  projectId,
  productId,
  events,
  start,
}: {
  projectId: string;
  productId?: string;
  events: ReportHistoryEvent[];
  start?: number;
}) {
  const { t } = useTranslation();
  return (
    <ol start={start} className='flex w-full flex-col gap-3'>
      {events.map((e) => {
        const change = [valueText(t, e.before), valueText(t, e.after)]
          .filter(Boolean)
          .join(' → ');
        return (
          <li key={e.key} className='flex flex-col gap-0.5'>
            <span className='flex flex-wrap items-baseline gap-x-2'>
              <time dateTime={e.at} className='text-ink-muted'>
                {stamp(e.at)}
              </time>
              <strong>{eventLabel(t, e)}</strong>
              {change && <span>{change}</span>}
            </span>
            <EventSource
              projectId={projectId}
              productId={productId}
              event={e}
            />
          </li>
        );
      })}
    </ol>
  );
}

/** «Источник исторического события · <источник>» with «Открыть источник →» while the record exists. */
function EventSource({
  projectId,
  productId,
  event,
}: {
  projectId: string;
  productId?: string;
  event: ReportHistoryEvent;
}) {
  const { t } = useTranslation();
  const s = event.source;
  const mode = t(`${k}.history.mode`);
  const open = t('reports.baseline.open');
  let label: string;
  let link: ReactNode = null;
  switch (s.kind) {
    case 'passport':
      label = t(`${k}.history.source.passport`);
      link = (
        <Link
          to='/projects/$projectId/passport'
          params={{ projectId }}
          className={linkCls}
        >
          {open}
        </Link>
      );
      break;
    case 'checkpoint': {
      label = t(`${k}.history.source.checkpoint`, {
        at: s.at ? stamp(s.at) : '',
      });
      const id = `report-checkpoint-${s.id}`;
      link = (
        <button
          type='button'
          onClick={() => reveal({ id, parent: baselineAnchor(productId) })}
          className={linkCls}
        >
          {open}
        </button>
      );
      break;
    }
    case 'task': {
      label = t(`${k}.history.source.task`, { title: s.label.trim() || s.id });
      const anchor = s.section
        ? stepAnchor('reports', `${s.section}:${s.id}`)
        : null;
      link = anchor && (
        <button
          type='button'
          onClick={() => reveal(anchor)}
          className={linkCls}
        >
          {open}
        </button>
      );
      break;
    }
    case 'goal':
      label = t('reports.baseline.source.goal', { label: s.label });
      link = (
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId, gateSlug: 'starting-point' }}
          hash='gate0-block-project-goal'
          onClick={() => reveal({ id: 'gate0-block-project-goal' })}
          className={linkCls}
        >
          {open}
        </Link>
      );
      break;
    default:
      label = t('reports.baseline.source.unavailable', { id: s.id ?? '' });
  }
  return (
    <div className='flex flex-wrap items-baseline gap-x-3 text-ink-muted'>
      <span>
        {mode} · {label}
      </span>
      {link}
    </div>
  );
}

/** Store the calendar view on the occurrence's day and scope, then open the calendar (legacy «Открыть в календаре»). */
function openCalendarDay(projectId: string, date: string, productId?: string) {
  const key = `guru-calendar-view:${projectId}`;
  try {
    const current = JSON.parse(
      window.localStorage.getItem(key) ?? '{}',
    ) as Record<string, unknown>;
    const next = productId
      ? { ...current, scope: 'product', product: productId, date, range: 'day' }
      : { ...current, scope: 'company', date, range: 'day' };
    window.localStorage.setItem(key, JSON.stringify(next));
  } catch {
    // A blocked storage only loses the chosen day.
  }
}

/** «Действия календаря»: «План и текущие статусы» and «Подтверждённое выполнение» (legacy `g7ReportCalendarHtml`). */
function CalendarActions({
  projectId,
  productId,
  items,
}: {
  projectId: string;
  productId?: string;
  items: ReportCalendarAction[];
}) {
  const { t } = useTranslation();
  const plan = items.filter((i) => i.status !== 'done');
  const facts = items.filter((i) => i.status === 'done');
  const list = (rows: ReportCalendarAction[]) => (
    <ul className='flex flex-col gap-2'>
      {rows.map((i) => {
        const tool = i.tool ? t(`calendar.tools.${i.tool}`) : '';
        const meta = [
          i.date,
          t(`calendar.type.${i.type}`),
          i.format,
          tool,
          i.status === 'planned'
            ? t(`${k}.calendar.planned`)
            : t(`calendar.status.${i.status}`),
          i.completed_at
            ? t(`${k}.calendar.confirmed`, { at: stamp(i.completed_at) })
            : '',
        ].filter(Boolean);
        return (
          <li key={`${i.event_id}-${i.date}`} className='flex flex-col gap-0.5'>
            <strong>{i.title}</strong>
            <span className='text-ink-muted'>{meta.join(' · ')}</span>
            <Link
              to='/projects/$projectId/gates/$gateSlug'
              params={{ projectId, gateSlug: 'implementation' }}
              hash={CALENDAR_ANCHOR}
              onClick={() => {
                openCalendarDay(projectId, i.date, productId);
                reveal({ id: CALENDAR_ANCHOR });
              }}
              className={linkCls}
            >
              {t(`${k}.calendar.open`)}
            </Link>
          </li>
        );
      })}
    </ul>
  );
  return (
    <div className='flex w-full flex-col gap-2'>
      <h4 className='font-semibold'>{t(`${k}.calendar.title`)}</h4>
      {plan.length > 0 && (
        <>
          <h5 className='font-medium'>{t(`${k}.calendar.plan`)}</h5>
          {list(plan)}
        </>
      )}
      {facts.length > 0 && (
        <>
          <h5 className='font-medium'>{t(`${k}.calendar.facts`)}</h5>
          {list(facts)}
        </>
      )}
    </div>
  );
}
