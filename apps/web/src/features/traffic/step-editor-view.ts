import type {
  TrafficCustomField,
  TrafficLayout,
  TrafficService,
  TrafficServiceStep,
  TrafficStepEdit,
} from '@guru/api-client';

/** The step editor (docs/domain/01-gates-0-2.md «Gate 2 · Step editor»; legacy `gate2-step-editor.js`): pure
 * layout changes, sent whole to `PUT …/services/{service_id}/layout`. */

const hex = () => crypto.randomUUID().replaceAll('-', '');
export const newStepId = () => `custom_${hex()}`;
export const newFieldId = () => `field_${hex()}`;

/** The legacy group a new step lands in when its group is missing. */
export const EXTRA_GROUP = 'Дополнительно';

/** One group of the edit view: its title and the steps of the project's version, in layout order. */
export type EditGroup = { title: string; steps: TrafficServiceStep[] };

/** The edit view: every layout group (empty ones too), the steps looked up in the built sections. */
export function editGroups(service: TrafficService): EditGroup[] {
  const steps = new Map(
    service.sections.flatMap((s) => s.steps).map((s) => [s.id, s]),
  );
  return (service.layout?.groups ?? []).map((g) => ({
    title: g.title,
    steps: g.steps
      .map((id) => steps.get(id))
      .filter((s): s is TrafficServiceStep => !!s),
  }));
}

/** «Поля: …» of a compact row: system fields, then the step's own. */
export function fieldNames(step: TrafficServiceStep): string[] {
  return [...step.system_fields, ...step.fields.map((f) => f.label)];
}

/** Deleting asks first when the step holds data (legacy `g2StepSourceHasData`): a mark, a field value or a Gate 0
 * value it shows. */
export function hasData(
  step: TrafficServiceStep,
  website: string,
  crm: string,
): boolean {
  return (
    step.result === 'done' ||
    step.fields.some((f) => f.value.trim() !== '') ||
    (step.site_context && website.trim() !== '') ||
    (step.needs_crm && crm.trim() !== '')
  );
}

export function removeStep(layout: TrafficLayout, id: string): TrafficLayout {
  const edits = { ...layout.edits };
  delete edits[id];
  return {
    ...layout,
    groups: layout.groups.map((g) => ({
      ...g,
      steps: g.steps.filter((s) => s !== id),
    })),
    added: layout.added.filter((s) => s !== id),
    edits,
  };
}

/** What the form holds. */
export type StepForm = Omit<TrafficStepEdit, 'fields'> & {
  fields: TrafficCustomField[];
};

export function formOf(step: TrafficServiceStep | null): StepForm {
  return {
    what: step?.what ?? '',
    where: step?.where ?? '',
    check: step?.check ?? '',
    troubleshooting: step?.troubleshooting ?? '',
    reconciliation: step?.reconciliation ?? '',
    source_url: step?.source_url ?? '',
    fields: step
      ? step.fields.map(({ id, label, kind }) => ({ id, label, kind }))
      : [],
  };
}

/** «Готово» of the form (legacy `g2StepSaveForm`): every field is saved; a new step joins its group. A step with
 * system fields keeps no own fields. */
export function saveStep(
  layout: TrafficLayout,
  target: { id: string } | { groupIndex: number; newId: string },
  form: StepForm,
  systemFields: boolean,
): TrafficLayout {
  const trim = (s: string) => s.trim();
  const edit: TrafficStepEdit = {
    what: trim(form.what),
    where: trim(form.where),
    check: trim(form.check),
    troubleshooting: trim(form.troubleshooting),
    reconciliation: trim(form.reconciliation),
    source_url: trim(form.source_url),
    fields: systemFields
      ? []
      : form.fields.map((f) => ({ ...f, label: trim(f.label) || 'Поле' })),
  };
  if ('id' in target)
    return { ...layout, edits: { ...layout.edits, [target.id]: edit } };
  const groups = layout.groups.map((g) => ({ ...g, steps: [...g.steps] }));
  const group =
    groups[target.groupIndex] ??
    (groups[target.groupIndex] = { title: EXTRA_GROUP, steps: [] });
  group.steps.push(target.newId);
  return {
    ...layout,
    groups,
    added: [...layout.added, target.newId],
    edits: { ...layout.edits, [target.newId]: edit },
  };
}
