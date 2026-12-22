import assert from 'node:assert/strict';

// Prepared route-specific actions for X02's paired browser harness. Each action
// runs in a fresh browser context against an isolated real Axum fixture.
const copy = {
  login: 'Вход',
  register: 'Регистрация',
  email: 'Email',
  name: 'Имя',
  password: 'Пароль',
  loginButton: 'Войти',
  registerButton: 'Создать аккаунт',
  invalidCredentials: 'Неверный email или пароль.',
  invalidEmail: 'Некорректный email.',
  emptyName: 'Укажите имя.',
  shortPassword: 'Пароль должен быть не короче 10 символов.',
  longPassword: 'Пароль слишком длинный.',
  passwordHint: 'Не короче 10 символов',
  emailTaken: 'Пользователь с таким email уже существует.',
  signupDisabled: 'Регистрация отключена. Обратитесь к администратору.',
  generic: 'Что-то пошло не так. Попробуйте ещё раз.',
};
const endpoint = (kind) => `/api/auth/${kind}`;
const postResponse = (page, kind) =>
  page.waitForResponse(
    (response) =>
      new URL(response.url()).pathname === endpoint(kind) &&
      response.request().method() === 'POST',
  );
const control = (page, label) => page.getByLabel(label, { exact: true });
const submit = (page, kind) =>
  page.getByRole('button', {
    name: kind === 'login' ? copy.loginButton : copy.registerButton,
    exact: true,
  });
const alert = (page) => page.getByRole('alert');

async function openForm(page, origin, kind) {
  await page.goto(new URL('/' + kind, origin).href);
  await page.getByRole('heading', { name: copy[kind], exact: true }).waitFor();
  const form = page.locator('main form');
  assert(await form.evaluate((element) => element.noValidate));
  const email = control(page, copy.email);
  const password = control(page, copy.password);
  assert.equal(await email.getAttribute('type'), 'email');
  assert.equal(await email.getAttribute('autocomplete'), 'email');
  assert.equal(await password.getAttribute('type'), 'password');
  assert.equal(
    await password.getAttribute('autocomplete'),
    kind === 'login' ? 'current-password' : 'new-password',
  );
  assert(await email.evaluate((element) => element.required));
  assert(await password.evaluate((element) => element.required));
  if (kind === 'register') {
    const name = control(page, copy.name);
    assert.equal(await name.evaluate((element) => element.tagName), 'TEXTAREA');
    assert.equal(await name.getAttribute('autocomplete'), 'name');
    assert(
      await name.evaluate((element) => element.required && element.rows === 1),
    );
    assert.equal(
      await password.evaluate(
        (element) =>
          document.getElementById(element.getAttribute('aria-describedby'))
            ?.textContent,
      ),
      copy.passwordHint,
    );
  }
  assert(await submit(page, kind).isEnabled());
  assert.equal(await alert(page).count(), 0);
}

async function fillLogin(page, values) {
  await control(page, copy.email).fill(values.email);
  await control(page, copy.password).fill(values.password);
}
async function fillRegister(page, values) {
  await control(page, copy.name).fill(values.name);
  await fillLogin(page, values);
}
async function expectResponse(response, status, code, field) {
  assert.equal(response.status(), status);
  const body = await response.json();
  assert.equal(body.error.code, code);
  if (field) assert.equal(body.error.details.field, field);
  return body.error.message;
}
async function expectGeneral(page, message) {
  await alert(page).waitFor({ state: 'visible' });
  assert.equal(await alert(page).innerText(), message);
  for (const label of [copy.name, copy.email, copy.password]) {
    const input = control(page, label);
    if (await input.count())
      assert.equal(await input.getAttribute('aria-invalid'), null);
  }
}
async function expectInline(page, field, message) {
  const input = control(page, copy[field]);
  await page.waitForFunction(
    (label) =>
      Array.from(document.querySelectorAll('label')).some(
        (el) =>
          el.textContent === label &&
          el.control?.getAttribute('aria-invalid') === 'true',
      ),
    copy[field],
  );
  assert.equal(
    await input.evaluate(
      (element) =>
        document.getElementById(element.getAttribute('aria-describedby'))
          ?.textContent,
    ),
    message,
  );
  assert.equal(await alert(page).count(), 0);
  for (const other of ['name', 'email', 'password'].filter(
    (value) => value !== field,
  ))
    assert.equal(
      await control(page, copy[other]).getAttribute('aria-invalid'),
      null,
    );
  if (field === 'password')
    assert.equal(
      await page.getByText(copy.passwordHint, { exact: true }).count(),
      0,
    );
}

async function invalidLogin(page, origin, values, viaEnter = false) {
  await openForm(page, origin, 'login');
  await fillLogin(page, values);
  const response = postResponse(page, 'login');
  if (viaEnter) await control(page, copy.password).press('Enter');
  else await submit(page, 'login').click();
  assert.equal(
    await expectResponse(await response, 401, 'invalid_credentials'),
    copy.invalidCredentials,
  );
  await expectGeneral(page, copy.invalidCredentials);
}
async function invalidRegister(
  page,
  origin,
  values,
  field,
  message,
  viaEnter = false,
) {
  await openForm(page, origin, 'register');
  await fillRegister(page, values);
  const response = postResponse(page, 'register');
  if (viaEnter) await control(page, copy.name).press('Enter');
  else await submit(page, 'register').click();
  assert.equal(
    await expectResponse(await response, 422, 'validation_failed', field),
    message,
  );
  await expectInline(page, field, message);
}

async function generalRegister(page, origin, values, status, code, message) {
  await openForm(page, origin, 'register');
  await fillRegister(page, values);
  const response = postResponse(page, 'register');
  await submit(page, 'register').click();
  assert.equal(await expectResponse(await response, status, code), message);
  await expectGeneral(page, message);
}

// Hold an actual backend response. The generic paired harness invokes cleanup
// after the pending-state screenshot, then closes the context.
async function holdRealResponse(page, kind, expected) {
  const pattern = '**' + endpoint(kind);
  let release, resolveFetched, rejectFetched;
  const held = new Promise((resolve) => (release = resolve));
  const fetched = new Promise((resolve, reject) => {
    resolveFetched = resolve;
    rejectFetched = reject;
  });
  const handler = async (route) => {
    try {
      const response = await route.fetch();
      resolveFetched(response);
      await held;
      await route.fulfill({ response });
    } catch (error) {
      rejectFetched(error);
      await route.abort().catch(() => {});
    }
  };
  await page.route(pattern, handler);
  const browserResponse = postResponse(page, kind);
  try {
    await submit(page, kind).click();
    await page.waitForFunction(
      () =>
        document.querySelector('main form button[type=submit]')?.disabled ===
        true,
    );
    const real = await fetched;
    assert.equal(
      await expectResponse(real, expected.status, expected.code),
      expected.message,
    );
    assert.equal(await alert(page).count(), 0);
    for (const label of [copy.name, copy.email, copy.password]) {
      const input = control(page, label);
      if (await input.count()) assert(await input.isEnabled());
    }
    return async () => {
      release();
      try {
        assert.equal(
          await expectResponse(
            await browserResponse,
            expected.status,
            expected.code,
          ),
          expected.message,
        );
        await expectGeneral(page, expected.message);
        assert(await submit(page, kind).isEnabled());
      } finally {
        await page.unroute(pattern, handler);
      }
    };
  } catch (error) {
    release();
    await page.unroute(pattern, handler);
    throw error;
  }
}

async function failedSession({ page, origin }, expanded) {
  const pattern = '**/api/auth/me';
  const handler = (route) => route.abort('failed');
  await page.route(pattern, handler);
  try {
    await page.goto(new URL('/', origin).href);
    await page.getByText('Something went wrong!', { exact: true }).waitFor();
    const toggle = page.getByRole('button', {
      name: 'Show Error',
      exact: true,
    });
    assert(await toggle.isVisible());
    assert.equal(new URL(page.url()).pathname, '/');
    if (expanded) {
      await toggle.click();
      await page
        .getByRole('button', { name: 'Hide Error', exact: true })
        .waitFor();
      assert.equal(
        await page.locator('pre code').innerText(),
        'Failed to fetch',
      );
    } else {
      assert.equal(await page.locator('pre code').count(), 0);
    }
  } finally {
    await page.unroute(pattern, handler);
  }
}

export function authVisualScenarios(fixture) {
  assert(fixture.email && fixture.password, 'Seed a disposable user first');
  const valid = {
    email: 'new-reference@example.test',
    name: 'Тестовая мастерская',
    password: 'sample-password-2026',
  };
  const duplicate = {
    ...valid,
    email: fixture.email,
    password: fixture.password,
  };
  const wrong = { email: fixture.email, password: 'wrong-reference-password' };
  const full = { fullPage: true, top: true };
  return [
    {
      name: 'login-initial',
      screenshotOptions: full,
      action: ({ page, origin }) => openForm(page, origin, 'login'),
    },
    {
      name: 'login-invalid-credentials',
      screenshotOptions: full,
      action: ({ page, origin }) => invalidLogin(page, origin, wrong, true),
    },
    {
      name: 'login-blank-form',
      screenshotOptions: full,
      action: ({ page, origin }) =>
        invalidLogin(page, origin, { email: '', password: '' }),
    },
    {
      name: 'login-malformed-email',
      screenshotOptions: full,
      action: ({ page, origin }) =>
        invalidLogin(page, origin, { ...wrong, email: 'bad-email' }),
    },
    {
      name: 'login-pending',
      screenshotOptions: { ...full, waitForNetworkIdle: false },
      action: async ({ page, origin }) => {
        await openForm(page, origin, 'login');
        await fillLogin(page, wrong);
        return holdRealResponse(page, 'login', {
          status: 401,
          code: 'invalid_credentials',
          message: copy.invalidCredentials,
        });
      },
    },
    {
      name: 'login-network-error',
      screenshotOptions: full,
      action: async ({ page, origin }) => {
        await openForm(page, origin, 'login');
        await fillLogin(page, wrong);
        const pattern = '**' + endpoint('login');
        const handler = (route) => route.abort('failed');
        await page.route(pattern, handler);
        await submit(page, 'login').click();
        await expectGeneral(page, copy.generic);
        await page.unroute(pattern, handler);
      },
    },
    {
      name: 'register-initial',
      screenshotOptions: full,
      action: ({ page, origin }) => openForm(page, origin, 'register'),
    },
    {
      name: 'register-invalid-email',
      screenshotOptions: full,
      action: ({ page, origin }) =>
        invalidRegister(
          page,
          origin,
          { email: 'bad-email', name: '', password: 'short' },
          'email',
          copy.invalidEmail,
        ),
    },
    {
      name: 'register-empty-name',
      screenshotOptions: full,
      action: ({ page, origin }) =>
        invalidRegister(
          page,
          origin,
          { ...valid, name: '   ', password: 'short' },
          'name',
          copy.emptyName,
        ),
    },
    {
      name: 'register-short-password',
      screenshotOptions: full,
      action: ({ page, origin }) =>
        invalidRegister(
          page,
          origin,
          { ...valid, password: 'short' },
          'password',
          copy.shortPassword,
          true,
        ),
    },
    {
      name: 'register-long-password',
      screenshotOptions: full,
      action: ({ page, origin }) =>
        invalidRegister(
          page,
          origin,
          { ...valid, password: 'я'.repeat(513) },
          'password',
          copy.longPassword,
        ),
    },
    {
      name: 'register-duplicate-email',
      screenshotOptions: full,
      action: ({ page, origin }) =>
        generalRegister(
          page,
          origin,
          duplicate,
          409,
          'email_taken',
          copy.emailTaken,
        ),
    },
    {
      name: 'register-pending',
      screenshotOptions: { ...full, waitForNetworkIdle: false },
      action: async ({ page, origin }) => {
        await openForm(page, origin, 'register');
        await fillRegister(page, duplicate);
        return holdRealResponse(page, 'register', {
          status: 409,
          code: 'email_taken',
          message: copy.emailTaken,
        });
      },
    },
    {
      name: 'register-signup-disabled',
      requiresSignupDisabled: true,
      screenshotOptions: full,
      action: ({ page, origin }) =>
        generalRegister(
          page,
          origin,
          valid,
          403,
          'signup_disabled',
          copy.signupDisabled,
        ),
    },
    {
      name: 'register-name-wrap',
      screenshotOptions: full,
      action: async ({ page, origin }) => {
        await openForm(page, origin, 'register');
        const name = control(page, copy.name);
        const long = 'Тестовая мастерская ручной работы. '.repeat(5);
        await name.fill(long + '\nДоставка');
        assert.equal(await name.inputValue(), long + ' Доставка');
        assert(
          await name.evaluate(
            (element) => element.scrollHeight <= element.clientHeight + 1,
          ),
        );
      },
    },
    {
      name: 'session-error-collapsed',
      screenshotOptions: full,
      action: (opened) => failedSession(opened, false),
    },
    {
      name: 'session-error-expanded',
      screenshotOptions: full,
      action: (opened) => failedSession(opened, true),
    },
  ];
}

// Behavior-only session success. Use a separate context and disposable seed for
// each frontend. F05.1 list/header integration supplies the logout control.
export async function verifyLoginSession({
  page,
  context,
  origin,
  fixture,
  redirect = '/',
}) {
  await page.goto(
    new URL('/login?redirect=' + encodeURIComponent(redirect), origin).href,
  );
  await page.getByRole('heading', { name: copy.login, exact: true }).waitFor();
  await fillLogin(page, { email: fixture.email, password: fixture.password });
  const response = postResponse(page, 'login');
  await control(page, copy.password).press('Enter');
  const login = await response;
  assert.equal(login.status(), 200);
  const user = await login.json();
  await page.waitForURL(
    (url) => url.pathname + url.search + url.hash === redirect,
  );
  const me = await context.request.get(
    new URL('/api/auth/me', fixture.apiOrigin ?? origin).href,
  );
  assert.equal(me.status(), 200);
  assert.equal((await me.json()).id, user.id);
  const session = (await context.cookies()).find(
    (cookie) => cookie.name === 'guru_session',
  );
  assert(session?.httpOnly, 'Expected a browser-owned HttpOnly session cookie');
  return user;
}

export async function verifyGuardRedirect({ page, origin, target }) {
  assert(target.startsWith('/'));
  await page.goto(new URL(target, origin).href);
  await page.waitForURL((url) => url.pathname === '/login');
  assert.equal(new URL(page.url()).searchParams.get('redirect'), target);
  await page.getByRole('heading', { name: copy.login, exact: true }).waitFor();
}

export async function verifyRegisterSession({
  page,
  context,
  origin,
  fixture,
  values,
}) {
  assert(
    values.email && values.name && values.password,
    'Use a unique disposable registration for this frontend',
  );
  await openForm(page, origin, 'register');
  await fillRegister(page, values);
  const response = postResponse(page, 'register');
  await submit(page, 'register').click();
  const registered = await response;
  assert.equal(registered.status(), 201);
  const user = await registered.json();
  assert.equal(user.email, values.email.trim().toLowerCase());
  assert.equal(user.name, values.name.trim().split(/\s+/).join(' '));
  assert.equal(user.role, 'user');
  await page.waitForURL((url) => url.pathname === '/');
  const apiOrigin = fixture.apiOrigin ?? origin;
  const me = await context.request.get(new URL('/api/auth/me', apiOrigin).href);
  assert.equal(me.status(), 200);
  assert.equal((await me.json()).id, user.id);
  const projects = await context.request.get(
    new URL('/api/projects', apiOrigin).href,
  );
  assert.equal(projects.status(), 200);
  assert.deepEqual(await projects.json(), []);
  assert(
    (await context.cookies()).find((cookie) => cookie.name === 'guru_session')
      ?.httpOnly,
  );
  return user;
}

export async function verifyAuthLinks({ page, origin }) {
  await openForm(page, origin, 'login');
  await page
    .getByRole('link', { name: 'Зарегистрироваться', exact: true })
    .click();
  await page.waitForURL((url) => url.pathname === '/register');
  await page
    .getByRole('heading', { name: copy.register, exact: true })
    .waitFor();
  await page.getByRole('link', { name: 'Войти', exact: true }).click();
  await page.waitForURL((url) => url.pathname === '/login');
  await page.getByRole('heading', { name: copy.login, exact: true }).waitFor();
}

export async function verifyRegistrationErrorRecovery({ page, origin }) {
  await invalidRegister(
    page,
    origin,
    { email: 'bad-email', name: '', password: 'short' },
    'email',
    copy.invalidEmail,
  );
  await control(page, copy.email).fill('new-reference@example.test');
  // React retains the server error on typing until another submission.
  await expectInline(page, 'email', copy.invalidEmail);
  let response = postResponse(page, 'register');
  await submit(page, 'register').click();
  assert.equal(
    await expectResponse(await response, 422, 'validation_failed', 'name'),
    copy.emptyName,
  );
  await expectInline(page, 'name', copy.emptyName);
  await control(page, copy.name).fill('Тестовая мастерская');
  await expectInline(page, 'name', copy.emptyName);
  response = postResponse(page, 'register');
  await control(page, copy.name).press('Enter');
  assert.equal(
    await expectResponse(await response, 422, 'validation_failed', 'password'),
    copy.shortPassword,
  );
  await expectInline(page, 'password', copy.shortPassword);
}

// Playwright's fixed clock can make performance resource entries unavailable.
// Track the real response before navigation and verify the actual Wasm asset.
export function withWasmEvidence(action, assets) {
  return async (opened) => {
    opened.page.on('response', (response) => {
      const url = new URL(response.url());
      if (
        url.origin === opened.origin.origin &&
        url.pathname.endsWith('.wasm') &&
        response.ok()
      )
        assets.add(url.pathname);
    });
    const result = await action(opened);
    assert(
      assets.size > 0,
      'Candidate must load a successful same-origin WASM response.',
    );
    return result;
  };
}
