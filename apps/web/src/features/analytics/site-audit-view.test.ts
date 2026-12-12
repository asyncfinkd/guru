import { describe, expect, it } from 'vitest';

import {
  phoneMask,
  charCount,
  facts,
  firstOpen,
  joinFacts,
  pagination,
  imageSrc,
  semanticsFileName,
  joinSiteCards,
  siteCards,
  tildaCodes,
  uploadedName,
} from './site-audit-view';

describe('Структура сайта — аудит · Главная «3 фактоида»', () => {
  it('splits three lines into three inputs', () => {
    expect(facts('')).toEqual(['', '', '']);
    expect(facts('10 лет\n500 клиентов\n3 города')).toEqual([
      '10 лет',
      '500 клиентов',
      '3 города',
    ]);
    expect(facts('одна строка')).toBeNull();
  });

  it('joins them back, empty when all are empty', () => {
    expect(joinFacts(['a', '', 'c'])).toBe('a\n\nc');
    expect(joinFacts(['', ' ', ''])).toBe('');
  });
});

describe('Структура сайта — аудит · view', () => {
  it('counts characters, not UTF-16 units', () => {
    expect(charCount('Пицца 🍕')).toBe(7);
  });

  it('opens the first section that is not ready', () => {
    expect(firstOpen(['ready', 'in_progress', 'not_started'])).toBe(1);
    expect(firstOpen(['ready'])).toBe(-1);
  });
});

describe('Структура сайта — аудит · «Пагинация + перелинковка» preview', () => {
  it('splits up to 12 per page evenly', () => {
    expect(pagination(30, { page: 1, shown: 0, more: false })).toMatchObject({
      pages: 3,
      size: 10,
      start: 1,
      end: 10,
    });
    expect(pagination(30, { page: 3, shown: 0, more: false })).toMatchObject({
      start: 21,
      end: 30,
    });
    expect(pagination(30, { page: 1, shown: 20, more: true })).toMatchObject({
      start: 1,
      end: 20,
    });
    expect(pagination(5, { page: 1, shown: 0, more: false })).toMatchObject({
      pages: 1,
      start: 1,
      end: 5,
    });
    expect(pagination(0, { page: 1, shown: 0, more: false })).toMatchObject({
      pages: 1,
      start: 0,
      end: 0,
    });
  });
});

describe('Структура сайта — аудит · Tilda codes · defaults', () => {
  it('reads the codes of a template label', () => {
    expect(tildaCodes('Tilda: BF504 + T183/T188')).toEqual([
      'BF504',
      'T183',
      'T188',
    ]);
    expect(tildaCodes('ST305N / ST340 · альт. SV402 / TE210')).toEqual([
      'ST305N',
      'ST340',
      'SV402',
      'TE210',
    ]);
    expect(tildaCodes('CN102+BF310N+CR12')).toEqual([
      'CN102',
      'BF310N',
      'CR12',
    ]);
    expect(tildaCodes('код Tilda требует уточнения')).toEqual([]);
  });
});

describe('«Семантика страницы» export file name', () => {
  it('slugs the page name', () => {
    expect(semanticsFileName('Каталог (Хаб)')).toBe(
      'page-semantics-каталог-хаб.csv',
    );
    expect(semanticsFileName('  ')).toBe('page-semantics-page.csv');
  });
});

describe('Image upload: image values', () => {
  it('reads uploaded images from the API and keeps legacy sources', () => {
    const v = '/api/projects/p/site-images/i#%D0%A4%D0%BE%D1%82%D0%BE.png';
    expect(imageSrc(v, 'https://api.test/')).toBe(
      'https://api.test/api/projects/p/site-images/i',
    );
    expect(uploadedName(v)).toBe('Фото.png');
    expect(imageSrc('https://x.ru/a.png', 'https://api.test')).toBe(
      'https://x.ru/a.png',
    );
    expect(imageSrc('/img/a.png', 'https://api.test')).toBe('/img/a.png');
    expect(imageSrc('javascript:alert(1)', 'https://api.test')).toBe('');
    expect(uploadedName('https://x.ru/a.png#b')).toBe('');
  });
});

describe('Карточка товара · Финальный CTA · phone mask', () => {
  it('formats as typed', () => {
    expect(phoneMask('')).toBe('');
    expect(phoneMask('8')).toBe('+7');
    expect(phoneMask('912')).toBe('+7 (912)');
    expect(phoneMask('89123456789')).toBe('+7 (912) 345-67-89');
    expect(phoneMask('+7 (912) 345-67-8999')).toBe('+7 (912) 345-67-89');
    expect(phoneMask('91234')).toBe('+7 (912) 34');
  });
});

describe('Страница услуги · Продукт/Услуга «site-like page» cards', () => {
  it('splits blocks by empty lines, else lines', () => {
    expect(siteCards(' \n')).toEqual([]);
    expect(siteCards('Старт\nАудит\n2 дня\n\n\nРост\nЗапуск')).toEqual([
      'Старт\nАудит\n2 дня',
      'Рост\nЗапуск',
    ]);
    expect(siteCards('Аудит\r\n Запуск \n')).toEqual(['Аудит', 'Запуск']);
  });

  it('joins edited cards back, dropping empty ones', () => {
    expect(joinSiteCards(['Аудит', ' ', 'Запуск'])).toBe('Аудит\nЗапуск');
    expect(joinSiteCards(['Аудит', 'Запуск\n3 дня'])).toBe(
      'Аудит\n\nЗапуск\n3 дня',
    );
    expect(joinSiteCards(['', ''])).toBe('');
    const raw = 'Старт\nАудит\n\nРост\nЗапуск';
    expect(joinSiteCards(siteCards(raw))).toBe(raw);
  });
});
