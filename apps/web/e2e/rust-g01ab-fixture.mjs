// Shared fixture of the G01Ab checks: a project with a selected product, two
// segments and a job, and valid bodies of both blocks' writes.

/** The React blocks of the Gate 1 page that are not ported yet. */
export const UNPORTED = [
  '#analytics-company-comparison',
  '#gate1-target-audience',
  '#product-demand-block',
  '#product-comparison-block',
  // The audit groups follow the demand groups.
  'main section > div > section[aria-labelledby] + section[aria-labelledby]',
].join(', ');

export const estimate = (low, high, more = {}) => ({
  low,
  high,
  source: 'Росстат',
  source_date: '2026-11-20',
  method: 'Подсчёт домохозяйств',
  assumptions: 'Одна покупка в год',
  evidence: 'fact',
  confidence: 'medium',
  ...more,
});
export const ASSESSMENT = {
  category: 'Платья на заказ',
  segment: 'Невесты',
  geography: 'Москва и область',
  service_conditions: 'Примерка на дому',
  start: '2026-12-01',
  end: '2026-12-31',
  unit: 'customers',
  forecast_matches_market: true,
  tam: estimate('12000', '15000.5'),
  sam: estimate('0', '900', { evidence: 'hypothesis', confidence: 'high' }),
  capacity: null,
};
export const research = (segment, more = {}) => ({
  segment_id: segment,
  jtbd_id: null,
  trigger: 'Назначена дата свадьбы',
  source: 'Интервью с покупателями',
  source_date: '2026-11-20',
  kind: 'interview',
  confidence: 'medium',
  need_to_purchase: { min: 30, max: 180 },
  contact_to_purchase: null,
  accelerators: 'Близкая дата',
  barriers: '',
  season_or_deadline: 'Лето',
  cohort_start: '2026-10-01',
  cohort_end: '2026-10-31',
  horizon_days: 90,
  actions: [
    {
      relationship: 'additional_offer',
      trigger: 'Платье выдано',
      period: { min: 3, max: 14 },
      date: null,
      offer: 'Химчистка платья',
      channel: 'Звонок',
      economic_goal: 'Повторная выручка',
      restriction: 'Не чаще раза в месяц',
    },
    {
      relationship: 'referral',
      trigger: 'Отзыв оставлен',
      period: null,
      date: '2027-02-01',
      offer: 'Скидка подруге',
      channel: 'Мессенджер',
      economic_goal: 'Новые заявки',
      restriction: 'Только с согласия',
    },
  ],
  forecast: {
    expected_orders: '1.5',
    expected_net_revenue_per_order: '45000',
    expected_contribution_per_order: '-1200.50',
    acquisition_cost: '3000',
    followup_cost: '200',
    source: 'Учёт 2025',
    source_date: '2026-11-01',
    confidence: 'low',
  },
  ...more,
});

/** `call(path, method, data, version)` is a signed-in API request. */
export async function seedProject(call, name, { selected = true } = {}) {
  const project = await call('/projects', 'POST', { name });
  const root = `/projects/${project.id}`;
  const category = await call(root + '/categories', 'POST', { name: 'Платья' });
  const product = await call(root + '/products', 'POST', {
    name: 'Свадебное платье',
    primary_category_id: category.id,
  });
  if (selected)
    await call(root + '/product-selection', 'PUT', {
      category_id: category.id,
      product_id: product.id,
      uncategorized: false,
    });
  return { root, product: product.id };
}

export async function seedChoices(call, { root, product }) {
  const segments = [];
  for (const body of [
    { name: 'Невесты', behavior: 'Долго выбирают', unified: 'Невесты 25–35' },
    { name: 'Мамы', unified: 'Мамы невест' },
  ])
    segments.push(await call(root + '/segments', 'POST', body));
  const job = await call(`${root}/products/${product}/jtbd`, 'POST');
  await call(
    `${root}/jtbd/${job.id}`,
    'PATCH',
    {
      situation: 'готовлюсь к свадьбе',
      desired_action: 'найти платье по фигуре',
      result: 'чувствовать себя уверенно',
    },
    job.version,
  );
  return { segments: segments.map(({ id }) => id), job: job.id };
}
