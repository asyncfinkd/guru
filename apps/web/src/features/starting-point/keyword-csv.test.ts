import { describe, expect, it } from 'vitest';

import {
  csvDelimiter,
  isKeywordFile,
  keywordsCsv,
  keywordsFileName,
  parseKeywordCsv,
  parseKeywordTables,
  productCardKeywordsFileName,
  productKeywordsFileName,
} from './keyword-csv';

// docs/domain/01-gates-0-2.md «Фундамент ключевых слов · Компания».
describe('keyword foundation CSV', () => {
  it('exports phrase,source,status with quoting, skipping empty rows', () => {
    expect(
      keywordsCsv([
        {
          value: 'платье "мини", красное',
          source: 'manual',
          status: 'confirmed',
        },
        { value: ' ', source: 'manual', status: 'confirmed' },
      ]),
    ).toBe(
      'phrase,source,status\r\n"платье ""мини"", красное",manual,confirmed',
    );
    expect(keywordsFileName('Мой  Проект!', 'id')).toBe(
      'keyword-foundation-company-мой-проект.csv',
    );
    expect(keywordsFileName('!!', 'id')).toBe(
      'keyword-foundation-company-id.csv',
    );
    expect(productKeywordsFileName('Кофе Эфиопия', 'pid')).toBe(
      'keyword-foundation-кофе-эфиопия.csv',
    );
    expect(productKeywordsFileName('', 'pid')).toBe(
      'keyword-foundation-pid.csv',
    );
  });

  it('round-trips our own format', () => {
    const text = keywordsCsv([
      { value: 'купить платье', source: 'generated', status: 'draft' },
      { value: 'своя', source: 'manual', status: 'confirmed' },
    ]);
    expect(parseKeywordCsv(text)).toEqual({
      format: 'guru',
      entries: [
        { value: 'купить платье', source: 'generated', status: 'draft' },
        { value: 'своя', source: 'manual', status: 'confirmed' },
      ],
    });
  });

  it('reads the first column of external tables up to «Итого», deduplicated', () => {
    const text =
      '\uFEFFЗапрос;Показы\r\nКупить платье;100\r\nкупить  ПЛАТЬЕ;5\r\n;\r\nплатье мини;10\r\nИтого;115\r\nпосле итого;1';
    expect(csvDelimiter(text)).toBe(';');
    expect(parseKeywordCsv(text)).toEqual({
      format: 'external',
      entries: [
        { value: 'Купить платье', source: undefined, status: undefined },
        { value: 'платье мини', source: undefined, status: undefined },
      ],
    });
  });

  it('detects tabs and headerless files', () => {
    expect(csvDelimiter('a\tb\tc')).toBe('\t');
    expect(csvDelimiter('Прогноз\nФраза;Показы;Запросы\nпицца;1;2')).toBe(';');
    expect(csvDelimiter('"a;b",c\nx')).toBe(',');
    expect(
      parseKeywordCsv('одна фраза\nдругая').entries.map((e) => e.value),
    ).toEqual(['одна фраза', 'другая']);
  });
});

// docs/domain/01-gates-0-2.md «Кандидаты из карточки» → «Экспорт CSV».
describe('card candidates CSV', () => {
  it('names the file keyword-foundation-middle-<product>', () => {
    expect(productCardKeywordsFileName('Пицца Маргарита', 'pid')).toBe(
      'keyword-foundation-middle-пицца-маргарита.csv',
    );
    expect(productCardKeywordsFileName('', 'pid')).toBe(
      'keyword-foundation-middle-pid.csv',
    );
  });
});

// docs/domain/01-gates-0-2.md «Фундамент ключевых слов · Компания» → «Импорт CSV/XLS/XLSX».
describe('«Фундамент ключевых слов · Компания» Импорт CSV/XLS/XLSX', () => {
  it('accepts CSV, XLS and XLSX files only', () => {
    expect(['a.csv', 'b.XLS', 'c.xlsx'].map(isKeywordFile)).toEqual([
      true,
      true,
      true,
    ]);
    expect(['d.txt', 'e.xlsm', 'xlsx'].map(isKeywordFile)).toEqual([
      false,
      false,
      false,
    ]);
  });

  it('reads every sheet with its own header and deduplicates across sheets', () => {
    const parsed = parseKeywordTables([
      {
        rows: [
          ['Отчёт'],
          ['Ключевая фраза', 'Показы'],
          ['купить диван', '1200'],
          ['Итого', '1200'],
          ['после', '1'],
        ],
      },
      {
        rows: [
          ['phrase', 'source', 'status'],
          ['Купить  диван', 'manual', 'confirmed'],
          ['диван угловой', 'manual', 'confirmed'],
        ],
      },
      { rows: [['кровать', 'x', 'y']] },
    ]);
    expect(parsed).toEqual({
      format: 'guru',
      entries: [
        { value: 'купить диван', source: undefined, status: undefined },
        { value: 'диван угловой', source: 'manual', status: 'confirmed' },
        { value: 'кровать', source: undefined, status: undefined },
      ],
    });
  });

  it('an external workbook is imported / draft', () => {
    expect(
      parseKeywordTables([{ rows: [['запрос'], ['диван']] }, { rows: [] }])
        .format,
    ).toBe('external');
  });
});
