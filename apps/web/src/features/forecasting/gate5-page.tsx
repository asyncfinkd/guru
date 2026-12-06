import type { GateDefinition } from "@guru/api-client";
import { useTranslation } from "react-i18next";

import { Card } from "../../components/ui";
import { CompanyCommand } from "./company-command";
import { CompanyFunnel } from "./company-funnel";

const k = "forecasting";

/** Gate 5 «Стратегия и прогнозирование» (docs/domain/02-gates-3-5.md «Gate 5»): the company command panel and «Маркетинговая воронка 5A». */
export function Gate5Page({ gate, projectId }: { gate: GateDefinition; projectId: string }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-10">
      <header>
        <p className="text-sm font-medium text-ink-muted">{t("gates.number", { n: gate.display_number })}</p>
        <h1 className="mt-1 text-2xl font-semibold">{gate.title}</h1>
      </header>
      <section>
        <h2 className="mb-4 text-lg font-semibold">{t(`${k}.company`)}</h2>
        <div className="flex flex-col gap-2">
          <CompanyCommand projectId={projectId} />
          <CompanyFunnel projectId={projectId} />
          <Card className="px-6 py-6">
            <p className="text-sm text-ink-muted">{t(`${k}.notBuilt`)}</p>
          </Card>
        </div>
      </section>
    </div>
  );
}
