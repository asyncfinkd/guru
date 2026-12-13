import type { NavigatorMissingItem } from '@guru/api-client';
import ru from '@guru/content/locales/ru.json';
import type { TFunction } from 'i18next';
import { describe, expect, it } from 'vitest';

import { navTarget } from './navigator-anchors';
import { missingLabel, missingTarget } from './navigator-missing-model';

const lookup = (path: string): unknown =>
  path
    .split('.')
    .reduce<unknown>(
      (o, k) => (o as Record<string, unknown> | undefined)?.[k],
      ru,
    );
const t = ((key: string, vars: Record<string, unknown> = {}) =>
  String(lookup(key)).replace(/\{\{(\w+)\}\}/g, (_, v: string) =>
    String(vars[v]),
  )) as unknown as TFunction;

const item = (x: Partial<NavigatorMissingItem>): NavigatorMissingItem => ({
  kind: 'block',
  field: null,
  filled: false,
  step: null,
  number: null,
  title: null,
  ...x,
});

describe('05 «What blocks readiness»: «Не хватает:»', () => {
  it("names the field, the tool's «Сервис», the step and the site check", () => {
    expect(
      missingLabel(t, 'project-goal', item({ kind: 'field', field: 'metric' })),
    ).toBe('Основной показатель');
    expect(
      missingLabel(
        t,
        'tool:pr_publications',
        item({ kind: 'field', field: 'service' }),
      ),
    ).toBe('Заполните поле «Сервис»');
    expect(
      missingLabel(
        t,
        'tool:pr_publications',
        item({ kind: 'field', field: 'service', filled: true }),
      ),
    ).toBe('Проверьте поле «Сервис»');
    expect(
      missingLabel(
        t,
        'company-ga4',
        item({ kind: 'step', step: 's1', number: 3, title: 'Создать ресурс' }),
      ),
    ).toBe('Шаг 03: Создать ресурс');
    expect(
      missingLabel(t, 'company-domain', item({ kind: 'site_check' })),
    ).toBe('Проверить сайт: получить актуальный результат автоматически');
    expect(missingLabel(t, 'basic-info', item({}))).toBe('Заполните блок');
  });

  it('links a line to the field or the step inside its block', () => {
    const goal = navTarget('starting-point', 'project-goal', 'company', null);
    if (!goal) throw new Error('no target');
    expect(
      missingTarget(
        goal,
        'starting-point',
        'project-goal',
        item({ kind: 'field', field: 'budget' }),
      ),
    ).toMatchObject({
      selector:
        '#gate0-block-project-goal [data-goal-primary] [data-field="budget"]',
      parent: '#gate0-block-project-goal',
    });
    const ga4 = navTarget('traffic-readiness', 'company-ga4', 'company', null);
    if (!ga4) throw new Error('no target');
    expect(
      missingTarget(
        ga4,
        'traffic-readiness',
        'company-ga4',
        item({ kind: 'step', step: 's1' }),
      ),
    ).toMatchObject({
      selector: '#g2-company-ga4-s1',
      parent: '#g2-group-google',
    });
    expect(
      missingTarget(ga4, 'traffic-readiness', 'company-ga4', item({})),
    ).toBe(ga4);
  });
});
