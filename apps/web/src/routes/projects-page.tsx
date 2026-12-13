import { type Project, unwrap, ApiError } from '@guru/api-client';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { type FormEvent, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button, Card } from '../components/ui';
import { api, errorMessage, projectsQuery } from '../lib/api';
import { AppHeader } from './app-header';

export function ProjectsPage() {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const [showArchived, setShowArchived] = useState(false);
  const [name, setName] = useState('');
  const projects = useQuery(projectsQuery(showArchived));

  const create = useMutation({
    mutationFn: () => unwrap(api.POST('/api/projects', { body: { name } })),
    onSuccess: async () => {
      setName('');
      await queryClient.invalidateQueries({ queryKey: ['projects'] });
    },
  });

  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (name.trim()) create.mutate();
  };

  return (
    <div className='min-h-screen'>
      <AppHeader />
      <main className='mx-auto max-w-3xl px-6 py-10'>
        <div className='mb-6 flex items-end justify-between gap-4'>
          <h1 className='text-2xl font-semibold'>{t('projects.title')}</h1>
          <label className='flex items-center gap-2 text-sm text-ink-muted'>
            <input
              type='checkbox'
              checked={showArchived}
              onChange={(e) => setShowArchived(e.target.checked)}
              className='accent-brand'
            />
            {t('projects.showArchived')}
          </label>
        </div>

        <form onSubmit={submit} className='mb-6 flex gap-2'>
          <input
            aria-label={t('projects.newPlaceholder')}
            placeholder={t('projects.newPlaceholder')}
            value={name}
            onChange={(e) => setName(e.target.value)}
            className='h-10 flex-1 rounded-lg border border-line bg-surface px-3 text-sm placeholder:text-ink-faint focus:border-brand focus:outline-none'
          />
          <Button type='submit' disabled={create.isPending || !name.trim()}>
            {t('projects.create')}
          </Button>
        </form>
        {create.isError && (
          <div className='mb-4'>
            <Alert>{errorMessage(create.error, t('errors.generic'))}</Alert>
          </div>
        )}

        {projects.isError && (
          <Alert>{errorMessage(projects.error, t('errors.generic'))}</Alert>
        )}
        {projects.data?.length === 0 && (
          <Card className='px-6 py-12 text-center text-sm text-ink-muted'>
            {t('projects.empty')}
          </Card>
        )}
        {projects.data && projects.data.length > 0 && (
          <Card>
            <ul className='divide-y divide-line'>
              {projects.data.map((p) => (
                <ProjectRow key={p.id} project={p} />
              ))}
            </ul>
          </Card>
        )}
      </main>
    </div>
  );
}

function ProjectRow({ project }: { project: Project }) {
  const { t, i18n } = useTranslation();
  const queryClient = useQueryClient();
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(project.name);
  const archived = project.lifecycle_status === 'archived';

  const update = useMutation({
    mutationFn: (body: {
      name?: string;
      lifecycle_status?: Project['lifecycle_status'];
    }) =>
      unwrap(
        api.PATCH('/api/projects/{id}', {
          params: {
            path: { id: project.id },
            header: { 'If-Match': String(project.version) },
          },
          body,
        }),
      ),
    onSettled: () => queryClient.invalidateQueries({ queryKey: ['projects'] }),
    onSuccess: () => setEditing(false),
  });

  const conflict =
    update.error instanceof ApiError && update.error.status === 409;
  const locale = i18n.language;
  const updatedFormatter = useMemo(
    () =>
      new Intl.DateTimeFormat(locale, {
        dateStyle: 'medium',
        timeStyle: 'short',
      }),
    [locale],
  );
  const updated = updatedFormatter.format(new Date(project.updated_at));

  return (
    <li className='flex flex-col gap-2 px-5 py-4'>
      <div className='flex items-center gap-4'>
        <div className='min-w-0 flex-1'>
          {editing ? (
            <form
              className='flex gap-2'
              onSubmit={(e) => {
                e.preventDefault();
                update.mutate({ name: draft });
              }}
            >
              <input
                aria-label={t('projects.rename')}
                autoFocus
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
                className='h-9 flex-1 rounded-lg border border-line px-3 text-sm focus:border-brand focus:outline-none'
              />
              <Button type='submit' disabled={update.isPending} className='h-9'>
                {t('projects.save')}
              </Button>
              <Button
                variant='ghost'
                className='h-9'
                onClick={() => {
                  setEditing(false);
                  setDraft(project.name);
                }}
              >
                {t('projects.cancel')}
              </Button>
            </form>
          ) : (
            <>
              <Link
                to='/projects/$projectId'
                params={{ projectId: project.id }}
                className='font-medium text-ink hover:text-brand'
              >
                {project.name}
              </Link>
              <p className='mt-0.5 text-xs text-ink-muted'>
                {archived && (
                  <span className='mr-2 rounded bg-canvas px-1.5 py-0.5'>
                    {t('projects.archived')}
                  </span>
                )}
                {t('projects.updated', { date: updated })}
              </p>
            </>
          )}
        </div>
        {!editing && (
          <div className='flex shrink-0 gap-1'>
            <Button
              variant='ghost'
              className='h-8 px-3'
              onClick={() => setEditing(true)}
            >
              {t('projects.rename')}
            </Button>
            <Button
              variant='ghost'
              className='h-8 px-3'
              disabled={update.isPending}
              onClick={() =>
                update.mutate({
                  lifecycle_status: archived ? 'active' : 'archived',
                })
              }
            >
              {archived ? t('projects.restore') : t('projects.archive')}
            </Button>
          </div>
        )}
      </div>
      {update.isError && (
        <Alert>
          {conflict
            ? update.error.message
            : errorMessage(update.error, t('errors.generic'))}
        </Alert>
      )}
    </li>
  );
}
