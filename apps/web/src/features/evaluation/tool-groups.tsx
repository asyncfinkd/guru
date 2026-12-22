import type { Schemas } from '@guru/api-client';
import {
  type BlockStatus,
  type EvaluationCatalog,
  type EvaluationImportStatus,
  type EvaluationPlatformView,
  type EvaluationTool,
  type EvaluationToolView,
} from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import {
  Disclosure as RememberedDetails,
  DisclosureScope,
} from '../../components/disclosure';
import { StatusPill } from '../starting-point/status-pill';
import { ActiveCard } from './active-card';
import { WorkflowGroup } from '../gates/workflow-group';
import { reportFactHash } from './active-tool';
import type { AnalysisData } from './analysis-blocks';
import { type GuidePlace, type GuideScope, toolPurpose } from './export-guide';

import { SearchWorkspace } from './search-workspace';
import { ExactDirectReportCard } from './exact-direct-report';

const k = 'evaluation';
const btn =
  'self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50';

/** Pill colours only; the label is the import state. */
const PILL: Record<EvaluationImportStatus, BlockStatus> = {
  not_loaded: 'not_started',
  loaded: 'ready',
};

/** One scope's tool groups; which tool is active and whether its card is open come from the page. */
export type Ctx = {
  projectId: string;
  scope: GuideScope;
  /** The tool of this scope that is active, if any. */
  active: EvaluationTool | null;
  activeOpen: boolean;
  exactReport?: Schemas['EvalExactDirectReport'];
  exactHash?: string;
  onSelect: (tool: EvaluationTool) => void;
  onReveal: (tool: EvaluationTool) => void;
};

/** The tool groups of one scope (docs/domain/02-gates-3-5.md «Tool catalogue»), then the Yandex tools on their own. */
export function ToolGroups({
  ctx,
  catalog,
}: {
  ctx: Ctx;
  catalog: EvaluationCatalog;
}) {
  const { t } = useTranslation();
  if (catalog.groups.length === 0 && catalog.separate.length === 0) return null;
  return (
    <WorkflowGroup
      title={t('gates.workflow.sourceResults')}
      scope={ctx.scope.kind}
    >
      {catalog.groups.map((group) => (
        <PlatformGroup
          key={group.platform}
          ctx={ctx}
          group={group}
          data={catalog}
        />
      ))}
      {catalog.separate.map((tool) => (
        <ToolCard
          key={tool.tool}
          ctx={ctx}
          tool={tool}
          data={catalog}
          place={{ platform: 'yandex', category: null }}
        />
      ))}
    </WorkflowGroup>
  );
}

function PlatformGroup({
  ctx,
  group,
  data,
}: {
  ctx: Ctx;
  group: EvaluationPlatformView;
  data: AnalysisData;
}) {
  const { t } = useTranslation();
  const platform = t(`${k}.platforms.${group.platform}`);
  return (
    <RememberedDetails
      preference={`platform:${group.platform}`}
      className='rounded-xl border border-line bg-surface'
      data-evaluation-platform={group.platform}
    >
      <summary className='cursor-pointer px-5 py-4 text-sm font-medium'>
        {t(`${k}.groupTitle.${ctx.scope.kind}`, { platform })}
      </summary>
      <div className='flex flex-col gap-4 border-t border-line px-5 py-4'>
        {group.categories.map((c) => {
          const place = { platform: group.platform, category: c.category };
          return (
            <section
              key={c.category}
              aria-label={t(`${k}.categories.${c.category}`)}
              className='flex flex-col gap-2'
            >
              <h3 className='text-xs font-semibold tracking-wide text-ink-muted uppercase'>
                {t(`${k}.categories.${c.category}`)}
              </h3>
              {c.direct.length > 0 && (
                <RememberedDetails
                  preference={`direct-family:${c.category}`}
                  className='rounded-lg border border-line'
                  data-evaluation-family='yandex_direct'
                >
                  <summary className='cursor-pointer px-4 py-3 text-sm font-medium'>
                    {t(`${k}.directFamily`)}
                  </summary>
                  <div className='flex flex-col gap-2 border-t border-line px-4 py-3'>
                    {c.direct.map((tool) => (
                      <ToolCard
                        key={tool.tool}
                        ctx={ctx}
                        tool={tool}
                        place={place}
                        data={data}
                      />
                    ))}
                  </div>
                </RememberedDetails>
              )}
              {c.tools.map((tool) => (
                <ToolCard
                  key={tool.tool}
                  ctx={ctx}
                  tool={tool}
                  place={place}
                  data={data}
                />
              ))}
            </section>
          );
        })}
      </div>
    </RememberedDetails>
  );
}

/**
 * A tool: name, import state, purpose. Clicking the header makes it the active tool (02 «Active tool»), whose card
 * opens with everything; clicking the header of the open active card only closes it. The other tools stay closed.
 * «Поиск» shows the Search workspace when active and nothing otherwise.
 */
function ToolCard({
  ctx,
  tool,
  place,
  data,
}: {
  ctx: Ctx;
  tool: EvaluationToolView;
  place: GuidePlace;
  data: AnalysisData;
}) {
  const { t } = useTranslation();
  const purpose = toolPurpose(t, tool.tool);
  const open = ctx.active === tool.tool && ctx.activeOpen;
  return (
    <details
      className={`rounded-lg border ${ctx.active === tool.tool ? 'border-ink-muted' : 'border-line'}`}
      id={reportFactHash(
        tool.tool,
        ctx.scope.kind === 'product' ? ctx.scope.id : null,
      )}
      data-evaluation-tool={tool.tool}
      data-active={ctx.active === tool.tool || undefined}
      open={open}
      onToggle={(e) => {
        if (e.target === e.currentTarget && e.currentTarget.open && !open)
          ctx.onReveal(tool.tool);
      }}
    >
      <summary
        className='cursor-pointer px-4 py-3'
        onClick={(e) => {
          e.preventDefault();
          ctx.onSelect(tool.tool);
        }}
      >
        <span className='flex min-w-0 flex-col gap-0.5'>
          <span className='flex flex-wrap items-center gap-2'>
            <strong className='text-sm font-medium'>
              {t(`${k}.tools.${tool.tool}.label`)}
            </strong>
            {tool.status && (
              <StatusPill
                status={PILL[tool.status]}
                label={t(`${k}.status.${tool.status}`)}
              />
            )}
          </span>
          {purpose && <span className='text-xs text-ink-muted'>{purpose}</span>}
        </span>
      </summary>
      {open && (
        <DisclosureScope name={`tool:${tool.tool}`}>
          <div className='flex flex-col gap-4 border-t border-line px-4 py-3'>
            {ctx.exactReport?.placement === tool.tool && ctx.exactHash && (
              <ExactDirectReportCard
                projectId={ctx.projectId}
                report={ctx.exactReport}
                hash={ctx.exactHash}
              />
            )}
            {tool.tool === 'yandex_search' ? (
              <SearchWorkspace
                key={`${ctx.projectId}:${ctx.scope.kind === 'product' ? ctx.scope.id : 'company'}:${ctx.exactReport?.report_id ?? 'latest'}`}
                projectId={ctx.projectId}
                productId={ctx.scope.kind === 'product' ? ctx.scope.id : null}
                exactReport={
                  ctx.exactReport?.placement === tool.tool
                    ? ctx.exactReport
                    : undefined
                }
              />
            ) : (
              <>
                {tool.tool === 'yandex_organic' &&
                  ctx.scope.kind === 'company' && (
                    <WebmasterMonitoring projectId={ctx.projectId} />
                  )}
                <ActiveCard
                  key={`${ctx.projectId}:${ctx.scope.kind === 'product' ? ctx.scope.id : 'company'}:${ctx.exactReport?.report_id ?? 'latest'}`}
                  projectId={ctx.projectId}
                  tool={tool.tool}
                  place={place}
                  scope={ctx.scope}
                  data={data}
                  exactReport={
                    ctx.exactReport?.placement === tool.tool
                      ? ctx.exactReport
                      : undefined
                  }
                />
              </>
            )}
          </div>
        </DisclosureScope>
      )}
    </details>
  );
}

const MONITORING = ['s31', 's32', 's33'] as const;

/** «Контроль индексации и позиций» (Gate 2 Вебмастер steps 3.1–3.3, which live moved here). The checks need the
 * Вебмастер API, which is not ported: «Проверить» stays disabled and every step «Требует наблюдения». */
function WebmasterMonitoring({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const w = `${k}.webmaster`;
  return (
    <section
      className='flex flex-col gap-3 rounded-lg border border-line px-4 py-3'
      aria-labelledby='g4-wm-title'
    >
      <header className='flex flex-wrap items-center justify-between gap-2'>
        <h4 id='g4-wm-title' className='text-sm font-semibold'>
          {t(`${w}.title`)}
        </h4>
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId, gateSlug: 'traffic-readiness' }}
          hash='g2-company-webmaster'
          className='text-xs font-medium underline underline-offset-2'
        >
          {t(`${w}.openGate2`)}
        </Link>
      </header>
      <ol className='flex flex-col gap-3'>
        {MONITORING.map((s) => (
          <li
            key={s}
            className='flex flex-col gap-1 rounded-md border border-line px-3 py-2 text-sm'
          >
            <span className='flex flex-wrap items-center gap-2'>
              <span className='text-xs text-ink-muted'>3.{s.slice(2)}</span>
              <strong className='font-medium'>
                {t(`${w}.steps.${s}.title`)}
              </strong>
              <StatusPill status='in_progress' label={t(`${w}.attention`)} />
            </span>
            <p className='text-xs text-ink-muted'>
              {t(`${w}.steps.${s}.lead`)}
            </p>
            <RememberedDetails preference='tool-groups:WebmasterMonitoring'>
              <summary className='cursor-pointer text-xs font-medium'>
                {t(`${w}.how`)}
              </summary>
              <p className='mt-1 text-xs'>{t(`${w}.steps.${s}.how`)}</p>
            </RememberedDetails>
            <p className='text-xs'>{t(`${w}.press`)}</p>
            <p className='text-xs text-ink-muted'>{t(`${w}.notChecked`)}</p>
            <span className='flex flex-wrap items-center gap-3'>
              <button
                type='button'
                disabled
                title={t(`${w}.checkUnavailable`)}
                className={btn}
              >
                {t(`${w}.check`)}
              </button>
              <a
                href='https://webmaster.yandex.ru/'
                target='_blank'
                rel='noopener noreferrer'
                className='text-xs font-medium underline underline-offset-2'
              >
                {t(`${w}.open`)}
              </a>
            </span>
          </li>
        ))}
      </ol>
    </section>
  );
}
