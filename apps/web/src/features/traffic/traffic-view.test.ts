import type {
  TrafficService,
  TrafficServiceStep,
  ProductTrafficService,
  ProductTrafficStep,
} from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import {
  currentStep,
  groupProgress,
  groupStatus,
  productHint,
  productNumbers,
  reviewButtons,
  stepNumber,
  stepOffsets,
  stepTitle,
  vkGroup,
} from './traffic-view';

const step = (
  id: string,
  done: boolean,
  title = '',
  state?: TrafficServiceStep['state'],
): TrafficServiceStep => ({
  id,
  title,
  what: `what ${id}`,
  where: '',
  check: '',
  source_url: '',
  troubleshooting: '',
  reconciliation: '',
  guide: [],
  site_context: false,
  state: state ?? (done ? 'ready' : 'not_started'),
  result: done ? 'done' : null,
  ok_label: '',
  fail_label: '',
  needs_crm: false,
  markdown: false,
  review: 'none',
  number: '',
  optional: false,
  can_pass: true,
  links: [],
  fields: [],
  system_fields: [],
  custom: false,
});

describe('traffic readiness view', () => {
  it('titles and numbers steps like live', () => {
    expect(stepTitle(step('a', false, 'Title'))).toBe('Title');
    expect(stepTitle(step('a', false))).toBe('what a');
    expect(stepNumber(false, 0, 2)).toBe('03');
    expect(stepNumber(true, 1, 0)).toBe('2.1');
    expect(stepNumber(true, 2, 0, '3.1.1')).toBe('3.1.1');
  });

  it('keeps counting across titled groups', () => {
    const service = {
      sections: [
        {
          title: 'a',
          steps: [step('a', false), step('b', false), step('c', false)],
        },
        { title: 'b', steps: [step('d', false)] },
      ],
    } as TrafficService;
    expect(stepOffsets(service)).toEqual([0, 3]);
  });

  it('opens the first step that is not done', () => {
    const service = {
      status: 'in_progress',
      sections: [{ title: '', steps: [step('a', true), step('b', false)] }],
    } as TrafficService;
    expect(currentStep(service)).toBe('b');
    expect(currentStep({ ...service, status: 'not_needed' })).toBeNull();
    const skipped = { ...step('b', false), state: 'not_needed' as const };
    expect(
      currentStep({
        ...service,
        sections: [
          {
            ...service.sections[0]!,
            steps: [step('a', true), skipped, step('c', false)],
          },
        ],
      }),
    ).toBe('c');
  });

  it('offers the buttons of a reviewed step', () => {
    const s = step('a', false);
    expect(reviewButtons(s)).toEqual([]);
    expect(reviewButtons({ ...s, review: 'three' })).toEqual([
      'done',
      'review',
      'failed',
    ]);
    expect(reviewButtons({ ...s, review: 'confirm' })).toEqual([
      'done',
      'failed',
    ]);
    expect(reviewButtons({ ...s, review: 'three', optional: true })).toEqual([
      'done',
      'review',
      'failed',
      'not_needed',
    ]);
  });

  it('counts a group of services', () => {
    const of = (status: TrafficService['status']) =>
      ({ status }) as TrafficService;
    expect(
      groupProgress([of('ready'), of('not_needed'), of('in_progress')]),
    ).toEqual({
      ready: 1,
      total: 2,
      notNeeded: 1,
    });
  });

  it('summarizes applicable sections without marking an empty group ready', () => {
    const of = (status: TrafficService['status']) => ({ status });
    expect(groupStatus([])).toBe('not_needed');
    expect(groupStatus([of('not_needed')])).toBe('not_needed');
    expect(groupStatus([of('ready'), of('not_needed')])).toBe('ready');
    expect(groupStatus([of('ready'), of('not_started')])).toBe('in_progress');
    expect(groupStatus([of('ready'), of('recheck')])).toBe('recheck');
    expect(groupStatus([of('recheck'), of('problem')])).toBe('problem');
  });

  it('sums the VK group like live', () => {
    const of = (status: TrafficService['status'], done = 0, total = 10) =>
      ({ status, done, total }) as TrafficService;
    expect(vkGroup([of('not_started'), of('not_started', 0, 16)])).toEqual({
      status: 'not_started',
      done: 0,
      total: 26,
      ready: 0,
      count: 2,
    });
    expect(vkGroup([of('ready', 10), of('in_progress', 3, 16)]).status).toBe(
      'in_progress',
    );
    expect(vkGroup([of('ready', 10), of('problem', 3, 16)]).status).toBe(
      'problem',
    );
    expect(vkGroup([of('ready', 10), of('not_needed', 0, 0)])).toMatchObject({
      status: 'ready',
      ready: 2,
    });
  });
});

describe('product services', () => {
  const step = (id: string, ready = false) =>
    ({ id, what: id, ready }) as ProductTrafficStep;
  const service = (sections: ProductTrafficStep[][]) =>
    ({
      sections: sections.map((steps, i) => ({ title: String(i), steps })),
    }) as ProductTrafficService;

  it('numbers steps across sections like live', () => {
    expect(
      productNumbers(service([[step('a'), step('b')], [step('c')]])),
    ).toEqual({ a: '01', b: '02', c: '03' });
  });

  it('points at the first step that does not count', () => {
    expect(
      productHint(service([[step('a', true), step('b')], [step('c')]])),
    ).toEqual({
      id: 'b',
      number: '1.2',
      what: 'b',
    });
    expect(productHint(service([[step('a', true)], [step('c')]]))?.number).toBe(
      '2.1',
    );
    expect(productHint(service([[step('a', true)]]))).toBeNull();
  });
});
