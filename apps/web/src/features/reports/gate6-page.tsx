import type { GateDefinition } from "@guru/api-client";
import { useTranslation } from "react-i18next";

import { Card } from "../../components/ui";
import { ReportBaseline } from "./report-baseline";
import { TaskJournal } from "./task-journal";
import { GateExports } from "../gates/gate-exports";

/**
 * Gate 6 «Отчёты и журнал выполнения» (docs/domain/03-calendar-reports-tools.md): the company section with «Точка
 * отсчёта» and «Все задачи проекта». The other report sections (История развития … Журнал и выводы) and the product
 * report are not ported yet.
 */
export function Gate6Page({ gate, projectId }: { gate: GateDefinition; projectId: string }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-10">
      <header>
        <p className="text-sm font-medium text-ink-muted">{t("gates.number", { n: gate.display_number })}</p>
        <h1 className="mt-1 text-2xl font-semibold">{gate.title}</h1>
        <GateExports gate={gate} projectId={projectId} />
      </header>
      <section className="flex flex-col gap-4">
        <h2 className="text-lg font-semibold">{t("reports.company")}</h2>
        <ReportBaseline projectId={projectId} />
        <Card className="px-6 py-6">
          <p className="text-sm text-ink-muted">{t("reports.reportNotBuilt")}</p>
        </Card>
        <TaskJournal projectId={projectId} gateLabel={`${gate.display_number}. ${gate.title}`} />
      </section>
    </div>
  );
}
