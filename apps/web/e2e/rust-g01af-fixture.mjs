// Data of the G01Af checks: a product with search phrases, a product card and
// competitors of every type. `call(path, method, data, version)` is a signed-in
// API request; `upload(path, bytes)` sends a file.
import { crc32, deflateSync } from 'node:zlib';
import { seedChoices, seedProject } from './rust-g01ab-fixture.mjs';

export const PHRASES = [
  'купить свадебное платье',
  'платье на заказ',
  'платье напрокат',
  'лекала платья',
  'фата',
];
const FREQUENCIES = ['12500.5', '900', '900', '15'];

/** A PNG of one color. */
export function png(width, height, [red, green, blue]) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const length = Buffer.alloc(4);
    const sum = Buffer.alloc(4);
    length.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc32(body));
    return Buffer.concat([length, body, sum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const row = [0, ...Array(width).fill([red, green, blue]).flat()];
  const pixels = Buffer.from(Array(height).fill(row).flat());
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(pixels)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

export async function seedProduct(call, name) {
  const seeded = await seedProject(call, name);
  const productRoot = `${seeded.root}/products/${seeded.product}`;
  return Object.assign(seeded, {
    productRoot,
    comparison: productRoot + '/comparison',
  });
}

export async function seedPhrases(call, seeded) {
  await seedChoices(call, seeded);
  for (const value of PHRASES)
    await call(seeded.productRoot + '/demand/phrases', 'POST', { value });
  for (const key of PHRASES)
    await call(seeded.productRoot + '/demand/assignment', 'PUT', {
      key,
      bucket: 'primary',
    });
  for (const [i, value] of FREQUENCIES.entries())
    await call(seeded.productRoot + '/demand/metric', 'PUT', {
      key: PHRASES[i],
      metric: 'query_count',
      value,
    });
}

/** «Карточка товара» and the addresses of «Платформа»: the column «Мы». */
export async function seedOwn(call, upload, { root, product }) {
  const page = `${root}/site-audit/product-pages/${product}`;
  await call(page, 'POST');
  for (const [key, value] of [
    ['h1', 'Свадебное платье по фигуре'],
    ['short_description', 'Шьём за три недели'],
    ['meaning_text', 'Платье, в котором удобно весь день'],
    ['price', '45000'],
    ['delivery_description', 'Доставка по Москве за день'],
    ['button_primary', 'Записаться на примерку'],
    ['button_secondary', 'Спросить'],
    ['review_1_text', 'Село идеально'],
  ])
    await call(page + '/fields', 'PATCH', { key, value });
  const { value } = await upload(
    `${root}/site-images?name=own.png`,
    png(60, 40, [180, 40, 90]),
  );
  await call(page + '/photos', 'POST', { values: [value] });
  const system = await call(root + '/marketing-system');
  await call(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        products: { [product]: 'https://atelie-nit.ru/platya/svadebnoe/' },
      },
      infra: [],
      channels: [],
    },
    system.version,
  );
}

const competitor = (domain, name, more = {}) => ({
  domain,
  name,
  title: `${name}: платья`,
  kind: 'direct',
  similar: true,
  ...more,
});
/** `[body, phrases by index]` */
const COMPETITORS = [
  [
    competitor('https://www.salon-nevest.ru/a', 'Салон невест', {
      description: 'Платья с примеркой дома',
      rating: '4,8',
      reviews: '120',
      price: '39 900',
      landing_url:
        'https://salon-nevest.ru/%D0%BF%D0%BB%D0%B0%D1%82%D1%8C%D1%8F/',
      product: 'Готовые платья всех размеров',
      ctas: ['Купить', 'Примерить дома'],
    }),
    [0, 1],
  ],
  [competitor('prokat.example.com', 'Прокат', { kind: 'substitute' }), [0, 2]],
  [competitor('atelie.example.org', 'Ателье у дома', { similar: false }), [1]],
];

/** Competitors with every derived type, answers, notes and rated phrases. */
export async function seedCompetitors(call, { root, comparison }) {
  const add = (body, index) =>
    call(comparison + '/competitors', 'POST', { key: PHRASES[index], ...body });
  const ids = [];
  for (const [body, found] of COMPETITORS) {
    for (const index of found) ids.push((await add(body, index)).id);
    ids.splice(-found.length, found.length, ids.at(-1));
  }
  // Without a landing page the type is derived.
  const bare = { without_landing: true, name: '', title: 'Без страницы' };
  ids.push((await add({ ...bare, domain: 'bare.example.net' }, 0)).id);
  ids.push(
    (await add({ ...bare, domain: 'other.example.net', similar: false }, 0)).id,
  );
  const patch = (index, body) =>
    call(`${comparison}/competitors/${ids[index]}`, 'PATCH', body);
  const answer = (index, criterion, value) =>
    patch(index, { answer: { criterion, value } });
  await answer(0, 'audience', 'yes');
  await answer(0, 'task', 'no');
  await answer(0, 'delivery', 'yes');
  await answer(1, 'region', 'no');
  await patch(0, { note: { criterion: 'task', value: 'Первая\nВторая' } });
  await patch(0, { field: { key: 'taskClosure', value: 'Частично' } });
  await patch(0, { field: { key: 'details', value: 'Доставка завтра' } });
  await patch(0, { field: { key: 'evidence', value: 'https://ya.ru/x' } });
  await patch(1, { field: { key: 'fixedDate', value: '20.12.2026' } });
  await call(comparison + '/own', 'PUT', {
    criterion: 'delivery',
    value: 'no',
  });
  const finish = (index) =>
    call(comparison + '/finish', 'POST', { key: PHRASES[index] });
  const rate = (index, relevance) =>
    call(comparison.replace(/comparison$/, 'demand/relevance'), 'PUT', {
      key: PHRASES[index],
      relevance,
    });
  await finish(0);
  await rate(0, 'high');
  await call(comparison + '/selected', 'PUT', {
    key: PHRASES[0],
    selected: true,
  });
  await finish(2);
  await rate(3, 'low');
  // A competitor of the company, known by its domain.
  await call(root + '/keywords/import', 'POST', {
    mode: 'add',
    entries: [{ value: 'ателье', source: 'manual', status: 'confirmed' }],
  });
  await call(root + '/company-comparison/competitors', 'POST', {
    key: 'ателье',
    domain: 'company.example.com',
    title: 'Из компании',
    name: 'Конкурент компании',
    kind: 'close',
  });
  return ids;
}
