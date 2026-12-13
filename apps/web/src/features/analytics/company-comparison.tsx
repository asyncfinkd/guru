import {
  ApiError,
  type CompanyComparison,
  type ComparisonCompetitor,
  type ComparisonPhrase,
  type CompetitorField,
  type CompetitorKind,
  unwrap,
} from '@guru/api-client';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { type FormEvent, type ReactNode, useEffect, useState } from 'react';
import { Trans, useTranslation } from 'react-i18next';

import {
  Disclosure as RememberedDetails,
  useRememberedDisclosure,
} from '../../components/disclosure';
import { Alert, Button, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { reveal } from '../gates/sidebar-anchors';
import { useSerial } from '../../lib/autosave';
import { jump } from '../starting-point/company-foundation-model';
import { validationField } from '../starting-point/field-error';
import { LazyDetails } from '../starting-point/lazy-details';
import { StatusPill } from '../starting-point/status-pill';
import {
  canLeave,
  cell,
  columns,
  companies,
  type CompaniesView,
  companiesDefault,
  currentPhrase,
  guideOrder,
  nextPhrase,
  pageOptions,
  phraseProgress,
  queries,
  type QueriesView,
  queriesDefault,
  sortCompanies,
  sortQueries,
  yandexOrder,
} from './comparison-view';
import { useDemandSort } from './demand-sort';
import { companyComparisonQuery } from './company-comparison-model';

const COMPARISON_ANCHOR = 'analytics-company-comparison';
const RELEVANCE_ANCHOR = 'analytics-company-comparison-relevance';
const KINDS: CompetitorKind[] = ['close', 'far', 'neighbor'];

/** Same rule as the server, for the form's live hints only (docs «Domain normalization»). */
function looksLikeDomain(value: string): string {
  const raw = value.trim().replace(/^https?:\/\//i, '');
  const host = (raw.split(/[/?#]/, 1)[0] ?? '')
    .replace(/:\d+$/, '')
    .replace(/\.$/, '')
    .toLowerCase();
  return host.includes('.') ? host.replace(/^www\./, '') : '';
}

const copyText = async (text: string) => navigator.clipboard.writeText(text);

function findComparisonCompetitor(
  domain: string,
  competitors: ComparisonCompetitor[],
) {
  const host = looksLikeDomain(domain);
  if (!host) return undefined;
  return competitors.find(
    (competitor) =>
      (competitor.site_domain || looksLikeDomain(competitor.domain)) === host,
  );
}

type CompetitorDraft = {
  domain: string;
  title: string;
  name: string;
  kind: CompetitorKind | '';
};

function useComparisonWrites(projectId: string) {
  const { t } = useTranslation();
  const k = 'analytics.comparison';
  const queryClient = useQueryClient();
  const serial = useSerial();
  const [error, setError] = useState<unknown>(null);
  const apply = (next: CompanyComparison) => {
    queryClient.setQueryData(companyComparisonQuery(projectId).queryKey, next);
    void queryClient.invalidateQueries({
      queryKey: ['project', projectId],
      predicate: (q) =>
        q.queryKey[2] !== 'company-comparison' &&
        q.queryKey[2] !== 'company-demand',
    });
  };
  /** Every write answers with the whole block. */
  const run = (task: () => Promise<CompanyComparison>) =>
    serial(async () => {
      setError(null);
      try {
        apply(await task());
        return true;
      } catch (e) {
        setError(e);
        return false;
      }
    }) as Promise<boolean>;
  const path = { params: { path: { id: projectId } } };
  const patch = (
    id: string,
    body: { field?: CompetitorField; value?: string; kind?: CompetitorKind },
  ) =>
    unwrap(
      api.PATCH(
        '/api/projects/{id}/company-comparison/competitors/{competitor_id}',
        {
          params: { path: { id: projectId, competitor_id: id } },
          body,
        },
      ),
    );
  const setFound = (competitorId: string, key: string, found: boolean) =>
    run(() =>
      unwrap(
        api.PUT('/api/projects/{id}/company-comparison/found', {
          ...path,
          body: { competitor_id: competitorId, key, found },
        }),
      ),
    );
  const setPhrase = (
    key: string,
    body: { relevance?: string; selected?: boolean },
  ) =>
    run(() =>
      unwrap(
        api.PUT('/api/projects/{id}/company-comparison/phrase', {
          ...path,
          body: { key, ...body },
        }),
      ),
    );
  const remove = (c: ComparisonCompetitor) => {
    const name = c.name || c.domain || t(`${k}.matches.competitorFallback`);
    if (!window.confirm(t(`${k}.matches.removeConfirm`, { name }))) return;
    void run(() =>
      unwrap(
        api.POST(
          '/api/projects/{id}/company-comparison/competitors/{competitor_id}/remove',
          {
            params: { path: { id: projectId, competitor_id: c.id } },
          },
        ),
      ),
    );
  };

  return {
    apply,
    run,
    path,
    patch,
    setFound,
    setPhrase,
    remove,
    error,
    setError,
    serial,
  };
}

function comparisonGuideActions({
  ordered,
  phrase,
  formTyped,
  path,
  run,
  setChosen,
  setNotice,
  t,
}: {
  ordered: ComparisonPhrase[];
  phrase: ComparisonPhrase | null | undefined;
  formTyped: boolean;
  path: { params: { path: { id: string } } };
  run: (task: () => Promise<CompanyComparison>) => Promise<boolean>;
  setChosen: (key: string) => void;
  setNotice: (message: string) => void;
  t: ReturnType<typeof useTranslation>['t'];
}) {
  const k = 'analytics.comparison';
  const goTo = (key: string, guard: 'form' | 'search') => {
    const blocker = guideNavigationBlocker(guard, formTyped, phrase, key);
    if (blocker) return setNotice(t(`${k}.guide.${blocker}`));
    setChosen(key);
    setNotice('');
  };

  const finish = () => {
    if (!phrase) return;
    if (formTyped) return setNotice(t(`${k}.guide.formFirst`));
    void run(() =>
      unwrap(
        api.POST('/api/projects/{id}/company-comparison/finish', {
          ...path,
          body: { key: phrase.key },
        }),
      ),
    ).then((ok) => ok && setNotice(t(`${k}.guide.finishedNotice`)));
  };
  const next = () => {
    if (!phrase || !canLeave(phrase))
      return setNotice(t(`${k}.guide.nextBlocked`));
    const n = nextPhrase(ordered, phrase.key);
    if (n) setChosen(n.key);
    setNotice('');
  };

  return { goTo, finish, next };
}

function guideNavigationBlocker(
  guard: 'form' | 'search',
  formTyped: boolean,
  phrase: ComparisonPhrase | undefined | null,
  key: string,
) {
  if (guard === 'form' && formTyped) return 'formFirst';
  if (guard === 'search' && phrase && key !== phrase.key && !canLeave(phrase))
    return 'leaveFirst';
  return null;
}

/** Gate 1 «Сравнение проектов · Компания» (docs/domain/01-gates-0-2.md «Сравнение проектов · Компания»). */
export function CompanyComparisonBlock({
  projectId,
  unratedRequest = 0,
}: {
  projectId: string;
  unratedRequest?: number;
}) {
  const { t } = useTranslation();
  const { data } = useQuery(companyComparisonQuery(projectId));
  const k = 'analytics.comparison';
  useEffect(() => {
    if (unratedRequest)
      reveal({ id: RELEVANCE_ANCHOR, parent: COMPARISON_ANCHOR });
  }, [unratedRequest]);
  return (
    <LazyDetails
      id={COMPARISON_ANCHOR}
      storageKey={`${projectId}:analytics:company-comparison`}
      className='rounded-xl border border-line bg-surface'
      bodyClassName='border-t border-line px-5 py-4'
      summary={
        <summary className='flex cursor-pointer flex-col gap-0.5 px-5 py-4'>
          <span className='text-sm font-medium'>
            {t('analytics.blocks.company-comparison')}
          </span>
          {data && (
            <small className='text-xs text-ink-muted'>
              {t(`${k}.scope`, { name: data.own.name })} ·{' '}
              {t(`${k}.columnsCount`, { count: data.competitors.length })}
            </small>
          )}
          <small className='text-xs text-ink-muted'>{t(`${k}.hint`)}</small>
          {data && (
            <>
              <span className='flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-ink-muted'>
                {t(`${k}.summaryCompetitors`)}
                {data.total > 0 && (
                  <>
                    <span>
                      ·{' '}
                      {t(`${k}.answers`, {
                        filled: data.filled,
                        total: data.total,
                      })}
                    </span>
                    <StatusPill status={data.status} />
                  </>
                )}
              </span>
              <small className='text-xs text-ink-muted'>
                {t(`${k}.summaryQueries`, {
                  progress: t(
                    `${k}.guide.processedText`,
                    phraseProgress(data.phrases),
                  ),
                })}
              </small>
            </>
          )}
        </summary>
      }
    >
      <CompanyComparisonEditor
        projectId={projectId}
        unratedRequest={unratedRequest}
      />
    </LazyDetails>
  );
}

function CompanyComparisonEditor({
  projectId,
  unratedRequest,
}: {
  projectId: string;
  unratedRequest: number;
}) {
  const { t } = useTranslation();
  const comparison = useQuery(companyComparisonQuery(projectId));
  const [chosen, setChosen] = useState<string | null>(null);
  const [demandSort] = useDemandSort(projectId);
  const [notice, setNotice] = useState('');
  const {
    apply,
    run,
    path,
    patch,
    setFound,
    setPhrase,
    remove,
    error,
    setError,
    serial,
  } = useComparisonWrites(projectId);
  const [formOpen, setFormOpen] = useState(false);
  const [form, setForm] = useState<CompetitorDraft>({
    domain: '',
    title: '',
    name: '',
    kind: '',
  });
  const [formError, setFormError] = useState('');

  if (comparison.isError)
    return <Alert>{errorMessage(comparison.error, t('errors.generic'))}</Alert>;
  if (!comparison.data) return <Skeleton className='h-40 w-full' />;
  const data = comparison.data;
  const k = 'analytics.comparison';

  const ordered = guideOrder(data.phrases, demandSort);
  const phrase = currentPhrase(ordered, chosen);
  const formTyped =
    formOpen && [form.domain, form.title, form.name].some((v) => v.trim());
  const { goTo, finish, next } = comparisonGuideActions({
    ordered,
    phrase,
    formTyped,
    path,
    run,
    setChosen,
    setNotice,
    t,
  });

  const existing = findComparisonCompetitor(form.domain, data.competitors);
  const existingMarked =
    !!existing && !!phrase && existing.found.includes(phrase.key);
  const resetForm = () => {
    setForm({ domain: '', title: '', name: '', kind: '' });
    setFormError('');
    setFormOpen(false);
  };
  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (!phrase) return;
    void serial(async () => {
      setFormError('');
      try {
        const r = await unwrap(
          api.POST('/api/projects/{id}/company-comparison/competitors', {
            ...path,
            body: {
              key: phrase.key,
              domain: form.domain,
              name: form.name,
              title: form.title,
              kind: form.kind || null,
            },
          }),
        );
        apply(r.comparison);
        resetForm();
        setNotice(
          t(
            `${k}.form.${r.outcome === 'added' ? 'added' : r.outcome === 'marked' ? 'marked' : 'alreadyNotice'}`,
          ),
        );
      } catch (err) {
        if (err instanceof ApiError && validationField(err))
          setFormError(errorMessage(err, t('errors.generic')));
        else setError(err);
      }
    });
  };

  const typeLabel = (kind: CompetitorKind | null | undefined) =>
    t(`${k}.types.${kind ?? 'none'}`);

  return (
    <div className='flex flex-col gap-4 text-sm'>
      <h3 className='font-medium'>{t(`${k}.title`)}</h3>
      {error != null && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}

      {/* «Поисковый запрос» */}
      <section className='flex flex-col gap-3 rounded-lg border border-line p-4'>
        {!phrase ? (
          <>
            <strong>{t(`${k}.guide.title`)}</strong>
            <p className='text-ink-muted'>{t(`${k}.guide.noPhrases`)}</p>
            <button
              type='button'
              className='self-start text-xs font-medium text-brand hover:underline'
              onClick={() => jump('keyword-foundation')}
            >
              {t(`${k}.guide.openFoundation`)}
            </button>
          </>
        ) : (
          <>
            <div className='flex flex-wrap items-center justify-between gap-2'>
              <strong>{t(`${k}.guide.title`)}</strong>
              <QueryNavigator
                phrases={ordered}
                current={phrase}
                onPick={(key) => goTo(key, 'form')}
              />
            </div>
            <p className='text-xs text-ink-muted'>{t(`${k}.guide.text`)}</p>
            <div className='flex flex-col'>
              <strong className='text-base'>{phrase.value}</strong>
              <small className='text-xs text-ink-muted'>
                <Frequency value={phrase.frequency} />
              </small>
            </div>
            <ComparisonGuideActions
              formOpen={formOpen}
              setFormOpen={setFormOpen}
              k={k}
              phrase={phrase}
              finish={finish}
              data={data}
              next={next}
            />

            {formOpen && (
              <CompetitorAddForm
                submit={submit}
                k={k}
                form={form}
                setForm={setForm}
                setFormError={setFormError}
                existing={existing}
                existingMarked={existingMarked}
                formError={formError}
                resetForm={resetForm}
              />
            )}

            <ComparisonPhraseResult phrase={phrase} setPhrase={setPhrase} />
          </>
        )}
        {notice && (
          <small role='status' className='text-xs font-medium'>
            {notice}
          </small>
        )}

        <CompaniesDisclosure
          data={data}
          typeLabel={typeLabel}
          onPhrase={(key) => goTo(key, 'search')}
        />
        <QueriesDisclosure
          key={unratedRequest}
          initiallyUnrated={unratedRequest > 0}
          data={data}
          typeLabel={typeLabel}
          onPhrase={(key) => goTo(key, 'search')}
        />
        {phrase && (
          <Matches
            data={data}
            phrase={phrase}
            typeLabel={typeLabel}
            onFound={(c, key, v) => void setFound(c.id, key, v)}
            onKind={(c, kind) => void run(() => patch(c.id, { kind }))}
            onField={(c, field, value) =>
              run(() => patch(c.id, { field, value }))
            }
            onRemove={remove}
          />
        )}
      </section>

      <Columns
        data={data}
        typeLabel={typeLabel}
        onPick={(p) => void setPhrase(p.key, { selected: !p.selected })}
        onRelevance={(p, v) => void setPhrase(p.key, { relevance: v })}
        onField={(c, field, value) => run(() => patch(c.id, { field, value }))}
        onRemove={remove}
      />
    </div>
  );
}

function ComparisonPhraseResult({
  phrase,
  setPhrase,
}: {
  phrase: ComparisonPhrase;
  setPhrase: (
    key: string,
    values: { relevance?: string; selected?: boolean },
  ) => Promise<boolean>;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison';
  const counts = phrase.counts;
  return (
    <>
      <div className='flex flex-wrap items-center gap-2'>
        {phrase.finished ? (
          <>
            <RelevanceSelect
              phrase={phrase}
              onChange={(v) => void setPhrase(phrase.key, { relevance: v })}
            />
            <Button
              variant='secondary'
              aria-pressed={phrase.selected}
              onClick={() =>
                void setPhrase(phrase.key, { selected: !phrase.selected })
              }
            >
              {phrase.selected ? t(`${k}.guide.hide`) : t(`${k}.guide.show`)}
            </Button>
          </>
        ) : (
          <small className='text-xs text-ink-muted'>
            {t(`${k}.guide.afterFinish`)}
          </small>
        )}
      </div>
      {phrase.finished && (
        <div role='status' className='flex flex-wrap gap-x-4 gap-y-1 text-xs'>
          <span>
            {t(`${k}.guide.found`)} <strong>{counts.total}</strong>
          </span>
          {KINDS.map((kind) => (
            <span key={kind}>
              {t(`${k}.types.${kind}`)} <strong>{counts[kind]}</strong>
            </span>
          ))}
          {counts.unclassified > 0 && (
            <span>
              {t(`${k}.types.unknown`)} <strong>{counts.unclassified}</strong>
            </span>
          )}
        </div>
      )}
      <small className='text-xs text-ink-muted'>
        {phrase.finished
          ? phrase.relevance
            ? t(`${k}.guide.ratedNote`)
            : t(`${k}.guide.rateNote`)
          : t(`${k}.guide.pendingNote`)}
      </small>{' '}
    </>
  );
}

function ComparisonGuideActions({
  formOpen,
  setFormOpen,
  k,
  phrase,
  finish,
  data,
  next,
}: {
  formOpen: boolean;
  setFormOpen: import('react').Dispatch<
    import('react').SetStateAction<boolean>
  >;
  k: string;
  phrase: ComparisonPhrase;
  finish: () => void;
  data: CompanyComparison;
  next: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap gap-2'>
      <Button
        variant='secondary'
        aria-expanded={formOpen}
        onClick={() => setFormOpen((o) => !o)}
      >
        {t(`${k}.guide.addCompetitor`)}
      </Button>
      <CopyButton text={phrase.value} />
      <Button variant='secondary' disabled={phrase.finished} onClick={finish}>
        {phrase.finished ? t(`${k}.guide.finished`) : t(`${k}.guide.finish`)}
      </Button>
      <Button
        variant='secondary'
        disabled={!canLeave(phrase) || data.phrases.length < 2}
        title={
          canLeave(phrase)
            ? t(`${k}.guide.nextReady`)
            : t(`${k}.guide.nextBlocked`)
        }
        onClick={next}
      >
        {t(`${k}.guide.next`)}
      </Button>
    </div>
  );
}

function CompetitorAddForm({
  submit,
  k,
  form,
  setForm,
  setFormError,
  existing,
  existingMarked,
  formError,
  resetForm,
}: {
  submit: (e: FormEvent) => void;
  k: string;
  form: CompetitorDraft;
  setForm: import('react').Dispatch<
    import('react').SetStateAction<CompetitorDraft>
  >;
  setFormError: import('react').Dispatch<
    import('react').SetStateAction<string>
  >;
  existing: ComparisonCompetitor | undefined;
  existingMarked: boolean;
  formError: string;
  resetForm: () => void;
}) {
  const { t } = useTranslation();
  return (
    <form
      className='flex flex-col gap-3 rounded-lg bg-canvas p-3'
      onSubmit={submit}
    >
      <CompetitorIdentityFields
        k={k}
        form={form}
        setForm={setForm}
        setFormError={setFormError}
        existing={existing}
        existingMarked={existingMarked}
      />
      {!existing && (
        <fieldset className='flex flex-col gap-2'>
          <legend className='mb-1 text-xs text-ink-muted'>
            {t(`${k}.form.type`)}
          </legend>
          <div className='grid gap-2 sm:grid-cols-3'>
            {KINDS.map((kind) => (
              <label
                key={kind}
                className='flex gap-2 rounded-lg border border-line p-2'
              >
                <input
                  type='radio'
                  name='kind'
                  checked={form.kind === kind}
                  onChange={() => setForm({ ...form, kind })}
                />
                <span className='flex flex-col'>
                  <b className='font-medium'>{t(`${k}.types.${kind}`)}</b>
                  <small className='text-xs text-ink-muted'>
                    {t(`${k}.types.${kind}Hint`)}
                  </small>
                </span>
              </label>
            ))}
          </div>
        </fieldset>
      )}
      {formError && (
        <small role='alert' className='text-xs text-danger'>
          {formError}
        </small>
      )}
      <div className='flex gap-2'>
        <Button type='submit' disabled={existingMarked}>
          {!existing
            ? t(`${k}.form.add`)
            : existingMarked
              ? t(`${k}.form.already`)
              : t(`${k}.form.mark`)}
        </Button>
        <Button variant='ghost' onClick={resetForm}>
          {t(`${k}.form.cancel`)}
        </Button>
      </div>
    </form>
  );
}

function CompetitorIdentityFields({
  k,
  form,
  setForm,
  setFormError,
  existing,
  existingMarked,
}: {
  k: string;
  form: CompetitorDraft;
  setForm: import('react').Dispatch<
    import('react').SetStateAction<CompetitorDraft>
  >;
  setFormError: import('react').Dispatch<
    import('react').SetStateAction<string>
  >;
  existing: ComparisonCompetitor | undefined;
  existingMarked: boolean;
}) {
  const { t } = useTranslation();
  return (
    <div className='grid gap-3 sm:grid-cols-3'>
      <Field label={t(`${k}.form.domain`)}>
        <input
          aria-label={t(`${k}.form.domain`)}
          className={inputClass}
          inputMode='url'
          required
          placeholder='example.ru'
          value={form.domain}
          onChange={(e) => {
            setForm({ ...form, domain: e.target.value });
            setFormError('');
          }}
        />
        <small className='text-xs text-ink-muted' aria-live='polite'>
          {!looksLikeDomain(form.domain) &&
          /^(?:https?:\/\/)?\d+\.?$/i.test(form.domain.trim())
            ? t(`${k}.form.digits`)
            : existing
              ? t(
                  existingMarked
                    ? `${k}.form.existingMarked`
                    : `${k}.form.existing`,
                  {
                    name: existing.name || existing.site_domain,
                  },
                )
              : ''}
        </small>
      </Field>
      {!existing && (
        <>
          <Field label={t(`${k}.form.title`)}>
            <input
              className={inputClass}
              placeholder={t(`${k}.form.titlePlaceholder`)}
              value={form.title}
              onChange={(e) => setForm({ ...form, title: e.target.value })}
            />
          </Field>
          <Field label={t(`${k}.form.name`)}>
            <input
              className={inputClass}
              autoComplete='organization'
              placeholder={t(`${k}.form.namePlaceholder`)}
              value={form.name}
              onChange={(e) => setForm({ ...form, name: e.target.value })}
            />
          </Field>
        </>
      )}
    </div>
  );
}

const inputClass =
  'h-10 w-full rounded-lg border border-line bg-surface px-3 text-sm text-ink';

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className='flex flex-col gap-1 text-xs text-ink-muted'>
      {label}
      {children}
    </label>
  );
}

function Frequency({ value }: { value?: number | null }) {
  const { t } = useTranslation();
  return value == null
    ? t('analytics.comparison.frequencyNone')
    : t('analytics.comparison.frequency', {
        value: value.toLocaleString('ru-RU'),
      });
}

function CopyButton({ text, small }: { text: string; small?: boolean }) {
  const { t } = useTranslation();
  const [state, setState] = useState('');
  return (
    <Button
      variant='secondary'
      className={small ? 'h-8 px-2 text-xs' : ''}
      onClick={() =>
        void copyText(text).then(
          () => setState(t('analytics.comparison.columns.copied')),
          () => setState(t('analytics.comparison.columns.copyFailed')),
        )
      }
      onBlur={() => setState('')}
    >
      {state || t('analytics.comparison.copy')}
    </Button>
  );
}

function RelevanceSelect({
  phrase,
  onChange,
}: {
  phrase: ComparisonPhrase;
  onChange: (value: string) => void;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison.relevance';
  return (
    <label className='flex items-center gap-2 text-xs text-ink-muted'>
      {t(`${k}.label`)}
      <select
        className='h-9 rounded-lg border border-line bg-surface px-2 text-sm text-ink'
        aria-label={`${t(`${k}.label`)} ${phrase.value}`}
        value={phrase.relevance ?? ''}
        onChange={(e) => onChange(e.target.value)}
      >
        <option value=''>{t(`${k}.none`)}</option>
        <option value='high'>{t(`${k}.high`)}</option>
        <option value='medium'>{t(`${k}.medium`)}</option>
        <option value='low'>{t(`${k}.low`)}</option>
      </select>
    </label>
  );
}

function QueryNavigator({
  phrases,
  current,
  onPick,
}: {
  phrases: ComparisonPhrase[];
  current: ComparisonPhrase;
  onPick: (key: string) => void;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison.guide';
  const [open, setOpen] = useState(false);
  const { processed, total } = phraseProgress(phrases);
  const index = phrases.findIndex((p) => p.key === current.key) + 1;
  return (
    <div className='relative'>
      <button
        type='button'
        className='flex items-center gap-3 rounded-lg border border-line px-3 py-1.5 text-xs'
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
        onKeyDown={(e) => e.key === 'Escape' && setOpen(false)}
      >
        <span>
          <Trans
            i18nKey={`${k}.processed`}
            values={{ processed, total }}
            components={{ strong: <strong /> }}
          />
        </span>
        <span className='text-ink-muted'>
          {t(`${k}.position`, { index, total })}
        </span>
        <span
          className='h-1.5 w-16 overflow-hidden rounded-full bg-canvas'
          aria-hidden
        >
          <span
            className='block h-full bg-brand'
            style={{
              width: `${total ? (processed / total) * 100 : 0}%`,
            }}
          />
        </span>
      </button>
      {open && (
        <div className='absolute right-0 z-20 mt-1 max-h-80 w-96 overflow-y-auto rounded-lg border border-line bg-surface p-1 shadow-lg'>
          {phrases.map((p, i) => (
            <button
              key={p.key}
              type='button'
              aria-current={p.key === current.key}
              className={`flex w-full flex-col gap-1 rounded-md px-3 py-2 text-left text-xs hover:bg-canvas ${p.key === current.key ? 'bg-canvas' : ''}`}
              onClick={() => {
                setOpen(false);
                onPick(p.key);
              }}
            >
              <span className='flex items-center gap-2'>
                <span className='text-ink-muted'>{i + 1}</span>
                <strong className='flex-1 text-sm'>{p.value}</strong>
                <small className='text-ink-muted'>
                  {p.processed ? t(`${k}.navProcessed`) : t(`${k}.navPending`)}
                </small>
              </span>
              <span className='flex flex-wrap gap-x-3 text-ink-muted'>
                <span>{t(`${k}.navFound`, { count: p.counts.total })}</span>
                <span>{t(`${k}.navClose`, { count: p.counts.close })}</span>
                <span>{t(`${k}.navFar`, { count: p.counts.far })}</span>
                <span>
                  {t(`${k}.navNeighbor`, { count: p.counts.neighbor })}
                </span>
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

function Disclosure({
  title,
  count,
  children,
  id,
}: {
  title: string;
  count: number;
  children: ReactNode;
  id?: string;
}) {
  return (
    <RememberedDetails
      id={id}
      preference={`phrase-disclosure:${title}`}
      open
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {title} <span className='text-ink-muted'>· {count}</span>
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        {children}
      </div>
    </RememberedDetails>
  );
}

function Segmented({
  items,
}: {
  items: {
    key: string;
    label: string;
    pressed: boolean;
    onClick: () => void;
  }[];
}) {
  return (
    <div className='flex flex-wrap gap-1' role='group'>
      {items.map((x) => (
        <button
          key={x.key}
          type='button'
          aria-pressed={x.pressed}
          className={`rounded-full border px-3 py-1 text-xs ${x.pressed ? 'border-ink bg-ink text-surface' : 'border-line'}`}
          onClick={x.onClick}
        >
          {x.label}
        </button>
      ))}
    </div>
  );
}

function CompaniesDisclosure({
  data,
  typeLabel,
  onPhrase,
}: {
  data: CompanyComparison;
  typeLabel: (k: CompetitorKind | null | undefined) => string;
  onPhrase: (key: string) => void;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison.companies';
  const [view, setView] = useState<CompaniesView>(companiesDefault);
  const [expanded, setExpanded] = useRememberedDisclosure(
    'company-expanded-competitor',
    '',
  );
  const r = companies(data.phrases, data.competitors, typeLabel, view);
  const arrow = (sort: CompaniesView['sort']) =>
    view.sort === sort ? (view.direction === 'asc' ? ' ↑' : ' ↓') : '';
  const showTop = view.sort === 'found' && view.direction === 'desc';
  return (
    <>
      <Disclosure title={t(`${k}.title`)} count={data.competitors.length}>
        <p className='text-xs text-ink-muted'>{t(`${k}.hint`)}</p>
        <div className='flex flex-wrap items-center gap-2'>
          <input
            type='search'
            className={`${inputClass} h-9 w-64`}
            placeholder={t(`${k}.search`)}
            aria-label={t(`${k}.search`)}
            value={view.search}
            onChange={(e) => setView({ ...view, search: e.target.value })}
          />
          <Segmented
            items={[
              {
                key: '',
                label: t(`${k}.all`, { count: r.total }),
                pressed: !view.type,
                onClick: () => setView({ ...view, type: '' }),
              },
              ...r.types.map((x) => ({
                key: x.label,
                label: `${x.label} ${x.count}`,
                pressed: view.type === x.label,
                onClick: () => setView({ ...view, type: x.label }),
              })),
            ]}
          />
        </div>
        {(view.search.trim() || view.type) && (
          <div className='flex items-center gap-2 text-xs'>
            <strong>{t(`${k}.active`)}</strong>
            <button
              type='button'
              className='text-brand hover:underline'
              onClick={() => setView({ ...view, search: '', type: '' })}
            >
              {t(`${k}.reset`)}
            </button>
          </div>
        )}
        <div className='grid grid-cols-[2fr_1fr_1fr] gap-2 text-xs text-ink-muted'>
          <button
            type='button'
            className='text-left'
            onClick={() => setView(sortCompanies(view, 'name'))}
          >
            {t(`${k}.competitor`)}
            {arrow('name')}
          </button>
          <span>{t(`${k}.type`)}</span>
          <button
            type='button'
            className='text-left'
            onClick={() => setView(sortCompanies(view, 'found'))}
          >
            {t(`${k}.found`)}
            {arrow('found')}
          </button>
        </div>
        {r.rows.length ? (
          r.rows.map((row, i) => (
            <div key={row.id} className='border-t border-line pt-2'>
              <button
                type='button'
                aria-expanded={expanded === row.id}
                className='grid w-full grid-cols-[2fr_1fr_1fr] gap-2 text-left'
                onClick={() => setExpanded(expanded === row.id ? '' : row.id)}
              >
                <span className='flex flex-col'>
                  <strong className='font-medium'>{row.title}</strong>
                  <small className='text-xs text-ink-muted'>
                    {row.site_domain || row.domain || t(`${k}.noDomain`)}
                  </small>
                </span>
                <span className='text-xs'>{row.typeLabel}</span>
                <span className='text-xs'>
                  <strong>{row.count}</strong>{' '}
                  <small className='text-ink-muted'>
                    {t(`${k}.of`, { total: data.phrases.length })}
                  </small>
                  {showTop && i < 5 && (
                    <small className='ml-1 rounded bg-canvas px-1'>
                      {t(`${k}.top`)}
                    </small>
                  )}
                </span>
              </button>
              {expanded === row.id && (
                <div className='mt-2 flex flex-wrap gap-1'>
                  {row.queries.length ? (
                    row.queries.map((q) => (
                      <PhraseChip
                        key={q.key}
                        value={q.value}
                        onClick={() => onPhrase(q.key)}
                      />
                    ))
                  ) : (
                    <small className='text-xs text-ink-muted'>
                      {t(`${k}.noQueries`)}
                    </small>
                  )}
                </div>
              )}
            </div>
          ))
        ) : (
          <p className='text-xs text-ink-muted'>{t(`${k}.empty`)}</p>
        )}
      </Disclosure>
      {r.unmatched.length > 0 && (
        <RememberedDetails
          preference='company-comparison:CompaniesDisclosure'
          className='rounded-lg border border-line'
        >
          <summary className='cursor-pointer px-3 py-2 font-medium'>
            {t(`${k}.unmatched`, { count: r.unmatched.length })}
          </summary>
          <div className='flex flex-wrap gap-1 border-t border-line px-3 py-3'>
            {r.unmatched.map((q) => (
              <PhraseChip
                key={q.key}
                value={q.value}
                onClick={() => onPhrase(q.key)}
              />
            ))}
          </div>
        </RememberedDetails>
      )}
    </>
  );
}

function PhraseChip({
  value,
  onClick,
}: {
  value: string;
  onClick: () => void;
}) {
  return (
    <button
      type='button'
      className='rounded-full border border-line px-2 py-0.5 text-xs hover:bg-canvas'
      onClick={onClick}
    >
      {value}
    </button>
  );
}

function QueriesDisclosure({
  data,
  typeLabel,
  onPhrase,
  initiallyUnrated,
}: {
  data: CompanyComparison;
  typeLabel: (k: CompetitorKind | null | undefined) => string;
  onPhrase: (key: string) => void;
  initiallyUnrated: boolean;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison.queries';
  const [view, setView] = useState<QueriesView>(() =>
    initiallyUnrated
      ? { ...queriesDefault, relevance: 'unrated' }
      : queriesDefault,
  );
  const [expanded, setExpanded] = useRememberedDisclosure(
    'company-expanded-query',
    '',
  );
  const r = queries(data.phrases, data.competitors, view);
  const counts =
    view.relevance === 'unrated' &&
    !r.counts.some((entry) => entry.key === 'unrated')
      ? [...r.counts, { key: 'unrated', count: 0 }]
      : r.counts;
  const active = !!(view.search.trim() || view.relevance || view.sort);
  const head = (['query', 'close', 'far', 'neighbor'] as const).map((col) => {
    const on = col === (view.sort || 'close');
    return {
      col,
      on,
      arrow: on ? (view.sort && view.direction === 'asc' ? ' ↑' : ' ↓') : '',
    };
  });
  const relevanceLabel = (key: string) =>
    t(`analytics.comparison.relevance.${key}`);
  return (
    <Disclosure
      id={RELEVANCE_ANCHOR}
      title={t(`${k}.title`)}
      count={data.phrases.length}
    >
      <div className='rounded-lg bg-canvas p-3'>
        <strong>{t(`${k}.total`)}</strong>
        <div className='mt-2 grid grid-cols-3 gap-2'>
          {(
            [
              [r.outcome.close, 'withClose'],
              [r.outcome.other, 'otherOnly'],
              [r.outcome.empty, 'noData'],
            ] as const
          ).map(([n, label]) => (
            <div key={label} className='flex flex-col'>
              <strong className='text-lg'>{n}</strong>
              <small className='text-xs text-ink-muted'>
                {t(`${k}.${label}`)}
              </small>
            </div>
          ))}
        </div>
        <p className='mt-2 text-xs text-ink-muted'>{t(`${k}.hint`)}</p>
      </div>
      <div className='flex flex-wrap items-center gap-2'>
        <input
          type='search'
          className={`${inputClass} h-9 w-64`}
          placeholder={t(`${k}.search`)}
          aria-label={t(`${k}.search`)}
          value={view.search}
          onChange={(e) => setView({ ...view, search: e.target.value })}
        />
        <Segmented
          items={[
            {
              key: '',
              label: t('analytics.comparison.companies.all', {
                count: r.total,
              }),
              pressed: !view.relevance,
              onClick: () => setView({ ...view, relevance: '' }),
            },
            ...counts.map((x) => ({
              key: x.key,
              label: `${relevanceLabel(x.key)} ${x.count}`,
              pressed: view.relevance === x.key,
              onClick: () => setView({ ...view, relevance: x.key }),
            })),
          ]}
        />
      </div>
      <div className='grid grid-cols-[3fr_1fr_1fr_1fr] gap-2 text-xs text-ink-muted'>
        {head.map((h) => (
          <button
            key={h.col}
            type='button'
            aria-pressed={h.on}
            className='text-left'
            onClick={() => setView(sortQueries(view, h.col))}
          >
            {t(`${k}.${h.col}`)}
            {h.arrow}
          </button>
        ))}
      </div>
      {r.shown ? (
        r.groups.map((g) => (
          <section key={g.key} className='flex flex-col gap-1'>
            <h4 className='text-xs font-medium'>
              {relevanceLabel(g.key)}{' '}
              <span className='text-ink-muted'>· {g.rows.length}</span>
            </h4>
            {g.rows.map((p) => (
              <div key={p.key} className='border-t border-line pt-1'>
                <button
                  type='button'
                  aria-expanded={expanded === p.key}
                  className='grid w-full grid-cols-[3fr_1fr_1fr_1fr] gap-2 py-1 text-left'
                  onClick={() => setExpanded(expanded === p.key ? '' : p.key)}
                >
                  <span>{p.value}</span>
                  <span className='font-medium'>{cell(p, 'close')}</span>
                  <span>{cell(p, 'far')}</span>
                  <span>{cell(p, 'neighbor')}</span>
                </button>
                {expanded === p.key && (
                  <div className='flex flex-wrap items-center gap-2 pb-2 text-xs'>
                    {data.competitors.filter((c) => c.found.includes(p.key))
                      .length ? (
                      data.competitors
                        .filter((c) => c.found.includes(p.key))
                        .map((c) => (
                          <span key={c.id}>
                            {c.title}{' '}
                            <small className='text-ink-muted'>
                              ·{' '}
                              {c.kind
                                ? typeLabel(c.kind)
                                : t('analytics.comparison.types.unknown')}
                            </small>
                          </span>
                        ))
                    ) : (
                      <small className='text-ink-muted'>
                        {t(`${k}.noCompanies`)}
                      </small>
                    )}
                    <button
                      type='button'
                      className='text-brand hover:underline'
                      onClick={() => onPhrase(p.key)}
                    >
                      {t(`${k}.goTo`)}
                    </button>
                  </div>
                )}
              </div>
            ))}
          </section>
        ))
      ) : (
        <p className='text-xs text-ink-muted'>
          {t('analytics.comparison.companies.empty')}
        </p>
      )}
      <div className='flex items-center gap-3 text-xs text-ink-muted'>
        <span>{t(`${k}.shown`, { shown: r.shown, total: r.total })}</span>
        {active && (
          <>
            <span>{t('analytics.comparison.companies.active')}</span>
            <button
              type='button'
              className='text-brand hover:underline'
              onClick={() => setView(queriesDefault)}
            >
              {t('analytics.comparison.companies.reset')}
            </button>
          </>
        )}
      </div>
    </Disclosure>
  );
}

/** A text input saved on blur when changed; the server's answer replaces the draft. */
function SavedInput({
  value,
  label,
  placeholder,
  multiline,
  onSave,
}: {
  value: string;
  label: string;
  placeholder?: string;
  multiline?: boolean;
  onSave: (value: string) => Promise<unknown>;
}) {
  const [draft, setDraft] = useState(value);
  const [base, setBase] = useState(value);
  if (value !== base) {
    setBase(value);
    setDraft(value);
  }
  const props = {
    'aria-label': label,
    placeholder,
    value: draft,
    onChange: (e: { target: { value: string } }) => setDraft(e.target.value),
    onBlur: () => {
      if (draft !== value) void onSave(draft);
    },
  };
  return multiline ? (
    <textarea
      {...props}
      rows={2}
      className='w-full resize-y rounded-lg border border-line bg-surface px-2 py-2 text-sm'
    />
  ) : (
    <input {...props} className={inputClass} />
  );
}

function Matches({
  data,
  phrase,
  typeLabel,
  onFound,
  onKind,
  onField,
  onRemove,
}: {
  data: CompanyComparison;
  phrase: ComparisonPhrase;
  typeLabel: (k: CompetitorKind | null | undefined) => string;
  onFound: (c: ComparisonCompetitor, key: string, found: boolean) => void;
  onKind: (c: ComparisonCompetitor, kind: CompetitorKind) => void;
  onField: (
    c: ComparisonCompetitor,
    field: CompetitorField,
    value: string,
  ) => Promise<boolean>;
  onRemove: (c: ComparisonCompetitor) => void;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison.matches';
  const [open, setOpen] = useRememberedDisclosure<string[]>(
    `matches-open:${phrase.key}`,
    [],
  );
  const openIds = new Set(open);
  const [domainError, setDomainError] = useState<Record<string, string>>({});
  return (
    <RememberedDetails
      preference={`matches:${phrase.key}`}
      open
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {t(`${k}.title`)}
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-3'>
        {data.competitors.length === 0 && (
          <small className='text-xs text-ink-muted'>{t(`${k}.empty`)}</small>
        )}
        {data.competitors.map((c) => {
          const panel = openIds.has(c.id);
          return (
            <div
              key={c.id}
              className='flex flex-col gap-2 border-t border-line pt-2 first:border-t-0 first:pt-0'
            >
              <div className='flex flex-wrap items-center gap-3'>
                <label className='flex flex-1 items-center gap-2'>
                  <input
                    type='checkbox'
                    checked={c.found.includes(phrase.key)}
                    onChange={(e) => onFound(c, phrase.key, e.target.checked)}
                  />
                  <span className='flex flex-col'>
                    <b className='font-medium'>{c.title}</b>
                    <small className='text-xs text-ink-muted'>
                      {c.site_domain ||
                        t('analytics.comparison.companies.noDomain')}
                    </small>
                  </span>
                  <small className='text-xs text-ink-muted'>
                    {t(`${k}.foundBy`)}
                  </small>
                </label>
                <select
                  className='h-9 rounded-lg border border-line bg-surface px-2 text-sm'
                  aria-label={t(`${k}.typeLabel`, {
                    name: c.name || c.site_domain,
                  })}
                  value={c.kind ?? ''}
                  onChange={(e) =>
                    e.target.value &&
                    onKind(c, e.target.value as CompetitorKind)
                  }
                >
                  <option value=''>{typeLabel(null)}</option>
                  {KINDS.map((kind) => (
                    <option key={kind} value={kind}>
                      {typeLabel(kind)}
                    </option>
                  ))}
                </select>
                <Button
                  variant='ghost'
                  aria-label={t(`${k}.removeLabel`, { name: c.title })}
                  onClick={() => onRemove(c)}
                >
                  {t(`${k}.remove`)}
                </Button>
                <Button
                  variant='secondary'
                  aria-expanded={panel}
                  onClick={() =>
                    setOpen(
                      panel ? open.filter((x) => x !== c.id) : [...open, c.id],
                    )
                  }
                >
                  {t(`${k}.data`, { count: c.found.length })}
                </Button>
              </div>
              {panel && (
                <div className='flex flex-col gap-3 rounded-lg bg-canvas p-3'>
                  <div className='grid gap-3 sm:grid-cols-3'>
                    <Field label={t('analytics.comparison.form.domain')}>
                      <SavedInput
                        value={c.domain || c.site_domain}
                        label={t('analytics.comparison.form.domain')}
                        placeholder='example.ru'
                        onSave={async (v) => {
                          const ok = await onField(c, 'domain', v);
                          setDomainError({
                            ...domainError,
                            [c.id]: ok
                              ? ''
                              : t('analytics.comparison.matches.domainInvalid'),
                          });
                        }}
                      />
                      <small className='text-xs text-danger' aria-live='polite'>
                        {domainError[c.id]}
                      </small>
                    </Field>
                    <Field label={t('analytics.comparison.form.title')}>
                      <SavedInput
                        value={c.serp_title}
                        label={t('analytics.comparison.form.title')}
                        placeholder={t(
                          'analytics.comparison.form.titlePlaceholder',
                        )}
                        onSave={(v) => onField(c, 'serp_title', v)}
                      />
                    </Field>
                    <Field label={t('analytics.comparison.form.name')}>
                      <SavedInput
                        value={c.name}
                        label={t('analytics.comparison.form.name')}
                        placeholder={t(
                          'analytics.comparison.form.namePlaceholder',
                        )}
                        onSave={(v) => onField(c, 'name', v)}
                      />
                    </Field>
                  </div>
                  <div>
                    <strong className='text-xs'>
                      {t(`${k}.queries`, {
                        count: c.found.length,
                        total: data.phrases.length,
                      })}
                    </strong>
                    <ul className='mt-1 flex flex-col gap-1'>
                      {data.phrases.map((p) => (
                        <li key={p.key}>
                          <label className='flex items-center gap-2 text-xs'>
                            <input
                              type='checkbox'
                              checked={c.found.includes(p.key)}
                              onChange={(e) =>
                                onFound(c, p.key, e.target.checked)
                              }
                            />
                            {p.value}
                          </label>
                        </li>
                      ))}
                    </ul>
                  </div>
                </div>
              )}
            </div>
          );
        })}
      </div>
    </RememberedDetails>
  );
}

function Columns({
  data,
  typeLabel,
  onPick,
  onRelevance,
  onField,
  onRemove,
}: {
  data: CompanyComparison;
  typeLabel: (k: CompetitorKind | null | undefined) => string;
  onPick: (p: ComparisonPhrase) => void;
  onRelevance: (p: ComparisonPhrase, value: string) => void;
  onField: (
    c: ComparisonCompetitor,
    field: CompetitorField,
    value: string,
  ) => Promise<boolean>;
  onRemove: (c: ComparisonCompetitor) => void;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison.columns';
  const [filter, setFilter] = useState('');
  const [page, setPage] = useState(0);
  const view = columns(data.competitors, filter, page);
  const rated = data.phrases.filter((p) => p.relevance).length;
  const selected = data.phrases.filter((p) => p.selected).length;
  const own = data.own;
  return (
    <section className='flex flex-col gap-3'>
      <h3 className='font-medium'>{t('analytics.comparison.title')}</h3>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <Segmented
          items={[
            {
              key: '',
              label: t(`${k}.all`, { count: data.competitors.length }),
              pressed: !view.filter,
              onClick: () => (setFilter(''), setPage(0)),
            },
            ...KINDS.filter((kind) => view.counts[kind]).map((kind) => ({
              key: kind,
              label: t(`${k}.${kind}`, { count: view.counts[kind] }),
              pressed: view.filter === kind,
              onClick: () => (setFilter(kind), setPage(0)),
            })),
          ]}
        />
        {view.count > 3 && (
          <nav
            className='flex items-center gap-2 text-xs'
            aria-label={t(`${k}.pick`)}
          >
            <span>
              {t(`${k}.page`, {
                start: view.start + 1,
                end: view.end,
                count: view.count,
              })}
            </span>
            <Button
              variant='ghost'
              className='h-8 px-2'
              aria-label={t(`${k}.prev`)}
              disabled={view.page === 0}
              onClick={() => setPage(view.page - 1)}
            >
              ‹
            </Button>
            <select
              className='h-8 rounded-lg border border-line bg-surface px-2'
              aria-label={t(`${k}.pick`)}
              value={view.page}
              onChange={(e) => setPage(Number(e.target.value))}
            >
              {pageOptions(view.count).map((label, i) => (
                <option key={label} value={i}>
                  {label}
                </option>
              ))}
            </select>
            <Button
              variant='ghost'
              className='h-8 px-2'
              aria-label={t(`${k}.next`)}
              disabled={view.page === view.lastPage}
              onClick={() => setPage(view.page + 1)}
            >
              ›
            </Button>
          </nav>
        )}
      </div>
      <div className='overflow-x-auto'>
        <div
          className='grid min-w-[56rem] gap-3'
          style={{
            gridTemplateColumns: `repeat(${view.rows.length + 1}, minmax(16rem, 1fr))`,
          }}
        >
          <section className='flex flex-col gap-3 rounded-lg border border-line p-3'>
            <header className='flex flex-col'>
              <span className='text-xs font-medium tracking-wide text-ink-muted uppercase'>
                {t(`${k}.own`)}
              </span>
              <strong>{own.name}</strong>
              <small className='text-xs text-ink-muted'>
                {t(`${k}.ownSource`)}
              </small>
            </header>
            <div className='flex flex-col gap-1'>
              <h4 className='text-xs font-medium'>{t(`${k}.serp`)}</h4>
              <small className='text-xs text-ink-muted'>
                {t(`${k}.ownSerpNote`)}
              </small>
              <div className='rounded-lg bg-canvas p-2 text-xs'>
                <p className='text-ink-faint'>{t(`${k}.serpTitle`)}</p>
                <p className={own.landing ? 'text-ink' : 'text-ink-faint'}>
                  {own.landing || t(`${k}.serpUrl`)}
                </p>
                <p className='text-ink-faint'>{t(`${k}.serpDescription`)}</p>
              </div>
            </div>
            <small className='text-xs'>
              {own.geography
                ? t(`${k}.region`, { value: own.geography })
                : t(`${k}.regionMissing`)}{' '}
              {!own.geography && (
                <button
                  type='button'
                  className='text-brand hover:underline'
                  onClick={() => jump('basic-info')}
                >
                  {t('analytics.comparison.guide.openFoundation')}
                </button>
              )}
            </small>
            <RememberedDetails
              preference='company-comparison:Columns'
              className='rounded-lg border border-line'
            >
              <summary className='flex cursor-pointer flex-col px-2 py-1.5 text-xs'>
                <strong>{t(`${k}.yandex`)}</strong>
                <span className='text-ink-muted'>
                  {t(`${k}.yandexCounts`, {
                    total: data.phrases.length,
                    rated,
                    selected,
                  })}
                </span>
              </summary>
              <div className='flex flex-col gap-2 border-t border-line p-2'>
                {data.phrases.length === 0 ? (
                  <small className='text-xs text-ink-muted'>
                    {t('analytics.comparison.guide.noPhrases')}
                  </small>
                ) : (
                  yandexOrder(data.phrases).map((phrase) => {
                    return (
                      <div
                        key={phrase.key}
                        className='flex flex-col gap-1 border-t border-line pt-2 first:border-t-0 first:pt-0'
                      >
                        <button
                          type='button'
                          aria-pressed={phrase.selected}
                          title={
                            phrase.selected
                              ? t(`${k}.pickHide`)
                              : t(`${k}.pickShow`)
                          }
                          className={`self-start rounded px-1 text-left font-mono text-xs ${phrase.selected ? 'bg-ink text-surface' : 'bg-canvas'}`}
                          onClick={() => onPick(phrase)}
                        >
                          {phrase.value}
                        </button>
                        <small className='text-xs text-ink-muted'>
                          <Frequency value={phrase.frequency} />
                        </small>
                        <div className='flex flex-wrap items-center gap-2'>
                          <CopyButton text={phrase.value} small />
                          <RelevanceSelect
                            phrase={phrase}
                            onChange={(v) => onRelevance(phrase, v)}
                          />
                        </div>
                      </div>
                    );
                  })
                )}
              </div>
            </RememberedDetails>
            <div className='flex flex-col gap-1'>
              <span className='text-xs font-medium'>
                {t(`${k}.positioning`)}
              </span>
              <p className='text-xs whitespace-pre-line'>{own.positioning}</p>
            </div>
          </section>
          {view.rows.map((c) => (
            <CompetitorColumn
              key={c.id}
              c={c}
              typeLabel={typeLabel}
              onField={onField}
              onRemove={onRemove}
            />
          ))}
        </div>
      </div>
    </section>
  );
}

function CompetitorColumn({
  c,
  typeLabel,
  onField,
  onRemove,
}: {
  c: ComparisonCompetitor;
  typeLabel: (k: CompetitorKind | null | undefined) => string;
  onField: (
    c: ComparisonCompetitor,
    field: CompetitorField,
    value: string,
  ) => Promise<boolean>;
  onRemove: (c: ComparisonCompetitor) => void;
}) {
  const { t } = useTranslation();
  const k = 'analytics.comparison.columns';
  const [copied, setCopied] = useState('');
  const fields: CompetitorField[] = ['positioning', 'strengths', 'weaknesses'];
  if (c.kind === 'close' || c.kind === 'far')
    fields.push('takeaway', 'differentiate');
  return (
    <section className='flex flex-col gap-3 rounded-lg border border-line p-3'>
      <header className='flex flex-col gap-1'>
        <div className='flex items-center justify-between gap-2'>
          <strong>{c.title}</strong>
          <Button
            variant='ghost'
            className='h-8 px-2 text-xs'
            onClick={() => onRemove(c)}
          >
            {t('analytics.comparison.matches.remove')}
          </Button>
        </div>
        {c.site_domain && (
          <div className='flex items-center gap-2 text-xs'>
            <a
              className='text-brand hover:underline'
              href={`https://${c.site_domain}`}
              target='_blank'
              rel='noopener noreferrer'
            >
              {c.site_domain}
            </a>
            <button
              type='button'
              className='text-ink-muted hover:text-ink'
              aria-label={t(`${k}.copyLink`)}
              title={t(`${k}.copyLink`)}
              onClick={() =>
                void copyText(`https://${c.site_domain}/`)
                  .then(() => setCopied(t(`${k}.copied`)))
                  .catch(() => setCopied(t(`${k}.copyFailed`)))
              }
            >
              ⧉
            </button>
            <span role='status' aria-live='polite'>
              {copied}
            </span>
          </div>
        )}
        <small className='text-xs'>
          <Trans
            i18nKey={`${k}.type`}
            values={{ type: typeLabel(c.kind) }}
            components={{ b: <b /> }}
          />
        </small>
      </header>
      <div className='flex flex-col gap-1'>
        <h4 className='text-xs font-medium'>{t(`${k}.serp`)}</h4>
        <small className='text-xs text-ink-muted'>{t(`${k}.serpNote`)}</small>
        <SavedInput
          value={c.serp_title}
          label={t(`${k}.serpTitle`)}
          placeholder={t(`${k}.serpTitle`)}
          onSave={(v) => onField(c, 'serp_title', v)}
        />
        <SavedInput
          value={c.serp_description}
          label={t(`${k}.serpDescription`)}
          placeholder={t(`${k}.serpDescription`)}
          multiline
          onSave={(v) => onField(c, 'serp_description', v)}
        />
      </div>
      {fields.map((f) => (
        <label key={f} className='flex flex-col gap-1 text-xs font-medium'>
          {t(`${k}.${f}`)}
          <SavedInput
            value={c[f as keyof ComparisonCompetitor] as string}
            label={t(`${k}.${f}`)}
            placeholder={t(`${k}.answer`)}
            multiline
            onSave={(v) => onField(c, f, v)}
          />
        </label>
      ))}
    </section>
  );
}
