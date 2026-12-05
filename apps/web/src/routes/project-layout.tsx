import { type GateDefinition } from "@guru/api-client";
import { useQuery } from "@tanstack/react-query";
import { Link, Outlet, useParams } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";

import { Alert } from "../components/ui";
import { errorMessage, gatesQuery, projectQuery, startingPointStatusQuery } from "../lib/api";
import { AppHeader } from "./app-header";

export function ProjectLayout() {
  const { t } = useTranslation();
  const { projectId } = useParams({ from: "/authed/projects/$projectId" });
  const project = useQuery(projectQuery(projectId));
  const gates = useQuery(gatesQuery);
  const navGates = gates.data?.filter((g) => g.in_navigation) ?? [];

  return (
    <div className="flex min-h-screen flex-col">
      <AppHeader />
      <div className="flex flex-1">
        <aside className="w-72 shrink-0 border-r border-line bg-surface">
          <div className="sticky top-0 max-h-screen overflow-y-auto px-4 py-6">
            <Link to="/" className="mb-4 block px-2 text-xs text-ink-muted hover:text-ink">
              ← {t("projects.back")}
            </Link>
            <p className="mb-4 truncate px-2 text-lg font-semibold">{project.data?.name ?? " "}</p>
            <Link
              to="/projects/$projectId/passport"
              params={{ projectId }}
              className="mb-6 block rounded-lg px-2 py-2 text-sm text-ink-muted hover:bg-canvas hover:text-ink"
              activeProps={{
                className: "bg-brand-soft !text-brand font-medium",
                "aria-current": "page",
              }}
            >
              {t("startingPoint.passport.nav")}
            </Link>
            <p className="mb-2 px-2 text-xs font-medium tracking-wide text-ink-faint uppercase">{t("gates.navTitle")}</p>
            <nav aria-label={t("gates.navTitle")}>
              <ul className="flex flex-col gap-0.5">
                {navGates.map((g) => (
                  <GateLink key={g.slug} gate={g} projectId={projectId} />
                ))}
              </ul>
            </nav>
          </div>
        </aside>
        <main className="min-w-0 flex-1 px-10 py-8">
          {project.isError ? <Alert>{errorMessage(project.error, t("errors.notFound"))}</Alert> : <Outlet />}
        </main>
      </div>
    </div>
  );
}

function GateLink({ gate, projectId }: { gate: GateDefinition; projectId: string }) {
  const { t } = useTranslation();
  // Only Gate 0 has blocks so far; other gates get theirs with their slices.
  const status = useQuery({
    ...startingPointStatusQuery(projectId),
    enabled: gate.slug === "starting-point",
  });
  const counted = status.data?.blocks.filter((b) => b.counted).length;
  return (
    <li>
      <Link
        to="/projects/$projectId/gates/$gateSlug"
        params={{ projectId, gateSlug: gate.slug }}
        className="flex items-center gap-3 rounded-lg px-2 py-2 text-sm text-ink-muted hover:bg-canvas hover:text-ink"
        activeProps={{
          className: "bg-brand-soft !text-brand font-medium",
          "aria-current": "page",
        }}
      >
        <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-md border border-line bg-surface text-xs font-semibold tabular-nums">
          {gate.display_number}
        </span>
        <span className="flex flex-col leading-snug">
          <span>{gate.title}</span>
          {gate.slug === "starting-point" && status.data && (
            <span className="text-xs font-normal text-ink-faint">
              {t("startingPoint.gate.progress", {
                blocks: counted,
                progress: status.data.progress,
              })}
            </span>
          )}
        </span>
      </Link>
    </li>
  );
}
