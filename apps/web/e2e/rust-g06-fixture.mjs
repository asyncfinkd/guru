// Shared fixture of the Gate 6 checks.
import assert from 'node:assert/strict';
import { seedProducts } from './rust-g02-fixture.mjs';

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

const landing = 'https://atelier.example.test/';
const placement = 'yandex_search';

export async function seedConfirmedBusiness(api, root, productId) {
  const product = productId ?? (await seedProducts(api, root)).first;
  await api(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        fixed: { catalog: 'https://atelier.example.test/catalog' },
        products: { [product]: landing },
      },
      infra: [],
      channels: [],
    },
    0,
  );
  const input = {
    entry: { tool: placement },
    file_name: 'search.csv',
    mode: 'skip',
    placement_confirmed: false,
    revision_confirmed: false,
    sheets: [
      {
        name: 'Отчёт',
        rows: [
          ['Отчёт: Статистика по кампании · Размещение в поиске'],
          ['Клиент: ООО Лавка (synthetic-shop)'],
          ['Период: 01.11.2026 - 14.11.2026'],
          ['Часовой пояс: Europe/Moscow'],
          ['Атрибуция: Последний значимый переход'],
          ['Цель: Заявка'],
          ['НДС: без НДС'],
          [
            'Фильтры отчёта: API Директа, все кампании кабинета, Тип площадки = Поиск',
          ],
          [
            '№ Кампании',
            'Кампания',
            '№ Группы',
            '№ Объявления',
            'Тип площадки',
            'Показы',
            'Клики',
            'CTR, %',
            'Расход, ₽',
            'Конверсии',
            'CPA',
          ],
          [
            '7123456',
            'Ателье на поиске',
            '551',
            '9001',
            'Поиск',
            '1200',
            '60',
            '5',
            '2000',
            '3',
            '1000',
          ],
          ['Итого', '', '', '', '', '1200', '60', '5', '2000', '3', '1000'],
        ],
      },
    ],
  };
  const path = root + '/evaluation';
  const preview = await api(path + '/imports/preview', 'POST', input);
  assert.equal(preview.report.rows, 1);
  const imported = await api(path + '/imports', 'POST', {
    ...input,
    meta: { ...preview.report.meta, confirmed: true },
  });
  assert.equal(imported.outcome.kind, 'imported');
  const { registry } = await api(path + '/data');
  assert.equal(registry.length, 1);
  await api(
    `${path}/registry/${registry[0].id}/landings?placement=${placement}`,
    'PUT',
    {
      checked_url: landing,
      entity_id: '551',
      level: 'group',
      page_key: `product:${product}`,
      same_destination: true,
    },
  );
  const business = `${path}/business?product_id=${product}`;
  const [unconfirmed] = await api(business);
  const target = unconfirmed.context.target;
  assert.equal(target.report_id, imported.import_id);
  const date = '2026-11-03';
  const lead = {
    date,
    qualification: 'qualified',
    source: 'crm',
  };
  const paid = await api(
    business,
    'PUT',
    {
      target,
      lead: {
        ...lead,
        lead_id: 'fixture-paid',
        orders: [
          {
            id: 'fixture-order',
            date,
            status: 'confirmed',
            items_complete: true,
            costs: { goods: '200' },
            items: [
              {
                id: 'fixture-item',
                product_id: product,
                quantity: '1',
                amount: '1500',
              },
            ],
            payments: [
              {
                id: 'fixture-payment',
                date,
                amount: '1500',
                refunds: [
                  { id: 'fixture-refund', date: '2026-11-04', amount: '100' },
                ],
              },
            ],
          },
        ],
      },
    },
    0,
  );
  assert.equal(paid.version, 1);
  const closed = await api(
    business,
    'PUT',
    {
      target,
      lead: {
        ...lead,
        lead_id: 'fixture-closed',
        orders: [],
        closed_without_sale: true,
      },
    },
    0,
  );
  assert.equal(closed.version, 1);
  const [confirmed] = await api(business);
  assert.equal(confirmed.metrics.qualified_leads, 2);
  assert.equal(confirmed.metrics.paid_orders, 1);
  assert.equal(confirmed.metrics.refund_events, 1);
  return { target, product };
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
  await fix(/\/report(\?.*)?$/, fixReportTimes);
}

function fixReportTimes(data) {
  data.history.forEach((event, i) => {
    event.at = minute(i);
    if (event.source.at) event.source.at = minute(i);
    if (event.source.id) event.source.id = FIXED_ID;
    fixLabel(event.source);
  });
  for (const action of data.calendar)
    if (action.completed_at) action.completed_at = minute(9);
}

/** A task with its fields; `result` and `status` are optional. */
async function seedTask(call, root, { section = 'new', ...task }) {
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

const id = (n) => `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
export const CHANGE = id(41);

/** Measured results and campaign comparisons as the server answers them. They
 * need imported Direct reports, an approved plan and a stored forecast, so the
 * checks put them into the answer. */
function reportResults(product, linked = false) {
  const period = { start: '2026-12-08', end: '2026-12-14' };
  const page = {
    account: null,
    campaign_id: null,
    page_key: 'fixed:catalog',
    page_name: 'Коллекции',
    page_url:
      'https://shop.example/kollekcii?utm_source=yandex&utm_campaign=zima',
    product_id: product ?? null,
  };
  const observation = {
    period,
    complete_through: '2026-12-13',
    checked_at: '2026-12-15T02:00:00Z',
    source_detail: 'shop.example',
  };
  const before = { start: '2026-12-01', end: '2026-12-07' };
  const row = (metric, value, unit, previous, percent) => ({
    metric,
    value,
    unit,
    previous:
      previous === undefined
        ? null
        : { value: previous, period: before, percent: percent ?? null },
  });
  const direct = {
    ...page,
    source: 'direct',
    tool: 'yandex_search',
    source_id: id(1),
    account: 'atelier-direct',
    campaign_id: '70012345',
  };
  const cell = (metric, unit, values = {}) => ({
    metric,
    unit,
    plan: null,
    forecast: null,
    fact: null,
    plan_unit: null,
    forecast_unit: null,
    plan_difference: null,
    plan_percent: null,
    plan_reason: null,
    forecast_difference: null,
    forecast_percent: null,
    forecast_reason: null,
    ...values,
  });
  const schedule = {
    version: 3,
    metric: 'leads',
    mode: 'range',
    period: { start: '2026-12-01', end: '2026-12-31' },
    minimum: '10',
    total: '42.5',
    budget: null,
    interval_days: 7,
    intervals: 3,
  };
  const interval = (index, period, status, values = {}) => ({
    index,
    period,
    status,
    minimum: '10',
    actual: null,
    complete_through: null,
    completed_days: 0,
    days_left: 0,
    current_daily: null,
    required_daily: null,
    remaining: null,
    difference: null,
    ...values,
  });
  const change = (n, after, values = {}) => ({
    id: id(n),
    change_date: '2026-12-09',
    check_date: null,
    metric: 'cpa',
    status: 'planned',
    after,
    outcome: '',
    linked: false,
    ...values,
  });
  const campaign = {
    scope: direct,
    campaign_name: 'Зимняя коллекция · поиск',
    period,
    plan_id: id(11),
    plan_at: '2026-12-02T09:15:30Z',
    forecast_id: id(12),
    forecast_plan_id: id(11),
    forecast_at: '2026-12-03T10:20:40Z',
    report_id: id(13),
    report_name: 'direct-week-50.csv',
    metrics: [
      cell('ad_impressions', 'показы', {
        plan: '120000',
        forecast: '110000',
        fact: '118250',
        plan_difference: '-1750',
        plan_percent: '-1.458333',
        forecast_difference: '8250',
        forecast_percent: '7.5',
      }),
      cell('ad_spend', 'RUB', {
        plan: '45000.5',
        plan_unit: 'RUB',
        forecast: '500',
        forecast_unit: 'USD',
        fact: '43999.99',
        plan_difference: '-1000.51',
        forecast_reason: 'basis_mismatch',
      }),
      cell('direct_conversions', 'конверсии', {
        fact: '0',
        plan_reason: 'attribution',
        forecast_reason: 'no_metric',
      }),
    ],
    goal_binding: {
      plan_id: id(11),
      campaign_id: id(1),
      selected_at: '2026-12-02T09:00:00Z',
      snapshot: {
        scope: direct,
        period: schedule.period,
        description: 'Заявка на примерку',
        budget: '30000',
        allowed_cost: '1250.75',
        planned_sales: null,
        goal: {
          version: 3,
          metric: 'leads',
          target: '42.5',
          deadline: null,
          company_goal_id: null,
          schedule,
        },
      },
    },
    goal: {
      schedule,
      total_actual: '17',
      total_result: 'pending',
      interval_result: 'missed',
      intervals: [
        interval(0, before, 'missed', {
          actual: '7',
          difference: '-3',
          complete_through: before.end,
        }),
        interval(1, period, 'in_progress', { actual: '10', difference: '0' }),
        interval(2, { start: '2026-12-15', end: '2026-12-21' }, 'scheduled'),
      ],
    },
    goal_sources: [
      {
        period: before,
        report_id: id(14),
        source: 'direct-week-49.csv',
        checked_at: '2026-12-08T05:00:00Z',
        complete_through: before.end,
        basis: {
          time_zone: 'Europe/Moscow',
          currency: 'RUB',
          vat: 'included',
          coverage: 'Все кампании аккаунта',
          attribution: 'lsc',
          conversion: 'Заявка',
        },
      },
    ],
    changes: [
      change(40, 'Поднять ставку на запрос «платье на заказ»', {
        linked: true,
        status: 'worked',
        check_date: '2026-12-13',
        outcome: 'Стоимость заявки снизилась на 12 %',
      }),
      change(41, 'Добавить минус-слова', { linked, metric: 'ctr' }),
      change(42, 'Новый заголовок объявления '.repeat(8).trim()),
    ],
  };
  return {
    initial_goal: {
      description: '155 заявок с сайта',
      deadline: product ? null : '2027-03-31',
    },
    page_facts: [
      {
        ...observation,
        scope: direct,
        metrics: [
          row('ad_impressions', '118250', 'показы', '100000', '18.25'),
          row('ad_spend', '43999.994', '₽', '51000', '-13.725502'),
          row('paid_clicks', '1204.6', 'клики', '0'),
          row('direct_conversions', '0', 'конверсии'),
        ],
      },
      {
        ...observation,
        scope: {
          ...page,
          source: 'webmaster',
          tool: 'yandex_organic',
          source_id: 'shop.example',
        },
        metrics: [row('organic_clicks', '40', 'клики', '32', '25')],
      },
    ],
    campaign_comparisons: [
      campaign,
      {
        ...campaign,
        scope: {
          ...direct,
          tool: 'yandex_rsya',
          source_id: id(2),
          page_name: page.page_url,
        },
        campaign_name: 'РСЯ',
        plan_at: null,
        forecast_at: null,
        report_name: null,
        goal: null,
        goal_sources: [],
        changes: [],
      },
      {
        ...campaign,
        scope: { ...direct, source_id: id(3) },
        campaign_name: 'Без цели',
        report_id: null,
        goal: null,
        goal_binding: null,
        goal_sources: [],
        metrics: campaign.metrics.slice(0, 1),
        changes: [],
      },
    ],
  };
}

/** Puts `reportResults` into the reports; `state.linked` links the change. */
export const routeResults = (page, state = {}) =>
  page.route(/\/report(\?.*)?$/, async (route) => {
    const response = await route.fetch();
    const product = new URL(route.request().url()).searchParams.get('product');
    const results = reportResults(product, state.linked);
    const json = { ...(await response.json()), ...results };
    fixReportTimes(json);
    return route.fulfill({ response, json });
  });
