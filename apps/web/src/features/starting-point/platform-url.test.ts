import { describe, expect, it } from 'vitest';

import { seoUrlFromName, urlSlug } from './platform-url';

// docs/domain/01-gates-0-2.md «Текущее состояние маркетинговой системы · Компания» → «Платформа».
describe('platform «Из названия»', () => {
  it('transliterates names into slugs', () => {
    expect(urlSlug('Платья мини 2024')).toBe('platya-mini-2024');
    expect(urlSlug('  Щётки & Co!  ')).toBe('shchyotki-co');
    expect(urlSlug('!!!')).toBe('');
  });

  it('builds a unique address on the site', () => {
    expect(seoUrlFromName('Платья', 'https://shop.ru/', [])).toBe(
      'https://shop.ru/platya',
    );
    expect(seoUrlFromName('Платья', 'shop.ru', [])).toBe('/platya');
    expect(
      seoUrlFromName('Платья', 'https://shop.ru', [
        'https://shop.ru/platya/',
        'https://shop.ru/platya-2',
      ]),
    ).toBe('https://shop.ru/platya-3');
    expect(seoUrlFromName('Платья', '', ['/platya'])).toBe('/platya-2');
    expect(seoUrlFromName('!!', 'https://shop.ru', [])).toBe('');
  });
});
