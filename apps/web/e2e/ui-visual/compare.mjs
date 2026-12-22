import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';

// Both fixture servers use the original React token stylesheet. No style patch,
// screenshot masks or pixel tolerance is applied.
const react = new URL(
  process.env.GURU_UI_REACT_ORIGIN ?? 'http://127.0.0.1:5189/e2e/ui-visual/',
);
const rust = new URL(
  process.env.GURU_UI_RUST_ORIGIN ?? 'http://127.0.0.1:5190/',
);
for (const url of [react, rust])
  assert(['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname));
assert(
  process.env.GURU_UI_VISUAL_OUTPUT,
  'Set GURU_UI_VISUAL_OUTPUT to an evidence directory',
);
const output = process.env.GURU_UI_VISUAL_OUTPUT;
await mkdir(output, { recursive: true });
const browser = await chromium.launch();
const results = [];
const fixedTime = '2026-12-22T12:00:00.000Z';
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

async function open(url, theme, viewport) {
  const context = await browser.newContext({
    viewport,
    colorScheme: theme,
    locale: 'ru-RU',
    timezoneId: 'Europe/Moscow',
    deviceScaleFactor: 1,
    reducedMotion: 'reduce',
  });
  await context.addInitScript(
    (theme) => localStorage.setItem('guru:theme', theme),
    theme,
  );
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.clock.setFixedTime(new Date(fixedTime));
  await page.goto(url.href);
  await page
    .locator('#ui-fixture')
    .waitFor({ state: 'visible', timeout: 60000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForLoadState('networkidle');
  assert.equal(await page.locator('html').getAttribute('data-theme'), theme);
  return { page, context, errors };
}

async function screenshot(page, fullPage = true) {
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(100);
  return page.screenshot({
    fullPage,
    animations: 'disabled',
    caret: 'hide',
    scale: 'css',
  });
}

async function compare(page, a, b) {
  return page.evaluate(
    async ({ a, b }) => {
      async function read(data) {
        const image = new Image();
        image.src = `data:image/png;base64,${data}`;
        await image.decode();
        const canvas = document.createElement('canvas');
        canvas.width = image.width;
        canvas.height = image.height;
        const context = canvas.getContext('2d');
        context.drawImage(image, 0, 0);
        return {
          width: canvas.width,
          height: canvas.height,
          rgba: context.getImageData(0, 0, canvas.width, canvas.height).data,
        };
      }
      const left = await read(a);
      const right = await read(b);
      const width = Math.max(left.width, right.width);
      const height = Math.max(left.height, right.height);
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      const context = canvas.getContext('2d');
      const diff = context.createImageData(width, height);
      let differing = 0;
      for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
          const offset = (y * width + x) * 4;
          let same =
            x < left.width &&
            x < right.width &&
            y < left.height &&
            y < right.height;
          if (same)
            for (let channel = 0; channel < 4; channel++)
              if (
                left.rgba[(y * left.width + x) * 4 + channel] !==
                right.rgba[(y * right.width + x) * 4 + channel]
              )
                same = false;
          if (!same) differing++;
          diff.data.set(same ? [255, 255, 255, 255] : [255, 0, 0, 255], offset);
        }
      }
      context.putImageData(diff, 0, 0);
      return {
        differing,
        pixels: width * height,
        react: { width: left.width, height: left.height },
        rust: { width: right.width, height: right.height },
        diff: canvas.toDataURL('image/png').split(',')[1],
      };
    },
    { a: a.toString('base64'), b: b.toString('base64') },
  );
}

async function verifySemantics(page) {
  const email = page.getByLabel('Email', { exact: true });
  const name = page.getByLabel('Название', { exact: true });
  const password = page.getByLabel('Пароль', { exact: true });
  const price = page.getByLabel('Цена, ₽', { exact: true });
  const area = page.getByLabel('Описание', { exact: true });
  const select = page.getByLabel('Тип продукта', { exact: true });
  const toggle = page.getByLabel('Показать архивные', { exact: true });
  assert.equal(await email.getAttribute('type'), 'email');
  assert.equal(await email.getAttribute('autocomplete'), 'email');
  assert(await email.evaluate((el) => el.required));
  assert.equal(await name.evaluate((el) => el.tagName), 'TEXTAREA');
  assert.equal(await password.getAttribute('aria-invalid'), 'true');
  assert.equal(
    await password.evaluate(
      (el) =>
        document.getElementById(el.getAttribute('aria-describedby'))
          .textContent,
    ),
    'Не короче 10 символов',
  );
  assert.equal(await price.evaluate((el) => el.tagName), 'INPUT');
  assert.equal(await area.evaluate((el) => el.rows), 1);
  assert.equal(
    await name.evaluate((el) => el.scrollHeight <= el.clientHeight + 1),
    true,
  );
  await name.fill('Первая строка\nВторая строка');
  assert.equal(await name.inputValue(), 'Первая строка Вторая строка');
  await name.press('Enter');
  assert.equal(await page.locator('[data-submissions]').textContent(), '1');
  await area.fill('Первая строка\nВторая строка\nТретья строка');
  assert.equal(
    await area.inputValue(),
    'Первая строка\nВторая строка\nТретья строка',
  );
  await select.selectOption('service');
  assert.equal(await select.inputValue(), 'service');
  await toggle.check();
  assert(await toggle.isChecked());
  assert.equal(
    await page
      .getByRole('button', { name: 'Сохранить', exact: true })
      .nth(1)
      .isDisabled(),
    true,
  );
  await password.focus();
}

async function openPopover(page) {
  const detail = page.locator('#fixture-detail');
  const key =
    'guru:disclosure:["fixture-user","fixture-project"]/fixture-detail';
  await detail.evaluate((el) => {
    el.open = true;
  });
  await page.waitForTimeout(100);
  assert.equal(
    await page.evaluate((key) => localStorage.getItem(key), key),
    null,
  );
  await detail.locator('summary').click();
  await page.waitForFunction(
    (key) => localStorage.getItem(key) === 'false',
    key,
  );
  await detail.locator('summary').click();
  await page.waitForFunction(
    (key) => localStorage.getItem(key) === 'true',
    key,
  );
  await page.getByRole('button', { name: 'Заполнены', exact: true }).click();
  assert.equal(
    await page
      .getByRole('button', { name: 'Заполнены', exact: true })
      .getAttribute('aria-pressed'),
    'true',
  );
  const anchor = page.getByRole('button', {
    name: 'Открыть меню',
    exact: true,
  });
  await anchor.evaluate((el) => el.scrollIntoView({ block: 'center' }));
  await anchor.click();
  const menu = page.getByRole('dialog', { name: 'Меню', exact: true });
  await menu.waitFor();
  assert(
    await menu.evaluate((el) => {
      const rect = el.getBoundingClientRect();
      return (
        rect.left >= 0 && rect.right <= document.documentElement.clientWidth + 1
      );
    }),
  );
  await page.keyboard.press('Escape');
  await menu.waitFor({ state: 'hidden' });
  await anchor.click();
  await menu.waitFor();
  await page.locator('#fixture-detail summary').click();
  await menu.waitFor({ state: 'hidden' });
  await detail.locator('summary').click();
  await anchor.evaluate((el) => el.scrollIntoView({ block: 'center' }));
  await anchor.click();
  await menu.waitFor();
}

async function openDialog(page) {
  await page.keyboard.press('Escape');
  await page
    .getByRole('dialog', { name: 'Меню', exact: true })
    .waitFor({ state: 'hidden' });
  const trigger = page.getByRole('button', {
    name: 'Открыть диалог',
    exact: true,
  });
  await trigger.evaluate((el) => el.scrollIntoView({ block: 'center' }));
  await trigger.click();
  const dialog = page.getByRole('dialog', {
    name: 'Подтвердить действие',
    exact: true,
  });
  await dialog.waitFor();
  assert(
    await dialog.evaluate(
      (el) => el.matches(':modal') && el.contains(document.activeElement),
    ),
  );
  await page.keyboard.press('Escape');
  await dialog.waitFor({ state: 'hidden' });
  assert(await trigger.evaluate((el) => el === document.activeElement));
  await trigger.click();
  await dialog.waitFor();
}

try {
  for (const theme of ['light', 'dark']) {
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ]) {
      const reference = await open(react, theme, viewport);
      const migrated = await open(rust, theme, viewport);
      try {
        for (const state of [
          'initial',
          'edited-focus',
          'popover-open',
          'dialog-open',
        ]) {
          if (state === 'edited-focus') {
            await verifySemantics(reference.page);
            await verifySemantics(migrated.page);
          }
          if (state === 'popover-open') {
            await openPopover(reference.page);
            await openPopover(migrated.page);
          }
          if (state === 'dialog-open') {
            await openDialog(reference.page);
            await openDialog(migrated.page);
          }
          const fullPage = state === 'initial' || state === 'edited-focus';
          const a = await screenshot(reference.page, fullPage);
          const b = await screenshot(migrated.page, fullPage);
          const { diff, ...comparison } = await compare(reference.page, a, b);
          const prefix = `${theme}-${viewport.width}-${state}`;
          await Promise.all([
            writeFile(join(output, `${prefix}-react.png`), a),
            writeFile(join(output, `${prefix}-rust.png`), b),
            writeFile(
              join(output, `${prefix}-diff.png`),
              Buffer.from(diff, 'base64'),
            ),
          ]);
          results.push({
            theme,
            viewport,
            state,
            ...comparison,
            sha256: { react: sha256(a), rust: sha256(b) },
          });
          console.log(prefix, comparison.differing, 'differing pixels');
        }
        assert.deepEqual(reference.errors, []);
        assert.deepEqual(migrated.errors, []);
      } finally {
        await reference.context.close();
        await migrated.context.close();
      }
    }
  }
  assert(
    results.every((result) => result.differing === 0),
    'Unexplained pixel differences',
  );
} finally {
  await writeFile(
    join(output, 'manifest.json'),
    JSON.stringify(
      { browser: browser.version(), fixedTime, results },
      null,
      2,
    ) + '\n',
  );
  await browser.close();
}
