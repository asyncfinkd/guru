import { type Schemas, unwrap } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { smallBtn } from './blog-parts';
import { CompanyLaunchPanel, CompanyPreparationBadge } from './company-launch';
import { CompanyRsyaCard } from './company-rsya';
import { companySearchQuery } from './company-search-model';
import { DirectSearchGroup } from './direct-search-group';
import { SearchGroupBudget } from './search-group-budget';
import {
  FrequencyReadout,
  WordstatFilters,
} from '../analytics/wordstat-frequency';
import {
  type FrequencyFilter,
  matchesFrequency,
} from '../analytics/wordstat-model';

const k = 'implementation.companySearch';
const groupLabels = 'implementation.paidTools.groups';
type IntentCard = Schemas['CompanySearchIntent'];
type Group = Schemas['CompanySearchGroup'];

export function CompanyPaidTools({
  projectId,
  visible = true,
}: {
  projectId: string;
  visible?: boolean;
}) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const search = useQuery({
    ...companySearchQuery(projectId),
    enabled: visible,
  });

  const groups = search.data?.intents.flatMap((intent) =>
    intent.groups
      .filter((group) => group.phrases.length > 0)
      .map((group) => ({
        id: group.id,
        name: `${t(`startingPoint.intent.names.${intent.intent}`)} · ${t(`${groupLabels}.group`, { number: intent.groups.indexOf(group) + 1 })}`,
        phrases: group.phrases.map((phrase) => phrase.text),
        forecast: group.forecast,
      })),
  );
  return (
    <section className='flex flex-col gap-2'>
      <h4 className='font-semibold'>{t(`${k}.title`)}</h4>
      <RememberedDetails
        id='g4-company-direct-search'
        preference='company-paid-tools'
        className='rounded-lg border border-line'
        onToggle={(e) => setOpen(e.currentTarget.open)}
      >
        <summary className='flex cursor-pointer flex-wrap items-center justify-between gap-2 px-3 py-2 font-medium'>
          <span>{t(`${k}.search`)}</span>
          <CompanyPreparationBadge
            projectId={projectId}
            placement='search'
            groups={visible && search.isSuccess ? groups : undefined}
          />
        </summary>
        <div className='flex flex-col gap-3 border-t border-line p-3'>
          <h5 className='font-semibold'>{t(`${k}.step`)}</h5>
          {open && search.isPending && <Skeleton className='h-20' />}
          {search.isError && (
            <Alert>{errorMessage(search.error, t('errors.generic'))}</Alert>
          )}
          {search.data?.intents.length === 0 && (
            <p className='flex flex-wrap gap-2 text-ink-muted'>
              {t(`${k}.empty`)} <SourceLink projectId={projectId} gate0 />
            </p>
          )}
          {search.data?.intents.map((intent) => (
            <SearchIntentCard
              key={intent.intent}
              projectId={projectId}
              intent={intent}
            />
          ))}
          {search.data?.forecast && (
            <SearchGroupBudget assessment={search.data.forecast} campaign />
          )}
          {groups && (
            <CompanyLaunchPanel
              projectId={projectId}
              placement='search'
              groups={groups}
            />
          )}
        </div>
      </RememberedDetails>
      <CompanyRsyaCard projectId={projectId} visible={visible} />
    </section>
  );
}

function SourceLink({
  projectId,
  gate0,
}: {
  projectId: string;
  gate0: boolean;
}) {
  const { t } = useTranslation();
  return (
    <Link
      className='underline underline-offset-2'
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId, gateSlug: gate0 ? 'starting-point' : 'analytics' }}
      hash={
        gate0
          ? 'gate0-block-keyword-foundation'
          : 'analytics-company-comparison'
      }
    >
      {t(`${k}.${gate0 ? 'keywords' : 'relevance'}`)}
    </Link>
  );
}

function SearchIntentCard({
  projectId,
  intent,
}: {
  projectId: string;
  intent: IntentCard;
}) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState<Group | 'new' | null>(null);
  const active = editing === 'new' ? null : editing;
  return (
    <RememberedDetails
      preference={`search-intent:${intent.intent}`}
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {t(`startingPoint.intent.names.${intent.intent}`)}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line p-3'>
        {intent.groups.map((group, index) => (
          <article
            key={group.id}
            id={`company-search-group-${group.id}`}
            className='rounded-lg border border-line p-3'
          >
            <div className='flex flex-wrap items-center gap-2'>
              <h6 className='font-medium'>
                {t(`${groupLabels}.group`, { number: index + 1 })}
              </h6>
              <span className='text-xs text-ink-muted'>
                {t(`${groupLabels}.draftGroup`)}
              </span>
              {active?.id !== group.id && (
                <button
                  type='button'
                  className={`${smallBtn} ml-auto`}
                  disabled={editing !== null}
                  onClick={() => setEditing(group)}
                >
                  {t(`${groupLabels}.edit`)}
                </button>
              )}
            </div>
            {active?.id === group.id ? (
              <DraftEditor
                projectId={projectId}
                intent={intent}
                group={active}
                onClose={() => setEditing(null)}
              />
            ) : (
              <ul className='mt-1 list-disc pl-5 text-ink-muted'>
                {group.phrases.map((phrase) => (
                  <li key={phrase.key}>
                    {phrase.text}
                    <FrequencyReadout
                      frequency={phrase.frequency}
                      intent={intent.intent}
                      relevance={phrase.relevance}
                    />
                  </li>
                ))}
              </ul>
            )}
            {group.forecast && (
              <SearchGroupBudget assessment={group.forecast} />
            )}
          </article>
        ))}
        {editing === 'new' ? (
          <DraftEditor
            projectId={projectId}
            intent={intent}
            onClose={() => setEditing(null)}
          />
        ) : (
          <button
            type='button'
            className={`${smallBtn} self-start`}
            disabled={
              editing !== null ||
              (!!intent.unavailable &&
                !intent.groups.some((group) =>
                  group.phrases.some(
                    (phrase) =>
                      phrase.relevance === 'high' ||
                      phrase.relevance === 'medium',
                  ),
                ))
            }
            onClick={() => setEditing('new')}
          >
            {t(`${groupLabels}.create`)}
          </button>
        )}
        {intent.unavailable && (
          <p className='flex flex-wrap gap-2 text-ink-muted'>
            {t(`${k}.unavailable.${intent.unavailable}`)}
            {intent.unavailable !== 'already_assigned' && (
              <SourceLink
                projectId={projectId}
                gate0={intent.unavailable === 'no_confirmed_phrases'}
              />
            )}
          </p>
        )}
      </div>
    </RememberedDetails>
  );
}

function DraftEditor({
  projectId,
  intent,
  group,
  onClose,
}: {
  projectId: string;
  intent: IntentCard;
  group?: Group;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const client = useQueryClient();
  const queryKey = companySearchQuery(projectId).queryKey;
  const saved = group?.phrases ?? [];
  const savedKeys = new Set(saved.map((phrase) => phrase.key));
  const [selected, setSelected] = useState(
    () =>
      new Set(
        (group?.phrases ?? intent.candidates).map((phrase) => phrase.key),
      ),
  );
  const [band, setBand] = useState<FrequencyFilter>('all');
  const choices = [
    ...saved.map((phrase) => ({
      phrase,
      source: undefined,
      number: undefined,
    })),
    ...intent.candidates
      .filter((phrase) => !savedKeys.has(phrase.key))
      .map((phrase) => ({ phrase, source: undefined, number: undefined })),
    ...intent.groups.flatMap((source, index) =>
      source.id === group?.id
        ? []
        : source.phrases
            .filter(
              (phrase) =>
                phrase.relevance === 'high' || phrase.relevance === 'medium',
            )
            .map((phrase) => ({ phrase, source, number: index + 1 })),
    ),
  ];
  const visible = choices.filter(({ phrase }) =>
    matchesFrequency(phrase.frequency, band),
  );
  const phraseKeys = choices
    .filter(({ phrase }) => selected.has(phrase.key))
    .map(({ phrase }) => phrase.key);
  const moves = intent.groups.flatMap((source) => {
    const phrase_keys = choices
      .filter(
        (choice) =>
          choice.source?.id === source.id && selected.has(choice.phrase.key),
      )
      .map((choice) => choice.phrase.key);
    return phrase_keys.length
      ? [{ group: source.id, version: source.version, phrase_keys }]
      : [];
  });
  const save = useMutation({
    mutationFn: (phrase_keys: string[]) =>
      group
        ? unwrap(
            api.PUT(
              '/api/projects/{id}/implementation/company-search/groups/{group}',
              {
                params: { path: { id: projectId, group: group.id } },
                body: {
                  phrase_keys,
                  version: group.version,
                  ...(moves.length ? { moves } : {}),
                },
              },
            ),
          )
        : unwrap(
            api.POST(
              '/api/projects/{id}/implementation/company-search/groups',
              {
                params: { path: { id: projectId } },
                body: {
                  phrase_keys,
                  intent: intent.intent,
                  ...(moves.length ? { moves } : {}),
                },
              },
            ),
          ),
    onSuccess: (next) => {
      client.setQueryData(queryKey, next);
      onClose();
    },
    onError: () => client.invalidateQueries({ queryKey }),
  });

  return (
    <form
      className='mt-2 flex flex-col gap-2'
      onSubmit={(e) => {
        e.preventDefault();
        if (phraseKeys.length && !save.isPending) save.mutate(phraseKeys);
      }}
    >
      {group && (
        <DirectSearchGroup
          scope={{ projectId, placement: 'search', group: group.id }}
        />
      )}
      <fieldset disabled={save.isPending} className='flex flex-col gap-1'>
        <legend className='pb-1 font-medium'>{t(`${k}.review`)}</legend>
        <WordstatFilters band={band} onBand={setBand} />
        <p className='text-xs text-ink-muted'>
          {t('analytics.demand.wordstat.hold')}
        </p>
        <div className='flex flex-wrap gap-2 text-xs'>
          <button
            type='button'
            className={smallBtn}
            onClick={() =>
              setSelected(new Set(visible.map(({ phrase }) => phrase.key)))
            }
          >
            {t('analytics.demand.wordstat.select_visible')}
          </button>
          <button
            type='button'
            className={smallBtn}
            onClick={() => setSelected(new Set())}
          >
            {t('analytics.demand.wordstat.clear_selection')}
          </button>
          <span>
            {t('analytics.demand.wordstat.selected', {
              count: phraseKeys.length,
            })}
          </span>
        </div>
        {visible.map(({ phrase, number }) => (
          <label key={phrase.key} className='flex items-start gap-2'>
            <input
              type='checkbox'
              aria-label={phrase.text}
              className='mt-1'
              checked={selected.has(phrase.key)}
              onChange={(e) => {
                const next = new Set(selected);
                if (e.target.checked) next.add(phrase.key);
                else next.delete(phrase.key);
                setSelected(next);
              }}
            />
            <span>
              {phrase.text}
              {number && (
                <span className='block text-status-work text-xs'>
                  {t('analytics.demand.wordstat.move_from', { number })}
                </span>
              )}
              <FrequencyReadout
                frequency={phrase.frequency}
                intent={intent.intent}
                relevance={phrase.relevance}
              />
            </span>
          </label>
        ))}
      </fieldset>
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
      <div className='flex gap-2'>
        <button
          type='submit'
          className={smallBtn}
          disabled={!phraseKeys.length || save.isPending}
        >
          {t(`${k}.save`)}
        </button>
        <button
          type='button'
          className={smallBtn}
          disabled={save.isPending}
          onClick={onClose}
        >
          {t('projects.cancel')}
        </button>
      </div>
    </form>
  );
}
