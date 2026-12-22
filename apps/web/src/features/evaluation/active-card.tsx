import type {
  EvalHistoryItem,
  EvaluationTool,
  Schemas,
} from '@guru/api-client';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { StatusPill } from '../starting-point/status-pill';
import { type AnalysisData, AnalysisBlocks } from './analysis-blocks';
import type { GuidePlace, GuideScope } from './export-guide';
import { GuidePanel } from './guide-panel';
import {
  deleteImport,
  evaluationDataQuery,
  evaluationKey,
  fmtDate,
  fmtDateTime,
} from './import-api';
import { ImportFlow } from './import-dialog';
import { AiButton, CompareSection, FactCard, PlanSection } from './plan-fact';
import { ApprovedComparisons } from './approved-comparison';
import { DirectGoalHistory } from './direct-goal-facts';
import { reportFactHash } from './active-tool';
import { MetrikaLandingFacts } from './metrika-landing-facts';
import { LifecycleSummary } from '../analytics/customer-lifecycle';
import { EcommerceEvidence } from '../traffic/ecommerce-evidence';
import { WebmasterLandingFacts } from './webmaster-landing-facts';

const a = 'evaluation.active';
const im = 'evaluation.imports';
const btn =
  'self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';
const note = 'text-xs text-ink-muted';
const disclosure = 'rounded-lg border border-line';
const disclosureSummary = 'cursor-pointer px-3 py-2 text-sm font-medium';
const cell = 'px-2 py-1.5';

function Step({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className='flex flex-col gap-3'>
      {title && <h4 className='text-sm font-semibold'>{title}</h4>}
      {children}
    </section>
  );
}

/** «Тип» of a history row: the report type, «Структура кампании» or «—». */
function historyType(t: (key: string) => string, h: EvalHistoryItem): string {
  if (h.kind === 'structure') return t(`${im}.kinds.structure`);
  if (h.report_type) return t(`${im}.reportTypes.${h.report_type}`);
  return t(`${im}.kinds.failed`);
}

/**
 * The active tool's card (docs/domain/02-gates-3-5.md «Active tool»): the export guide, «Импортировать отчёт» with
 * its preview, «Последняя загрузка», «Дополнительный импорт и история», «История импортов · N», the Gate 3 sources,
 * «Аналитические разделы», «Фактические результаты», «План и прогноз», «План, факт и отклонение» and «ИИ · Анализ и
 * оптимизация» (disabled: no AI features, docs/TECH.md).
 */
export function ActiveCard({
  projectId,
  tool,
  place,
  scope,
  data,
  exactReport,
}: {
  projectId: string;
  tool: EvaluationTool;
  place: GuidePlace;
  scope: GuideScope;
  data: AnalysisData;
  exactReport?: Schemas['EvalExactDirectReport'];
}) {
  const { t } = useTranslation();
  const productId = scope.kind === 'product' ? scope.id : null;
  const showSharedHeading =
    tool === 'yandex_metrika' ||
    tool === 'yandex_organic' ||
    (tool === 'review_collection' && scope.kind === 'company');
  const view = useQuery(evaluationDataQuery(projectId, productId));
  const sources = data.gate3_sources.filter((s) => s.tool === tool);
  const state = view.data?.tools.find((x) => x.tool === tool);
  const importIds = new Set(state?.imports);
  const mine = (view.data?.history ?? []).filter(
    (h) => importIds.has(h.id) || (h.tool === tool && h.direct_goals?.length),
  );
  if (exactReport)
    return (
      <AnalysisBlocks
        data={data}
        direct={tool === 'yandex_rsya'}
        view={view.data}
        scope={scope.kind}
        showSharedHeading={showSharedHeading}
        projectId={projectId}
        productId={productId}
        exactReport={exactReport}
      />
    );
  return (
    <>
      <Step>
        <GuidePanel tool={tool} place={place} scope={scope} />
        <ImportFlow
          projectId={projectId}
          entry={{ tool, productId }}
          trigger={(pick, busy) => (
            <button
              type='button'
              className={btn}
              disabled={busy}
              onClick={pick}
              data-evaluation-import={tool}
            >
              {t('evaluation.import')}
            </button>
          )}
        />
        {state?.loaded && state.last_import_at && (
          <p
            className='flex flex-wrap items-center gap-2 text-xs'
            data-evaluation-loaded
          >
            <StatusPill status='ready' label={t(`${im}.loaded`)} />
            {t(`${im}.lastLoad`, { at: fmtDateTime(state.last_import_at) })}
          </p>
        )}
        <ExtraImport projectId={projectId} history={view.data?.history ?? []} />
        <RememberedDetails
          id={reportFactHash(tool, productId, 'history')}
          preference='active-card:ActiveCard'
          className={disclosure}
          open
        >
          <summary className={disclosureSummary}>
            {t(`${a}.history.title`, { count: mine.length })}
          </summary>
          <div className='border-t border-line px-3 py-2'>
            {mine.length === 0 ? (
              <p className={note}>{t(`${a}.history.empty`)}</p>
            ) : (
              <ul className='flex flex-col gap-1 text-xs'>
                {mine.map((h) => (
                  <li key={h.id}>
                    {t(`${im}.historyLine`, {
                      file: h.file_name,
                      at: fmtDateTime(h.created_at),
                      status: t(`${im}.status.${h.status}`),
                    })}
                    {h.period_start &&
                      h.period_end &&
                      t(`${im}.historyPeriod`, {
                        start: fmtDate(h.period_start),
                        end: fmtDate(h.period_end),
                      })}
                    <DirectGoalHistory item={h} />
                  </li>
                ))}
              </ul>
            )}
          </div>
        </RememberedDetails>
        {sources.map((s) => (
          <p key={s.source} className='text-xs'>
            {t(`${a}.gate3Source`, {
              title: t(`implementation.tools.items.${s.source}.title`),
              service: t(`implementation.tools.items.${s.source}.service`),
            })}
          </p>
        ))}
        <AnalysisBlocks
          data={data}
          direct={tool === 'yandex_rsya'}
          view={view.data}
          scope={scope.kind}
          showSharedHeading={showSharedHeading}
          projectId={projectId}
          productId={productId}
        />
      </Step>
      <ToolFacts
        projectId={projectId}
        productId={productId}
        tool={tool}
        observations={state?.observations}
        pages={view.data?.metrika_landings}
        webmasterPages={view.data?.webmaster_landings}
      />
      <Step title={t(`${a}.plan.title`)}>
        <PlanSection
          projectId={projectId}
          productId={productId}
          tool={tool}
          view={view.data}
        />
      </Step>
      <Step title={t(`${a}.compare.title`)}>
        {tool === 'yandex_rsya' && (
          <ApprovedComparisons
            projectId={projectId}
            productId={productId}
            placement={tool}
            mode='compare'
          />
        )}
        <CompareSection state={state} />
      </Step>
      <Step>
        <AiButton />
      </Step>
    </>
  );
}

function ToolFacts({
  projectId,
  productId,
  tool,
  observations = [],
  pages,
  webmasterPages,
}: {
  projectId: string;
  productId: string | null;
  tool: EvaluationTool;
  observations?: Schemas['EvalObservationView'][];
  pages?: Schemas['EvalMetrikaLanding'][];
  webmasterPages?: Schemas['EvalWebmasterLanding'][];
}) {
  const { t } = useTranslation();
  const entryPages = tool === 'yandex_metrika' ? (pages ?? []) : [];
  const organicPages = tool === 'yandex_organic' ? (webmasterPages ?? []) : [];
  return (
    <Step title={t(`${a}.facts.title`)}>
      {entryPages.length > 0 && <MetrikaLandingFacts pages={entryPages} />}
      {tool === 'yandex_metrika' && productId && (
        <EcommerceEvidence
          scope={{ projectId, productId }}
          period={
            entryPages.find(({ key }) => key === `product:${productId}`)?.fact
          }
        />
      )}
      {tool === 'yandex_metrika' && (
        <LifecycleSummary
          projectId={projectId}
          productId={productId ?? undefined}
        />
      )}
      {organicPages.length > 0 && (
        <WebmasterLandingFacts projectId={projectId} pages={organicPages} />
      )}
      {observations.map((observation) => (
        <FactCard
          key={`${observation.campaign_id}:${observation.period_start}:${observation.period_end}`}
          o={observation}
          tool={tool}
        />
      ))}
      {entryPages.length === 0 &&
        organicPages.length === 0 &&
        observations.length === 0 && (
          <p className={note}>{t(`${a}.facts.empty`)}</p>
        )}
    </Step>
  );
}

/** «Дополнительный импорт и история»: the shared import card and the last 12 imports of the scope. */
function ExtraImport({
  projectId,
  history,
}: {
  projectId: string;
  history: EvalHistoryItem[];
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const k = `${a}.extraImport`;
  const heads = t(`${k}.columns`, { returnObjects: true }) as string[];
  const remove = async (h: EvalHistoryItem) => {
    if (!window.confirm(t(`${im}.deleteConfirm`, { file: h.file_name })))
      return;
    await deleteImport(projectId, h.id);
    await qc.invalidateQueries({ queryKey: evaluationKey(projectId) });
  };
  return (
    <section
      className='flex flex-col gap-2 rounded-lg border border-line px-4 py-3'
      data-evaluation-extra-import
    >
      <h5 className='text-sm font-semibold'>{t(`${k}.title`)}</h5>
      <p className={note}>{t(`${k}.lead`)}</p>
      <ImportFlow
        projectId={projectId}
        entry={null}
        trigger={(pick, busy, fileName) => (
          <div className='flex flex-wrap items-end gap-3'>
            <span className='flex flex-col gap-1 text-xs font-medium uppercase'>
              {t(`${k}.file`)}
              <button
                type='button'
                className={btn}
                disabled={busy}
                onClick={pick}
              >
                {t(`${k}.choose`)}
              </button>
            </span>
            <StatusPill
              status={fileName ? 'ready' : 'not_started'}
              label={fileName ?? t(`${k}.noFile`)}
            />
          </div>
        )}
      />
      <p className={note}>{t(`${k}.note`)}</p>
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
            {history.length === 0 ? (
              <tr>
                <td colSpan={heads.length} className={`${cell} text-ink-muted`}>
                  {t(`${k}.empty`)}
                </td>
              </tr>
            ) : (
              history.slice(0, 12).map((h) => (
                <tr
                  key={h.id}
                  className='border-b border-line last:border-0'
                  data-evaluation-history={h.status}
                >
                  <td className={cell}>{fmtDateTime(h.created_at)}</td>
                  <td className={cell}>{h.file_name}</td>
                  <td className={cell}>{historyType(t, h)}</td>
                  <td className={cell}>{t(`${im}.status.${h.status}`)}</td>
                  <td className={cell}>{h.campaigns.join(', ') || '—'}</td>
                  <td
                    className={cell}
                  >{`${h.groups} / ${h.ads} / ${h.phrases}`}</td>
                  <td className={cell}>
                    <button
                      type='button'
                      className='text-xs underline'
                      onClick={() => void remove(h)}
                    >
                      {t(`${im}.delete`)}
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
}
