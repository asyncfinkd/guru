import type { GateDefinition } from "@guru/api-client";
import { useTranslation } from "react-i18next";

import { Card } from "../../components/ui";
import { CompanyMessageBlock } from "./company-message";

const k = "implementation";

/** Gate 3 «Реализация» (docs/domain/02-gates-3-5.md «Gate 3 · Реализация»): the company section, first block. */
export function Gate3Page({ gate, projectId }: { gate: GateDefinition; projectId: string }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-10">
      <header>
        <p className="text-sm font-medium text-ink-muted">{t("gates.number", { n: gate.display_number })}</p>
        <h1 className="mt-1 text-2xl font-semibold">{gate.title}</h1>
      </header>
      <section>
        <div className="mb-4">
          <h2 className="text-lg font-semibold">{t(`${k}.company`)}</h2>
          <p className="mt-1 text-sm text-ink-muted">{t(`${k}.companyLead`)}</p>
        </div>
        <div className="flex flex-col gap-2">
          <CompanyMessageBlock projectId={projectId} />
          <Card className="px-6 py-6">
            <p className="text-sm text-ink-muted">{t(`${k}.notBuilt`)}</p>
          </Card>
        </div>
      </section>
    </div>
  );
}
