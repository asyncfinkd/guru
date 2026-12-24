// Data of the G01Ae checks: a product with three JTBD, phrases of every origin
// and state, an import with metrics and candidates of its card. `call(path, method, data, version)` is a signed-in
// API request.
import { seedChoices, seedProject } from './rust-g01ab-fixture.mjs';

const MAIN = 'купить свадебное платье';
export const FIRST = 'платье на заказ';
export const SECOND = 'пошив платья к дате';
/** Queries without impressions. */
export const ANOMALY = 'платье за неделю';
const COMPANY = 'ателье рядом';
export const GATE0 = 'платье по фигуре';
export const IMPORTED = 'платье москва';
/** Moved out of the analysis with its data. */
export const MOVED = 'фата в подарок';

const WORDSTAT = {
  count: 1200,
  region: 'Москва',
  period_start: '2026-11-01',
  period_end: '2026-11-30',
  query_type: '"фраза"',
  received_on: '2026-12-01',
  source: 'wordstat',
};
const IMPORT = [
  ['Прогноз'],
  ['Фраза', 'Показы в месяц', 'Количество запросов', 'Цена клика'],
  [FIRST, '5000', '900', '45,5'],
  [IMPORTED, '300', '20', '30 ₽'],
  ['плохая', 'много', '1', '1'],
  ['Итого', '5300', '920', ''],
];

export async function seedProduct(call, name, options) {
  const seeded = await seedProject(call, name, options);
  const productRoot = `${seeded.root}/products/${seeded.product}`;
  return Object.assign(seeded, {
    productRoot,
    demand: productRoot + '/demand',
  });
}

/** Type and page of the product: «Семантика страницы» can be ticked. */
async function seedPage(call, { root, product }) {
  const { products } = await call(root + '/catalog');
  const current = products.find(({ id }) => id === product);
  await call(
    `${root}/products/${product}`,
    'PATCH',
    { ...current, continuum: 'pure_product' },
    current.version,
  );
  await call(`${root}/site-audit/product-pages/${product}`, 'POST');
}

export async function seedDemand(call, seeded) {
  const { root, product, productRoot, demand } = seeded;
  await seedChoices(call, seeded);
  await seedPage(call, seeded);
  const jobs = [];
  for (const parts of [
    { situation: 'сроки горят', desired_action: 'успеть', result: 'спокойна' },
    {},
  ]) {
    const job = await call(productRoot + '/jtbd', 'POST');
    if (parts.result)
      await call(`${root}/jtbd/${job.id}`, 'PATCH', parts, job.version);
    jobs.push(job.id);
  }
  const keyword = async (path, value) => {
    const added = await call(path, 'POST');
    await call(
      `${root}/keywords/${added.id}`,
      'PATCH',
      { value },
      added.version,
    );
    return added.id;
  };
  await keyword(productRoot + '/keywords', GATE0);
  for (const value of [MAIN, FIRST, SECOND, ANOMALY, COMPANY, MOVED])
    await call(demand + '/phrases', 'POST', { value });
  const put = (what, body) => call(`${demand}/${what}`, 'PUT', body);
  for (const [key, bucket] of [
    [MAIN, 'primary'],
    [FIRST, 'primary'],
    [SECOND, `additional:${jobs[0]}`],
    [COMPANY, 'company'],
  ])
    await put('assignment', { key, bucket });
  await call(demand + '/import', 'POST', {
    file_name: 'metrics.csv',
    rows: IMPORT,
    filter: 'all',
  });
  for (const [key, metric, value] of [
    [MAIN, 'vol', '12 000'],
    [MAIN, 'query_count', '1500'],
    [MAIN, 'forecast_clicks', '300'],
    [MAIN, 'click_price', '55'],
    [MAIN, 'bid', '60'],
    [MAIN, 'forecast_budget', '16500'],
    [SECOND, 'query_count', '900'],
    [ANOMALY, 'vol', '0'],
    [ANOMALY, 'query_count', '40'],
    [MOVED, 'vol', '70'],
  ])
    await put('metric', { key, metric, value });
  await put('relevance', { key: MAIN, relevance: 'high' });
  await put('relevance', { key: SECOND, relevance: 'low' });
  await put('relevance', {
    key: ANOMALY,
    relevance: 'medium',
    not_relevant: true,
  });
  await put('relevance', { key: MOVED, relevance: 'high' });
  await put('wordstat', {
    key: MAIN,
    observation: { phrase_key: MAIN, ...WORDSTAT },
  });
  for (const key of [MAIN, GATE0])
    await call(demand + '/phrases/to-page', 'POST', { key });
  // The card: generated, moved and imported phrases.
  await call(`${root}/site-audit/product-pages/${product}/fields`, 'PATCH', {
    key: 'meaning_text',
    value: 'Тонкое кружево и шёлк',
  });
  await call(demand + '/card/generate', 'POST');
  await call(demand + '/phrases/to-candidates', 'POST', { key: MOVED });
  await call(demand + '/card/import', 'POST', {
    mode: 'add',
    rows: [
      ['phrase', 'source', 'status'],
      ['платье с кружевом', 'imported', 'draft'],
      ['кружево ручной работы', 'manual', 'confirmed'],
    ],
  });
  return { ...seeded, jobs };
}
