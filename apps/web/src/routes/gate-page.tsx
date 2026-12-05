import { useQuery } from "@tanstack/react-query";
import { useParams } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";

import { Card } from "../components/ui";
import { GATE_PHASE } from "../features/gates/phases";
import { gatesQuery } from "../lib/api";

export function GatePage() {
  const { t } = useTranslation();
  const { gateSlug } = useParams({ from: "/authed/projects/$projectId/gates/$gateSlug" });
  const gates = useQuery(gatesQuery);
  const gate = gates.data?.find((g) => g.slug === gateSlug);

  if (gates.isSuccess && !gate) {
    return <p className="text-ink-muted">{t("errors.notFound")}</p>;
  }
  if (!gate) return null;

  return (
    <div className="max-w-3xl">
      <p className="text-sm font-medium text-ink-muted">{t("gates.number", { n: gate.display_number })}</p>
      <h1 className="mt-1 mb-6 text-2xl font-semibold">{gate.title}</h1>
      <Card className="px-6 py-10 text-center">
        <p className="text-sm text-ink">{t("gates.notBuilt")}</p>
        <p className="mt-2 text-xs text-ink-muted">{t("gates.phase", { phase: GATE_PHASE[gate.slug] })}</p>
      </Card>
    </div>
  );
}
