// G03Af behavior journey of «Блог · Компания» on the React reference and the
// Rust candidate against one isolated local API. The observed requests, bodies,
// statuses and values must be identical. Everything is saved for real.
// - the first article, and one that is refused;
// - the fields: saved when left, untouched ones not, refused and saved again,
//   half-typed text saved by the click on the preview;
// - contents and questions: added, edited in place, a middle row removed, the
//   last one kept;
// - blocks added, moved, filled and removed; the settings and the main text;
// - pictures uploaded, not an image, refused, and saved after leaving the page;
// - products, the calendar of the plan and the remembered disclosures.
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { openGate0, origins, register } from './rust-g00-gate0-page.mjs';
import { seedProducts } from './rust-g02-fixture.mjs';
import { UNPORTED, routeMedia } from './rust-g03-fixture.mjs';

const account = {
  email: `g03af-journey-${randomUUID()}@example.com`,
  password: randomUUID(),
  name: 'Проверка блога',
};
const PICTURE = {
  name: 'cover.png',
  mimeType: 'image/png',
  buffer: Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAQAAAADCAIAAAA7ljmRAAAAGElEQVR4nGPQqNhyIsoGQjLAWUCSAVkGADtyEC0egh5zAAAAAElFTkSuQmCC',
    'base64',
  ),
};
const browser = await chromium.launch();

async function journey(origin) {
  const { context, page, errors, writes, api, root, quiet } = await openGate0(
    browser,
    origin,
    account,
    'Ателье «Нить»',
  );
  await routeMedia(page);
  const { first, second } = await seedProducts(api, root);
  const plain = (value) =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(first, ':first')
        .replaceAll(second, ':second')
        .replaceAll(root, '')
        .replaceAll(/[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}/g, ':id'),
    );
  const observed = {};
  const bodies = [];
  let reads = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    const path = url.pathname.replace('/api' + root, '') + url.search;
    if (request.method() !== 'GET')
      bodies.push([
        request.method(),
        path,
        // An uploaded picture is not JSON.
        path.startsWith('/site-images')
          ? request.headers()['content-type']
          : request.postDataJSON(),
      ]);
    // The others are read by blocks that the Leptos page does not have yet.
    else if (/plan\?|visualization|materials|blog|sidebar/.test(path))
      reads.push(path);
  });
  /** The GETs since the last call, in any order. */
  const read = () => {
    const seen = reads.sort();
    reads = [];
    return seen;
  };
  await page.addInitScript((unported) => {
    document.addEventListener('DOMContentLoaded', () => {
      const style = document.createElement('style');
      style.textContent = `${unported} { display: none !important; }`;
      document.head.append(style);
    });
  }, UNPORTED);
  const blog = page.locator('#g4-company-blog');
  const visit = async () => {
    await page.goto('about:blank');
    await page.goto(origin + root + '/gates/implementation');
    const plan = page.locator('#g4-company-plan');
    await plan.waitFor({ timeout: 60000 });
    if (!(await plan.evaluate((node) => node.open)))
      await plan.locator(':scope > summary').click();
    await blog.getByText('Статьи блога').waitFor();
    await quiet();
  };
  const button = (scope, name) =>
    scope.getByRole('button', { name, exact: true });
  const field = (scope, name) =>
    scope.getByRole('textbox', { name, exact: true });
  /** The texts, the controls and the disclosures of the block. */
  const state = () =>
    blog.evaluate((node) => ({
      text: node.innerText,
      controls: [...node.querySelectorAll('button, input, textarea')].map(
        (control) => [
          control.ariaLabel ??
            (control.innerText || control.parentNode.innerText),
          control.type === 'checkbox' ? control.checked : control.value,
          control.getAttribute('aria-pressed'),
          control.disabled,
        ],
      ),
      pictures: [...node.querySelectorAll('img')].map((image) => [
        image.getAttribute('src').replace(/^https?:\/\/127[^/]*/, ''),
        image.alt,
      ]),
      open: [...node.querySelectorAll('details')].map((item) => item.open),
      links: [...node.querySelectorAll('a')].map((link) => link.href),
    }));
  const leave = async (input, value) => {
    await input.fill(value);
    await input.blur();
    await quiet();
  };
  const refuse = (method, url) =>
    page.route(
      url,
      (route) =>
        route.request().method() === method
          ? route.fulfill({
              status: 500,
              json: { error: { code: 'internal', message: 'Сбой сервера' } },
            })
          : route.fallback(),
      { times: 1 },
    );

  await visit();
  observed.start = [await state(), read()];
  await refuse('POST', '**/implementation/blog/articles');
  await button(blog, '+ Добавить статью').click();
  await blog.getByRole('alert').waitFor();
  observed.addRefused = await state();
  await button(blog, '+ Добавить статью').click();
  await quiet();
  observed.added = [await state(), read()];
  const article = blog.locator('[data-blog-article]').first();

  // The fields.
  const title = field(article, 'Главный заголовок статьи');
  let count = bodies.length;
  await title.focus();
  await title.blur();
  await quiet();
  observed.untouched = bodies.length - count;
  await refuse('PATCH', '**/implementation/blog/articles/*');
  await leave(title, 'Как выбрать фасон');
  observed.titleRefused = await state();
  await title.focus();
  await title.blur();
  await quiet();
  observed.titleSaved = [await state(), bodies.at(-1), read()];
  await leave(field(article, 'Дата публикации'), '2026-12-24');
  await leave(field(article, 'Время чтения, мин.'), '7');
  await leave(field(article, 'Имя автора').first(), 'Анна Нитко');
  await leave(field(article, 'Вступление к статье'), 'Первая\nВторая');
  // Two fields one after another: the first answer must not undo the second.
  await field(article, 'Главная → Блог → Статья').fill('Главная / Блог');
  await field(article, 'Краткое описание статьи').fill('Три вопроса');
  await field(article, 'Об авторе').focus();
  await quiet();
  observed.fields = await state();
  // The click leaves the field, so its text is saved before the preview.
  await field(article, 'Об авторе').fill('12 лет в ателье');
  count = bodies.length;
  await button(article, 'Предпросмотр').click();
  await quiet();
  observed.preview = [await state(), bodies.slice(count)];
  await button(article, 'Мобильный').click();
  observed.mobile = await article
    .locator(':scope > div.mx-auto')
    .evaluate((node) => node.clientWidth);
  await button(article, 'Компьютер').click();
  await button(article, 'Редактировать').click();

  // The contents.
  const contents = article.locator('ol > li');
  await leave(contents.first().locator('textarea'), 'Ткань');
  for (const text of ['Посадка', 'Случай']) {
    await button(article, '+ Раздел оглавления').click();
    await quiet();
    await leave(contents.last().locator('textarea'), text);
  }
  await contents.nth(2).evaluate((node) => (node.dataset.kept = 'yes'));
  await button(contents.nth(1), 'Удалить раздел').click();
  await quiet();
  observed.contents = [
    await state(),
    await contents.nth(1).evaluate((node) => node.dataset.kept),
    bodies.slice(-1),
  ];
  await button(contents.nth(1), 'Удалить раздел').click();
  await quiet();
  observed.oneRow = await button(contents, 'Удалить раздел').isDisabled();

  // The questions.
  const questions = article.locator('details').filter({ hasText: 'Вопрос' });
  await questions.first().evaluate((node) => (node.open = true));
  await leave(field(questions.first(), 'Вопрос'), 'Сколько примерок?');
  await leave(field(questions.first(), 'Ответ'), 'Обычно две.');
  await button(article, '+ Вопрос FAQ').click();
  await quiet();
  observed.questions = [await state(), bodies.slice(-3)];
  await button(questions.first(), 'Удалить вопрос').click();
  await quiet();
  observed.questionRemoved = [await state(), bodies.at(-1)];

  // The blocks.
  for (const kind of ['+ H2', '+ Абзац', '+ Фотография', '+ H3']) {
    await button(article, kind).click();
    await quiet();
  }
  await leave(field(article, 'Подзаголовок').first(), 'Что взять с собой');
  await leave(field(article, 'Текст абзаца'), 'Туфли.');
  await leave(field(article, 'Подпись к фотографии'), 'Набор');
  await button(article, 'Переместить блок вниз').first().click();
  await quiet();
  await button(article, 'Переместить блок вверх').last().click();
  await quiet();
  observed.blocks = [await state(), bodies.slice(-2)];
  await button(article, 'Удалить блок').first().click();
  await quiet();
  observed.blockRemoved = [await state(), bodies.at(-1)];

  // The settings and the main text.
  await article
    .locator('summary')
    .filter({ hasText: 'SEO, изображения и настройки' })
    .click();
  for (const [name, value] of [
    ['Публичный URL', 'https://example.com/blog/fason'],
    ['Пропорции обложки: 16/9, 3/2, 4/3, 1/1', '1/1'],
    ['Ссылка CTA', 'https://example.com/fitting'],
    ['Ссылка автора', 'javascript:alert(1)'],
    ['ALT обложки', 'Платье'],
    ['ALT', 'Булавки'],
  ])
    await leave(field(article, name), value);
  await leave(
    article.locator('textarea[rows="6"]'),
    '## Ткань\nЛён и [шёлк](https://example.com/silk).\n\n![Плечо](https://media.example.com/a.png "Шов")\n\n### Плечо',
  );
  observed.settings = await state();
  observed.ratio = await article
    .locator('figure > div')
    .first()
    .evaluate((node) => node.style.aspectRatio);

  // The pictures.
  const files = article.locator('input[type=file]');
  await files.first().setInputFiles({
    ...PICTURE,
    buffer: Buffer.from('not an image'),
  });
  await article.locator('small[role=alert]').waitFor();
  observed.notImage = await state();
  await files.first().setInputFiles({ ...PICTURE, mimeType: 'text/plain' });
  await quiet();
  observed.notPicture = await state();
  await refuse('POST', '**/site-images?*');
  await files.first().setInputFiles(PICTURE);
  await quiet();
  observed.uploadRefused = await state();
  await files.first().setInputFiles(PICTURE);
  await quiet();
  await files.last().setInputFiles(PICTURE);
  await quiet();
  observed.uploaded = [await state(), bodies.slice(-4)];

  // The products and the calendar of the plan.
  const product = article.getByRole('checkbox').first();
  await product.click();
  await quiet();
  observed.linked = [await product.isChecked(), bodies.at(-1)];
  await refuse('PATCH', '**/implementation/blog/articles/*');
  await product.click();
  await quiet();
  observed.unlinkRefused = [await product.isChecked(), await state()];
  await product.click();
  await quiet();
  observed.unlinked = [await product.isChecked(), bodies.at(-1)];
  await button(blog, '+ Добавить статью').click();
  await quiet();
  await visit();
  observed.reloaded = await state();
  const visualization = page.locator('#g4-company-visualization');
  await visualization.locator(':scope > summary').click();
  const card = visualization
    .locator('article')
    .filter({ hasText: 'Как выбрать фасон' });
  observed.card = await card.innerText();
  await button(card, 'Открыть').click();
  await page.waitForTimeout(500);
  observed.revealed = await article.evaluate(
    (node) => node.getBoundingClientRect().top < innerHeight,
  );

  // An upload that ends after the page has gone.
  let release;
  const held = new Promise((resolve) => {
    release = resolve;
  });
  await page.route(
    '**/site-images?*',
    async (route) => {
      await held;
      await route.continue();
    },
    { times: 1 },
  );
  await files.first().setInputFiles(PICTURE);
  await page.waitForTimeout(500);
  await page
    .getByRole('link', { name: 'Паспорт проекта', exact: true })
    .click();
  await page.waitForURL(/passport/);
  count = bodies.length;
  release();
  await page.waitForTimeout(1500);
  await quiet();
  observed.leftEarly = bodies.slice(count);

  observed.bodies = bodies;
  observed.writes = writes;
  observed.errors = errors;
  await context.close();
  return plain(observed);
}

try {
  await register(browser, account);
  const [react, rust] = await Promise.all([
    journey(origins.react),
    journey(origins.rust),
  ]);
  console.log(JSON.stringify({ react, rust }, null, 2));
  // The reference itself must show the behavior these steps look for.
  assert.equal(react.untouched, 0);
  assert.equal(react.preview[1].length, 1);
  assert.equal(react.contents[1], 'yes');
  assert.equal(react.oneRow, true);
  assert.equal(react.ratio.replaceAll(' ', ''), '1/1');
  assert.deepEqual(
    react.uploaded[1].map(([method]) => method),
    ['POST', 'PATCH', 'POST', 'PATCH'],
  );
  assert.equal(react.revealed, true);
  assert.equal(react.uploaded[0].pictures.length, 3);
  assert.deepEqual(react.errors, []);
  assert.deepEqual(rust, react);
  console.log('G03Af journey: React and Rust observations are identical.');
} finally {
  await browser.close();
}
