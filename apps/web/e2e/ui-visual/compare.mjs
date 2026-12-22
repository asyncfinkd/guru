import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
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

async function open(url, theme, viewport, instance = browser) {
  const context = await instance.newContext({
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
  await page.evaluate(
    () =>
      new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(resolve)),
      ),
  );
  await page.waitForTimeout(200);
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
      let maxDelta = 0;
      let bounds = null;
      const points = [];
      for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
          const offset = (y * width + x) * 4;
          let same =
            x < left.width &&
            x < right.width &&
            y < left.height &&
            y < right.height;
          let delta = 255;
          let colors;
          if (same) {
            const l = (y * left.width + x) * 4;
            const r = (y * right.width + x) * 4;
            delta = Math.max(
              ...[0, 1, 2, 3].map((channel) =>
                Math.abs(left.rgba[l + channel] - right.rgba[r + channel]),
              ),
            );
            same = delta === 0;
            if (!same)
              colors = {
                left: [...left.rgba.subarray(l, l + 4)],
                right: [...right.rgba.subarray(r, r + 4)],
              };
          }
          if (!same) {
            differing++;
            maxDelta = Math.max(maxDelta, delta);
            bounds = bounds
              ? [
                  Math.min(bounds[0], x),
                  Math.min(bounds[1], y),
                  Math.max(bounds[2], x),
                  Math.max(bounds[3], y),
                ]
              : [x, y, x, y];
            if (points.length < 128) points.push({ x, y, delta, ...colors });
          }
          diff.data.set(same ? [255, 255, 255, 255] : [255, 0, 0, 255], offset);
        }
      }
      context.putImageData(diff, 0, 0);
      return {
        differing,
        maxDelta,
        bounds,
        points,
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
}

async function closeDialog(page) {
  const dialog = page.getByRole('dialog', {
    name: 'Подтвердить действие',
    exact: true,
  });
  await page.keyboard.press('Escape');
  await dialog.waitFor({ state: 'hidden' });
  return page
    .getByRole('button', { name: 'Открыть диалог', exact: true })
    .evaluate((el) => el === document.activeElement);
}

async function openKeyboardDialog(page) {
  const trigger = page.getByRole('button', {
    name: 'Открыть диалог',
    exact: true,
  });
  await trigger.focus();
  await trigger.press('Enter');
  const dialog = page.getByRole('dialog', {
    name: 'Подтвердить действие',
    exact: true,
  });
  await dialog.waitFor();
  assert(
    await dialog.evaluate(
      (el) =>
        el.matches(':modal') &&
        el.contains(document.activeElement) &&
        document.activeElement.matches(':focus-visible'),
    ),
  );
}

// Chromium may composite a few underlying rounded-edge backdrop pixels one
// channel value apart even between identical React dialogs. Only classify a
// pixel if an independently repeated React dialog produces the exact alternate
// color at that same coordinate, outside the modal itself. Keep every raw diff.
async function verifyBackdropNoise(
  reference,
  comparison,
  theme,
  viewport,
  prefix,
  original,
  state,
  previous = null,
) {
  if (
    !comparison.differing ||
    comparison.differing !== comparison.points.length ||
    comparison.maxDelta > 1 ||
    comparison.react.width !== comparison.rust.width ||
    comparison.react.height !== comparison.rust.height
  )
    return null;
  const rect =
    previous?.rect ??
    (await reference.page
      .getByRole('dialog', { name: 'Подтвердить действие', exact: true })
      .evaluate((el) => {
        const r = el.getBoundingClientRect();
        return { left: r.left, right: r.right, top: r.top, bottom: r.bottom };
      }));
  const unresolved = new Map(
    (previous?.unresolved ?? comparison.points).map((point) => [
      `${point.x},${point.y}`,
      point,
    ]),
  );
  if (
    [...unresolved.values()].some(
      (point) =>
        (point.x >= rect.left &&
          point.x < rect.right &&
          point.y >= rect.top &&
          point.y < rect.bottom) ||
        !point.left ||
        point.left[3] !== point.right?.[3],
    )
  )
    return null;
  const repeats = [...(previous?.repeats ?? [])];
  const confirmed = [...(previous?.confirmed ?? [])];
  const limit = repeats.length + (previous ? 6 : 3);
  for (
    let attempt = repeats.length + 1;
    attempt <= limit && unresolved.size;
    attempt++
  ) {
    const instance = previous ? await chromium.launch() : browser;
    const repeat = await open(react, theme, viewport, instance);
    try {
      await verifySemantics(repeat.page);
      await openPopover(repeat.page);
      await openDialog(repeat.page);
      if (state === 'dialog-keyboard') {
        await closeDialog(repeat.page);
        await openKeyboardDialog(repeat.page);
      }
      const bytes = await screenshot(repeat.page, false);
      const { diff, ...self } = await compare(repeat.page, original, bytes);
      const file = `${prefix}-react-repeat-${attempt}`;
      await writeFile(join(output, `${file}.png`), bytes);
      await writeFile(
        join(output, `${file}-diff.png`),
        Buffer.from(diff, 'base64'),
      );
      repeats.push({ file: `${file}.png`, sha256: sha256(bytes), ...self });
      for (const point of self.points) {
        const key = `${point.x},${point.y}`;
        const cross = unresolved.get(key);
        if (
          cross &&
          point.delta <= 1 &&
          JSON.stringify(cross.right) === JSON.stringify(point.right) &&
          JSON.stringify(cross.left) === JSON.stringify(point.left)
        ) {
          confirmed.push(cross);
          unresolved.delete(key);
        }
      }
      assert.deepEqual(repeat.errors, []);
    } finally {
      await repeat.context.close();
      if (previous) await instance.close();
    }
  }
  return {
    reason:
      'Independently repeated React native modal backdrop compositing at identical outside-modal pixels',
    rect,
    repeats,
    confirmed,
    unresolved: [...unresolved.values()],
  };
}

async function verifyExtras(page) {
  const tooltip = page.getByRole('button', {
    name: 'Редактировать',
    exact: true,
  });
  const remove = page.getByRole('button', { name: 'Удалить', exact: true });
  assert.equal(await tooltip.getAttribute('title'), 'Редактировать запись');
  const cell = page.getByRole('cell', { name: 'Нет данных', exact: true });
  assert.equal(await cell.getAttribute('colspan'), '2');
  assert.equal(await page.getByRole('columnheader').count(), 2);
  for (const accept of [false, true]) {
    let observed;
    page.once('dialog', async (dialog) => {
      observed = { type: dialog.type(), message: dialog.message() };
      if (accept) await dialog.accept();
      else await dialog.dismiss();
    });
    await remove.click();
    assert.deepEqual(observed, { type: 'confirm', message: 'Удалить запись?' });
    await page.waitForFunction(
      (count) =>
        document.querySelector('[data-confirmed]').textContent === count,
      String(Number(accept)),
    );
  }
  await page.mouse.move(0, 0);
  await page.keyboard.press('Shift+Tab');
  assert(
    await tooltip.evaluate(
      (el) => el === document.activeElement && el.matches(':focus-visible'),
    ),
  );
}

const reactivePreference =
  'guru:disclosure:["fixture-user","fixture-project"]/reactive-detail';
async function verifyReactive(page) {
  const button = page.getByRole('button', { name: 'Переключить', exact: true });
  const detail = page.locator('#reactive-detail');
  assert((await button.getAttribute('class')).includes('bg-surface'));
  assert.equal(await detail.evaluate((el) => el.open), false);
  await button.click();
  await page.waitForFunction(
    () => document.querySelector('#reactive-detail').open,
  );
  await page.waitForTimeout(100);
  assert((await button.getAttribute('class')).includes('bg-brand'));
  assert.equal(
    await page.evaluate((key) => localStorage.getItem(key), reactivePreference),
    null,
  );
  await page.mouse.move(0, 0);
}
async function verifyReactivePersistence(page) {
  await page.locator('#reactive-detail summary').click();
  await page.waitForFunction(
    (key) => localStorage.getItem(key) === 'false',
    reactivePreference,
  );
  const button = page.getByRole('button', { name: 'Переключить', exact: true });
  await button.click();
  await button.click();
  await page.waitForTimeout(100);
  assert((await button.getAttribute('class')).includes('bg-brand'));
  assert.equal(
    await page.locator('#reactive-detail').evaluate((el) => el.open),
    false,
  );
  assert.equal(
    await page.evaluate((key) => localStorage.getItem(key), reactivePreference),
    'false',
  );
}

async function runSimpleFixture(query, states, interact, finalize) {
  const reactUrl = new URL(react);
  reactUrl.searchParams.set(query, '1');
  const rustUrl = new URL(rust);
  rustUrl.searchParams.set(query, '1');
  for (const theme of ['light', 'dark']) {
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ]) {
      const reference = await open(reactUrl, theme, viewport);
      const migrated = await open(rustUrl, theme, viewport);
      try {
        for (const state of states) {
          if (state === states[1]) {
            await interact(reference.page);
            await interact(migrated.page);
          }
          const a = await screenshot(reference.page);
          const b = await screenshot(migrated.page);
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
        if (finalize) {
          await finalize(reference.page);
          await finalize(migrated.page);
        }
        assert.deepEqual(reference.errors, []);
        assert.deepEqual(migrated.errors, []);
      } finally {
        await reference.context.close();
        await migrated.context.close();
      }
    }
  }
}

// Auxiliary native-confirm raster evidence is kept separate from modal backdrop
// evidence. Reproduction must be at the exact same reference pixel and color.
async function repeatAuxiliaryReference(item, original, prefix) {
  if (
    item.state !== 'extras-confirmed' ||
    item.differing !== item.points.length ||
    item.maxDelta > 1
  )
    return null;
  const unresolved = new Map(
    item.points.map((point) => [`${point.x},${point.y}`, point]),
  );
  const confirmed = [],
    repeats = [];
  const url = new URL(react);
  url.searchParams.set('extras', '1');
  let buttonRect;
  for (let attempt = 1; attempt <= 6 && unresolved.size; attempt++) {
    const instance = await chromium.launch();
    const repeat = await open(url, item.theme, item.viewport, instance);
    try {
      await verifyExtras(repeat.page);
      buttonRect = await repeat.page
        .getByRole('button', { name: 'Удалить', exact: true })
        .evaluate((el) => {
          const r = el.getBoundingClientRect();
          return { left: r.left, right: r.right, top: r.top, bottom: r.bottom };
        });
      const atRoundedRightEdge = (point) =>
        point.x >= buttonRect.right - 3 &&
        point.x < buttonRect.right &&
        (point.y <= buttonRect.top + 8 || point.y >= buttonRect.bottom - 8);
      if (
        item.points.some(
          (point) =>
            !atRoundedRightEdge(point) || point.left?.[3] !== point.right?.[3],
        )
      )
        return null;
      const bytes = await screenshot(repeat.page);
      const { diff, ...self } = await compare(repeat.page, original, bytes);
      const file = `${prefix}-react-confirm-repeat-${attempt}`;
      await writeFile(join(output, `${file}.png`), bytes);
      await writeFile(
        join(output, `${file}-diff.png`),
        Buffer.from(diff, 'base64'),
      );
      repeats.push({ file: `${file}.png`, sha256: sha256(bytes), ...self });
      for (const point of self.points) {
        const key = `${point.x},${point.y}`;
        const cross = unresolved.get(key);
        if (
          cross &&
          point.delta <= 1 &&
          JSON.stringify(cross.right) === JSON.stringify(point.right) &&
          JSON.stringify(cross.left) === JSON.stringify(point.left)
        ) {
          confirmed.push(cross);
          unresolved.delete(key);
        }
      }
      assert.deepEqual(repeat.errors, []);
    } finally {
      await repeat.context.close();
      await instance.close();
    }
  }
  return {
    reason:
      'Independent React native-confirm state rounded secondary button edge raster evidence',
    buttonRect,
    repeats,
    confirmed,
    unresolved: [...unresolved.values()],
  };
}

async function verifyAuxiliaryGeometry(item) {
  const reactUrl = new URL(react);
  reactUrl.searchParams.set('extras', '1');
  const rustUrl = new URL(rust);
  rustUrl.searchParams.set('extras', '1');
  const reference = await open(reactUrl, item.theme, item.viewport);
  const migrated = await open(rustUrl, item.theme, item.viewport);
  const geometry = async (page) => {
    await verifyExtras(page);
    await page.waitForTimeout(250);
    return page.evaluate(() => ({
      text: document.querySelector('#ui-fixture').innerText,
      focus: {
        text: document.activeElement.textContent,
        visible: document.activeElement.matches(':focus-visible'),
      },
      elements: [
        ...document.querySelectorAll(
          '#ui-fixture, #ui-fixture button, #ui-fixture [data-confirmed], #ui-fixture table, #ui-fixture th, #ui-fixture td',
        ),
      ].map((el) => {
        const r = el.getBoundingClientRect();
        const style = getComputedStyle(el);
        return {
          tag: el.tagName,
          text: el.innerText,
          rect: { x: r.x, y: r.y, width: r.width, height: r.height },
          font: style.font,
          color: style.color,
          background: style.backgroundColor,
          border: style.border,
          borderRadius: style.borderRadius,
          outline: style.outline,
        };
      }),
    }));
  };
  try {
    const actualReact = await geometry(reference.page);
    const actualRust = await geometry(migrated.page);
    assert.deepEqual(actualReact, actualRust);
    assert.deepEqual(reference.errors, []);
    assert.deepEqual(migrated.errors, []);
    return { equal: true, react: actualReact, rust: actualRust };
  } finally {
    await reference.context.close();
    await migrated.context.close();
  }
}

try {
  if (process.env.GURU_UI_VISUAL_REPEAT_EXTRAS === '1') {
    const previous = JSON.parse(
      await readFile(join(output, 'manifest.json'), 'utf8'),
    );
    assert.equal(previous.browser, browser.version());
    assert.equal(previous.fixedTime, fixedTime);
    assert.equal(previous.results.length, 8);
    for (const item of previous.results) {
      const prefix = `${item.theme}-${item.viewport.width}-${item.state}`;
      const original = await readFile(join(output, `${prefix}-react.png`));
      assert.equal(sha256(original), item.sha256.react);
      assert.equal(
        sha256(await readFile(join(output, `${prefix}-rust.png`))),
        item.sha256.rust,
      );
      for (const repeat of item.auxiliaryNoise?.repeats ?? [])
        assert.equal(
          sha256(await readFile(join(output, repeat.file))),
          repeat.sha256,
        );
      if (item.differing) {
        if (item.auxiliaryNoise?.confirmed.length !== item.differing)
          item.auxiliaryNoise = await repeatAuxiliaryReference(
            item,
            original,
            prefix,
          );
        if (item.auxiliaryNoise?.confirmed.length === item.differing)
          item.geometryVerification = await verifyAuxiliaryGeometry(item);
        console.log(
          prefix,
          item.auxiliaryNoise?.confirmed.length ?? 0,
          'confirmed repeated reference pixels of',
          item.differing,
        );
      }
      results.push(item);
    }
  } else if (process.env.GURU_UI_VISUAL_REACTIVE === '1') {
    await runSimpleFixture(
      'reactive',
      ['reactive-initial', 'reactive-active'],
      verifyReactive,
      verifyReactivePersistence,
    );
  } else if (process.env.GURU_UI_VISUAL_EXTRAS === '1') {
    await runSimpleFixture(
      'extras',
      ['extras-initial', 'extras-confirmed'],
      verifyExtras,
    );
  } else if (process.env.GURU_UI_VISUAL_RESUME_NOISE === '1') {
    const previous = JSON.parse(
      await readFile(join(output, 'manifest.json'), 'utf8'),
    );
    assert.equal(previous.browser, browser.version());
    assert.equal(previous.fixedTime, fixedTime);
    assert.equal(
      previous.results.length,
      20,
      'Only resume a completed paired capture',
    );
    for (const item of previous.results) {
      const prefix = `${item.theme}-${item.viewport.width}-${item.state}`;
      const original = await readFile(join(output, `${prefix}-react.png`));
      assert.equal(sha256(original), item.sha256.react);
      assert.equal(
        sha256(await readFile(join(output, `${prefix}-rust.png`))),
        item.sha256.rust,
      );
      for (const repeat of item.backdropNoise?.repeats ?? [])
        assert.equal(
          sha256(await readFile(join(output, repeat.file))),
          repeat.sha256,
        );
      if (item.backdropNoise?.unresolved.length) {
        item.backdropNoise = await verifyBackdropNoise(
          null,
          item,
          item.theme,
          item.viewport,
          prefix,
          original,
          item.state,
          item.backdropNoise,
        );
        console.log(
          prefix,
          item.backdropNoise.confirmed.length,
          'confirmed repeated reference pixels of',
          item.differing,
        );
      }
      results.push(item);
    }
  } else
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
            'dialog-keyboard',
          ]) {
            if (state === 'edited-focus') {
              await verifySemantics(reference.page);
              await verifySemantics(migrated.page);
            }
            if (state === 'popover-open') {
              await openPopover(reference.page);
              await openPopover(migrated.page);
            }
            let focusReturn;
            if (state === 'dialog-open') {
              await openDialog(reference.page);
              await openDialog(migrated.page);
            } else if (state === 'dialog-keyboard') {
              await openKeyboardDialog(reference.page);
              await openKeyboardDialog(migrated.page);
            }
            const fullPage = state === 'initial' || state === 'edited-focus';
            const a = await screenshot(reference.page, fullPage);
            const b = await screenshot(migrated.page, fullPage);
            const { diff, ...comparison } = await compare(reference.page, a, b);
            const prefix = `${theme}-${viewport.width}-${state}`;
            const backdropNoise = state.startsWith('dialog-')
              ? await verifyBackdropNoise(
                  reference,
                  comparison,
                  theme,
                  viewport,
                  prefix,
                  a,
                  state,
                )
              : null;
            await Promise.all([
              writeFile(join(output, `${prefix}-react.png`), a),
              writeFile(join(output, `${prefix}-rust.png`), b),
              writeFile(
                join(output, `${prefix}-diff.png`),
                Buffer.from(diff, 'base64'),
              ),
            ]);
            if (state.startsWith('dialog-')) {
              focusReturn = {
                react: await closeDialog(reference.page),
                rust: await closeDialog(migrated.page),
              };
              if (react.href !== rust.href)
                assert(
                  focusReturn.rust,
                  'Leptos dialog did not restore trigger focus',
                );
            }
            results.push({
              theme,
              viewport,
              state,
              ...(focusReturn ? { focusReturn } : {}),
              ...(backdropNoise ? { backdropNoise } : {}),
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
    results.every(
      (result) =>
        result.differing === 0 ||
        result.backdropNoise?.confirmed.length === result.differing ||
        (result.auxiliaryNoise?.confirmed.length === result.differing &&
          result.geometryVerification?.equal),
    ),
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
