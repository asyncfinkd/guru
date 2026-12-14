import { type ReactNode, useId } from 'react';
import { useTranslation } from 'react-i18next';

export function WorkflowGroup({
  title,
  scope,
  children,
}: {
  title: string;
  scope: 'company' | 'product';
  children: ReactNode;
}) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <section aria-labelledby={id} className='flex min-w-0 flex-col gap-2'>
      <h3 id={id} className='text-sm font-semibold text-ink-muted'>
        {t('gates.workflow.label', {
          title,
          scope: t(`gates.workflow.${scope}`),
        })}
      </h3>
      {children}
    </section>
  );
}
