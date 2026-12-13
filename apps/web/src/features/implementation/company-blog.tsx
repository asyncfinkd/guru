import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { Alert, Skeleton } from '../../components/ui';
import { errorMessage } from '../../lib/api';
import { StatusPill } from '../starting-point/status-pill';
import { BlogArticleEditor } from './blog-article';
import { kb, smallBtn } from './blog-parts';
import { companyBlogQuery, useBlogMutations } from './blog-query';

/**
 * «Блог · Компания» (docs/domain/02-gates-3-5.md «Блог · Компания»): «Статьи блога», «+ Добавить статью» and one page
 * model editor per article; the status follows the articles' readiness.
 */
export function CompanyBlogBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(companyBlogQuery(projectId));
  const { add, edit } = useBlogMutations(projectId);
  const data = query.data;
  const error = add.error ?? edit.error;

  return (
    <RememberedDetails
      open
      id='g4-company-blog'
      className='rounded-xl border border-line bg-surface'
    >
      <summary className='flex cursor-pointer flex-wrap items-center gap-2 px-5 py-4'>
        <span className='flex flex-col'>
          <span className='text-sm font-medium'>{t(`${kb}.title`)}</span>
          {data && (
            <span className='text-xs text-ink-muted'>
              {t(`${kb}.progress`, { n: data.count })}
            </span>
          )}
        </span>
        {data && (
          <span className='ml-auto'>
            <StatusPill status={data.status} />
          </span>
        )}
      </summary>
      <div className='flex flex-col gap-4 border-t border-line px-5 py-4 text-sm'>
        {query.isPending && <Skeleton className='h-24' />}
        {query.isError && (
          <Alert>{errorMessage(query.error, t('errors.generic'))}</Alert>
        )}
        {data && (
          <section className='flex flex-col gap-4'>
            <div className='flex flex-wrap items-start justify-between gap-3'>
              <div className='flex flex-col'>
                <strong>{t(`${kb}.panelTitle`)}</strong>
                <span className='text-xs text-ink-muted'>
                  {t(`${kb}.panelHint`)}
                </span>
              </div>
              <button
                type='button'
                className={smallBtn}
                disabled={add.isPending}
                onClick={() => add.mutate()}
              >
                {t(`${kb}.add`)}
              </button>
            </div>
            {error && <Alert>{errorMessage(error, t('errors.generic'))}</Alert>}
            <div className='flex flex-col gap-6'>
              {data.articles.map((article) => (
                <BlogArticleEditor
                  key={article.id}
                  projectId={projectId}
                  article={article}
                  products={data.products}
                  onEdit={(body) => edit.mutate({ article: article.id, body })}
                />
              ))}
              {data.articles.length === 0 && (
                <p className='text-ink-muted'>{t(`${kb}.empty`)}</p>
              )}
            </div>
          </section>
        )}
      </div>
    </RememberedDetails>
  );
}
