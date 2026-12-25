// Shared fixture of the Gate 6 checks.
import { seedProducts } from './rust-g02-fixture.mjs';

/** The report sections which the Leptos page does not have yet. */
export const UNPORTED = ['company', 'product']
  .flatMap((scope) =>
    ['dynamics', 'comparison', 'efficiency'].map(
      (section) => `#report-${scope}-${section}`,
    ),
  )
  .join(', ');

export const companyGoal = {
  description: '155 заявок с сайта',
  metric: 'leads',
  target_value: '1155',
  deadline: '2027-03-31',
  budget: '250000.5',
};
export const productGoal = {
  description: 'Заявка на примерку',
  metric: 'leads',
  mode: 'range',
  start: '2027-01-01',
  end: '2027-01-31',
  target: '42',
  budget: '30000',
};

/** A project with two products, the first of them selected. */
export async function seedReport(call, root) {
  const { first, second } = await seedProducts(call, root);
  return { root, first, second };
}

export const capture = (call, root, product) =>
  call(
    `${root}/report/baseline/checkpoints${product ? `?product=${product}` : ''}`,
    'POST',
  );

/** Goals of the company and the first product, and snapshots of both. */
export async function seedSnapshots(call, { root, first }) {
  const goal = await call(root + '/goals', 'POST', companyGoal);
  await call(`${root}/products/${first}/goal`, 'PUT', productGoal, 0);
  await capture(call, root);
  await capture(call, root, first);
  const changed = await call(
    `${root}/goals/${goal.id}`,
    'PATCH',
    { ...companyGoal, target_value: '1200', budget: null },
    goal.version,
  );
  await capture(call, root);
  await call(
    `${root}/goals/${goal.id}`,
    'PATCH',
    { ...companyGoal, description: null, metric: 'revenue', deadline: null },
    changed.version,
  );
  await capture(call, root);
  return goal.id;
}

const minute = (i) => `2026-12-2${i % 10}T10:${10 + i}:07.123Z`;

const FIXED_ID = '01a2aa97-1e88-773c-bfc8-33be8032b414';
const fixLabel = (source) => {
  source.label = source.label.replace(/^[0-9a-f-]{36}$/, FIXED_ID);
};

/** The snapshots, events and confirmed actions of both sides carry the same
 * times; what has no name of its own is named by its id. */
export async function fixTimes(page) {
  const fix = (path, change) =>
    page.route(path, async (route) => {
      const response = await route.fetch();
      if (!response.ok()) return route.fulfill({ response });
      const data = await response.json();
      change(data);
      return route.fulfill({ response, json: data });
    });
  // A capture answers with its outcome and the same view.
  await fix(/\/report\/baseline/, (data) => {
    const { checkpoints, goal } = data.baseline ?? data;
    fixLabel(goal.source);
    checkpoints.forEach((item, i) => {
      item.taken_at = minute(i);
      fixLabel(item.goal.source);
    });
  });
  await fix(/\/report(\?.*)?$/, (data) => {
    data.history.forEach((event, i) => {
      event.at = minute(i);
      if (event.source.at) event.source.at = minute(i);
      if (event.source.id) event.source.id = FIXED_ID;
      fixLabel(event.source);
    });
    for (const action of data.calendar)
      if (action.completed_at) action.completed_at = minute(9);
  });
}

/** A task with its fields; `result` and `status` are optional. */
export async function seedTask(call, root, { section = 'new', ...task }) {
  const tasks = root + '/journal/tasks';
  const { id } = await call(tasks, 'POST', { section, task: task.task });
  for (const field of ['date', 'result'])
    if (task[field] !== undefined)
      await call(`${tasks}/${id}/field`, 'PUT', { field, value: task[field] });
  if (task.status)
    await call(`${tasks}/${id}/status`, 'PUT', { status: task.status });
  return id;
}

/** Tasks of every section, the last one first. */
export async function seedJournal(call, root) {
  for (const task of [
    { task: '', date: '' },
    {
      task: 'Собрать отзывы клиентов после примерки, сфотографировать готовые работы и подготовить подборку для страницы услуги и карточек товара',
      date: '2027-01-15',
    },
    { task: 'Позвонить поставщику «Лён»', date: '2027-02-01' },
    { section: 'regular', task: 'Ответить на заявки', date: '2026-12-01' },
    {
      task: 'Обновить витрину',
      date: '2027-01-20',
      status: 'in_progress',
      result:
        'Первая строка результата\nВторая строка результата\nТретья строка результата\nЧетвёртая строка результата\nПятая строка',
    },
    {
      task: 'Согласовать договор <аренды> & страховку',
      date: '2026-12-10',
      status: 'ready',
      result: 'Договор подписан, копия в папке «Документы»',
    },
  ])
    await seedTask(call, root, task);
}

/** Actions of the company's and the product's calendar: planned, in work, done
 * and cancelled. */
export async function seedCalendar(call, root, product) {
  const actions = [
    { title: 'Съёмка новой коллекции', type: 'internal', date: '2027-02-10' },
    {
      title: 'Публикация отзывов',
      type: 'content',
      date: '2027-02-12',
      format: 'Пост с фото',
      tool: 'vk_content',
      action: 'working',
    },
    {
      title: 'Рассылка постоянным клиентам о днях примерки и скидках сезона',
      type: 'campaign',
      date: '2027-02-14',
      tool: 'email',
      action: 'done',
    },
    {
      title: 'Ярмарка',
      type: 'external',
      date: '2027-02-16',
      source: 'https://example.com/fair',
      checked: '2026-12-20',
      geography: 'Москва',
      action: 'cancelled',
    },
  ];
  for (const product_ids of [[], [product]])
    for (const { action, ...event } of actions) {
      const body = { ...event, product_ids };
      const { id } = await call(root + '/calendar/events', 'POST', body);
      if (!action) continue;
      const { date } = event;
      const { view } = await call(`${root}/calendar?date=${date}`);
      const { revision } = view.day.find((card) => card.event?.id === id).event;
      await call(`${root}/calendar/events/${id}/actions`, 'POST', {
        action,
        date,
        revision,
      });
    }
}
