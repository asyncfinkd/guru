import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { request } from 'playwright';

const origin = new URL(
  process.env.GURU_REFERENCE_API ?? 'http://127.0.0.1:58137',
);
assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
const output = process.env.GURU_REFERENCE_OUTPUT;
assert(
  output,
  'Set GURU_REFERENCE_OUTPUT to a local, non-repository evidence directory',
);
await mkdir(output, { recursive: true });

async function account(kind) {
  const context = await request.newContext({ baseURL: origin.origin });
  const email = `${kind}-reference@fixture.example`;
  const password = randomUUID();
  async function api(path, method = 'GET', data, version) {
    const response = await context.fetch(`/api${path}`, {
      method,
      data,
      headers: version === undefined ? {} : { 'If-Match': String(version) },
    });
    assert(
      response.ok(),
      `${method} ${path}: ${response.status()} ${await response.text()}`,
    );
    const body = await response.text();
    return body ? JSON.parse(body) : undefined;
  }
  await api('/auth/register', 'POST', {
    email,
    password,
    name: 'Референс GURU',
  });
  return { context, api, email, password };
}

async function seed(kind, demandRows) {
  const { context, api, email, password } = await account(kind);
  try {
    const project = await api('/projects', 'POST', {
      name: 'Мастерская подарков',
    });
    const empty = await api('/projects', 'POST', { name: 'Новый проект' });
    const root = `/projects/${project.id}`;
    await api(
      `${root}/profile`,
      'PUT',
      {
        website: 'https://reference.example/',
        niche: 'Подарки ручной работы',
        geography: 'Москва',
      },
      0,
    );
    const category = await api(`${root}/categories`, 'POST', {
      name: 'Подарки',
    });
    const product = await api(`${root}/products`, 'POST', {
      name: 'Коза — символ года',
      description: 'Керамическая фигурка ручной работы в подарочной упаковке.',
      primary_category_id: category.id,
      continuum: 'pure_product',
    });
    const control = await api(`${root}/products`, 'POST', {
      name: 'Шапка Коза',
      primary_category_id: category.id,
      continuum: 'pure_product',
    });
    const service = await api(`${root}/products`, 'POST', {
      name: 'Подарочная упаковка',
      primary_category_id: category.id,
      continuum: 'pure_service',
    });
    await api(
      `${root}/marketing-system`,
      'PUT',
      {
        platform: {
          fixed: { catalog: '/kollekcii' },
          hub_name: 'Коллекции',
          products: {
            [product.id]: '/simvol-2027-koza',
            [control.id]: '/shapka-koza',
            [service.id]: '/podarochnaya-upakovka',
          },
        },
        infra: [],
        channels: [],
      },
      0,
    );
    await api(`${root}/goals`, 'POST', {
      description: 'Получить 155 квалифицированных заявок',
      metric: 'leads',
      target_value: '155',
      deadline: '2027-03-31',
      budget: '300000',
      allowed_cost: '1935.5',
    });
    const productRoot = `${root}/products/${product.id}`;
    await api(
      `${productRoot}/goal`,
      'PUT',
      {
        metric: 'sales',
        mode: 'range',
        start: '2026-12-01',
        end: '2027-01-31',
        target: '100',
      },
      0,
    );
    await api(
      `${productRoot}/unit-economics`,
      'PUT',
      {
        materials: [],
        labor: [],
        budgets: [
          {
            id: 'b1',
            name: 'Директ',
            category: 'Реклама и продажи',
            amount: '5000',
          },
        ],
        product: {
          name: 'Коза — символ года',
          type: 'product',
          base_materials: [],
          work: [],
          extra_materials: [],
          individual: [
            { id: 'i1', name: 'Материалы и упаковка', amount: '300' },
          ],
          quality_loss: '',
        },
        pricing: { markup: '50', fees: '10', round: '100', actual: '1890' },
      },
      0,
    );
    const jtbd = await api(`${productRoot}/jtbd`, 'POST');
    await api(
      `${root}/jtbd/${jtbd.id}`,
      'PATCH',
      {
        situation: 'Перед Новым годом',
        desired_action: 'выбрать подарок',
        result: 'порадовать близких',
      },
      jtbd.version,
    );
    await api(`${root}/site-audit/product-pages/${product.id}`, 'POST');
    await api(
      `${root}/site-audit/semantics`,
      'PUT',
      {
        page: `product:${product.id}`,
        keywords: ['Купить символ 2027 года', 'Керамическая коза'],
      },
      0,
    );
    await api(
      `${root}/site-audit/semantics`,
      'PUT',
      {
        page: 'catalog-hub',
        keywords: ['Каталог подарков'],
      },
      0,
    );
    const rows = [
      [
        'Фраза',
        'Показы в месяц',
        'Количество запросов',
        'Переходы в мес',
        'Цена клика',
        'Бюджет',
      ],
      ...Array.from({ length: demandRows }, (_, index) => [
        `подарок коза ручной работы вариант ${String(index + 1).padStart(3, '0')}`,
        String(1000 + index * 2),
        String(120 + index),
        String(30 + index),
        '12,5',
        String(375 + index * 5),
      ]),
    ];
    const demand = await api(`${productRoot}/demand/import`, 'POST', {
      file_name: 'reference-demand.csv',
      rows,
      filter: 'all',
    });
    assert(
      demand.phrases.length >= demandRows,
      'Demand fixture did not import all rows',
    );
    await api(`${root}/calendar/events`, 'POST', {
      title: 'Публикация новогодней коллекции',
      date: '2026-12-24',
      type: 'content',
      product_ids: [product.id],
      format: 'Блог / SEO-статья',
      tool: 'articles_cases',
      details: 'Подготовить описание и фотографии подарков.',
    });
    await api(
      `${root}/product-selection`,
      'PUT',
      {
        category_id: category.id,
        product_id: product.id,
        uncategorized: false,
      },
      0,
    );
    const fixture = {
      email,
      password,
      projectId: project.id,
      emptyProjectId: empty.id,
      categoryId: category.id,
      productId: product.id,
      controlProductId: control.id,
      serviceId: service.id,
      demandRows: demand.phrases.length,
    };
    if (kind === 'visual') {
      const emptyAccount = await account('empty');
      fixture.emptyEmail = emptyAccount.email;
      fixture.emptyPassword = emptyAccount.password;
      await emptyAccount.context.dispose();
    }
    await writeFile(
      join(output, `${kind}-fixture.json`),
      JSON.stringify(fixture, null, 2),
      { mode: 0o600 },
    );
    console.log(
      `${kind}: seeded 2 projects, 3 catalog items, ${fixture.demandRows} demand phrases, goal, unit economics and calendar event`,
    );
  } finally {
    await context.dispose();
  }
}

await seed('visual', 8);
await seed('performance', 150);
