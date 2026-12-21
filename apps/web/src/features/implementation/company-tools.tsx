import {
  type BlockStatus,
  type CompanyTools,
  type ImplementationToolGroup,
  type ImplementationToolGroupView,
  type ImplementationToolStatus,
  type ImplementationToolView,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { type ReactNode, useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton, TextField } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { orNull } from '../../lib/autosave';
import { LifecycleSummary } from '../analytics/customer-lifecycle';
import { StatusPill } from '../starting-point/status-pill';
import { revealExecutor } from './executor-reveal';
import { companyToolsQuery } from './company-tools-model';

const k = 'implementation.tools';
const STAGES = ['aware', 'appeal', 'ask', 'act', 'advocate'] as const;

/** Pill colours only; the label is the tool status itself. */
const PILL: Record<ImplementationToolStatus, BlockStatus> = {
  no_implementation: 'not_started',
  not_started: 'not_started',
  ready: 'ready',
  not_needed: 'not_required',
};

/** The groups that live in «Контент-план · Компания»: «Блог / SEO-статья» under the plan, the others docked under a
 * planned activity («Открыть инструмент»). The rest stay in «Рекомендации по работе с инструментами». */
const PLAN_GROUPS: readonly ImplementationToolGroup[] = [
  'pr',
  'article',
  'cart',
  'email',
  'loyalty',
];

/** One group «… · Инструменты реализации» with its tool cards (and, for the blog, «Блог · Компания»). */
export function ToolGroup({
  projectId,
  group,
  open,
  children,
}: {
  projectId: string;
  group: ImplementationToolGroupView;
  open?: boolean;
  children?: ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference={`tool-group:${group.group}`}
      open={open}
      className='rounded-lg border border-line'
      data-tool-group={group.group}
    >
      <summary className='cursor-pointer px-4 py-3 font-medium'>
        {t(`${k}.groupTitle`, { group: t(`${k}.groups.${group.group}`) })}
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-4 py-3'>
        {group.tools.map((tool) => (
          <ToolCard
            key={JSON.stringify([projectId, tool.tool])}
            projectId={projectId}
            tool={tool}
          />
        ))}
        {group.group === 'loyalty' && (
          <LifecycleSummary projectId={projectId} stage='advocate' />
        )}
        {children}
      </div>
    </RememberedDetails>
  );
}

/**
 * Company 5A tools (docs/domain/02-gates-3-5.md «Company 5A tools»): «Рекомендации по работе с инструментами» with
 * the tool groups that are not part of the content plan and the 5A stage explanations.
 */
export function CompanyToolsGuide({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(companyToolsQuery(projectId));
  return (
    <RememberedDetails
      id='g4-company-tools'
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='cursor-pointer px-5 py-4 text-sm font-medium'>
        {t(`${k}.guide`)}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-5 py-4 text-sm'>
        {query.isPending && <Skeleton className='h-24' />}
        {query.isError && (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        )}
        {query.data?.groups
          .filter((g) => !PLAN_GROUPS.includes(g.group))
          .map((g) => (
            <ToolGroup key={g.group} projectId={projectId} group={g} />
          ))}
        {STAGES.map((stage) => (
          <p key={stage} className='text-ink-muted'>
            {t(`${k}.stages.${stage}`)}
          </p>
        ))}
      </div>
    </RememberedDetails>
  );
}

function ToolCard({
  projectId,
  tool,
}: {
  projectId: string;
  tool: ImplementationToolView;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const base = `${k}.items.${tool.tool}`;
  const [draft, setDraft] = useState<{ value: string } | null>(null);
  const pending = useRef<{
    timer: ReturnType<typeof setTimeout>;
    commit: () => void;
  } | null>(null);
  const toolsKey = companyToolsQuery(projectId).queryKey;
  const save = useMutation({
    scope: { id: JSON.stringify(toolsKey) },
    mutationFn: (service: string | null) =>
      unwrap(
        api.PUT('/api/projects/{id}/implementation/tools/service', {
          params: { path: { id: projectId } },
          body: { tool: tool.tool, service },
        }),
      ),
    onSuccess: (next: CompanyTools) => qc.setQueryData(toolsKey, next),
  });

  // Moving away from the card within the app still saves the latest edit.
  useEffect(
    () => () => {
      const queued = pending.current;
      if (queued) {
        clearTimeout(queued.timer);
        queued.commit();
      }
    },
    [],
  );

  const change = (value: string) => {
    const next = { value };
    setDraft(next);
    clearTimeout(pending.current?.timer);
    const commit = () => {
      pending.current = null;
      save.mutate(orNull(value), {
        onSuccess: () =>
          setDraft((current) => (current === next ? null : current)),
      });
    };
    pending.current = { timer: setTimeout(commit, 500), commit };
  };
  const value = draft?.value ?? tool.service ?? '';
  const service = value.trim() || t(`${base}.service`);
  const note = t(`${base}.note`, { defaultValue: '' });
  return (
    <article
      id={`g4-tool-${tool.tool}`}
      className='rounded-lg border border-line px-4 py-3'
      data-tool={tool.tool}
    >
      <div className='flex flex-wrap items-start gap-2'>
        <div className='flex min-w-0 flex-1 flex-col gap-0.5'>
          <span className='font-medium'>
            {t(`${k}.cardTitle`, { title: t(`${base}.title`), service })}
          </span>
          <span className='text-xs text-ink-muted'>{service}</span>
          {note && <span className='text-xs text-ink-faint'>{note}</span>}
        </div>
        <StatusPill
          status={PILL[tool.status]}
          label={t(`${k}.status.${tool.status}`)}
        />
      </div>
      {tool.tool === 'articles_cases' && (
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId, gateSlug: 'starting-point' }}
          onClick={() => revealExecutor(t(`${k}.portfolioPage`))}
          className='mt-3 inline-block rounded-md border border-line px-3 py-1 text-xs font-medium'
        >
          {t(`${k}.openExecutor`)}
        </Link>
      )}
      {tool.choose_service && (
        <TextField
          className='mt-3'
          label={t(`${k}.service`)}
          data-field='service'
          placeholder={t(`${k}.servicePlaceholder`)}
          value={value}
          maxLength={200}
          onChange={(e) => change(e.target.value)}
          error={
            save.isError
              ? errorMessage(save.error, t('errors.generic'))
              : undefined
          }
        />
      )}
    </article>
  );
}
