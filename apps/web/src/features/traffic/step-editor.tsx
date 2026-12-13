import {
  type TrafficCustomField,
  type TrafficFieldKind,
  type TrafficLayout,
  type TrafficReadiness,
  type TrafficService,
  type TrafficServiceStep,
  type TrafficStepResult,
  unwrap,
} from '@guru/api-client';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import {
  createContext,
  type ReactNode,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { useTranslation } from 'react-i18next';

import { Alert } from '../../components/ui';
import { api, errorMessage } from '../../lib/api';
import { trafficReadinessQuery } from './traffic-query';
import {
  editGroups,
  fieldNames,
  formOf,
  hasData,
  newFieldId,
  newStepId,
  removeStep,
  saveStep,
  type StepForm,
} from './step-editor-view';

const k = 'traffic.editor';
const textButton = 'text-sm font-semibold hover:underline disabled:opacity-50';
const input =
  'w-full rounded-md border border-line bg-surface px-3 py-2 text-sm font-normal text-ink focus:outline-none focus:ring-2 focus:ring-ink/20';

type Draft = { id: string } | { groupIndex: number; newId: string };
type ActiveDraft = { serviceId: string; draft: Draft };

/** Only one service can have its step editor open at a time. */
const ActiveForm = createContext<{
  activeForm: ActiveDraft | null;
  openForm: (draft: ActiveDraft) => void;
  closeForm: (serviceId?: string) => void;
}>({
  activeForm: null,
  openForm: () => {},
  closeForm: () => {},
});

export function StepEditorProvider({ children }: { children: ReactNode }) {
  const [activeForm, setActiveForm] = useState<ActiveDraft | null>(null);
  const value = useMemo(
    () => ({
      activeForm,
      openForm: setActiveForm,
      closeForm: (serviceId?: string) =>
        setActiveForm((current) =>
          !serviceId || current?.serviceId === serviceId ? null : current,
        ),
    }),
    [activeForm],
  );
  return <ActiveForm.Provider value={value}>{children}</ActiveForm.Provider>;
}

/** The removed step kept for «Отменить» for 6 s (legacy `g2StepUndo`). */
type Undo = {
  layout: TrafficLayout;
  stepId: string;
  result: TrafficStepResult | null;
  values: Record<string, string>;
};

/** «Изменить» of a company service (docs/domain/01-gates-0-2.md «Gate 2 · Step editor»): the compact list with
 * «Изменить» / «Удалить» per step, «+ Добавить шаг» per group and the step form. */
export function StepEditor({
  projectId,
  service,
  website,
  crm,
}: {
  projectId: string;
  service: TrafficService;
  website: string;
  crm: string;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const { activeForm, openForm, closeForm } = useContext(ActiveForm);
  const [confirming, setConfirming] = useState('');
  const [undo, setUndo] = useState<Undo | null>(null);
  const draft = activeForm?.serviceId === service.id ? activeForm.draft : null;
  const layout = service.layout as TrafficLayout;

  const save = useMutation({
    mutationFn: (body: {
      layout: TrafficLayout;
      restore?: {
        step_id: string;
        result: TrafficStepResult | null;
        values: Record<string, string>;
      };
    }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/traffic-readiness/services/{service_id}/layout',
          {
            params: { path: { id: projectId, service_id: service.id } },
            body: { layout: body.layout, restore: body.restore ?? null },
          },
        ),
      ),
    onSuccess: (next: TrafficReadiness) =>
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });

  useEffect(() => {
    if (!undo) return;
    const timer = setTimeout(() => setUndo(null), 6000);
    return () => clearTimeout(timer);
  }, [undo]);

  const open = (d: Draft) => {
    openForm({ serviceId: service.id, draft: d });
    setConfirming('');
  };
  const close = () => {
    closeForm(service.id);
    setConfirming('');
  };
  const remove = (step: TrafficServiceStep) => {
    const values = Object.fromEntries(step.fields.map((f) => [f.id, f.value]));
    save.mutate(
      { layout: removeStep(layout, step.id) },
      {
        onSuccess: () => {
          close();
          setUndo({
            layout,
            stepId: step.id,
            result: step.result ?? null,
            values,
          });
        },
      },
    );
  };

  const groups = editGroups(service);
  let index = 0;
  return (
    <div
      className='flex flex-col gap-4'
      onKeyDown={(e) => {
        if (e.key === 'Escape' && (draft || confirming)) {
          e.preventDefault();
          close();
        }
      }}
    >
      {save.isError && (
        <Alert>{errorMessage(save.error, t('errors.generic'))}</Alert>
      )}
      {groups.map((group, gi) => {
        const adding = draft && 'newId' in draft && draft.groupIndex === gi;
        return (
          <section key={gi} className='flex flex-col'>
            {group.title && (
              <h4 className='text-sm font-semibold'>{group.title}</h4>
            )}
            <ol className='flex flex-col'>
              {group.steps.map((step) => {
                const number = String(++index).padStart(2, '0');
                if (draft && 'id' in draft && draft.id === step.id)
                  return (
                    <li
                      key={step.id}
                      className='border-b border-line py-4 sm:pl-[72px]'
                    >
                      <StepFormView
                        title={t(`${k}.editTitle`)}
                        step={step}
                        pending={save.isPending}
                        onCancel={close}
                        onSave={(form) =>
                          save.mutate(
                            {
                              layout: saveStep(
                                layout,
                                { id: step.id },
                                form,
                                step.system_fields.length > 0,
                              ),
                            },
                            { onSuccess: close },
                          )
                        }
                      />
                    </li>
                  );
                const names = fieldNames(step);
                return (
                  <li key={step.id} className='border-b border-line'>
                    <div className='grid grid-cols-[28px_32px_minmax(0,1fr)] items-center gap-3 py-3 sm:grid-cols-[28px_32px_minmax(0,1fr)_auto]'>
                      <span className='text-xs font-semibold text-ink-muted'>
                        {number}
                      </span>
                      <span
                        aria-hidden='true'
                        className='flex h-6 w-6 items-center justify-center rounded-full border border-line text-xs opacity-70'
                      >
                        {step.state === 'ready'
                          ? '✓'
                          : step.state === 'problem'
                            ? '!'
                            : ''}
                      </span>
                      <span className='flex min-w-0 flex-col gap-0.5'>
                        <strong className='text-sm font-semibold break-words'>
                          {step.what}
                        </strong>
                        <small className='text-xs text-ink-muted'>
                          {names.length
                            ? t(`${k}.fields`, { names: names.join(', ') })
                            : t(`${k}.noFields`)}
                        </small>
                      </span>
                      <span className='col-start-3 flex flex-wrap items-center gap-3 sm:col-start-auto'>
                        <button
                          type='button'
                          className={textButton}
                          onClick={() => open({ id: step.id })}
                        >
                          {t(`${k}.edit`)}
                        </button>
                        <button
                          type='button'
                          className={`${textButton} text-status-problem`}
                          disabled={save.isPending}
                          onClick={() => {
                            if (hasData(step, website, crm)) {
                              closeForm();
                              setConfirming(step.id);
                            } else remove(step);
                          }}
                        >
                          {t(`${k}.delete`)}
                        </button>
                      </span>
                    </div>
                    {confirming === step.id && (
                      <div className='flex flex-wrap items-center justify-between gap-3 border-t border-line py-3 text-sm sm:pl-[72px]'>
                        <span>
                          {t(`${k}.confirmDelete`, { title: step.what })}
                        </span>
                        <span className='flex gap-3'>
                          <button
                            type='button'
                            className={textButton}
                            autoFocus
                            onClick={() => setConfirming('')}
                          >
                            {t(`${k}.cancel`)}
                          </button>
                          <button
                            type='button'
                            className={`${textButton} text-status-problem`}
                            disabled={save.isPending}
                            onClick={() => remove(step)}
                          >
                            {t(`${k}.delete`)}
                          </button>
                        </span>
                      </div>
                    )}
                  </li>
                );
              })}
              {adding && (
                <li className='border-b border-line py-4 sm:pl-[72px]'>
                  <StepFormView
                    title={t(`${k}.newTitle`)}
                    step={null}
                    pending={save.isPending}
                    onCancel={close}
                    onSave={(form) =>
                      save.mutate(
                        {
                          layout: saveStep(
                            layout,
                            { groupIndex: gi, newId: draft.newId },
                            form,
                            false,
                          ),
                        },
                        { onSuccess: close },
                      )
                    }
                  />
                </li>
              )}
            </ol>
            {!group.steps.length && !adding && (
              <p className='mt-3 text-xs text-ink-muted sm:ml-[72px]'>
                {t(`${k}.empty`)}
              </p>
            )}
            <button
              type='button'
              className={`${textButton} mt-2 self-start sm:ml-[72px]`}
              onClick={() => open({ groupIndex: gi, newId: newStepId() })}
            >
              {t(`${k}.addStep`)}
            </button>
          </section>
        );
      })}
      {undo && (
        <div
          role='status'
          className='fixed bottom-5 left-1/2 z-50 flex -translate-x-1/2 items-center gap-1.5 rounded-md border border-line bg-surface px-4 py-2.5 text-sm whitespace-nowrap shadow-lg'
        >
          {t(`${k}.deleted`)}
          <button
            type='button'
            className='font-semibold underline'
            onClick={() => {
              const u = undo;
              setUndo(null);
              save.mutate({
                layout: u.layout,
                restore: {
                  step_id: u.stepId,
                  result: u.result,
                  values: u.values,
                },
              });
            }}
          >
            {t(`${k}.undo`)}
          </button>
        </div>
      )}
    </div>
  );
}

const kinds: TrafficFieldKind[] = ['text', 'digits', 'url'];

/** «Изменить шаг» / «Новый шаг» (legacy `g2StepEditorForm`). */
function StepFormView({
  title,
  step,
  pending,
  onCancel,
  onSave,
}: {
  title: string;
  step: TrafficServiceStep | null;
  pending: boolean;
  onCancel: () => void;
  onSave: (form: StepForm) => void;
}) {
  const { t } = useTranslation();
  const [form, setForm] = useState<StepForm>(() => formOf(step));
  const [error, setError] = useState(false);
  const whatRef = useRef<HTMLTextAreaElement>(null);
  const system = step?.system_fields ?? [];
  useEffect(() => whatRef.current?.focus(), []);
  const set = (key: keyof Omit<StepForm, 'fields'>, value: string) =>
    setForm((f) => ({ ...f, [key]: value }));
  const setField = (id: string, patch: Partial<TrafficCustomField>) =>
    setForm((f) => ({
      ...f,
      fields: f.fields.map((x) => (x.id === id ? { ...x, ...patch } : x)),
    }));
  const area = (
    key: 'where' | 'check' | 'troubleshooting' | 'reconciliation',
  ) => (
    <label
      key={key}
      className='flex flex-col gap-1 text-xs font-bold text-ink-muted'
    >
      <span>{t(`${k}.${key}`)}</span>
      <textarea
        rows={1}
        className={`${input} resize-y`}
        value={form[key]}
        onChange={(e) => set(key, e.target.value)}
      />
    </label>
  );

  return (
    <form
      className='flex w-full max-w-[780px] flex-col gap-4'
      onSubmit={(e) => {
        e.preventDefault();
        if (!form.what.trim()) {
          setError(true);
          whatRef.current?.focus();
          return;
        }
        onSave(form);
      }}
    >
      <h5 className='text-sm font-semibold'>{title}</h5>
      <label className='flex flex-col gap-1 text-xs font-bold text-ink-muted'>
        <span>{t(`${k}.what`)}</span>
        <textarea
          ref={whatRef}
          rows={2}
          required
          className={`${input} resize-y`}
          value={form.what}
          onChange={(e) => set('what', e.target.value)}
        />
      </label>
      {error && (
        <small className='text-xs font-bold'>{t(`${k}.whatRequired`)}</small>
      )}
      <div className='flex flex-col gap-3'>
        {area('where')}
        {area('check')}
        {area('troubleshooting')}
        {area('reconciliation')}
        <label className='flex flex-col gap-1 text-xs font-bold text-ink-muted'>
          <span>{t(`${k}.source`)}</span>
          <input
            type='url'
            className={input}
            value={form.source_url}
            onChange={(e) => set('source_url', e.target.value)}
          />
        </label>
      </div>
      <div className='flex flex-col gap-2.5'>
        <strong className='text-sm font-semibold'>
          {t(`${k}.stepFields`)}
        </strong>
        {system.length > 0 ? (
          <p className='text-xs text-ink-muted'>
            {t(`${k}.systemFields`, { names: system.join(', ') })}
          </p>
        ) : (
          <>
            {form.fields.map((f) => (
              <div
                key={f.id}
                className='grid grid-cols-[minmax(0,1fr)_minmax(110px,40%)] items-end gap-2.5 sm:grid-cols-[minmax(0,1fr)_minmax(120px,180px)_auto]'
              >
                <label className='flex flex-col gap-1 text-xs font-bold text-ink-muted'>
                  <span>{t(`${k}.fieldName`)}</span>
                  <input
                    className={input}
                    value={f.label}
                    onChange={(e) => setField(f.id, { label: e.target.value })}
                  />
                </label>
                <label className='flex flex-col gap-1 text-xs font-bold text-ink-muted'>
                  <span>{t(`${k}.fieldType`)}</span>
                  <select
                    className={input}
                    value={f.kind}
                    onChange={(e) =>
                      setField(f.id, {
                        kind: e.target.value as TrafficFieldKind,
                      })
                    }
                  >
                    {kinds.map((kind) => (
                      <option key={kind} value={kind}>
                        {t(`${k}.kinds.${kind}`)}
                      </option>
                    ))}
                  </select>
                </label>
                <button
                  type='button'
                  className={`${textButton} justify-self-start text-status-problem`}
                  onClick={() =>
                    setForm((x) => ({
                      ...x,
                      fields: x.fields.filter((y) => y.id !== f.id),
                    }))
                  }
                >
                  {t(`${k}.removeField`)}
                </button>
              </div>
            ))}
            <button
              type='button'
              className={`${textButton} self-start`}
              onClick={() =>
                setForm((x) => ({
                  ...x,
                  fields: [
                    ...x.fields,
                    { id: newFieldId(), label: '', kind: 'text' },
                  ],
                }))
              }
            >
              {t(`${k}.addField`)}
            </button>
          </>
        )}
      </div>
      <div className='flex justify-end gap-3'>
        <button type='button' className={textButton} onClick={onCancel}>
          {t(`${k}.cancel`)}
        </button>
        <button
          type='submit'
          className={`${textButton} font-bold`}
          disabled={pending}
        >
          {t(`${k}.save`)}
        </button>
      </div>
    </form>
  );
}

/** A field the user gave a step, in the normal view; saved on change (legacy `g2StepCustomFieldControl`). */
export function StepFieldInputs({
  projectId,
  serviceId,
  step,
  disabled,
}: {
  projectId: string;
  serviceId: string;
  step: TrafficServiceStep;
  disabled: boolean;
}) {
  const qc = useQueryClient();
  const save = useMutation({
    mutationFn: ({ field, value }: { field: string; value: string }) =>
      unwrap(
        api.PUT(
          '/api/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}/fields/{field_id}',
          {
            params: {
              path: {
                id: projectId,
                service_id: serviceId,
                step_id: step.id,
                field_id: field,
              },
            },
            body: { value },
          },
        ),
      ),
    onSuccess: (next) =>
      qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });
  if (!step.fields.length) return null;
  return (
    <div className='flex w-full max-w-[420px] flex-col gap-2.5'>
      {step.fields.map((f) => (
        <label
          key={f.id}
          className={`flex flex-col gap-1 text-xs font-bold text-ink-muted ${f.kind === 'digits' ? 'max-w-[180px]' : ''}`}
        >
          <span>{f.label}</span>
          <input
            type={f.kind === 'url' ? 'url' : 'text'}
            inputMode={f.kind === 'digits' ? 'numeric' : undefined}
            pattern={f.kind === 'digits' ? '[0-9]*' : undefined}
            className={input}
            defaultValue={f.value}
            disabled={disabled}
            onBlur={(e) => {
              if (e.target.value !== f.value)
                save.mutate({ field: f.id, value: e.target.value });
            }}
          />
        </label>
      ))}
    </div>
  );
}
