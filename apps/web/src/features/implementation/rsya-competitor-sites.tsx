import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";

import { useOpenTarget } from "../navigator/use-open-target";
import type { ToolsScope } from "./paid-tools-query";
import { rk } from "./rsya-query";

const k = `${rk}.groups`;
const comparison = "product-comparison-block";

export function RsyaCompetitorSites({ scope, domains }: { scope: ToolsScope; domains: readonly string[] }) {
  const { t } = useTranslation();
  const openTarget = useOpenTarget(scope.projectId);

  return (
    <div className="flex flex-col gap-1 text-xs">
      <span className="font-medium">{t(`${k}.competitorSites`)}</span>
      {domains.length ? (
        <ul className="list-disc break-all pl-5 text-ink-muted">
          {domains.map((domain) => <li key={domain}>{domain}</li>)}
        </ul>
      ) : (
        <>
          <p className="text-ink-muted">{t(`${k}.competitorSitesEmpty`)}</p>
          <Link
            to="/projects/$projectId/gates/$gateSlug"
            params={{ projectId: scope.projectId, gateSlug: "analytics" }}
            hash={comparison}
            className="self-start underline underline-offset-2"
            onClick={(event) => {
              if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
              event.preventDefault();
              void openTarget({
                page: { gate: "analytics" },
                selector: `#${comparison} > details`,
                productId: scope.productId,
              });
            }}
          >
            {t(`${k}.openCompetitorAnalysis`)}
          </Link>
        </>
      )}
    </div>
  );
}
