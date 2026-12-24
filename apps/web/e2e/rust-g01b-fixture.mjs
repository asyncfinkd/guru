// Shared fixture of the G01B site audit checks. `call(path, method, data,
// version)` is a signed-in API request.
import { randomUUID } from 'node:crypto';
import { crc32, deflateSync } from 'node:zlib';

/** The React block of the Gate 1 page that is not ported yet. */
export const UNPORTED = '#product-demand-block';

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
      {
        website: website === true ? 'https://atelier.example.com' : website,
      },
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

/** Products of the first category and the addresses of «Платформа»: pages with
 * and without an address, and one that is not an address. */
export async function seedPlatform(call, { root, categories }, more = 0) {
  const products = [];
  for (const product of [
    { name: 'Свадебное платье', description: 'Кружево и шёлк, две примерки' },
    { name: 'Вечернее платье' },
    { name: 'Платье на выпускной' },
    ...Array.from({ length: more }, (_, i) => ({ name: `Платье ${i + 4}` })),
  ]) {
    const { id } = await call(root + '/products', 'POST', {
      ...product,
      primary_category_id: categories[0],
      additional_category_ids: [],
    });
    products.push(id);
  }
  await call(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        fixed: { catalog: '/katalog', about: '/o-nas', blog: '/blog' },
        hub_name: 'Коллекции',
        categories: {
          [categories[0]]: '/platya',
          [categories[1]]: '/kostyumy',
        },
        products: { [products[0]]: '/svadebnoe', [products[1]]: 'не адрес' },
      },
      infra: [],
      channels: [],
    },
    0,
  );
  return products;
}

const HUB = {
  breadcrumbs_path: 'Главная / Коллекции',
  h1: 'Коллекции ателье «Нить»',
  intro: 'Выберите вещь: дальше покажем ткани и цены',
  lead_title: 'Не знаете, что выбрать?',
  lead_body: 'Пришлите фото — подскажем фасон',
  lead_button: 'Получить совет',
  trust_has_reviews: 'yes',
  trust_reference: 'Отзывы с Яндекс Карт',
  final_cta: 'Записаться на примерку',
  final_target: '/kontakty',
  page_title: 'Коллекции',
  page_description: 'Платья, костюмы и ремонт одежды.',
  seo_title: 'Каталог ателье «Нить»',
  seo_description: 'Платья и костюмы по вашим меркам.',
  seo_keywords: 'ателье, платья на заказ',
};
export async function seedHub(call, { audit, categories }) {
  const hub = `${audit}/cards/catalog-hub`;
  for (const [key, value] of Object.entries(HUB))
    await call(`${hub}/fields`, 'PATCH', { key, value });
  await call(`${hub}/fields`, 'PATCH', {
    key: `image:${categories[0]}`,
    value: PICTURE,
  });
  await call(`${hub}/links`, 'PUT', {
    links: [`categories:${categories[0]}`, `categories:${categories[2]}`],
  });
}

const CATEGORY = {
  breadcrumbs_path: 'Главная / Коллекции / Платья',
  h1: 'Платья на заказ',
  lead_title: 'Поможем с выбором',
  lead_body: 'Три вопроса о фигуре и событии',
  lead_button: 'Подобрать платье',
  lead_call: 'Позвонить мастеру',
  trust_title: 'Нам доверяют',
  trust_has_reviews: 'yes',
  review1_photo: PICTURE,
  review1_name: 'Анна',
  review1_caption: 'Свадебное платье',
  review1_text: 'Село идеально',
  related_heading: 'Смотрите также костюмы',
  final_title: 'Сошьём ваше платье',
  final_cta: 'Записаться на примерку',
  final_target: '/kontakty',
  page_title: 'Платья',
  seo_title: 'Платья на заказ в Москве',
};
/** The page of the first category and a page added by hand. */
export async function seedCategoryPages(call, seeded, products) {
  const { audit, categories } = seeded;
  const page = `${audit}/category-pages/${categories[0]}`;
  await call(`${page}/page-needed`, 'PUT', { page_needed: 'needed' });
  for (const [key, value] of Object.entries({
    ...CATEGORY,
    [`product:${products[0]}:image`]: PICTURE,
    [`product:${products[0]}:price`]: 'от 45 000 ₽',
    [`product:${products[1]}:order`]: 'Заказать пошив',
  }))
    await call(`${page}/fields`, 'PATCH', { key, value });
  const { categories: saved } = await call(`${audit}/category-pages`, 'POST');
  const own = saved.pages.at(-1).id;
  await call(`${audit}/category-pages/${own}/name`, 'PUT', {
    name: 'Аренда платьев',
  });
  await call(`${audit}/category-pages/${own}/page-needed`, 'PUT', {
    page_needed: 'needed',
  });
  return own;
}

export async function seedBlog(call, { audit }) {
  for (const [key, value] of Object.entries({
    opt_cover: 'yes',
    opt_breadcrumbs: 'yes',
    opt_navigation: 'more',
    breadcrumbs: 'Главная / Блог',
    h1: 'Блог ателье',
    summary: 'Как выбрать ткань и фасон',
    feed_title: 'Новые статьи',
    cover_url: PICTURE,
    cover_alt: 'Мастер за работой',
    cover_ratio: '16:7',
    seo_title: 'Блог ателье «Нить»',
  }))
    await call(`${audit}/cards/blog/fields`, 'PATCH', { key, value });
}

export const hub = (page) => page.locator('#site-audit-catalog-hub > details');
export const categoriesCard = (page) =>
  page.locator('#site-audit-categories > details');
export const blog = (page) => page.locator('#site-audit-categories + details');
/** The page of the categories card by its place. */
export const categoryPage = (page, index) =>
  categoriesCard(page).locator(':scope > div > section').nth(index);

export async function openCard(page, card) {
  await show(block(page));
  await card(page).waitFor();
  await show(card(page));
  // The decisions; the cookie banner has none, but a status.
  await card(page).locator('[role=group], aside[role=status]').last().waitFor();
}
export async function openCategoryPage(page, index) {
  await openCard(page, categoriesCard);
  const of = categoryPage(page, index);
  const toggle = of.getByRole('button', { name: /^Показать или скрыть/ });
  // By key: on a phone the select beside it covers the button, as in React.
  if ((await toggle.getAttribute('aria-expanded')) === 'false')
    await toggle.press('Enter');
  return of;
}
/** Open the closed sections inside. */
export async function openWithin(within) {
  const closed = within.locator('details.rounded-lg:not([open]) > summary');
  while (await closed.count())
    await closed.first().click({ position: { x: 14, y: 10 } });
}
/** The section inside whose title starts with `title`. */
export const sectionIn = (within, title) =>
  within.locator('details').filter({
    has: within
      .page()
      .locator(':scope > summary > span:first-child', { hasText: title }),
  });

/** Addresses, landing pages and answers of «Условия проекта» in «Платформа». */
export const LEGAL = {
  processes_personal_data: true,
  data_basis: 'consent',
  tracking_consent: true,
  audience: 'mixed',
  sale_type: 'shipped_goods_services',
  distance_goods: true,
  contract: 'public',
  site_functions: 'ugc',
  site_rules_placement: 'page',
};
export const seedTerms = (call, { root }, legal = LEGAL, landings = []) =>
  call(
    root + '/marketing-system',
    'PUT',
    {
      platform: {
        fixed: {
          about: 'https://example.com/o-nas',
          contacts: 'https://example.com/kontakty',
          delivery: 'https://example.com/dostavka',
          offer: 'https://example.com/oferta',
          privacy: 'https://example.com/privacy',
          returns: 'https://example.com/vozvrat',
        },
        pages: landings.map((name) => ({
          id: randomUUID(),
          group: 'commercial',
          category_id: null,
          page_type: 'landing',
          name,
          url: 'https://example.com/lp',
        })),
        legal,
      },
      infra: [],
      channels: [],
    },
    0,
  );

export const seedFields = async (call, { audit }, card, fields) => {
  for (const [key, value] of Object.entries(fields))
    await call(`${audit}/cards/${card}/fields`, 'PATCH', { key, value });
};
export const ABOUT = {
  h1: 'Ателье «Нить»',
  h1__flag: 'works',
  about_hero_photo: 'Мастер у стола',
  about_hero_photo__flag: 'needs_improvement',
  about_hero_photo__flagNote: 'Снять при дневном свете',
  about_factoids: '12 лет\n3 000 платьев',
  about_founder: 'Анна Нить',
  about_founder__flag: 'broken',
  about_founder__flagNote: 'Фото не открывается',
  about_team: 'Пять мастеров',
  about_team__flag: 'not_needed',
  about_backstage__flag: 'missing',
  about_final_cta: 'Записаться на примерку',
  page_title: 'О нас',
  seo_title: 'Об ателье «Нить»',
};
export const CONTACTS = {
  h1: 'Контакты ателье',
  contacts_intro: 'Приезжайте на примерку',
  contacts_phone: '+7 495 000-00-00',
  contacts_messengers: 'WhatsApp, Telegram',
  contacts_email: 'atelier@example.com',
  contacts_address: 'Москва, Тверская, 1',
  contacts_legal: 'ИП Нить, ИНН 000000000000',
  contacts_communication__result: 'Проверено',
  contacts_communication__proof: 'Скрин',
  contacts_communication__proof__flag: 'needs_improvement',
  final_cta: 'Позвонить мастеру',
};
export const DELIVERY = {
  h1: 'Доставка и гарантии',
  delivery_intro: 'Привозим по Москве',
  delivery_geography: 'Москва и область',
  delivery_payment: 'Карта, наличные',
  delivery_guarantees: 'Год на швы',
  seo_title: 'Доставка — ателье «Нить»',
};

/** The card with the id `site-audit-<name>`. */
export const cardOf = (name) => (page) =>
  page.locator(`#site-audit-${name} > details`);
export async function openAll(page, name) {
  const card = cardOf(name);
  await openCard(page, card);
  await openWithin(card(page));
  return card(page);
}

/** Texts of the cookie banner by their short key. */
export const banner = (texts) =>
  Object.fromEntries(
    Object.entries(texts).map(([key, value]) => [
      `legal_cookie_banner_${key}`,
      value,
    ]),
  );

/** «Страница услуги» of the chosen product. */
export const service = (page) => page.locator('#service-page-block');
const PHOTO = { url: PICTURE, alt: 'Платье на манекене' };
const LISTS = {
  service_pain_solutions: 'Не садится → снимем мерки\nДолго → семь дней',
  service_cases: 'Свадьба за неделю\nПиджак по фото',
  service_reviews: '«Село идеально»\nАнна\n\n«Быстро»',
  service_process_steps: 'Замер\nЭскиз\nПримерка\nГотово',
  service_package_cards: 'Базовый\nСрочный',
  service_price: 'От 15 000 ₽\nтри примерки\n\nОт 30 000 ₽',
  service_payment: 'Предоплата 30 %\nВозврат до раскроя',
  service_faq: 'Сколько ждать? Неделю.\nЕсть примерка? Да.',
  service_other_services: 'Ремонт\nПодгонка\nХимчистка',
};
export const SERVICE = {
  h1: 'Платье на заказ за семь дней',
  service_subhead: 'Примерка дома и один мастер',
  service_social_proof: '4,9 на Картах',
  service_mini_block: 'Гарантия год',
  service_hero_button: 'Записаться',
  service_pain_title: 'Платье из магазина не садится?',
  service_pain_button: 'Обсудить',
  service_cases_format: 'Сетка',
  service_process_title: 'Как мы шьём',
  service_video: 'https://example.com/video',
  service_process_buttons: 'Записаться на замер',
  service_packages_title: 'Три варианта',
  service_packages_subtitle: 'Выберите свой',
  service_packages: 'Ткань входит в цену',
  service_price_title: 'Цена без доплат',
  service_bonus: 'Чехол в подарок',
  service_calculator: 'Длина и ткань',
  service_price_buttons: 'Рассчитать',
  service_faq_button: 'Задать вопрос',
  service_contact_form: 'Перезвоним за час',
  service_contact_phone: '+7 (999) 123-45-67',
  service_contact_messengers: 'Telegram',
  service_contact_hours: 'Ежедневно с 10 до 20',
  service_final_offer: 'Сошьём ваше платье',
  service_final_trust: 'Срок в договоре',
  service_final_button: 'Начать',
  page_title: 'Платье на заказ',
  page_description: 'Пошив платьев за семь дней.',
  seo_title: 'Платье на заказ в Москве',
  seo_description: 'Сошьём платье по меркам.',
  seo_keywords: 'платье на заказ',
  ...LISTS,
};

/** A product without a type, which has «Страница услуги», and its page. */
export async function seedService(call, seeded, fields, { page = true } = {}) {
  const { root, audit, categories } = seeded;
  const { id } = await call(root + '/products', 'POST', {
    name: 'Пошив платья',
    primary_category_id: categories[0],
    additional_category_ids: [],
  });
  seeded.product = id;
  await call(root + '/product-selection', 'PUT', {
    category_id: categories[0],
    product_id: id,
    uncategorized: false,
  });
  if (!page) return;
  await call(`${audit}/service-pages/${id}`, 'POST');
  const set = (key, value) =>
    call(`${audit}/service-pages/${id}/fields`, 'PATCH', { key, value });
  for (const [key, value] of Object.entries(fields ?? {}))
    await set(key, value);
}

/** Photos of the first screen, the process, two cases and one other service. */
export async function seedPhotos(call, { audit, product }) {
  const set = (key, value) =>
    call(`${audit}/service-pages/${product}/fields`, 'PATCH', {
      key,
      value: JSON.stringify(value),
    });
  const photos = (after, before = null) => ({ after, before });
  for (const [key, value] of [
    ['service_hero_media', photos(PHOTO, { ...PHOTO, alt: '' })],
    [
      'service_process_media',
      photos({ url: 'https://images.example.com/missing.png', alt: 'Нет' }),
    ],
  ])
    await set(key, { previous_media: '', value: JSON.stringify(value) });
  for (const [key, list, before] of [
    ['service_cases_media', 'service_cases', PHOTO],
    ['service_related_media', 'service_other_services', null],
  ]) {
    const source = LISTS[list];
    const cards = source.split('\n').map((text, i) => ({
      id: `card-${i}`,
      text,
      photos: i ? photos(null) : photos(PHOTO, before),
    }));
    await set(key, {
      previous_source: source,
      previous_media: '',
      value: JSON.stringify({ source, cards }),
    });
  }
}

export const PHRASES = {
  'платье на заказ': 'high',
  'пошив платья': 'high',
  'сшить платье': 'medium',
  'выкройка платья': 'low',
  'платье напрокат': null,
};
/** Phrases of «Семантика и спрос» with their relevance; `picked` of
 * them and two other queries are on the page. */
export async function seedPhrases(call, seeded, picked = 1, kind = 'service') {
  const { root, audit, product } = seeded;
  const demand = `${root}/products/${product}/demand`;
  for (const [key, relevance] of Object.entries(PHRASES)) {
    await call(`${demand}/phrases`, 'POST', { value: key });
    if (relevance) await call(`${demand}/relevance`, 'PUT', { key, relevance });
  }
  if (!picked) return;
  const page = `${kind}:${product}`;
  await call(`${audit}/semantics`, 'PUT', {
    page,
    keywords: ['сшить платье', 'ателье рядом'],
  });
  for (const key of ['платье на заказ', 'пошив платья'].slice(0, picked))
    await call(`${audit}/semantics/pick`, 'POST', { page, key });
}
export const rate = (call, { root, product }, key, relevance) =>
  call(`${root}/products/${product}/demand/relevance`, 'PUT', {
    key,
    relevance,
  });

/** «Семантика страницы» of the service. */
export const serviceSemantics = (page) =>
  service(page)
    .locator('details')
    .filter({
      has: page.locator(':scope > summary > span', {
        hasText: 'Семантика страницы',
      }),
    });
/** The page block «1. Герой»… of the service, opened. */
export async function openServiceSection(page, title) {
  const of = service(page)
    .locator('details')
    .filter({
      has: page.locator(':scope > summary > span', { hasText: title }),
    })
    .last();
  if (!(await of.evaluate((node) => node.open)))
    await of.locator(':scope > summary > span').first().click();
  return of;
}
/** Every block and setting of the service, but not its queries. */
export async function openService(page) {
  const closed = service(page).locator(
    'details[class*="rounded-[11px]"]:not([open]) > summary',
  );
  while (await closed.count())
    await closed.first().click({ position: { x: 14, y: 10 } });
}

/** A one-colour PNG. */
export function png(width, height, rgb) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const sizes = Buffer.alloc(8);
    sizes.writeUInt32BE(data.length, 0);
    sizes.writeUInt32BE(crc32(body), 4);
    return Buffer.concat([sizes.subarray(0, 4), body, sizes.subarray(4)]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const row = Buffer.from([0, ...Array(width).fill(rgb).flat()]);
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.concat(Array(height).fill(row)))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

/** «Карточка товара» of the chosen product. */
export const card = (page) => page.locator('#product-card-block');
export const CARD = {
  h1: 'Льняное платье «Нить»',
  price: '18 000 ₽, раньше 21 000 ₽',
  button_primary: 'Купить платье',
  button_secondary: 'Написать мастеру',
  short_description: 'Лён из Костромы\nДве примерки\nГотово за неделю',
  delivery_title: 'Привезём и поменяем',
  delivery_description: 'Курьер по Москве.\nОплата после примерки.',
  meaning_title: 'Платье, в котором не жарко',
  meaning_text: 'Лён держит форму и дышит.',
  meaning_button: 'Подобрать размер',
  creation: 'Замер\nРаскрой\nПошив\nПримерка',
  reviews_title: 'Что говорят покупатели',
  reviews_has_cases: 'yes',
  review_1_name: 'Анна',
  review_1_caption: 'Платье на выпускной',
  review_1_text: 'Село идеально.\nСпасибо!',
  review_2_name: 'Ольга',
  final_heading: 'Обсудим ваше платье',
  final_cta_description: 'Ответим за час и подскажем размер.',
  final_cta_name: 'Как вас зовут',
  final_cta_phone: 'Телефон для связи',
  final_cta_topic: 'Что вы ищете',
  final_cta_consent: 'Согласен на обработку данных',
  final_cta_consent_link: 'Политика',
  final_cta_button: 'Жду звонка',
  final_cta_destination: 'Форма в окне',
  page_title: 'Льняное платье',
  page_description: 'Льняное платье за неделю.',
  seo_title: 'Купить льняное платье',
  seo_description: 'Льняное платье с двумя примерками.',
  seo_keywords: 'льняное платье',
};

/** Goods, which have only «Карточка товара»; the chosen one and its page. */
export async function seedCard(call, seeded, fields, { page = true } = {}) {
  const { root, audit, categories } = seeded;
  const { id } = await call(root + '/products', 'POST', {
    name: 'Льняное платье',
    description: 'Лён, две примерки',
    continuum: 'pure_product',
    primary_category_id: categories[0],
    additional_category_ids: [],
  });
  seeded.product = id;
  await call(root + '/product-selection', 'PUT', {
    category_id: categories[0],
    product_id: id,
    uncategorized: false,
  });
  if (!page) return;
  seeded.card = `${audit}/product-pages/${id}`;
  await call(seeded.card, 'POST');
  await setCard(call, seeded, fields ?? {});
}
export const setCard = async (call, { card: path }, fields) => {
  for (const [key, value] of Object.entries(fields))
    await call(`${path}/fields`, 'PATCH', { key, value });
};
const COLOURS = [
  [214, 120, 60],
  [70, 130, 180],
  [90, 150, 90],
  [150, 90, 150],
];
export const uploadPicture = async (call, { root }, i) =>
  (
    await call(
      `${root}/site-images?name=photo-${i}.png`,
      'POST',
      png(40 + 20 * i, 60, COLOURS[i]),
    )
  ).value;
/** `count` photos, the second of which is the main one. */
export async function seedGallery(call, seeded, count) {
  const values = [];
  for (let i = 0; i < count; i++)
    values.push(await uploadPicture(call, seeded, i));
  const saved = await call(`${seeded.card}/photos`, 'POST', { values });
  const { photos } = saved.products.find(
    (of) => of.product_id === seeded.product,
  );
  if (count > 1)
    await call(`${seeded.card}/photos/main`, 'PUT', { value: photos[1] });
}
export async function seedCardPhotos(call, seeded) {
  await setCard(call, seeded, {
    meaning_photo: await uploadPicture(call, seeded, 2),
    review_1_photo: await uploadPicture(call, seeded, 0),
  });
}
/** Another product whose delivery and meaning can be copied. */
export async function seedSource(call, seeded) {
  const { root, audit, categories } = seeded;
  const { id } = await call(root + '/products', 'POST', {
    name: 'Шерстяное пальто',
    continuum: 'product_with_service',
    primary_category_id: categories[1],
    additional_category_ids: [],
  });
  const path = `${audit}/product-pages/${id}`;
  await call(path, 'POST');
  await setCard(
    call,
    { card: path },
    {
      delivery_title: 'Доставка пальто',
      delivery_description: 'Почтой по России',
      meaning_title: 'Пальто на десять лет',
      meaning_text: 'Шерсть не выцветает.',
    },
  );
}
export async function seedProductCtas(call, { root, product }) {
  const { id, version } = await call(
    `${root}/products/${product}/offers`,
    'POST',
  );
  await call(
    `${root}/product-offers/${id}`,
    'PATCH',
    { cta_primary: 'Заказать лён', cta_secondary: 'Спросить о ткани' },
    version,
  );
}

const cardDetails = (page, title) =>
  card(page)
    .locator('details')
    .filter({
      has: page.locator(':scope > summary > span', { hasText: title }),
    });
export async function openCardSection(page, title) {
  const of = cardDetails(page, title).last();
  await show(of);
  return of;
}
export const cardSemantics = (page) => cardDetails(page, 'Семантика страницы');
/** Every block and setting of the card, but not its queries. */
export async function openCardPage(page) {
  const closed = card(page).locator(
    'details[class*="rounded-[11px]"]:not([open]) > summary',
  );
  while (await closed.count())
    await closed.first().click({ position: { x: 14, y: 10 } });
}
