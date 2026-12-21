import {
  type CalendarAction,
  type CalendarCard,
  type CalendarDecision,
  type CalendarEventCard,
  type CalendarEventInput,
  type CalendarEventType,
  type CalendarPlanView,
  type CalendarTemplateCard,
  type MarketingCalendar,
} from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { type FormEvent, type RefObject, useState } from 'react';
import { useTranslation } from 'react-i18next';

import {
  Button,
  SelectField,
  TextAreaField,
  TextField,
} from '../../components/ui';
import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { taskAnchor } from '../reports/task-journal-model';
import { useOpenTarget } from '../navigator/use-open-target';
import { smallBtn } from './blog-parts';
import { formatStamp, templateDateLabel } from './marketing-calendar-format';
import { kc, useCalendarMutations } from './marketing-calendar-query';
import {
  calendarErrorMessage,
  newDraft,
  type Draft,
} from './marketing-calendar-cards-model';

const EVENT_TYPES: CalendarEventType[] = [
  'campaign',
  'content',
  'review',
  'internal',
  'external',
];
const DECISIONS: CalendarDecision[] = ['use', 'not_use', 'question'];
const MINTRUD = 'https://mintrud.gov.ru/labour/relationship/351';
const EDU = 'https://edu.gov.ru/press/9220/12-dekabrya-den-konstitucii-rf/';
const linkCls = 'text-brand underline-offset-2 hover:underline';

/** Shown after a write: a confirmation or the reason it was refused (docs «Events»). */
export type Feedback = (message: string) => void;

const pill = (status: string) =>
  `rounded-full border px-2 py-0.5 text-xs ${
    status === 'done'
      ? 'border-status-ready/40 text-status-ready'
      : status === 'working'
        ? 'border-status-work/40 text-status-work'
        : 'border-line text-ink-muted'
  }`;

function calendarDisclosureKey({ event, template, date }: CalendarCard) {
  return `calendar-card:${event?.id ?? template?.key}:${date ?? ''}`;
}

/** One occurrence of an event or a catalogue occasion (legacy `g6CalendarRow`). */
export function CalendarCardView({
  projectId,
  data,
  card,
  open,
  onFeedback,
}: {
  projectId: string;
  data: MarketingCalendar;
  card: CalendarCard;
  open?: boolean;
  onFeedback: Feedback;
}) {
  const { t } = useTranslation();
  const { event, template } = card;
  const names = new Map(data.products.map((p) => [p.id, p.name]));
  const title = event
    ? event.title
    : template
      ? t(`${kc}.templates.${template.name}.name`)
      : '';
  const dateLabel =
    card.date ?? (template?.label ? templateDateLabel(template.label, t) : '');
  const toolLabel = event?.tool ? t(`${kc}.tools.${event.tool}`) : '';
  const purpose = event
    ? [
        dateLabel,
        event.product_ids.map((id) => names.get(id) ?? id).join(', ') ||
          t(`${kc}.company`),
        toolLabel || t(`${kc}.type.${event.type}`),
        event.format && event.format !== toolLabel ? event.format : '',
      ]
    : [dateLabel];
  return (
    <RememberedDetails
      preference={calendarDisclosureKey(card)}
      className='rounded-lg border border-line bg-surface'
      open={open}
      data-calendar-event={event?.id}
      data-date={card.date ?? ''}
    >
      <summary className='flex cursor-pointer flex-col gap-1 px-4 py-3'>
        <span className='flex flex-wrap items-center gap-2'>
          <strong>{title}</strong>
          <span className={pill(card.status)}>
            {t(`${kc}.status.${card.status}`)}
          </span>
        </span>
        <span className='text-xs text-ink-muted'>
          {purpose.filter(Boolean).join(' · ')}
        </span>
      </summary>
      <CalendarCardBody
        projectId={projectId}
        data={data}
        card={card}
        onFeedback={onFeedback}
      />
    </RememberedDetails>
  );
}

function CalendarCardBody({
  projectId,
  data,
  card,
  onFeedback,
}: {
  projectId: string;
  data: MarketingCalendar;
  card: CalendarCard;
  onFeedback: Feedback;
}) {
  const { event, template } = card;
  return (
    <div className='flex flex-col gap-2 border-t border-line px-4 py-3'>
      {template && (
        <TemplateBody
          projectId={projectId}
          data={data}
          template={template}
          onFeedback={onFeedback}
        />
      )}
      {event && data.plan_activity_ids?.includes(event.id) ? (
        <PlanCalendarActivityLink projectId={projectId} event={event} />
      ) : (
        event &&
        card.date && (
          <EventBody
            projectId={projectId}
            data={data}
            event={event}
            date={card.date}
            onFeedback={onFeedback}
          />
        )
      )}
    </div>
  );
}

function TemplateBody({
  projectId,
  data,
  template,
  onFeedback,
}: {
  projectId: string;
  data: MarketingCalendar;
  template: CalendarTemplateCard;
  onFeedback: Feedback;
}) {
  const { t } = useTranslation();
  return (
    <>
      {template.holiday && (
        <p>
          {t(`${kc}.holidayCountry`)}
          <a
            className={linkCls}
            href={MINTRUD}
            target='_blank'
            rel='noopener noreferrer'
          >
            {t(`${kc}.holidaySource`)}
          </a>
        </p>
      )}
      {template.reference && (
        <p>
          {t(`${kc}.occasion.reference`)}
          <a
            className={linkCls}
            href={EDU}
            target='_blank'
            rel='noopener noreferrer'
          >
            {t(`${kc}.occasion.referenceSource`)}
          </a>
        </p>
      )}
      <p>
        {t(`${kc}.occasion.idea`, {
          seed: t(`${kc}.templates.${template.name}.seed`),
        })}
      </p>
      {template.label && <p>{t(`${kc}.occasion.undated`)}</p>}
      {template.plans.map((plan) => (
        <PlanBlock
          key={plan.owner ?? 'company'}
          projectId={projectId}
          data={data}
          templateKey={template.key}
          plan={plan}
          onFeedback={onFeedback}
        />
      ))}
    </>
  );
}

function PlanSummary({ plan }: { plan: CalendarPlanView }) {
  const { t } = useTranslation();
  return (
    <>
      {plan.yearless && <p>{t(`${kc}.plan.yearless`)}</p>}
      {plan.status && (
        <p className='flex items-center gap-2'>
          <span
            className={pill(
              plan.status === 'ready_launch' ? 'done' : 'neutral',
            )}
          >
            {t(`${kc}.plan.status.${plan.status}`)}
          </span>
          {t(`${kc}.plan.decisionText.${plan.decision ?? 'none'}`)}
        </p>
      )}
      <p>
        {plan.campaign
          ? t(`${kc}.plan.campaignLine`, { text: plan.campaign })
          : t(`${kc}.noPlan`)}
      </p>
      {plan.preparation && (
        <p>{t(`${kc}.plan.preparationLine`, { text: plan.preparation })}</p>
      )}
    </>
  );
}

/** A plan of an occasion for one owner (legacy `g6CalendarLegacyPlan`). */
function PlanBlock({
  projectId,
  data,
  templateKey,
  plan,
  onFeedback,
}: {
  projectId: string;
  data: MarketingCalendar;
  templateKey: string;
  plan: CalendarPlanView;
  onFeedback: Feedback;
}) {
  const { t } = useTranslation();
  const { plan: save } = useCalendarMutations(projectId);
  const [decisionDraft, setDecision] = useState<CalendarDecision | ''>();
  const decision = decisionDraft ?? plan.decision ?? '';
  const [campaignDraft, setCampaign] = useState<string>();
  const campaign = campaignDraft ?? plan.campaign;
  const [preparationDraft, setPreparation] = useState<string>();
  const preparation = preparationDraft ?? plan.preparation;
  const owner = plan.owner
    ? (data.products.find((p) => p.id === plan.owner)?.name ?? '')
    : t(`${kc}.company`);
  const planned = !!(plan.decision || plan.campaign || plan.preparation);
  const submit = (e: FormEvent) => {
    e.preventDefault();
    save.mutate(
      {
        key: templateKey,
        product_id: plan.owner ?? null,
        decision: decision || null,
        campaign,
        preparation,
      },
      {
        onSuccess: () => {
          setDecision((draft) => (draft === decision ? undefined : draft));
          setCampaign((draft) => (draft === campaign ? undefined : draft));
          setPreparation((draft) =>
            draft === preparation ? undefined : draft,
          );
          onFeedback(t(`${kc}.messages.saved`));
        },
        onError: (err) => onFeedback(calendarErrorMessage(err, t)),
      },
    );
  };
  return (
    <div className='flex flex-col gap-1 rounded-md bg-canvas px-3 py-2'>
      <strong>{owner}</strong>
      <PlanSummary plan={plan} />
      <RememberedDetails preference='marketing-calendar-cards:PlanBlock'>
        <summary className='cursor-pointer text-sm'>
          {t(`${kc}.plan.${planned ? 'change' : 'schedule'}`)}
        </summary>
        <form className='mt-2 flex flex-col gap-2' onSubmit={submit}>
          <SelectField
            label={t(`${kc}.plan.decision`)}
            value={decision}
            onChange={(e) =>
              setDecision(e.target.value as CalendarDecision | '')
            }
          >
            <option value=''>{t(`${kc}.plan.decisionNone`)}</option>
            {DECISIONS.map((d) => (
              <option key={d} value={d}>
                {t(`${kc}.plan.decisions.${d}`)}
              </option>
            ))}
          </SelectField>
          <TextField
            label={t(`${kc}.plan.campaign`)}
            value={campaign}
            maxLength={2000}
            onChange={(e) => setCampaign(e.target.value)}
          />
          <TextAreaField
            label={t(`${kc}.plan.preparation`)}
            value={preparation}
            maxLength={2000}
            onChange={(e) => setPreparation(e.target.value)}
          />
          <div>
            <Button type='submit' disabled={save.isPending}>
              {t(`${kc}.plan.save`)}
            </Button>
          </div>
        </form>
      </RememberedDetails>
    </div>
  );
}

function PlanCalendarActivityLink({
  projectId,
  event,
}: {
  projectId: string;
  event: CalendarEventCard;
}) {
  const { t } = useTranslation();
  const openTarget = useOpenTarget(projectId);
  return (
    <button
      type='button'
      className={smallBtn}
      onClick={() =>
        void openTarget({
          page: { gate: 'implementation' },
          selector: `[data-plan-activity="${event.id}"] > details`,
          parent: event.product_ids.length
            ? '#g4-product-plan'
            : '#g4-company-plan',
          productId: event.product_ids[0],
        })
      }
    >
      {t('implementation.message.creative.openMaterial')}
    </button>
  );
}

function EventBody({
  projectId,
  data,
  event,
  date,
  onFeedback,
}: {
  projectId: string;
  data: MarketingCalendar;
  event: CalendarEventCard;
  date: string;
  onFeedback: Feedback;
}) {
  const { t } = useTranslation();
  const { act } = useCalendarMutations(projectId);
  const openTarget = useOpenTarget(projectId);
  const run = (action: CalendarAction) =>
    act.mutate(
      { event: event.id, action, date, revision: event.revision },
      {
        onSuccess: () => onFeedback(t(`${kc}.messages.saved`)),
        onError: (err) => onFeedback(calendarErrorMessage(err, t)),
      },
    );
  return (
    <>
      {!event.details && !event.tool && <p>{t(`${kc}.noPlan`)}</p>}
      {event.preparation && (
        <p>
          {t(`${kc}.card.preparation`, { date: event.preparation })}
          {event.preparation_late && t(`${kc}.card.late`)}
        </p>
      )}
      {event.completed_at && (
        <p>
          {t(`${kc}.card.completed`, {
            stamp: formatStamp(event.completed_at),
          })}
        </p>
      )}
      {event.details && <p className='whitespace-pre-wrap'>{event.details}</p>}
      {data.creative_material_ids?.includes(event.id) && (
        <button
          type='button'
          className={smallBtn}
          onClick={() =>
            void openTarget({
              page: { gate: 'implementation' },
              selector: `#creative-material-${event.id}`,
              hash: `creative-material-${event.id}`,
              parent: event.product_ids.length
                ? '#g4-product-plan'
                : '#g4-company-plan',
              productId: event.product_ids[0],
            })
          }
        >
          {t('implementation.message.creative.openMaterial')}
        </button>
      )}
      {event.source && (
        <p>
          <a
            className={linkCls}
            href={event.source.href}
            target='_blank'
            rel='noopener noreferrer'
          >
            {t(`${kc}.card.source`)}
          </a>
          {t(`${kc}.card.checked`, { date: event.source.checked })}
          {event.source.geography ? ` · ${event.source.geography}` : ''}
        </p>
      )}
      <div className='flex flex-wrap gap-2'>
        {event.actions
          .filter((a) => a !== 'task')
          .map((a) => (
            <button
              key={a}
              type='button'
              className={smallBtn}
              disabled={act.isPending}
              onClick={() => run(a)}
            >
              {t(`${kc}.actions.${a}`)}
            </button>
          ))}
        {event.task && !event.actions.includes('task') ? (
          <Link
            to='/projects/$projectId/gates/$gateSlug'
            params={{ projectId, gateSlug: 'reports' }}
            hash={taskAnchor(event.task)}
            className={smallBtn}
          >
            {t(`${kc}.card.openTask`)}
          </Link>
        ) : (
          event.actions.includes('task') && (
            <button
              type='button'
              className={smallBtn}
              disabled={act.isPending}
              onClick={() => run('task')}
            >
              {t(`${kc}.actions.task`)}
            </button>
          )
        )}
      </div>
      {event.editable && (
        <RememberedDetails preference='marketing-calendar-cards:EventBody'>
          <summary className='cursor-pointer text-sm'>
            {t(`${kc}.card.edit`)}
          </summary>
          <div className='mt-2'>
            <EventForm
              projectId={projectId}
              data={data}
              event={event}
              onFeedback={onFeedback}
            />
          </div>
        </RememberedDetails>
      )}
    </>
  );
}

const fromEvent = (e: CalendarEventCard): Draft => ({
  title: e.title,
  date: e.base_date,
  preparation: e.base_preparation ?? '',
  type: e.type,
  tool: e.tool,
  format: e.format,
  product_ids: e.product_ids,
  yearly: e.yearly,
  details: e.details,
  source: e.source?.href ?? '',
  checked: e.source?.checked ?? '',
  geography: e.source?.geography ?? '',
});

/** «Добавить действие» / «Редактировать мероприятие» (legacy `g6CalendarForm`). */
export function EventForm({
  projectId,
  data,
  event,
  initial,
  titleRef,
  onFeedback,
  onCreated,
}: {
  projectId: string;
  data: MarketingCalendar;
  event?: CalendarEventCard;
  initial?: Draft;
  titleRef?: RefObject<HTMLInputElement | null>;
  onFeedback: Feedback;
  onCreated?: () => void;
}) {
  const { t } = useTranslation();
  const { add, edit } = useCalendarMutations(projectId);
  const [draft, setDraft] = useState<Draft>(() =>
    event ? fromEvent(event) : (initial ?? newDraft(data.view.date)),
  );
  const set = (patch: Partial<Draft>) => setDraft((d) => ({ ...d, ...patch }));
  const pending = add.isPending || edit.isPending;
  const submit = (e: FormEvent) => {
    e.preventDefault();
    const body: CalendarEventInput = { ...draft, revision: event?.revision };
    const done = {
      onSuccess: () => {
        onFeedback(t(`${kc}.messages.saved`));
        if (!event) {
          setDraft(
            newDraft(
              data.view.date,
              data.view.scope === 'product'
                ? (data.view.product ?? undefined)
                : undefined,
            ),
          );
          onCreated?.();
        }
      },
      onError: (err: unknown) => onFeedback(calendarErrorMessage(err, t)),
    };
    if (event) edit.mutate({ event: event.id, body }, done);
    else add.mutate(body, done);
  };
  const id = event?.id ?? 'new';
  return (
    <form className='flex flex-col gap-3' onSubmit={submit}>
      <label className='flex flex-col gap-1 text-sm'>
        <span className='font-medium'>{t(`${kc}.form.title`)}</span>
        <input
          ref={titleRef}
          name='title'
          required
          maxLength={220}
          className='h-10 rounded-lg border border-line bg-surface px-3'
          value={draft.title}
          onChange={(e) => set({ title: e.target.value })}
        />
      </label>
      <TextField
        label={t(`${kc}.form.date`)}
        type='date'
        required
        value={draft.date}
        onChange={(e) => set({ date: e.target.value })}
      />
      <TextField
        label={t(`${kc}.form.preparation`)}
        type='date'
        value={draft.preparation}
        onChange={(e) => set({ preparation: e.target.value })}
      />
      <SelectField
        label={t(`${kc}.form.type`)}
        value={draft.type}
        onChange={(e) => set({ type: e.target.value as CalendarEventType })}
      >
        {EVENT_TYPES.map((k) => (
          <option key={k} value={k}>
            {t(`${kc}.type.${k}`)}
          </option>
        ))}
      </SelectField>
      <SelectField
        label={t(`${kc}.form.tool`)}
        value={draft.tool}
        onChange={(e) => set({ tool: e.target.value })}
      >
        <option value=''>{t(`${kc}.form.noTool`)}</option>
        {data.view.form_tools.map((tool) => (
          <option key={tool} value={tool}>
            {t(`${kc}.tools.${tool}`)}
          </option>
        ))}
      </SelectField>
      <TextField
        label={t(`${kc}.form.format`)}
        maxLength={160}
        value={draft.format}
        onChange={(e) => set({ format: e.target.value })}
      />
      {data.products.length > 0 && (
        <label className='flex flex-col gap-1 text-sm'>
          <span className='font-medium'>{t(`${kc}.form.products`)}</span>
          <select
            multiple
            size={4}
            aria-describedby={`calendar-products-hint-${id}`}
            className='rounded-lg border border-line bg-surface px-2 py-1'
            value={draft.product_ids}
            onChange={(e) =>
              set({
                product_ids: [...e.target.selectedOptions].map((o) => o.value),
              })
            }
          >
            {data.products.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
          <small
            id={`calendar-products-hint-${id}`}
            className='text-xs text-ink-muted'
          >
            {t(`${kc}.form.productsHint`)}
          </small>
        </label>
      )}
      <SelectField
        label={t(`${kc}.form.repeat`)}
        value={draft.yearly ? 'yearly' : ''}
        onChange={(e) => set({ yearly: e.target.value === 'yearly' })}
      >
        <option value=''>{t(`${kc}.form.once`)}</option>
        <option value='yearly'>{t(`${kc}.form.yearly`)}</option>
      </SelectField>
      <TextAreaField
        label={t(`${kc}.form.details`)}
        maxLength={1000}
        value={draft.details}
        onChange={(e) => set({ details: e.target.value })}
      />
      <RememberedDetails
        preference='marketing-calendar-cards:EventForm'
        open={draft.type === 'external' && !draft.source ? true : undefined}
      >
        <summary className='cursor-pointer text-sm'>
          {t(`${kc}.form.source`)}
        </summary>
        <div className='mt-2 flex flex-col gap-3'>
          <TextField
            label={t(`${kc}.form.href`)}
            type='url'
            value={draft.source}
            onChange={(e) => set({ source: e.target.value })}
          />
          <TextField
            label={t(`${kc}.form.checked`)}
            type='date'
            value={draft.checked}
            onChange={(e) => set({ checked: e.target.value })}
          />
          <TextField
            label={t(`${kc}.form.geography`)}
            maxLength={160}
            value={draft.geography}
            onChange={(e) => set({ geography: e.target.value })}
          />
        </div>
      </RememberedDetails>
      <div>
        <Button type='submit' disabled={pending}>
          {t(`${kc}.form.${event ? 'save' : 'create'}`)}
        </Button>
      </div>
    </form>
  );
}
