import { unwrap } from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';

import { api } from '../../lib/api';

export const trafficReadinessQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'traffic-readiness'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/traffic-readiness', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const companyPageTrafficQuery = (projectId: string) =>
  queryOptions({
    queryKey: [
      ...trafficReadinessQuery(projectId).queryKey,
      'company-page-traffic',
    ],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/traffic-readiness/company-direct-pages', {
          params: { path: { id: projectId } },
        }),
      ),
  });

/** A step's Markdown «Как сделать», fetched when the guide opens; it only changes with a deploy. */
export const stepGuideQuery = (serviceId: string, stepId: string) =>
  queryOptions({
    queryKey: ['traffic-readiness', 'guide', serviceId, stepId],
    queryFn: () =>
      unwrap(
        api.GET('/api/traffic-readiness/guides/{service_id}/{step_id}', {
          params: { path: { service_id: serviceId, step_id: stepId } },
        }),
      ),
    staleTime: Infinity,
  });
