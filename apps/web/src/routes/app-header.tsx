import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link, useNavigate } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";

import { Button } from "../components/ui";
import { api, meQuery } from "../lib/api";

export function AppHeader() {
  const { t } = useTranslation();
  const me = useQuery(meQuery);
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const logout = useMutation({
    mutationFn: () => api.POST("/api/auth/logout"),
    onSuccess: async () => {
      queryClient.clear();
      await navigate({ to: "/login" });
    },
  });

  return (
    <header className="border-b border-line bg-surface">
      <div className="flex h-14 items-center justify-between px-6">
        <Link to="/" className="flex items-center gap-2 font-semibold">
          <span className="flex h-7 w-7 items-center justify-center rounded-lg bg-brand text-sm text-white">Г</span>
          {t("app.name")}
        </Link>
        <div className="flex items-center gap-3 text-sm">
          <span className="text-ink-muted">{me.data?.name}</span>
          <Button variant="ghost" className="h-8 px-3" onClick={() => logout.mutate()}>
            {t("auth.logout")}
          </Button>
        </div>
      </div>
    </header>
  );
}
