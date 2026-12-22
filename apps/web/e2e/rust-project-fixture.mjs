import { request } from 'playwright';
import assert from 'node:assert/strict';
import { readFile, writeFile } from 'node:fs/promises';
assert(
  process.env.GURU_REFERENCE_FIXTURE && process.env.GURU_PROJECT_FIXTURE,
  'Set disposable GURU_REFERENCE_FIXTURE and GURU_PROJECT_FIXTURE.',
);
const base = JSON.parse(
  await readFile(process.env.GURU_REFERENCE_FIXTURE, 'utf8'),
);
const origin = new URL(
  process.env.GURU_REFERENCE_ORIGIN ?? 'http://127.0.0.1:5189',
);
assert(['127.0.0.1', 'localhost', '[::1]'].includes(origin.hostname));
const api = await request.newContext({ baseURL: origin.href });
try {
  const email = `f05-project-pair-${Date.now()}@example.test`,
    password = 'fixture-password-2026',
    name = 'Тестовая мастерская';
  let response = await api.post('/api/auth/register', {
    data: { email, password, name },
  });
  assert.equal(response.status(), 201);
  const activeName = 'Тестовый активный проект',
    archivedName = 'Архивный проект';
  response = await api.post('/api/projects', { data: { name: activeName } });
  assert.equal(response.status(), 201);
  const active = await response.json();
  response = await api.post('/api/projects', { data: { name: archivedName } });
  assert.equal(response.status(), 201);
  const archived = await response.json();
  response = await api.patch(`/api/projects/${archived.id}`, {
    headers: { 'If-Match': String(archived.version) },
    data: { lifecycle_status: 'archived' },
  });
  assert.equal(response.status(), 200);
  await writeFile(
    process.env.GURU_PROJECT_FIXTURE,
    JSON.stringify({
      email,
      password,
      projectId: base.projectId,
      activeName,
      activeId: active.id,
      archivedName,
      archivedId: archived.id,
      emptyEmail: base.emptyEmail,
      emptyPassword: base.emptyPassword,
    }) + '\n',
    { mode: 0o600 },
  );
  console.log('Disposable project fixtures ready');
} finally {
  await api.dispose();
}
