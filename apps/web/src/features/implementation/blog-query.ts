import { type BlogEdit, type CompanyBlog, unwrap } from '@guru/api-client';
import {
  queryOptions,
  useMutation,
  useQueryClient,
} from '@tanstack/react-query';

import { api } from '../../lib/api';

export const companyBlogQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'implementation', 'blog'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/implementation/blog', {
          params: { path: { id: projectId } },
        }),
      ),
  });

/** «+ Добавить статью» and every article edit; the response replaces the cached block. */
export function useBlogMutations(projectId: string) {
  const client = useQueryClient();
  // The content plan and its calendar count and place the articles.
  const onSuccess = (data: CompanyBlog) => {
    client.setQueryData(companyBlogQuery(projectId).queryKey, data);
    void client.invalidateQueries({
      queryKey: ['project', projectId, 'implementation', 'plan'],
    });
  };
  const add = useMutation({
    mutationFn: () =>
      unwrap(
        api.POST('/api/projects/{id}/implementation/blog/articles', {
          params: { path: { id: projectId } },
        }),
      ),
    onSuccess,
  });
  const edit = useMutation({
    mutationFn: ({ article, body }: { article: string; body: BlogEdit }) =>
      unwrap(
        api.PATCH('/api/projects/{id}/implementation/blog/articles/{article}', {
          params: { path: { id: projectId, article } },
          body,
        }),
      ),
    onSuccess,
  });
  return { add, edit };
}
