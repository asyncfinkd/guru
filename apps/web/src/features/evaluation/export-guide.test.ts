import { describe, expect, it } from 'vitest';

import i18n from '../../i18n';
import { exportGuide, reportsOf, toolPurpose } from './export-guide';

const t = i18n.t.bind(i18n);
const company = { kind: 'company', name: 'test' } as const;

describe('Tool catalogue · Export guide', () => {
  it('writes the GA4 guide as live does for a company without a chosen campaign or period', () => {
    const g = exportGuide(
      t,
      'google_analytics',
      { platform: 'google', category: 'analytics' },
      company,
    );
    expect(g.context).toBe(
      'Google → Google Analytics 4 · Компания: test · кампания: не выбрана · кабинет: определяется источником · период ещё не выбран: задайте его во внешнем сервисе и сверьте в предпросмотре GURU',
    );
    expect(g.reports).toHaveLength(1);
    const r = g.reports[0]!;
    expect(r.title).toBe('GA4: сеансы и выбранное событие');
    expect(r.what[1]).toBe(
      'Нужен табличный отчёт: GA4: сеансы и выбранное событие. Показатели: URL, Сеансы. Результат — факты и применимые сравнения этого инструмента в Gate4.',
    );
    expect(r.service).toBe('https://analytics.google.com/');
    expect(r.steps).toHaveLength(16);
    expect(r.steps[0]).toBe(
      'Откройте официальный сервис по ссылке над шагами. Выберите свой аккаунт; принадлежность проверьте до выгрузки.',
    );
    expect(r.steps[9]).toBe(
      'Вернитесь в Gate4 → Компания → Google → Аналитика → Google Analytics 4. Выбранный контекст уже передаётся общему импорту.',
    );
    expect(r.steps[12]).toBe(
      'Неатрибутированные данные оставьте компании. Не назначайте продукт по сходству названия кампании.',
    );
    expect(r.help).toEqual([
      {
        url: 'https://support.google.com/analytics/answer/9317657?hl=ru',
        label: 'Официальная справка',
      },
    ]);
    expect(r.checks).toHaveLength(7);
    expect(r.checks[0]).toMatch(/^PDF не импортируется\./);
  });

  it('marks an unconfirmed export and adds the verification step (Meta Ads)', () => {
    const g = exportGuide(
      t,
      'meta_ads',
      { platform: 'meta', category: 'ads' },
      company,
    );
    const r = g.reports[0]!;
    expect(r.title).toBe(
      'Meta Ads: рекламные кампании · экспорт не подтверждён',
    );
    expect(r.what[0]).toBe(
      'Показать только фактически предоставленные показатели выбранного инструмента.',
    );
    expect(r.steps[1]).toMatch(/^Путь внешнего экспорта требует проверки\./);
    expect(r.steps[5]).toBe(
      'Вернитесь в Gate4 → Компания → Meta → Реклама → Meta Ads. Выбранный контекст уже передаётся общему импорту.',
    );
    expect(r.help[0]!.label).toBe(
      'Официальная справка · путь экспорта требует проверки',
    );
    expect(toolPurpose(t, 'meta_ads')).toBe('Meta Ads: рекламные кампании');
  });

  it('gives РСЯ the campaign, ad and placement reports with the Директ steps', () => {
    expect(reportsOf('yandex_rsya').map((r) => r.id)).toEqual([
      'direct_campaigns',
      'direct_ads',
      'direct_sites',
    ]);
    expect(reportsOf('yandex_search').map((r) => r.id)).not.toContain(
      'direct_sites',
    );
    const g = exportGuide(
      t,
      'yandex_rsya',
      { platform: 'yandex', category: 'ads' },
      company,
    );
    expect(g.context.startsWith('Яндекс → Директ · РСЯ · Компания: test')).toBe(
      true,
    );
    const campaigns = g.reports[0]!;
    expect(campaigns.steps[4]).toBe(
      'Для этого отчёта оставьте место показа «Сети». ЕПК — тип кампании, а Поиск/Сети — её размещения; ID кампании не меняется.',
    );
    expect(campaigns.help.map((h) => h.url)).toEqual([
      'https://yandex.ru/support/direct/ru/statistics/library',
      'https://b2b.yandex.ru/adv/news/master-otchetov-minus-frazy-csv',
    ]);
    expect(
      campaigns.steps.some((s) =>
        s.includes('Яндекс → Реклама → Яндекс Директ → РСЯ'),
      ),
    ).toBe(true);
    expect(toolPurpose(t, 'yandex_rsya')).toBeNull();
  });

  it("keeps a product's guide on its product_id and a separate Yandex tool on its own path", () => {
    const product = { kind: 'product', name: 'Маргарита', id: 'p-1' } as const;
    const g = exportGuide(
      t,
      'yandex_metrika',
      { platform: 'yandex', category: null },
      product,
    );
    expect(g.context).toContain(
      'Продукт / Услуга: Маргарита · product_id: p-1',
    );
    const steps = g.reports[0]!.steps;
    expect(steps).toContain(
      'Вернитесь в Gate4 → Продукт / Услуга → Яндекс Метрика. Выбранный контекст уже передаётся общему импорту.',
    );
    expect(
      steps.some((s) =>
        s.startsWith('Проверьте подтверждённый product_id p-1:'),
      ),
    ).toBe(true);
    const chat = exportGuide(
      t,
      'online_chat',
      { platform: 'site', category: 'services' },
      company,
    ).reports[0]!;
    expect(chat.service).toBeNull();
    expect(chat.help).toEqual([]);
  });
});
