import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link, useNavigate } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { Button } from '../components/ui';
import { api, meQuery } from '../lib/api';
import { THEMES, useTheme } from '../lib/theme';

export function AppHeader() {
  const { t } = useTranslation();
  const me = useQuery(meQuery);
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const logout = useMutation({
    mutationFn: () => api.POST('/api/auth/logout'),
    onSuccess: async () => {
      queryClient.clear();
      await navigate({ to: '/login' });
    },
  });

  return (
    <header className='border-b border-line bg-surface'>
      <div className='flex min-h-14 flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2 sm:px-6'>
        <Link to='/' className='flex items-center gap-2 font-semibold'>
          <span className='flex h-7 w-7 items-center justify-center rounded-lg bg-brand text-sm text-on-brand'>
            Г
          </span>
          {t('app.name')}
        </Link>
        <div className='flex min-w-0 flex-wrap items-center gap-2 text-sm sm:gap-3'>
          <ThemeSwitch />
          <span className='min-w-0 break-words text-ink-muted'>
            {me.data?.name}
          </span>
          <Button
            variant='ghost'
            className='h-8 px-3'
            onClick={() => logout.mutate()}
          >
            {t('auth.logout')}
          </Button>
        </div>
      </div>
    </header>
  );
}

function ThemeSwitch() {
  const { t } = useTranslation();
  const [theme, setTheme] = useTheme();
  return (
    <div
      role='group'
      aria-label={t('theme.label')}
      className='flex rounded-lg border border-line p-0.5'
    >
      {THEMES.map((option) => (
        <button
          key={option}
          type='button'
          aria-pressed={theme === option}
          onClick={() => setTheme(option)}
          className='rounded-md px-2 py-1 text-xs text-ink-muted hover:text-ink aria-pressed:bg-brand-soft aria-pressed:font-medium aria-pressed:text-brand'
        >
          {t(`theme.${option}`)}
        </button>
      ))}
    </div>
  );
}
