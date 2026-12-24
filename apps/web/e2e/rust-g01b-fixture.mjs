// Shared fixture of the G01B site audit checks. `call(path, method, data,
// version)` is a signed-in API request.

const CARDS = '#site-audit > div > div >';
/** The React blocks of the Gate 1 page that are not ported yet. */
export const UNPORTED = [
  '#gate1-target-audience',
  // The other page cards.
  `${CARDS} :is(div[id^="site-audit-"], details:not(#site-audit-home))`,
].join(', ');

export const PICTURE = 'https://images.example.com/photo.png';
/** 6 × 4 px, orange. */
const PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAYAAAAECAIAAAAiZtkUAAAAEklEQVR4nGP438CAhtD5RAsBAGzvI+kZ7/AKAAAAAElFTkSuQmCC',
  'base64',
);

/** Pictures of other sites, without the network. */
export const servePictures = (page) =>
  page.route('https://images.example.com/**', (route) =>
    route.request().url() === PICTURE
      ? route.fulfill({ contentType: 'image/png', body: PNG })
      : route.fulfill({ status: 404, body: '' }),
  );

export async function seedCompany(
  call,
  name,
  { website = true, categories = 3 } = {},
) {
  const project = await call('/projects', 'POST', { name });
  const root = `/projects/${project.id}`;
  if (website)
    await call(
      root + '/profile',
      'PUT',
      { website: 'https://atelier.example.com' },
      0,
    );
  const ids = [];
  for (const category of ['Платья', 'Костюмы', 'Ремонт одежды'].slice(
    0,
    categories,
  ))
    ids.push((await call(root + '/categories', 'POST', { name: category })).id);
  return { root, audit: root + '/site-audit', categories: ids };
}

export async function seedCtas(call, { root }) {
  const created = await call(root + '/offers', 'POST');
  await call(
    `${root}/offers/${created.id}`,
    'PATCH',
    {
      cta_primary: 'Записаться на примерку',
      cta_secondary: 'Посмотреть работы',
      cta_alternative: 'Написать нам',
    },
    created.version,
  );
}

const FIELDS = {
  h1: 'Платья на заказ по вашим меркам за семь дней',
  hero_usp: 'Примерка дома и один мастер от эскиза до готового платья',
  hero_proof: '4,9 на Яндекс Картах',
  hero_mini_blocks: 'Доставка по Москве\nСрок — 7 дней\nГарантия — 1 год',
  primary_button: 'Записаться на примерку',
  secondary_button: 'Посмотреть работы',
  hero_visual: 'Мастер снимает мерки',
  segment_title: 'Что вам сшить?',
  segment_description: 'Выберите вещь: дальше покажем ткани и цены',
  about_title: 'Ателье «Нить» с 2012 года',
  about_facts: '12 лет\n3 000 платьев\n5 мастеров',
  about_text: 'Мы шьём в центре Москвы.\nТкани привозим сами.',
  cases_title: 'Наши работы',
  portfolio_button: 'Все работы',
  process_title: 'Как мы работаем',
  process_steps: 'Замер\nЭскиз\nПримерка\nГотовое платье',
  process_button: 'Записаться на примерку',
  benefits_title: 'Почему выбирают нас',
  benefits: 'Один мастер\nПримерка дома',
  reviews_title: 'Отзывы невест',
  reviews: '«Село идеально»',
  reviews_button: 'Читать все отзывы',
  final_headline: 'Сошьём ваше платье',
  final_button: 'Записаться на примерку',
  final_alt: 'Написать в Telegram',
  page_title: 'Ателье «Нить» — платья на заказ',
  page_description: 'Платья на заказ в Москве за семь дней.',
  seo_title: 'Пошив платьев на заказ в Москве — ателье «Нить»',
  seo_description: 'Сошьём платье по вашим меркам за семь дней.',
  seo_keywords: 'пошив платьев, ателье',
};

/** Every text of «Главная», two cases, codes, pictures and descriptions. */
export async function seedHome(call, { audit, categories }, fields = FIELDS) {
  const home = `${audit}/cards/home`;
  for (const [key, value] of Object.entries(fields))
    await call(`${home}/fields`, 'PATCH', { key, value });
  await call(`${home}/fields`, 'PATCH', { key: 'hero_image', value: PICTURE });
  await call(`${home}/fields`, 'PATCH', {
    key: `segment_image:${categories[0]}`,
    value: PICTURE,
  });
  await call(`${audit}/cards/catalog-hub/fields`, 'PATCH', {
    key: `cta:${categories[0]}`,
    value: 'Выбрать платье',
  });
  await call(`${audit}/categories/${categories[0]}/description`, 'PUT', {
    value: 'Свадебные и вечерние платья по меркам',
  });
  for (const texts of [
    { title: 'Платье с рукавами', category: 'Платья', result: 'За 5 дней' },
    { title: 'Костюм тройка' },
  ]) {
    const { home: saved } = await call(`${home}/cases`, 'POST');
    for (const [field, value] of Object.entries(texts))
      await call(`${home}/cases/${saved.cases.at(-1).id}`, 'PATCH', {
        field,
        value,
      });
  }
  await call(`${audit}/tilda`, 'PUT', {
    block: 'home:hero',
    rows: ['BF504', 'T183'],
  });
  await call(`${audit}/tilda`, 'PUT', { block: 'home:cases', rows: [''] });
}

export const block = (page) => page.locator('#site-audit');
export const home = (page) => page.locator('#site-audit-home');
export const button = (within, name) =>
  within.getByRole('button', { name, exact: true });
/** The disclosure whose own title starts with `title`. */
export const section = (page, title) =>
  home(page)
    .locator('details')
    .filter({
      has: page.locator(':scope > summary > span:first-child', {
        hasText: title,
      }),
    });

const show = async (details) => {
  if (!(await details.evaluate((node) => node.open)))
    await details.locator(':scope > summary > span').first().click();
};
export async function openHome(page) {
  await show(block(page));
  await home(page).waitFor();
  await show(home(page));
  await home(page).locator('[role=group]').last().waitFor();
}
export const openSection = async (page, title) => {
  await show(section(page, title));
  return section(page, title);
};
/** Open every section of «Главная» that is not open yet. */
export async function openSections(page) {
  const titles = [
    '1. Герой-экран',
    '2. Навигация по сегментам',
    '3. О компании',
    '4. Кейсы',
    '5. Процесс работы',
    '6. Выгоды',
    '7. Отзывы',
    'Финальный CTA',
    'Заголовок и описание страницы',
    'SEO-сниппет',
  ];
  for (const title of titles) await openSection(page, title);
}

/** Queries of «Главная» with the metrics of an imported file. */
export const seedSemantics = (call, { audit }) =>
  call(`${audit}/semantics/import`, 'POST', {
    page: 'home',
    mode: 'replace',
    rows: [
      ['phrase', 'vol', 'query_count', 'click_price'],
      ['платье на заказ', '12 000', '3 400', '45,5'],
      ['пошив платья москва', '', '900', ''],
      ['ателье рядом', '', '', ''],
    ],
  });

export const semantics = (page) =>
  home(page)
    .locator('details')
    .filter({
      has: page.locator(':scope > summary > span', {
        hasText: 'Семантика страницы',
      }),
    });
export const openSemantics = (page) => show(semantics(page));
