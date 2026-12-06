import { unwrap } from "@guru/api-client";
import { queryOptions } from "@tanstack/react-query";

import { api } from "../../lib/api";

export const trafficReadinessQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "traffic-readiness"],
    queryFn: () =>
      unwrap(
        api.GET("/api/projects/{id}/traffic-readiness", {
          params: { path: { id: projectId } },
        }),
      ),
  });
