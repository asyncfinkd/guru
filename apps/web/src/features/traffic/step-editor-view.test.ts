import type {
  TrafficLayout,
  TrafficService,
  TrafficServiceStep,
} from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import {
  editGroups,
  EXTRA_GROUP,
  fieldNames,
  formOf,
  hasData,
  newStepId,
  removeStep,
  saveStep,
} from './step-editor-view';

const step = (
  id: string,
  over: Partial<TrafficServiceStep> = {},
): TrafficServiceStep =>
  ({
    id,
    title: '',
    what: `what ${id}`,
    where: 'w',
    check: 'c',
    troubleshooting: '',
    reconciliation: '',
    source_url: '',
    site_context: false,
    needs_crm: false,
    result: null,
    fields: [],
    system_fields: [],
    ...over,
  }) as TrafficServiceStep;

const layout: TrafficLayout = {
  groups: [
    { title: 'A', steps: ['a', 'b'] },
    { title: 'B', steps: [] },
  ],
  edits: {},
  added: [],
  template_ids: ['a', 'b'],
};

describe('step editor («Gate 2 · Step editor»)', () => {
  it('lists every layout group, empty ones too', () => {
    const service = {
      layout,
      sections: [{ steps: [step('a'), step('b')] }],
    } as unknown as TrafficService;
    const groups = editGroups(service);
    expect(groups.map((g) => g.title)).toEqual(['A', 'B']);
    expect(groups[0]!.steps.map((s) => s.id)).toEqual(['a', 'b']);
    expect(groups[1]!.steps).toEqual([]);
  });

  it("names system fields before the step's own", () => {
    const s = step('a', {
      system_fields: ['Адрес сайта из Gate 0'],
      fields: [{ id: 'f', label: 'ID', kind: 'text', value: '' }],
    });
    expect(fieldNames(s)).toEqual(['Адрес сайта из Gate 0', 'ID']);
  });

  it('asks before deleting a step with data', () => {
    expect(hasData(step('a'), '', '')).toBe(false);
    expect(hasData(step('a', { result: 'done' }), '', '')).toBe(true);
    expect(hasData(step('a', { site_context: true }), 'https://x.ru', '')).toBe(
      true,
    );
    expect(hasData(step('a', { needs_crm: true }), '', '')).toBe(false);
    expect(
      hasData(
        step('a', {
          fields: [{ id: 'f', label: 'x', kind: 'text', value: ' 1 ' }],
        }),
        '',
        '',
      ),
    ).toBe(true);
  });

  it('removes a step with its form', () => {
    const l = { ...layout, edits: { a: { ...formOf(step('a')), fields: [] } } };
    const next = removeStep(l, 'a');
    expect(next.groups[0]!.steps).toEqual(['b']);
    expect(next.edits).toEqual({});
  });

  it('saves every field of the form and adds new steps to their group', () => {
    const form = {
      ...formOf(step('a')),
      what: '  Новый текст ',
      fields: [{ id: 'f1', label: ' ', kind: 'url' as const }],
    };
    const edited = saveStep(layout, { id: 'a' }, form, false);
    expect(edited.edits['a']).toEqual({
      what: 'Новый текст',
      where: 'w',
      check: 'c',
      troubleshooting: '',
      reconciliation: '',
      source_url: '',
      fields: [{ id: 'f1', label: 'Поле', kind: 'url' }],
    });
    expect(
      saveStep(layout, { id: 'a' }, form, true).edits['a']!.fields,
    ).toEqual([]);
    const id = newStepId();
    expect(id).toMatch(/^custom_[0-9a-f]{32}$/);
    const added = saveStep(
      layout,
      { groupIndex: 1, newId: id },
      formOf(null),
      false,
    );
    expect(added.groups[1]!.steps).toEqual([id]);
    expect(added.added).toEqual([id]);
    const extra = saveStep(
      layout,
      { groupIndex: 2, newId: id },
      formOf(null),
      false,
    );
    expect(extra.groups[2]).toEqual({ title: EXTRA_GROUP, steps: [id] });
  });
});
