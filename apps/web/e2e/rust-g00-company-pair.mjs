// G00 paired React/Rust verification of the Gate 0 «Компания» section; see
// rust-g00-pair-runner.mjs. The product path has its own pairs.
import assert from 'node:assert/strict';
import {
  api,
  block,
  blur,
  hold,
  isPut,
  loaded,
  open as openBlocks,
  routeGets,
  runPairs,
  serverError,
} from './rust-g00-pair-runner.mjs';
import { settleVisualPage } from './visual-browser.mjs';

/** Offers for an active segment, an archived one and none, up to `count`. */
async function seedOffers(context, origin, root, count) {
  const make = async (offer) => {
    const created = await api(context, origin, root + '/offers', 'POST');
    return api(
      context,
      origin,
      `${root}/offers/${created.id}`,
      'PATCH',
      offer,
      created.version,
    );
  };
  const segment = (body) =>
    api(context, origin, root + '/segments', 'POST', body);
  const active = await segment({ name: 'Свадебные заказы' });
  const gone = await segment({ name: 'Театры' });
  await make({
    segment_id: active.id,
    rational: 'Примерка на дому',
    irrational: 'Уверенность в важный день',
    social: 'Отзывы невест',
    unified: 'Платье по фигуре за 7 дней',
    cta_primary: 'Записаться на примерку',
    cta_secondary: 'Посмотреть работы',
  });
  if (count > 1)
    await make({ segment_id: gone.id, unified: 'Костюмы к премьере' });
  for (let i = 2; i < count; i++)
    await make({ cta_alternative: 'Написать нам' });
  await api(context, origin, `${root}/segments/${gone.id}/archive`, 'POST');
}

/** Stale generated drafts, confirmed, manual, empty and imported phrases. */
async function seedKeywords(context, origin, root) {
  await api(
    context,
    origin,
    root + '/positioning',
    'PUT',
    {
      category: null,
      key_difference: null,
      basis: null,
      unified: 'Пошив свадебных платьев с примеркой',
    },
    0,
  );
  const generated = await api(
    context,
    origin,
    root + '/keywords/generate',
    'POST',
  );
  assert(generated.keywords.length > 1, 'Generated phrases');
  await api(
    context,
    origin,
    `${root}/keywords/${generated.keywords[0].id}/confirm`,
    'POST',
  );
  await api(context, origin, root + '/keywords/import', 'POST', {
    mode: 'add',
    entries: [
      { value: 'ателье на дому', source: 'manual', status: 'confirmed' },
      { value: 'ремонт одежды срочно', source: null, status: null },
    ],
  });
  await api(context, origin, root + '/keywords', 'POST');
  await api(
    context,
    origin,
    root + '/positioning',
    'PUT',
    {
      category: null,
      key_difference: null,
      basis: null,
      unified: 'Ателье вечерних нарядов',
    },
    1,
  );
}

/** A fresh project; with `filled`, every migrated company block has data. */
async function seed(context, origin, { filled, offer, offers, keywords }) {
  const project = await api(context, origin, '/projects', 'POST', {
    name: 'Ателье «Нить»',
  });
  const root = `/projects/${project.id}`;
  if (offer) {
    const created = await api(context, origin, root + '/offers', 'POST');
    await api(
      context,
      origin,
      `${root}/offers/${created.id}`,
      'PATCH',
      {
        unified: 'Платье по фигуре за 7 дней',
        rational: 'Примерка на дому',
        cta_primary: 'Записаться на примерку',
      },
      created.version,
    );
  }
  if (offers || filled) await seedOffers(context, origin, root, offers ?? 3);
  if (keywords || filled) await seedKeywords(context, origin, root);
  if (!filled) return { root };
  const profile = await api(context, origin, root + '/profile');
  await api(
    context,
    origin,
    root + '/profile',
    'PUT',
    {
      niche: 'Пошив одежды',
      website: 'https://example.com',
      geography: null,
      description: 'Индивидуальный пошив и ремонт',
      timezone: profile.timezone,
    },
    profile.version,
  );
  const primary = await api(context, origin, root + '/goals', 'POST', {
    description: 'Получить заявки с действующим контактом',
    metric: 'leads',
    target_value: '155',
    deadline: '2027-03-31',
    budget: '150000',
    allowed_cost: '900',
  });
  await api(context, origin, root + '/goals', 'POST', {
    description: 'Выручка с повторных заказов',
    metric: 'revenue',
  });
  const old = await api(context, origin, root + '/goals', 'POST', {
    description: 'Старая цель',
  });
  await api(context, origin, `${root}/goals/${old.id}/archive`, 'POST');
  assert(primary.is_primary);
  await api(
    context,
    origin,
    root + '/economics',
    'PUT',
    { average_check: '4500', target_cpa: '900' },
    0,
  );
  await api(
    context,
    origin,
    root + '/brand-purpose',
    'PUT',
    {
      functional: 'Шить по фигуре',
      higher: null,
      unified: 'Одежда, в которой удобно',
    },
    0,
  );
  await api(
    context,
    origin,
    root + '/positioning',
    'PUT',
    {
      category: 'Ателье',
      key_difference: 'Примерка на дому',
      basis: '12 лет опыта',
      unified: null,
    },
    2,
  );
  const usp = await api(
    context,
    origin,
    root + '/usp',
    'PUT',
    {
      client_gets: 'Платье за неделю',
      client_change: null,
      uniqueness: 'Свои лекала',
      strength: null,
      unified: 'Платье по фигуре за 7 дней',
    },
    0,
  );
  await api(
    context,
    origin,
    root + '/usp/archive',
    'POST',
    undefined,
    usp.version,
  );
  await api(
    context,
    origin,
    root + '/usp',
    'PUT',
    {
      client_gets: 'Ремонт за день',
      client_change: null,
      uniqueness: null,
      strength: null,
      unified: null,
    },
    0,
  );
  await api(context, origin, root + '/segments', 'POST', {
    name: 'Частные покупатели',
    geography: 'Москва',
    unified: 'Женщины 25–40 лет',
  });
  // An archived segment whose name an active one took again, and a free one.
  const wholesale = await api(context, origin, root + '/segments', 'POST', {
    name: 'Опт',
    unified: 'Оптовые заказы',
  });
  await api(
    context,
    origin,
    `${root}/segments/${wholesale.id}/archive`,
    'POST',
  );
  await api(context, origin, root + '/segments', 'POST', {
    name: 'Опт',
    demographics: 'Малый бизнес',
  });
  await api(context, origin, root + '/segments', 'POST', {
    demographics: 'Студии дизайна',
  });
  const studios = await api(context, origin, root + '/segments', 'POST', {
    name: 'Студии',
  });
  await api(context, origin, `${root}/segments/${studios.id}/archive`, 'POST');
  return { root };
}

const section = (page) =>
  page
    .getByRole('heading', { level: 2, name: 'Компания', exact: true })
    .locator('xpath=../..');
const MIGRATED = [
  'basic-info',
  'project-goal',
  'brand-purpose',
  'segmentation',
  'positioning',
  'usp',
  'offer',
  'keyword-foundation',
];

const open = (page, keys = MIGRATED) => openBlocks(page, keys);

async function openNested(page) {
  for (const name of [
    'Экономические параметры компании',
    /^Архив целей/,
    /^Архив сегментов/,
    'Сохранённые варианты УТП',
  ]) {
    const summary = section(page).locator('summary').filter({ hasText: name });
    if (!(await summary.evaluate((s) => s.parentElement.open)))
      await summary.click();
  }
  await section(page)
    .getByRole('button', { name: 'Показать подробности' })
    .click();
  await loaded(page);
}

/** The offer's `<details>`, opened. */
async function openOffer(page, n) {
  const offer = block(page, 'offer')
    .locator('details')
    .filter({ hasText: `Оффер ${n}` });
  if (!(await offer.evaluate((d) => d.open)))
    await offer.locator('strong').first().click();
  return offer;
}

async function chooseFile(page, name, text) {
  await block(page, 'keyword-foundation')
    .locator('input[type="file"]')
    .setInputFiles({ name, mimeType: 'text/csv', buffer: Buffer.from(text) });
}

const BODIES = [
  '/profile',
  '/goals',
  '/brand-purpose',
  '/segments',
  '/positioning',
  '/usp',
  '/offers',
  '/keywords',
];

const scenarios = [
  {
    // The status is pending: the section shows its block placeholders.
    name: 'loading',
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/starting-point/status'], hold),
    ready: (page) => section(page).getByRole('status').first(),
    action: async () => {},
  },
  {
    // Every block body and the foundation panel are pending.
    name: 'bodies-loading',
    pending: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [...BODIES, '/company-foundation'], hold),
    ready: (page) => block(page, 'usp'),
    action: async ({ page }) => {
      for (const key of MIGRATED)
        await block(page, key).locator(':scope > summary').click();
      await page.waitForFunction(
        () => document.querySelectorAll('main [aria-busy="true"]').length >= 7,
      );
    },
  },
  {
    name: 'economics-loading',
    pending: true,
    before: ({ page, seeded }) => routeGets(page, seeded, ['/economics'], hold),
    action: async ({ page }) => {
      await open(page, ['project-goal']);
      await block(page, 'project-goal')
        .locator('summary')
        .filter({ hasText: 'Экономические параметры компании' })
        .click();
      await section(page).locator('[aria-busy="true"]').waitFor();
    },
  },
  {
    // Every block body and the foundation panel fail after the retries.
    name: 'load-error',
    before: ({ page, seeded }) =>
      routeGets(page, seeded, [...BODIES, '/company-foundation'], serverError),
    ready: (page) => section(page).getByRole('alert').first(),
    action: async ({ page }) => {
      for (const key of MIGRATED)
        await block(page, key).locator(':scope > summary').click();
      await page.waitForFunction(
        () => document.querySelectorAll('main [role="alert"]').length >= 9,
        undefined,
        { timeout: 30000 },
      );
    },
  },
  {
    // Offer and CTA histories. Approval times differ between the seeds, saves
    // close together form one version, and the Gate 1 fields need a portrait,
    // so both sides get the same fixed history and confirmed keywords.
    name: 'offer-history',
    offer: true,
    before: ({ page, seeded }) =>
      routeGets(page, seeded, ['/company-foundation'], async (route) => {
        const response = await route.fetch();
        const json = await response.json();
        const { history } = json.offers[0];
        const first = history.find((v) => v.field === 'unified');
        history.unshift({ ...first, value: 'Платье за неделю' });
        history.forEach((version, i) => {
          version.approved_at = `2026-12-0${i + 1}T09:05:07.123456Z`;
        });
        Object.assign(
          history.findLast((v) => v.field === 'unified'),
          {
            origin: 'gate1-target-audience',
            reason: 'Уточнено в Целевой аудитории',
            jtbd: 'Прийти на праздник\nв новом платье',
            objections: 'Долго ждать',
            social: 'Подруги спросят, где сшито',
          },
        );
        json.keywords = ['пошив платья', 'ателье на дому'];
        json.keyword_count = '2 ключевых слова';
        await route.fulfill({ response, json });
      }),
    action: async ({ page }) => {
      const s = section(page);
      await s.getByRole('button', { name: 'Показать подробности' }).click();
      await s
        .getByRole('button', { name: 'История оффера', exact: true })
        .click();
      await s.getByRole('button', { name: /^История: / }).click();
      // Both evidence lists share one remembered preference.
      await s
        .locator('ol summary')
        .filter({ hasText: 'Потребность на момент' })
        .click();
      await s.locator('ol details[open]').nth(1).waitFor();
      await s
        .locator('details > summary')
        .filter({ hasText: '2 ключевых слова' })
        .click();
      assert.equal(await s.locator('ol').count(), 2);
      await s.getByText('Было: Платье за неделю').waitFor();
    },
  },
  {
    // React does not show an error response to «Сделать основной», but does
    // show one to «+ Добавить цель», under the goals.
    name: 'action-error',
    filled: true,
    action: async ({ page, seeded }) => {
      const answered = (path) =>
        page.waitForResponse(
          (r) => r.url().endsWith(path) && r.request().method() === 'POST',
        );
      await page.route(
        '**/api' + seeded.root + '/goals/*/primary',
        serverError,
      );
      await page.route('**/api' + seeded.root + '/goals', (route) =>
        route.request().method() === 'POST'
          ? serverError(route)
          : route.fallback(),
      );
      await open(page, ['project-goal']);
      const goal = block(page, 'project-goal');
      await Promise.all([
        answered('/primary'),
        goal.getByRole('button', { name: 'Сделать основной' }).click(),
      ]);
      await settleVisualPage(page);
      assert.equal(await goal.getByRole('alert').count(), 0);
      await Promise.all([
        answered('/goals'),
        goal.getByRole('button', { name: '+ Добавить цель' }).click(),
      ]);
      await goal.getByRole('alert').waitFor();
    },
  },
  {
    name: 'economics-conflict',
    filled: true,
    action: async ({ page, context, origin, seeded }) => {
      await open(page, ['project-goal']);
      const goal = block(page, 'project-goal');
      await goal
        .locator('summary')
        .filter({ hasText: 'Экономические параметры компании' })
        .click();
      await goal.getByLabel('Средний чек').waitFor();
      const current = await api(context, origin, seeded.root + '/economics');
      await api(
        context,
        origin,
        seeded.root + '/economics',
        'PUT',
        { average_check: '7000', target_cpa: '1100' },
        current.version,
      );
      await goal.getByLabel('Средний чек').fill('5000');
      await blur(page);
      await goal.getByRole('alert').waitFor();
    },
  },
  { name: 'collapsed', filled: false, action: async () => {} },
  { name: 'empty-open', filled: false, action: ({ page }) => open(page) },
  {
    name: 'filled-open',
    filled: true,
    action: async ({ page }) => {
      await open(page);
      await openNested(page);
      await openOffer(page, 2);
    },
  },
  {
    name: 'offers-full',
    offers: 5,
    action: async ({ page }) => {
      await open(page, ['offer']);
      await openOffer(page, 5);
      await block(page, 'offer')
        .getByText('Максимум 5 активных офферов')
        .waitFor();
    },
  },
  {
    // The segment select saves at once; the field error needs a too long text.
    name: 'offer-validation',
    offers: 1,
    action: async ({ page }) => {
      await open(page, ['offer']);
      const offer = block(page, 'offer');
      await offer.getByRole('combobox').selectOption('');
      await offer.getByRole('status').getByText('Сохранено').waitFor();
      await offer
        .getByLabel('Социальное', { exact: true })
        .fill('о'.repeat(2001));
      await blur(page);
      await offer.locator('[aria-invalid="true"]').waitFor();
    },
  },
  {
    name: 'offer-segment-error',
    offers: 1,
    action: async ({ page, seeded }) => {
      await page.route('**/api' + seeded.root + '/offers/*', (route) =>
        route.fulfill({
          status: 422,
          json: {
            error: {
              code: 'validation_failed',
              message: 'Выберите активный сегмент.',
              details: { field: 'segment_id' },
            },
          },
        }),
      );
      await open(page, ['offer']);
      await block(page, 'offer').getByRole('combobox').selectOption('');
      await block(page, 'offer').getByRole('alert').waitFor();
    },
  },
  {
    name: 'offer-conflict',
    offers: 1,
    action: async ({ page, context, origin, seeded }) => {
      await open(page, ['offer']);
      const [offer] = await api(context, origin, seeded.root + '/offers');
      await api(
        context,
        origin,
        `${seeded.root}/offers/${offer.id}`,
        'PATCH',
        { unified: 'Из другого окна', cta_primary: 'Заказать' },
        offer.version,
      );
      await block(page, 'offer')
        .getByLabel('Единый оффер компании')
        .fill('Моя правка');
      await blur(page);
      await block(page, 'offer')
        .getByText(/Оффер изменили в другом окне/)
        .waitFor();
    },
  },
  {
    // «+ Добавить оффер» and an offer's save both fail.
    name: 'offer-failed',
    offers: 1,
    action: async ({ page, seeded }) => {
      await page.route('**/api' + seeded.root + '/offers', (route) =>
        route.request().method() === 'POST'
          ? serverError(route)
          : route.fallback(),
      );
      await page.route('**/api' + seeded.root + '/offers/*', (route) =>
        route.abort(),
      );
      await open(page, ['offer']);
      const offer = block(page, 'offer');
      await offer.getByLabel('Рациональное', { exact: true }).fill('Скидка');
      await blur(page);
      await offer.getByRole('alert').waitFor();
      await offer.getByRole('button', { name: '+ Добавить оффер' }).click();
      await offer.getByRole('alert').nth(1).waitFor();
    },
  },
  {
    // A conflict on one phrase, a too long text in another, and a failed
    // generation; an HTTP error of × is not shown.
    name: 'keyword-errors',
    keywords: true,
    action: async ({ page, context, origin, seeded }) => {
      const path = seeded.root + '/keywords';
      await open(page, ['keyword-foundation']);
      const list = block(page, 'keyword-foundation');
      const phrases = list.getByLabel('Ключевая фраза');
      const { keywords } = await api(context, origin, path);
      await api(
        context,
        origin,
        `${path}/${keywords[0].id}`,
        'PATCH',
        { value: 'из другого окна' },
        keywords[0].version,
      );
      await phrases.nth(0).fill('моя правка');
      await blur(page);
      await list.getByText(/Фразу изменили в другом окне/).waitFor();
      await phrases.nth(1).fill('ф'.repeat(201));
      await blur(page);
      await list.locator('li').nth(1).locator('small').last().waitFor();
      await page.route('**/api' + path + '/**', (route) =>
        ['POST', 'DELETE'].includes(route.request().method())
          ? serverError(route)
          : route.fallback(),
      );
      const answered = (method) =>
        page.waitForResponse((r) => r.request().method() === method);
      await Promise.all([
        answered('DELETE'),
        list.getByLabel('Удалить ключевую фразу').first().click(),
      ]);
      await settleVisualPage(page);
      assert.equal(await list.getByRole('alert').count(), 0);
      await list
        .getByRole('button', { name: 'Сгенерировать кандидатов' })
        .click();
      await list.getByRole('alert').waitFor();
    },
  },
  ...[
    ['guru', 'phrase,source,status\nплатье,manual,confirmed\n'],
    ['external', 'Запрос;Показы\nплатье;10\nПлатье;5\nкостюм;1\nИтого;16'],
  ].map(([format, text]) => ({
    // The modal dialog itself, with the backdrop at its rounded corners.
    name: `keyword-import-${format}`,
    keywords: true,
    target: (page) => page.getByRole('dialog'),
    action: async ({ page }) => {
      await open(page, ['keyword-foundation']);
      await chooseFile(page, 'фразы проекта.csv', text);
      await page.getByRole('dialog').waitFor();
    },
  })),
  {
    name: 'segment-filter',
    filled: true,
    action: async ({ page }) => {
      await open(page, ['segmentation']);
      const chips = block(page, 'segmentation').getByRole('group');
      await chips.getByRole('button', { name: 'Опт', exact: true }).click();
    },
  },
  {
    name: 'validation',
    filled: false,
    action: async ({ page, seeded }) => {
      await open(page, ['project-goal']);
      const goal = block(page, 'project-goal');
      await goal.getByLabel('Целевое значение').fill('-5');
      await Promise.all([
        page.waitForResponse(
          (r) =>
            r.url().endsWith(seeded.root + '/goals') &&
            r.request().method() === 'POST',
        ),
        blur(page),
      ]);
      await goal.locator('[aria-invalid="true"]').first().waitFor();
    },
  },
  {
    name: 'saved',
    filled: false,
    action: async ({ page, seeded }) => {
      await open(page, ['positioning']);
      const positioning = block(page, 'positioning');
      await positioning.getByLabel('Категория', { exact: true }).fill('Ателье');
      await Promise.all([
        page.waitForResponse((r) =>
          isPut(seeded.root + '/positioning')(r.request()),
        ),
        blur(page),
      ]);
      await positioning.getByRole('status').getByText('Сохранено').waitFor();
    },
  },
  {
    name: 'conflict',
    filled: true,
    action: async ({ page, context, origin, seeded }) => {
      await open(page, ['brand-purpose']);
      const brand = block(page, 'brand-purpose');
      const current = await api(
        context,
        origin,
        seeded.root + '/brand-purpose',
      );
      await api(
        context,
        origin,
        seeded.root + '/brand-purpose',
        'PUT',
        {
          functional: 'Изменено в другом окне',
          higher: 'Красота',
          unified: null,
        },
        current.version,
      );
      await brand.getByLabel('Высшая цель').fill('Моя правка');
      await Promise.all([
        page.waitForResponse(
          (r) =>
            isPut(seeded.root + '/brand-purpose')(r.request()) &&
            r.status() === 409,
        ),
        blur(page),
      ]);
      await brand.getByText(/Цель бренда изменили в другом окне/).waitFor();
    },
  },
  {
    name: 'failed-request',
    filled: true,
    action: async ({ page, seeded }) => {
      await page.route('**/api' + seeded.root + '/brand-purpose', (route) =>
        isPut(seeded.root + '/brand-purpose')(route.request())
          ? route.abort()
          : route.continue(),
      );
      await open(page, ['brand-purpose']);
      const brand = block(page, 'brand-purpose');
      await brand.getByLabel('Высшая цель').fill('Не сохранится');
      await blur(page);
      await brand.getByRole('alert').waitFor();
    },
  },
];

await runPairs({
  scenarios,
  seed,
  section,
  ready: (page) => section(page).getByText('Стратегическая основа · Компания'),
});
