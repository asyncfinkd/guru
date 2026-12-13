import {
  ApiError,
  type LegalModel,
  type MarketingSystem,
  type RowSource,
  type ToolStatus,
  unwrap,
} from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link, useParams } from '@tanstack/react-router';
import { Fragment, type ReactNode, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Button } from '../../components/ui';
import { api, errorMessage, gatesQuery, marketingQuery } from '../../lib/api';
import {
  isConflict,
  orNull,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { type PlatformDoc, PlatformSection } from './platform';
import { SegmentationSkeleton } from './skeletons';

type Infra = MarketingSystem['infra'][number];
type Channel = MarketingSystem['channels'][number];
type Doc = { platform: PlatformDoc; infra: Infra[]; channels: Channel[] };

const docOf = (m: MarketingSystem): Doc => {
  const { hub_name, fixed, categories, products, pages, legal, intents } =
    m.platform;
  return {
    platform: { hub_name, fixed, categories, products, pages, legal, intents },
    infra: m.infra,
    channels: m.channels,
  };
};

/** Take the server's visibility and source links (they depend on every row's status). */
const withView = (d: Doc, m: MarketingSystem): Doc =>
  d.infra.length === m.infra.length && d.channels.length === m.channels.length
    ? {
        ...d,
        infra: d.infra.map((r, i) => ({
          ...r,
          visible: m.infra[i]!.visible,
          source: m.infra[i]!.source,
        })),
        channels: d.channels.map((r, i) => ({
          ...r,
          visible: m.channels[i]!.visible,
          source: m.channels[i]!.source,
        })),
      }
    : d;

const STATUSES = [
  'works',
  'needs_improvement',
  'broken',
  'missing',
  'not_needed',
] as const;

const cell = 'border-b border-line px-2 py-1.5 align-middle';
const input =
  'w-full min-w-24 rounded-md border border-line bg-surface px-2 py-1 text-sm';

/** Gate 0 «Текущее состояние маркетинговой системы · Компания» (docs/domain/01-gates-0-2.md). */
export function MarketingSystemBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(marketingQuery(projectId));
  if (query.isError)
    return <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>;
  if (!query.data) return <SegmentationSkeleton />;
  return <MarketingForm projectId={projectId} initial={query.data} />;
}

function MarketingForm({
  projectId,
  initial,
}: {
  projectId: string;
  initial: MarketingSystem;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [doc, setDoc] = useState<Doc>(() => docOf(initial));
  const [legalModel, setLegalModel] = useState<LegalModel>(
    initial.platform.legal_model,
  );
  const [pageIntents, setPageIntents] = useState(initial.platform.page_intents);
  const [error, setError] = useState<unknown>(null);
  const version = useRef(initial.version);
  const [initialSnapshot] = useState(() => JSON.stringify(docOf(initial)));
  const saved = useRef(initialSnapshot);

  const persist = (next: Doc) => {
    setDoc(next);
    const json = JSON.stringify(next);
    if (json === saved.current) return;
    saved.current = json;
    void serial(async () => {
      setError(null);
      try {
        const saved = await unwrap(
          api.PUT('/api/projects/{id}/marketing-system', {
            params: {
              path: { id: projectId },
              header: { 'If-Match': String(version.current) },
            },
            body: {
              platform: {
                ...next.platform,
                hub_name: orNull(next.platform.hub_name),
              },
              infra: next.infra.map((r) => ({
                key: r.key ?? null,
                name: r.key ? null : r.name,
                status: r.status ?? null,
                comment: orNull(r.comment ?? ''),
              })),
              channels: next.channels.map((r) =>
                r.key
                  ? { key: r.key, status: r.status ?? null }
                  : {
                      key: null,
                      channel: orNull(r.channel),
                      platform: orNull(r.platform),
                      kind: orNull(r.kind),
                      materials: orNull(r.materials),
                      status: r.status ?? null,
                    },
              ),
            },
          }),
        );
        version.current = saved.version;
        setLegalModel(saved.platform.legal_model);
        setPageIntents(saved.platform.page_intents);
        setDoc((d) => withView(d, saved));
      } catch (err) {
        if (isConflict(err) && err instanceof ApiError) {
          const current = (
            err.body?.error.details as { current?: MarketingSystem } | undefined
          )?.current;
          if (current) {
            version.current = current.version;
            saved.current = JSON.stringify(docOf(current));
            setDoc(docOf(current));
            setLegalModel(current.platform.legal_model);
            setPageIntents(current.platform.page_intents);
          }
        }
        setError(err);
      }
      await invalidate();
    });
  };

  const setInfra = (i: number, patch: Partial<Infra>, save: boolean) => {
    const next = {
      ...doc,
      infra: doc.infra.map((r, j) => (j === i ? { ...r, ...patch } : r)),
    };
    if (save) persist(next);
    else setDoc(next);
  };
  const setChannel = (i: number, patch: Partial<Channel>, save: boolean) => {
    const next = {
      ...doc,
      channels: doc.channels.map((r, j) => (j === i ? { ...r, ...patch } : r)),
    };
    if (save) persist(next);
    else setDoc(next);
  };
  const addTool = () => {
    const name = window.prompt(t('startingPoint.marketing.toolPrompt'))?.trim();
    if (!name) return;
    persist({
      ...doc,
      infra: [
        ...doc.infra,
        {
          key: null,
          name,
          hint: null,
          group: null,
          status: null,
          comment: null,
          platform: '',
          role: '',
          visible: true,
          source: null,
        },
      ],
    });
  };
  const addChannel = () =>
    persist({
      ...doc,
      channels: [
        ...doc.channels,
        {
          key: null,
          channel: '',
          platform: '',
          kind: '',
          materials: '',
          status: null,
          visible: true,
          source: null,
        },
      ],
    });

  return (
    <div className='flex flex-col gap-6'>
      {!!error && (
        <Alert>
          {isConflict(error)
            ? t('startingPoint.marketing.conflict')
            : errorMessage(error, t('errors.generic'))}
        </Alert>
      )}

      <PlatformSection
        projectId={projectId}
        value={doc.platform}
        model={legalModel}
        intents={pageIntents}
        onChange={(platform, save) =>
          save ? persist({ ...doc, platform }) : setDoc({ ...doc, platform })
        }
        onCommit={() => persist(doc)}
      />

      <SystemTable
        section='infra'
        rows={doc.infra.map((r, i) => ({
          index: i,
          visible: r.visible,
          source: r.source,
          status: r.status,
          group: r.group ?? '',
          name: r.name,
          nameTitle: r.key === 'crm' ? '' : (r.comment ?? ''),
          custom: !r.key,
          platform:
            r.key === 'crm' ? (
              <EditCell
                value={r.comment ?? ''}
                placeholder={t('startingPoint.marketing.crmPlaceholder')}
                onChange={(comment) => setInfra(i, { comment }, false)}
                onBlur={() => persist(doc)}
              />
            ) : (
              r.platform || '—'
            ),
          role: r.role,
          roleTitle: r.hint ?? '',
        }))}
        onStatus={(i, status) => setInfra(i, { status }, true)}
        onRemove={(i) =>
          persist({ ...doc, infra: doc.infra.filter((_, j) => j !== i) })
        }
        onAdd={addTool}
      />

      <SystemTable
        section='channels'
        rows={doc.channels.map((r, i) => {
          const edit = (
            field: 'kind' | 'platform' | 'channel',
            placeholder: string,
          ) => (
            <EditCell
              value={r[field]}
              placeholder={t(`startingPoint.marketing.${placeholder}`)}
              onChange={(v) => setChannel(i, { [field]: v }, false)}
              onBlur={() => persist(doc)}
            />
          );
          return {
            index: i,
            visible: r.visible,
            source: r.source,
            status: r.status,
            group: r.channel,
            name: r.kind || r.platform || r.channel,
            nameCell: r.key ? undefined : edit('kind', 'channelName'),
            nameTitle: '',
            custom: !r.key,
            platform: r.key ? r.platform || '—' : edit('platform', 'platform'),
            role: r.channel,
            roleCell: r.key ? undefined : edit('channel', 'role'),
            roleTitle: r.materials,
          };
        })}
        onStatus={(i, status) => setChannel(i, { status }, true)}
        onRemove={(i) =>
          persist({ ...doc, channels: doc.channels.filter((_, j) => j !== i) })
        }
        onAdd={addChannel}
      />
    </div>
  );
}

type SystemRow = {
  index: number;
  visible: boolean;
  source?: RowSource | null;
  status?: ToolStatus | null;
  group: string;
  name: string;
  nameCell?: ReactNode;
  nameTitle: string;
  custom: boolean;
  platform: ReactNode;
  role: string;
  roleCell?: ReactNode;
  roleTitle: string;
};

function EditCell(props: {
  value: string;
  placeholder: string;
  onChange: (v: string) => void;
  onBlur: () => void;
}) {
  return (
    <input
      aria-label={props.placeholder}
      placeholder={props.placeholder}
      value={props.value}
      onChange={(e) => props.onChange(e.target.value)}
      onBlur={props.onBlur}
      className={input}
    />
  );
}

const statusTone: Record<ToolStatus | 'unselected', string> = {
  works: 'border-status-ready/40 bg-status-ready/10 text-status-ready',
  needs_improvement: 'border-status-work/40 bg-status-work/10 text-status-work',
  broken: 'border-status-problem/40 bg-status-problem/10 text-status-problem',
  missing: 'border-status-problem/40 bg-status-problem/10 text-status-problem',
  not_needed: 'border-line bg-canvas text-ink-muted',
  unselected: 'border-line bg-surface text-ink-muted',
};

/** «Инфраструктура · Компания» / «Каналы · Компания»: used rows first, switched-off ones under «Неиспользуемые инструменты». */
function SystemTable(props: {
  section: 'infra' | 'channels';
  rows: SystemRow[];
  onStatus: (index: number, status: ToolStatus | null) => void;
  onRemove: (index: number) => void;
  onAdd: () => void;
}) {
  const { t } = useTranslation();
  const { projectId } = useParams({ strict: false });
  const gates = useQuery(gatesQuery);
  const shown = props.rows.filter((r) => r.visible);
  const hidden = props.rows.filter((r) => !r.visible);
  const working = shown.filter((r) => r.status === 'works').length;
  const k = `startingPoint.marketing.${props.section}`;

  const sourceCell = (r: SystemRow) => {
    const gate = r.source && gates.data?.find((g) => g.slug === r.source?.gate);
    if (!r.source || !gate || !projectId)
      return (
        <span
          className='text-ink-faint'
          title={t('startingPoint.marketing.noSource')}
        >
          —
        </span>
      );
    const title = t('startingPoint.marketing.openSource', {
      n: gate.display_number,
      label: r.source.label,
    });
    return (
      <Link
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: gate.slug }}
        title={title}
        aria-label={title}
        className='whitespace-nowrap rounded-md border border-line px-2 py-0.5 text-xs font-medium text-ink-muted hover:bg-canvas hover:text-ink'
      >
        {t('startingPoint.marketing.sourceButton', { n: gate.display_number })}
      </Link>
    );
  };

  const table = (rows: SystemRow[]) => {
    let previous = '';
    return (
      <div className='overflow-x-auto'>
        <table className='w-full min-w-[640px] table-fixed border-collapse text-left text-sm'>
          <colgroup>
            <col className='w-[26%]' />
            <col className='w-[20%]' />
            <col className='w-[22%]' />
            <col className='w-[18%]' />
            <col className='w-[14%]' />
          </colgroup>
          <thead className='text-xs uppercase tracking-wide text-ink-muted'>
            <tr>
              <th scope='col' className={cell}>
                {t('startingPoint.marketing.element')}
              </th>
              <th scope='col' className={cell}>
                {t('startingPoint.marketing.platform')}
              </th>
              <th scope='col' className={cell}>
                {t('startingPoint.marketing.role')}
              </th>
              <th scope='col' className={cell}>
                {t('startingPoint.marketing.status')}
              </th>
              <th scope='col' className={cell}>
                {t('startingPoint.marketing.source')}
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => {
              const group = r.group && r.group !== previous ? r.group : null;
              previous = r.group;
              const tone = statusTone[r.status ?? 'unselected'];
              return (
                <Fragment key={r.index}>
                  {group && (
                    <tr>
                      <td
                        colSpan={5}
                        className='px-2 pt-3 pb-1 text-xs font-semibold uppercase tracking-wide text-ink-muted'
                      >
                        {group}
                      </td>
                    </tr>
                  )}
                  <tr>
                    <td className={`${cell} font-medium`}>
                      {r.nameCell ?? (
                        <span title={r.nameTitle}>{r.name || '—'}</span>
                      )}
                    </td>
                    <td className={cell}>{r.platform}</td>
                    <td className={cell}>
                      {r.roleCell ?? (
                        <span title={r.roleTitle}>{r.role || '—'}</span>
                      )}
                    </td>
                    <td className={cell}>
                      <select
                        aria-label={t('startingPoint.marketing.statusOf', {
                          name: r.name || t('startingPoint.marketing.element'),
                        })}
                        value={r.status ?? ''}
                        onChange={(e) =>
                          props.onStatus(
                            r.index,
                            (e.target.value || null) as ToolStatus | null,
                          )
                        }
                        className={`w-full rounded-full border px-2 py-1 text-xs font-medium ${tone}`}
                      >
                        <option value=''>
                          {t('startingPoint.marketing.statuses.choose')}
                        </option>
                        {STATUSES.map((s) => (
                          <option key={s} value={s}>
                            {t(`startingPoint.marketing.statuses.${s}`)}
                          </option>
                        ))}
                      </select>
                    </td>
                    <td className={cell}>
                      <div className='flex items-center gap-1'>
                        {sourceCell(r)}
                        {r.custom && (
                          <Button
                            variant='ghost'
                            className='!h-7 !px-2'
                            title={t('startingPoint.marketing.remove')}
                            aria-label={t(
                              'startingPoint.marketing.removeNamed',
                              {
                                name:
                                  r.name ||
                                  t('startingPoint.marketing.element'),
                              },
                            )}
                            onClick={() => props.onRemove(r.index)}
                          >
                            ×
                          </Button>
                        )}
                      </div>
                    </td>
                  </tr>
                </Fragment>
              );
            })}
          </tbody>
        </table>
      </div>
    );
  };

  return (
    <section className='flex flex-col gap-2'>
      <div className='flex items-start justify-between gap-3'>
        <div>
          <strong className='text-sm'>{t(`${k}Title`)}</strong>
          <p className='mt-1 text-xs text-ink-muted'>{t(`${k}Hint`)}</p>
        </div>
        <span className='shrink-0 text-xs text-ink-muted'>
          {t('startingPoint.marketing.working', {
            count: working,
            total: shown.length,
          })}
        </span>
      </div>
      {shown.length > 0 && table(shown)}
      {hidden.length > 0 && (
        <RememberedDetails preference='marketing:SystemTable'>
          <summary className='cursor-pointer text-xs font-medium text-ink-muted'>
            {t('startingPoint.marketing.unused', { count: hidden.length })}
          </summary>
          {table(hidden)}
        </RememberedDetails>
      )}
      <div>
        <Button variant='secondary' className='!h-8' onClick={props.onAdd}>
          {t(`${k}Add`)}
        </Button>
      </div>
    </section>
  );
}
