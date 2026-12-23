// Data of the G01Ac checks: a company with search phrases, frequencies and
// competitors of every type. `call(path, method, data, version)` is a signed-in
// API request.

export const PHRASES = [
  'купить свадебное платье',
  'пошив платья на заказ',
  'ателье рядом',
  'платье напрокат',
  'лекала',
];
const FREQUENCIES = ['1200.5', '900', '900', '15'];

export async function seedCompany(call, name) {
  const project = await call('/projects', 'POST', { name });
  const root = `/projects/${project.id}`;
  return { root, comparison: root + '/company-comparison' };
}

export async function seedPhrases(call, { root }) {
  const { keywords } = await call(root + '/keywords/import', 'POST', {
    mode: 'add',
    entries: PHRASES.map((value) => ({
      value,
      source: 'manual',
      status: 'confirmed',
    })),
  });
  for (const [i, value] of FREQUENCIES.entries())
    await call(root + '/company-demand/metric', 'PUT', {
      key: PHRASES[i],
      metric: 'query_count',
      value,
    });
  return keywords;
}

/** `[domain, title, name, kind, phrases by index]` */
const COMPETITORS = [
  ['salon-nevest.ru', 'Салон невест — платья', 'Салон невест', 'close', [0, 1]],
  ['atelie.example.com', 'Ателье у дома', 'Ателье', 'far', [0, 1, 2]],
  ['market.example.org', 'Всё для свадьбы', 'Маркетплейс', 'neighbor', [0]],
  ['novyi.ru', 'Новый сайт', 'Новый', 'neighbor', [1]],
  ['blizkie.ru', 'Близкие ткани', 'Близкие', 'close', [2]],
];

export async function seedCompetitors(call, { comparison }) {
  const ids = [];
  for (const [domain, title, name, kind, found] of COMPETITORS) {
    let id;
    for (const index of found) {
      const added = await call(comparison + '/competitors', 'POST', {
        key: PHRASES[index],
        domain,
        title,
        name,
        kind,
      });
      id = added.competitor_id;
    }
    ids.push(id);
  }
  const field = (index, name, value) =>
    call(`${comparison}/competitors/${ids[index]}`, 'PATCH', {
      field: name,
      value,
    });
  await field(0, 'positioning', 'Платья с примеркой дома');
  await field(0, 'takeaway', 'Запись онлайн');
  await field(1, 'serp_description', 'Пошив и ремонт одежды');
  await field(1, 'weaknesses', 'Долгие сроки');
  const phrase = (index, body) =>
    call(comparison + '/phrase', 'PUT', { key: PHRASES[index], ...body });
  const finish = (index) =>
    call(comparison + '/finish', 'POST', { key: PHRASES[index] });
  await finish(0);
  await phrase(0, { relevance: 'high', selected: true });
  await finish(1);
  await finish(3);
  await phrase(3, { relevance: 'low' });
  return ids;
}
