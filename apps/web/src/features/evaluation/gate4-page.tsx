import type { GateDefinition } from "@guru/api-client";
import { useQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Skeleton } from "../../components/ui";
import { errorMessage, projectQuery } from "../../lib/api";
import { EvaluationPicker } from "./evaluation-picker";
import { evaluationToolsQuery, ToolGroups } from "./tool-groups";

const k = "evaluation";

/** Gate 4 «Оценка и оптимизация» (docs/domain/02-gates-3-5.md «Gate 4 · Live structure»): the company tool groups,
 * then the product section with «Для какого продукта / услуги оцениваем трафик?» and the product's tool groups. */
export function Gate4Page({ gate, projectId }: { gate: GateDefinition; projectId: string }) {
  const { t } = useTranslation();
  const tools = useQuery(evaluationToolsQuery(projectId));
  const project = useQuery(projectQuery(projectId));
  const body = (render: (data: NonNullable<typeof tools.data>) => ReactNode) =>
    tools.isError ? (
      <Alert>{errorMessage(tools.error, t("errors.generic"))}</Alert>
    ) : tools.data ? (
      render(tools.data)
    ) : (
      <Skeleton className="h-40" />
    );
  return (
    <div className="flex flex-col gap-10">
      <header>
        <p className="text-sm font-medium text-ink-muted">{t("gates.number", { n: gate.display_number })}</p>
        <h1 className="mt-1 text-2xl font-semibold">{gate.title}</h1>
      </header>
      <section data-gate-scope="company">
        <div className="mb-4">
          <h2 className="text-lg font-semibold">{t(`${k}.company`)}</h2>
          <p className="mt-1 text-sm text-ink-muted">{t(`${k}.companyLead`)}</p>
        </div>
        {body((data) => (
          <ToolGroups
            ctx={{ projectId, scope: { kind: "company", name: project.data?.name ?? "" } }}
            catalog={data.company}
          />
        ))}
      </section>
      <section data-gate-scope="product">
        <div className="mb-4">
          <h2 className="text-lg font-semibold">{t(`${k}.product`)}</h2>
          <p className="mt-1 text-sm text-ink-muted">{t(`${k}.productLead`)}</p>
        </div>
        <EvaluationPicker projectId={projectId}>
          {(selected) => (
            <div className="mt-4">
              {selected ? (
                body((data) => (
                  <ToolGroups
                    key={selected.id}
                    ctx={{ projectId, scope: { kind: "product", name: selected.name, id: selected.id } }}
                    catalog={data.product}
                  />
                ))
              ) : (
                <p className="text-sm text-ink-muted">{t(`${k}.picker.empty`)}</p>
              )}
            </div>
          )}
        </EvaluationPicker>
      </section>
    </div>
  );
}
