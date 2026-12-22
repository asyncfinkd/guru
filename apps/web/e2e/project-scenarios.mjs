import assert from 'node:assert/strict';
import {
  verifyLoginSession,
  verifyRegisterSession,
  verifyGuardRedirect,
} from './auth-scenarios.mjs';
const copy = {
  title: 'Проекты',
  name: 'Название проекта',
  create: 'Создать проект',
  showArchived: 'Показать архив',
  rename: 'Переименовать',
  save: 'Сохранить',
  cancel: 'Отмена',
  archive: 'В архив',
  restore: 'Вернуть из архива',
  archived: 'В архиве',
  empty: 'Проектов пока нет. Создайте первый.',
};
const heading = (page) =>
  page.getByRole('heading', { name: copy.title, exact: true });
const button = (scope, name) =>
  scope.getByRole('button', { name, exact: true });
const row = (page, name) =>
  page
    .getByRole('listitem')
    .filter({ has: page.getByRole('link', { name, exact: true }) });
const response = (page, method, pattern) =>
  page.waitForResponse(
    (item) =>
      item.request().method() === method &&
      pattern.test(new URL(item.url()).pathname),
  );
const projectList = async (opened, fixture) => {
  await verifyLoginSession({ ...opened, fixture });
  await heading(opened.page).waitFor();
};
async function expectProjectError(page, result, status, code) {
  assert.equal(result.status(), status);
  const body = await result.json();
  assert.equal(body.error.code, code);
  await page
    .getByRole('alert')
    .getByText(body.error.message, { exact: true })
    .waitFor();
}

async function invalidCreate(opened, fixture, held) {
  const { page } = opened;
  await projectList(opened, fixture);
  await page.getByRole('textbox', { name: copy.name }).fill('я'.repeat(201));
  const submit = button(page, copy.create);
  if (!held) {
    const result = response(page, 'POST', /^\/api\/projects$/);
    await submit.click();
    await expectProjectError(page, await result, 422, 'validation_failed');
    return;
  }
  let release, fetched, failed;
  const heldResponse = new Promise((resolve) => (release = resolve));
  const actualResponse = new Promise((resolve, reject) => {
    fetched = resolve;
    failed = reject;
  });
  const pattern = '**/api/projects';
  const handler = async (route) => {
    if (route.request().method() !== 'POST') return route.continue();
    try {
      const result = await route.fetch();
      fetched(result);
      await heldResponse;
      await route.fulfill({ response: result });
    } catch (error) {
      failed(error);
      await route.abort().catch(() => {});
    }
  };
  await page.route(pattern, handler);
  const result = response(page, 'POST', /^\/api\/projects$/);
  try {
    await submit.click();
    await page.waitForFunction(
      () =>
        document.querySelector('main form button[type=submit]')?.disabled ===
        true,
    );
    assert.equal((await actualResponse).status(), 422);
    assert(await page.getByRole('textbox', { name: copy.name }).isEnabled());
    assert.equal(await page.getByRole('alert').count(), 0);
    return {
      waitForNetworkIdle: false,
      cleanup: async () => {
        release();
        try {
          await expectProjectError(
            page,
            await result,
            422,
            'validation_failed',
          );
        } finally {
          await page.unroute(pattern, handler);
        }
      },
    };
  } catch (error) {
    release();
    await page.unroute(pattern, handler);
    throw error;
  }
}

export function projectVisualScenarios(fixture, projectName, archivedName) {
  return [
    { name: 'projects-list', action: (opened) => projectList(opened, fixture) },
    {
      name: 'projects-show-archive',
      action: async (opened) => {
        await projectList(opened, fixture);
        await opened.page
          .getByRole('checkbox', { name: copy.showArchived })
          .check();
        await row(opened.page, archivedName).waitFor();
        assert.equal(
          await row(opened.page, archivedName)
            .getByText(copy.archived, { exact: true })
            .count(),
          1,
        );
      },
    },
    {
      name: 'projects-rename',
      action: async (opened) => {
        await projectList(opened, fixture);
        await button(row(opened.page, projectName), copy.rename).click();
        const draft = opened.page.getByRole('textbox', { name: copy.rename });
        assert.equal(await draft.inputValue(), projectName);
        await opened.page.waitForFunction(() => {
          const node = document.activeElement;
          return (
            node instanceof HTMLInputElement &&
            node.getAttribute('aria-label') === 'Переименовать' &&
            node.selectionStart === node.value.length &&
            node.selectionEnd === node.value.length &&
            node.scrollLeft === Math.max(0, node.scrollWidth - node.clientWidth)
          );
        });
      },
    },
    {
      name: 'projects-empty',
      action: async (opened) => {
        await projectList(opened, {
          email: fixture.emptyEmail,
          password: fixture.emptyPassword,
        });
        await opened.page.getByText(copy.empty, { exact: true }).waitFor();
      },
    },
    {
      name: 'projects-typed-name',
      action: async (opened) => {
        await projectList(opened, fixture);
        await opened.page
          .getByRole('textbox', { name: copy.name })
          .fill('Новый тестовый проект');
        assert(await button(opened.page, copy.create).isEnabled());
      },
    },
    {
      name: 'projects-create-error',
      action: (opened) => invalidCreate(opened, fixture, false),
    },
    {
      name: 'projects-create-pending',
      action: (opened) => invalidCreate(opened, fixture, true),
    },
    {
      name: 'projects-rename-error',
      action: async (opened) => {
        const { page } = opened;
        await projectList(opened, fixture);
        await button(row(page, projectName), copy.rename).click();
        await page.getByRole('textbox', { name: copy.rename }).fill('   ');
        const result = response(page, 'PATCH', /^\/api\/projects\/[^/]+$/);
        await button(page, copy.save).click();
        await expectProjectError(page, await result, 422, 'validation_failed');
      },
    },
    {
      name: 'projects-conflict',
      action: async (opened) => {
        const { page, context, origin } = opened;
        await projectList(opened, fixture);
        await button(row(page, projectName), copy.rename).click();
        await page
          .getByRole('textbox', { name: copy.rename })
          .fill('Черновик другого названия');
        const url = new URL(`/api/projects/${fixture.activeId}`, origin).href;
        const current = await context.request.get(url);
        assert.equal(current.status(), 200);
        const project = await current.json();
        // Version changes on the real server while the screen keeps its draft.
        const changed = await context.request.patch(url, {
          headers: { 'If-Match': String(project.version) },
          data: { name: projectName },
        });
        assert.equal(changed.status(), 200);
        const result = response(page, 'PATCH', /^\/api\/projects\/[^/]+$/);
        await button(page, copy.save).click();
        await expectProjectError(page, await result, 409, 'version_conflict');
        assert.equal(
          await page.getByRole('textbox', { name: copy.rename }).inputValue(),
          'Черновик другого названия',
        );
      },
    },
  ];
}

async function verifyLogout({
  page,
  context,
  origin,
  fixture,
  protectedTarget = '/',
}) {
  const result = response(page, 'POST', /^\/api\/auth\/logout$/);
  await page.getByRole('button', { name: 'Выйти', exact: true }).click();
  assert.equal((await result).status(), 204);
  await page.waitForURL(
    (url) => url.pathname === '/login' && url.search === '' && url.hash === '',
  );
  assert.equal(
    (
      await context.request.get(
        new URL('/api/auth/me', fixture.apiOrigin ?? origin).href,
      )
    ).status(),
    401,
  );
  assert.equal(
    (await context.cookies()).some((cookie) => cookie.name === 'guru_session'),
    false,
  );
  await verifyGuardRedirect({ page, origin, target: protectedTarget });
}

export async function verifyProjectMutations(opened, fixture) {
  const { page, context, origin } = opened;
  const values = {
    email: `f05-project-${Date.now()}@example.test`,
    name: 'Тестовый пользователь',
    password: 'fixture-password-2026',
  };
  await verifyRegisterSession({ ...opened, fixture, values });
  await heading(page).waitFor();
  await page.getByText(copy.empty, { exact: true }).waitFor();
  const foreign = await context.request.get(
    new URL(`/api/projects/${fixture.projectId}`, origin).href,
  );
  assert.equal(foreign.status(), 404);
  const foreignUpdate = await context.request.patch(
    new URL(`/api/projects/${fixture.projectId}`, origin).href,
    { headers: { 'If-Match': '1' }, data: { name: 'Forbidden project name' } },
  );
  assert.equal(foreignUpdate.status(), 404);
  const input = page.getByRole('textbox', { name: copy.name });
  assert(await button(page, copy.create).isDisabled());
  await input.fill('   ');
  assert(await button(page, copy.create).isDisabled());
  let pending = response(page, 'POST', /^\/api\/projects$/);
  await input.fill('Тестовый проект');
  await button(page, copy.create).click();
  const created = await pending;
  assert.equal(created.status(), 201);
  const project = await created.json();
  await row(page, project.name).waitFor();
  assert.equal(await input.inputValue(), '');
  await button(row(page, project.name), copy.rename).click();
  let draft = page.getByRole('textbox', { name: copy.rename });
  await draft.fill('Отменённое имя');
  await button(page, copy.cancel).click();
  await row(page, project.name).waitFor();
  await button(row(page, project.name), copy.rename).click();
  draft = page.getByRole('textbox', { name: copy.rename });
  await draft.fill('Переименованный проект');
  pending = response(page, 'PATCH', /^\/api\/projects\/[^/]+$/);
  await button(page, copy.save).click();
  let updated = await pending;
  assert.equal(updated.status(), 200);
  assert.equal(
    updated.request().headers()['if-match'],
    String(project.version),
  );
  let current = await updated.json();
  await row(page, current.name).waitFor();
  assert.equal(current.name, 'Переименованный проект');
  await button(row(page, current.name), copy.rename).click();
  draft = page.getByRole('textbox', { name: copy.rename });
  await draft.fill('Старая версия');
  const external = await context.request.patch(
    new URL(`/api/projects/${project.id}`, origin).href,
    {
      headers: { 'If-Match': String(current.version) },
      data: { name: 'Обновление в другой вкладке' },
    },
  );
  assert.equal(external.status(), 200);
  const externalProject = await external.json();
  pending = response(page, 'PATCH', /^\/api\/projects\/[^/]+$/);
  await button(page, copy.save).click();
  const conflict = await pending;
  assert.equal(conflict.status(), 409);
  const err = await conflict.json();
  await page
    .getByRole('alert')
    .getByText(err.error.message, { exact: true })
    .waitFor();
  assert.equal(await draft.inputValue(), 'Старая версия');
  await button(page, copy.cancel).click();
  await row(page, externalProject.name).waitFor();
  pending = response(page, 'PATCH', /^\/api\/projects\/[^/]+$/);
  await button(row(page, externalProject.name), copy.archive).click();
  updated = await pending;
  assert.equal(updated.status(), 200);
  assert.equal(
    updated.request().headers()['if-match'],
    String(externalProject.version),
  );
  current = await updated.json();
  assert.equal(current.lifecycle_status, 'archived');
  await page.getByText(copy.empty, { exact: true }).waitFor();
  await page.getByRole('checkbox', { name: copy.showArchived }).check();
  await row(page, current.name).waitFor();
  await row(page, current.name)
    .getByText(copy.archived, { exact: true })
    .waitFor();
  pending = response(page, 'PATCH', /^\/api\/projects\/[^/]+$/);
  await button(row(page, current.name), copy.restore).click();
  updated = await pending;
  assert.equal(updated.status(), 200);
  current = await updated.json();
  assert.equal(current.lifecycle_status, 'active');
  await row(page, current.name)
    .getByText(copy.archived, { exact: true })
    .waitFor({ state: 'detached' });
  await page.getByRole('button', { name: 'Тёмная', exact: true }).click();
  assert.equal(await page.locator('html').getAttribute('data-theme'), 'dark');
  assert.equal(
    await page
      .getByRole('button', { name: 'Тёмная', exact: true })
      .getAttribute('aria-pressed'),
    'true',
  );
  assert.equal(
    await page.evaluate(() => localStorage.getItem('guru:theme')),
    'dark',
  );
  await page
    .getByRole('button', { name: 'Как в системе', exact: true })
    .click();
  assert.equal(await page.locator('html').getAttribute('data-theme'), null);
  assert.equal(
    await page.evaluate(() => localStorage.getItem('guru:theme')),
    null,
  );
  await verifyLogout({ ...opened, fixture });
}

// The caller supplies a disposable administrator and a project belonging to a
// different organization. The ordinary-user denial is checked in the main
// mutation journey using another disposable registration.
export async function verifyAdminProjectAccess(opened, fixture) {
  const { page, context, origin } = opened;
  const user = await verifyLoginSession({ ...opened, fixture });
  assert.equal(user.role, 'admin');
  await heading(page).waitFor();
  const link = page.locator(`a[href="/projects/${fixture.activeId}"]`);
  await link.waitFor();
  assert.equal(await link.innerText(), fixture.activeName);
  const item = page.getByRole('listitem').filter({ has: link });
  const url = new URL(`/api/projects/${fixture.activeId}`, origin).href;
  const current = await context.request.get(url);
  assert.equal(current.status(), 200);
  const project = await current.json();
  await button(item, copy.rename).click();
  await page
    .getByRole('textbox', { name: copy.rename, exact: true })
    .fill(fixture.activeName);
  const pending = page.waitForResponse(
    (item) =>
      item.request().method() === 'PATCH' &&
      new URL(item.url()).pathname === `/api/projects/${fixture.activeId}`,
  );
  await button(page, copy.save).click();
  const saved = await pending;
  assert.equal(saved.status(), 200);
  assert.equal(saved.request().headers()['if-match'], String(project.version));
  assert.equal((await saved.json()).name, fixture.activeName);
  await link.waitFor();
}
