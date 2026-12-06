import { unwrap } from "@guru/api-client";
import { queryOptions } from "@tanstack/react-query";

import { api } from "../../lib/api";

export const companyMessageQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "implementation", "message"],
    queryFn: () =>
      unwrap(
        api.GET("/api/projects/{id}/implementation/message", {
          params: { path: { id: projectId } },
        }),
      ),
  });
