import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Link, useNavigate } from '@tanstack/react-router';
import { type FormEvent, type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { unwrap, ApiError } from '@guru/api-client';
import { Alert, Button, Card, TextField } from '../components/ui';
import { api, errorMessage, meQuery } from '../lib/api';

function AuthShell({
  title,
  children,
  footer,
}: {
  title: string;
  children: ReactNode;
  footer: ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <main className='flex min-h-screen items-center justify-center px-4 py-12'>
      <div className='w-full max-w-sm'>
        <div className='mb-8 text-center'>
          <div className='mx-auto mb-3 flex h-11 w-11 items-center justify-center rounded-xl bg-brand text-lg font-bold text-on-brand'>
            Г
          </div>
          <p className='text-sm text-ink-muted'>{t('app.tagline')}</p>
        </div>
        <Card className='p-6'>
          <h1 className='mb-5 text-xl font-semibold'>{title}</h1>
          {children}
        </Card>
        <p className='mt-5 text-center text-sm text-ink-muted'>{footer}</p>
      </div>
    </main>
  );
}

function fieldError(err: unknown, field: string): string | undefined {
  if (err instanceof ApiError && err.body?.error.code === 'validation_failed') {
    const details = err.body.error.details as { field?: string } | undefined;
    return details?.field === field ? err.body.error.message : undefined;
  }
  return undefined;
}

export function LoginPage({ redirectTo }: { redirectTo?: string }) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');

  const login = useMutation({
    mutationFn: () =>
      unwrap(api.POST('/api/auth/login', { body: { email, password } })),
    onSuccess: async (me) => {
      queryClient.setQueryData(meQuery.queryKey, me);
      await navigate({
        to: redirectTo && redirectTo.startsWith('/') ? redirectTo : '/',
      });
    },
  });

  const submit = (e: FormEvent) => {
    e.preventDefault();
    login.mutate();
  };

  return (
    <AuthShell
      title={t('auth.loginTitle')}
      footer={
        <>
          {t('auth.noAccount')}{' '}
          <Link
            to='/register'
            className='font-medium text-brand hover:underline'
          >
            {t('auth.toRegister')}
          </Link>
        </>
      }
    >
      <form onSubmit={submit} className='flex flex-col gap-4' noValidate>
        {login.isError && (
          <Alert>{errorMessage(login.error, t('errors.generic'))}</Alert>
        )}
        <TextField
          label={t('auth.email')}
          type='email'
          autoComplete='email'
          required
          value={email}
          onChange={(e) => setEmail(e.target.value)}
        />
        <TextField
          label={t('auth.password')}
          type='password'
          autoComplete='current-password'
          required
          value={password}
          onChange={(e) => setPassword(e.target.value)}
        />
        <Button
          type='submit'
          disabled={login.isPending}
          className='mt-1 w-full'
        >
          {t('auth.login')}
        </Button>
      </form>
    </AuthShell>
  );
}

export function RegisterPage() {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const [form, setForm] = useState({ email: '', name: '', password: '' });

  const register = useMutation({
    mutationFn: () => unwrap(api.POST('/api/auth/register', { body: form })),
    onSuccess: async (me) => {
      queryClient.setQueryData(meQuery.queryKey, me);
      await navigate({ to: '/' });
    },
  });

  const submit = (e: FormEvent) => {
    e.preventDefault();
    register.mutate();
  };
  const err = register.error;
  const generalError =
    register.isError &&
    !['email', 'name', 'password'].some((f) => fieldError(err, f));

  return (
    <AuthShell
      title={t('auth.registerTitle')}
      footer={
        <>
          {t('auth.haveAccount')}{' '}
          <Link to='/login' className='font-medium text-brand hover:underline'>
            {t('auth.toLogin')}
          </Link>
        </>
      }
    >
      <form onSubmit={submit} className='flex flex-col gap-4' noValidate>
        {generalError && (
          <Alert>{errorMessage(err, t('errors.generic'))}</Alert>
        )}
        <TextField
          label={t('auth.name')}
          autoComplete='name'
          required
          value={form.name}
          error={fieldError(err, 'name')}
          onChange={(e) => setForm({ ...form, name: e.target.value })}
        />
        <TextField
          label={t('auth.email')}
          type='email'
          autoComplete='email'
          required
          value={form.email}
          error={fieldError(err, 'email')}
          onChange={(e) => setForm({ ...form, email: e.target.value })}
        />
        <TextField
          label={t('auth.password')}
          type='password'
          autoComplete='new-password'
          required
          hint={t('auth.passwordHint')}
          value={form.password}
          error={fieldError(err, 'password')}
          onChange={(e) => setForm({ ...form, password: e.target.value })}
        />
        <Button
          type='submit'
          disabled={register.isPending}
          className='mt-1 w-full'
        >
          {t('auth.register')}
        </Button>
      </form>
    </AuthShell>
  );
}
