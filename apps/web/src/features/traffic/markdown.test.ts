import { describe, expect, it } from 'vitest';

import { parseInline, parseMarkdown } from './markdown';

describe('step guide markdown', () => {
  it('reads inline code, links, bold and bare URLs', () => {
    expect(
      parseInline(
        'Откройте https://direct.yandex.ru/. **Важно** `x` [Справка](https://ya.ru/a\\&b) 1\\.',
      ),
    ).toEqual([
      { kind: 'text', text: 'Откройте ' },
      {
        kind: 'link',
        label: 'https://direct.yandex.ru/',
        href: 'https://direct.yandex.ru/',
      },
      { kind: 'text', text: '. ' },
      { kind: 'strong', text: 'Важно' },
      { kind: 'text', text: ' ' },
      { kind: 'code', text: 'x' },
      { kind: 'text', text: ' ' },
      { kind: 'link', label: 'Справка', href: 'https://ya.ru/a&b' },
      { kind: 'text', text: ' 1.' },
    ]);
  });

  it('keeps wrapped prose, list labels, and project notes in their blocks', () => {
    const blocks = parseMarkdown(
      [
        'Проверьте **наличие',
        'кабинета**.',
        '',
        '1. Откройте',
        '   [Справку Яндекса](https://ya.ru).',
        '2. Сверьте данные.',
        '',
        '[[project]] Сверьте данные',
        'проекта.',
      ].join('\n'),
    );
    expect(blocks).toMatchObject([
      {
        kind: 'paragraph',
        lines: [
          [
            { text: 'Проверьте ' },
            { kind: 'strong', text: 'наличие кабинета' },
            { text: '.' },
          ],
        ],
      },
      {
        kind: 'list',
        items: [
          {
            text: [
              { text: 'Откройте ' },
              { kind: 'link', label: 'Справку Яндекса' },
              { text: '.' },
            ],
          },
          { text: [{ text: 'Сверьте данные.' }] },
        ],
      },
      { kind: 'project', note: 'Сверьте данные проекта.' },
    ]);
  });

  it('preserves line breaks and indentation in fenced examples', () => {
    const sample = '  <a href="https://ya.ru">Example</a>';
    const blocks = parseMarkdown(
      ['Пример:', '```html', sample, '```', 'Дальше.'].join('\n'),
    );
    expect(blocks.map((block) => block.kind)).toEqual([
      'paragraph',
      'code',
      'paragraph',
    ]);
    expect(blocks[1]).toEqual({ kind: 'code', text: sample });
  });

  it('builds headings, lists, tables, paragraphs and the project box', () => {
    const blocks = parseMarkdown(
      [
        '# 1.1. Кабинет',
        '',
        'Первая строка  ',
        'вторая',
        '',
        '1. Шаг',
        '   - вложенный',
        '',
        '   продолжение',
        '',
        '2. Шаг два',
        '',
        '[[project]] Сверьте данные.',
        '',
        '| Проверка | Результат |',
        '|---|---|',
        '| Кабинет | Существует |',
      ].join('\n'),
    );
    expect(blocks.map((b) => b.kind)).toEqual([
      'heading',
      'paragraph',
      'list',
      'project',
      'table',
    ]);
    expect(blocks[0]).toMatchObject({ level: 3 });
    expect(blocks[1]).toMatchObject({
      lines: [[{ text: 'Первая строка' }], [{ text: 'вторая' }]],
    });
    const list = blocks[2];
    expect(list?.kind === 'list' && list.items.length).toBe(2);
    // An indented paragraph continues the innermost item, as on live.
    const nested =
      list?.kind === 'list' ? list.items[0]!.children[0] : undefined;
    expect(
      nested?.kind === 'list' && nested.items[0]!.children.map((c) => c.kind),
    ).toEqual(['paragraph']);
    expect(blocks[3]).toEqual({ kind: 'project', note: 'Сверьте данные.' });
    expect(blocks[4]?.kind === 'table' && blocks[4].rows.length).toBe(1);
  });
});
