import type { VkAds, VkAdsWorkspace } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { StatusPill } from '../starting-point/status-pill';
import { type ToolsScope, kt } from './paid-tools-query';
import { VkCreative } from './vk-creative';
import {
  type VkMutations,
  useVkMutations,
  vk,
  vkError,
  vkQuery,
} from './vk-query';
import { VkStage, vkInput } from './vk-stage';
import { VkTargetCard } from './vk-target';

const rub = new Intl.NumberFormat('ru-RU', { maximumFractionDigits: 3 });

/**
 * The «VK Реклама | Лента, клипы | Карусель, баннер, видео» row of «Платные инструменты продукта»
 * (docs/domain/02-gates-3-5.md «Таргет · VK Реклама · Продукт/Услуга»): the paid-social workspace and the
 * «Таргет · VK Реклама» card.
 */
export function VkRow({ scope }: { scope: ToolsScope }) {
  const { t } = useTranslation();
  const query = useQuery(vkQuery(scope));
  const data = query.data;
  return (
    <RememberedDetails
      preference='vk-row:VkRow'
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2'>
        {(['platform', 'tool', 'formats'] as const).map((p, i) => (
          <span key={p} className={i === 0 ? 'font-medium' : 'text-ink-muted'}>
            {t(`${kt}.nav.vk.${p}`)}
          </span>
        ))}
        <span className='ml-auto'>
          <StatusPill status={data?.row_status ?? 'not_started'} />
        </span>
        <span aria-hidden>›</span>
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-2'>
        {query.isPending && <Skeleton className='h-24' />}
        {query.isError && (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        )}
        {data && <Body scope={scope} data={data} />}
      </div>
    </RememberedDetails>
  );
}

function Body({ scope, data }: { scope: ToolsScope; data: VkAds }) {
  const { t } = useTranslation();
  const m = useVkMutations(scope);
  const error = vkError(m);
  const c = data.context;
  const ws = data.workspace;
  const rows: [string, string][] = [
    ['segment', c.segment],
    ['offer', c.offer],
    ['action', c.action],
    ['page', c.page],
  ];
  return (
    <>
      <section className='flex flex-col gap-2 rounded-lg border border-dashed border-line px-3 py-2'>
        <div className='flex flex-col'>
          <small className='text-xs text-ink-muted'>
            {t(`${vk}.context.title`)}
          </small>
          <strong>{c.product || t(`${vk}.context.productNone`)}</strong>
        </div>
        <dl className='grid gap-1 text-xs sm:grid-cols-[8rem_1fr]'>
          {rows.map(([key, value]) => (
            <div key={key} className='contents'>
              <dt className='text-ink-muted'>{t(`${vk}.context.${key}`)}</dt>
              <dd className='font-medium'>
                {value || t(`${vk}.context.none`)}
              </dd>
            </div>
          ))}
        </dl>
        {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
        <Platform ws={ws} m={m} />
      </section>
      <VkTargetCard scope={scope} c={data.target} m={m} />
    </>
  );
}

/** «VK Реклама · Аудитория → размещения → креатив → запуск · N / 9 этапов». */
function Platform({ ws, m }: { ws: VkAdsWorkspace; m: VkMutations }) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='vk-row:Platform'
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2'>
        <span className='flex flex-col'>
          <span className='font-medium'>{t(`${vk}.platform`)}</span>
          <small className='text-xs text-ink-muted'>{t(`${vk}.flow`)}</small>
        </span>
        <span className='ml-auto text-xs text-ink-muted'>
          {t(`${vk}.stagesCount`, {
            done: ws.ready_stages,
            total: ws.total_stages,
          })}
        </span>
        <span aria-hidden>⌄</span>
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        <div className='flex items-center gap-3'>
          <strong className='text-sm'>
            {t(`${vk}.progress`, {
              done: ws.ready_stages,
              total: ws.total_stages,
            })}
          </strong>
          <progress
            className='flex-1'
            max={ws.total_stages}
            value={ws.ready_stages}
          />
        </div>
        <div className='flex flex-col gap-2'>
          {ws.stages.map((s) => (
            <VkStage key={s.stage} stage={s} ws={ws} m={m} />
          ))}
        </div>
        <Formats ws={ws} m={m} />
        <Creatives ws={ws} m={m} />
        <section className='flex flex-col gap-2'>
          <h4 className='font-semibold'>{t(`${vk}.planFact.title`)}</h4>
          <div className='grid grid-cols-2 gap-2 sm:grid-cols-5'>
            {(
              [
                ['planned', String(ws.facts.planned)],
                ['ready', String(ws.facts.ready)],
                ['launched', String(ws.facts.launched)],
                ['spent', `${rub.format(ws.facts.spent)} ₽`],
                ['result', ws.facts.result || '—'],
              ] as const
            ).map(([key, value]) => (
              <div
                key={key}
                className='flex flex-col rounded-lg border border-line px-2 py-1'
              >
                <small className='text-xs text-ink-muted'>
                  {t(`${vk}.planFact.${key}`)}
                </small>
                <strong>{value}</strong>
              </div>
            ))}
          </div>
        </section>
      </div>
    </RememberedDetails>
  );
}

/** «Форматы и план»: «План» per format, «Готово: N», the status, the cards' angles. */
function Formats({ ws, m }: { ws: VkAdsWorkspace; m: VkMutations }) {
  const { t } = useTranslation();
  return (
    <RememberedDetails
      preference='vk-row:Formats'
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 font-medium'>
        {t(`${vk}.formatsTitle`)}
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-3 py-2'>
        {ws.formats.map((r) => {
          const name = t(`${vk}.formats.${r.format}`);
          return (
            <div
              key={r.format}
              className='flex flex-wrap items-center gap-3 text-sm'
            >
              <strong className='min-w-48'>{name}</strong>
              <label className='flex items-center gap-1'>
                {t(`${vk}.plan`)}
                <input
                  key={r.plan}
                  type='number'
                  min={0}
                  className={`${vkInput} w-20`}
                  defaultValue={r.plan}
                  aria-label={t(`${vk}.planAria`, { format: name })}
                  onBlur={(e) => {
                    const plan = Math.max(
                      0,
                      Math.floor(Number(e.target.value) || 0),
                    );
                    if (plan !== r.plan)
                      m.plan.mutate({ format: r.format, plan });
                  }}
                />
              </label>
              <span>{t(`${vk}.done`, { count: r.completed })}</span>
              <em className='not-italic text-ink-muted'>
                {t(`${vk}.status.${r.status}`)}
              </em>
              {r.angles && (
                <small className='text-xs text-ink-faint'>{r.angles}</small>
              )}
            </div>
          );
        })}
      </div>
    </RememberedDetails>
  );
}

/** «Карточки рекламных креативов · N», «+ Креатив», «Использовать идею из органического SMM». */
function Creatives({ ws, m }: { ws: VkAdsWorkspace; m: VkMutations }) {
  const { t } = useTranslation();
  const k = `${vk}.creatives`;
  const [idea, setIdea] = useState('');
  const [opened, setOpened] = useState<string | null>(null);
  const add = (from: string | null) =>
    m.addCreative.mutate(from, {
      onSuccess: (data) =>
        setOpened(data.workspace.creatives.at(-1)?.id ?? null),
    });
  return (
    <section className='flex flex-col gap-2'>
      <div className='flex items-center justify-between gap-2'>
        <h4 className='font-semibold'>
          {t(`${k}.title`, { count: ws.creatives.length })}
        </h4>
        <button
          type='button'
          className='rounded-lg border border-line px-3 py-1'
          onClick={() => add(null)}
        >
          {t(`${k}.add`)}
        </button>
      </div>
      <div className='flex flex-wrap items-end gap-2'>
        <label className='flex flex-col gap-1'>
          <span className='text-xs text-ink-muted'>{t(`${k}.import`)}</span>
          <select
            className={vkInput}
            value={idea}
            onChange={(e) => setIdea(e.target.value)}
          >
            <option value=''>{t(`${k}.pickIdea`)}</option>
            {ws.ideas.map((i) => (
              <option key={i.id} value={i.id}>
                {i.name}
              </option>
            ))}
          </select>
        </label>
        <button
          type='button'
          className='rounded-lg border border-line px-3 py-1'
          onClick={() => idea && add(idea)}
        >
          {t(`${k}.fromIdea`)}
        </button>
      </div>
      <div className='flex flex-col gap-2'>
        {ws.creatives.map((card) => (
          <VkCreative
            key={card.id}
            card={card}
            ws={ws}
            m={m}
            open={card.id === opened}
          />
        ))}
        {ws.creatives.length === 0 && (
          <p className='text-xs text-ink-muted'>{t(`${k}.empty`)}</p>
        )}
      </div>
    </section>
  );
}
