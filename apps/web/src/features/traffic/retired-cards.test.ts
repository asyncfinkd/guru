import ru from '@guru/content/locales/ru.json';
import { describe, expect, it } from 'vitest';

import { RETIRED_COMPANY } from './retired-cards-model';

describe('01 «Gate 2 · Ранее сохранённые разделы»', () => {
  const texts = ru.traffic.retired;

  it('lists the two section rows and the ten retired cards in live order', () => {
    expect(
      RETIRED_COMPANY.sections.map((s) => [texts.sections[s.key], s.total]),
    ).toEqual([
      ['Техническая доступность · Компания', 4],
      ['Поисковая инфраструктура · Компания', 6],
    ]);
    expect(RETIRED_COMPANY.cards.map((c) => texts.cards[c])).toEqual([
      'Платформа бренда, где бренд вообще существует',
      'Техническая основа доверия и доступности',
      'Измерение, чтобы бренд не был “слепым”',
      'Видимость бренда в поиске',
      'Локальное присутствие и доверие к бренду',
      'Привлечение платного спроса',
      'Приём и фиксация лидов',
      'Передача лидов из сайта в систему',
      'Возврат данных обратно в маркетинг',
      'Юридическая и техническая защита',
    ]);
  });

  it('shows the live count «16 карточек»', () => {
    expect(texts.count.replace('{{n}}', String(RETIRED_COMPANY.count))).toBe(
      '16 карточек',
    );
  });
});
