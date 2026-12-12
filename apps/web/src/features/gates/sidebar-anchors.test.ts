import ru from '@guru/content/locales/ru.json';
import { describe, expect, it } from 'vitest';

import { stepAnchor, stepTitle, stepTitleKey } from './sidebar-anchors';

const lookup = (path: string): unknown =>
  path
    .split('.')
    .reduce<unknown>(
      (o, k) => (o as Record<string, unknown> | undefined)?.[k],
      ru,
    );

describe('sidebar block lists (docs/domain/00 «Sidebar block lists»)', () => {
  it('links each step to its block on the gate page', () => {
    expect(stepAnchor('starting-point', 'basic-info')).toEqual({
      id: 'gate0-block-basic-info',
    });
    expect(stepAnchor('analytics', 'site-audit:home')).toEqual({
      id: 'site-audit-home',
      parent: 'site-audit',
    });
    expect(stepAnchor('analytics', 'company-demand')).toEqual({
      id: 'analytics-company-demand',
    });
    expect(stepAnchor('traffic-readiness', 'company-ga4')).toEqual({
      id: 'g2-company-ga4',
      parent: 'g2-group-google',
    });
    expect(stepAnchor('traffic-readiness', 'company-vk')).toEqual({
      id: 'g2-group-vk',
    });
    expect(stepAnchor('traffic-readiness', 'company-domain')).toEqual({
      id: 'g2-company-domain',
    });
    expect(stepAnchor('traffic-readiness', 'company-counter')).toEqual({
      id: 'g2-company-yandex-metrika-s12-title',
      parent: 'g2-group-yandex',
    });
    expect(stepAnchor('traffic-readiness', 'company-goal')).toEqual({
      id: 'g2-company-yandex-metrika-section-3',
      parent: 'g2-group-yandex',
    });
    expect(stepAnchor('evaluation', 'setup')).toBeNull();
    expect(stepAnchor('implementation', 'message')).toEqual({
      id: 'g4-company-message',
    });
    expect(stepAnchor('implementation', 'tool:loyalty')).toEqual({
      id: 'g4-tool-loyalty',
      parent: 'g4-company-plan',
    });
    expect(stepAnchor('implementation', 'blog')).toEqual({
      id: 'g4-company-blog',
      parent: 'g4-company-plan',
    });
    expect(stepAnchor('reports', 'work:0190')).toEqual({
      id: 'journal-task-0190',
      parent: 'journal-section-work',
    });
  });

  it('has a live title for every company step', () => {
    expect(lookup(stepTitleKey('analytics', 'site-audit:thank-you'))).toBe(
      'Thank you page · Компания',
    );
    expect(lookup(stepTitleKey('starting-point', 'keyword-foundation'))).toBe(
      'Фундамент ключевых слов · Компания',
    );
    expect(lookup(stepTitleKey('forecasting', 'forecast'))).toBe(
      'Прогноз · Компания',
    );
    expect(lookup(stepTitleKey('traffic-readiness', 'company-counter'))).toBe(
      'Яндекс Метрика · счётчик · Компания',
    );
    expect(lookup(stepTitleKey('traffic-readiness', 'company-goal'))).toBe(
      'Яндекс Метрика · конверсионная цель · Компания',
    );
    expect(lookup(stepTitleKey('implementation', 'tool:abandoned_cart'))).toBe(
      'Письма о брошенной корзине · Внешний сервис - требует выбора · Компания',
    );
    expect(lookup(stepTitleKey('implementation', 'message'))).toBe(
      'Что мы доносим до клиента · Компания',
    );
  });

  it('titles a journal task by its name, «Задача» when it has none', () => {
    const t = (key: string) => String(lookup(key));
    expect(stepTitle(t, 'reports', { key: 'new:1', title: 'Позвонить' })).toBe(
      'Позвонить',
    );
    expect(stepTitle(t, 'reports', { key: 'new:1', title: ' ' })).toBe(
      'Задача',
    );
    expect(stepTitle(t, 'forecasting', { key: 'forecast', title: null })).toBe(
      'Прогноз · Компания',
    );
  });
});
