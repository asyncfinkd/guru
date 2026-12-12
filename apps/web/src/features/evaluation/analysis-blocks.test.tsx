import type { EvaluationDataView } from "@guru/api-client";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { FinanceBody } from "./analysis-blocks";

type Period = EvaluationDataView["finance"]["periods"][number];

const missingAds = "Нет рекламных данных за этот период.";
const partialAds = "За выбранный период есть рекламные данные только по части кампаний. Общие CAC, ROAS и ROI не рассчитаны.";
const campaigns: Period["campaigns"] = [
  { campaign: "QA61 A", value: { spend: "1200", cac: "1200" } },
  { campaign: "QA61 B", value: { spend: "2400", cac: "1200" } },
];
const period = {
  start: "2026-11-24",
  end: "2026-11-30",
};
const absent = { campaign: "QA61 C", value: { gap: "missing_advertising" as const } };

function renderFinance(periods: Period[]) {
  return render(<FinanceBody checks={[]} view={{ finance: { automatic: 0, periods } }} />);
}

describe("financial summary advertising coverage", () => {
  it("explains partial coverage after manually selecting a period with confirmed spend", () => {
    renderFinance([
      { start: "2026-11-17", end: "2026-11-23", total: { spend: "3600", cac: "1200" }, campaigns },
      { ...period, total: { spend: "3600", gap: "missing_advertising" }, campaigns: [...campaigns, absent] },
    ]);

    fireEvent.change(screen.getByRole("combobox", { name: "Период финансовой оценки" }), {
      target: { value: "2026-11-24/2026-11-30" },
    });

    expect(screen.getByText(/Доступный подтверждённый расход: 3\s600/)).toBeInTheDocument();
    expect(screen.getByText(partialAds)).toBeInTheDocument();
    const cac = screen.getAllByText("CAC").find((element) => element.tagName === "SPAN");
    expect(cac?.parentElement).toHaveTextContent("Недостаточно данных");
    expect(within(screen.getByRole("row", { name: /QA61 C/ })).getByText(missingAds)).toBeInTheDocument();
  });

  it("shows that advertising data is missing when every campaign is missing it", () => {
    renderFinance([{ ...period, total: { gap: "missing_advertising" }, campaigns: [absent] }]);

    expect(screen.getByText(missingAds, { selector: "strong" })).toBeInTheDocument();
    expect(screen.queryByText(partialAds)).not.toBeInTheDocument();
  });

  it.each([
    ["incompatible_money", "Расходы различаются по валюте, часовому поясу или режиму НДС."],
    ["unconfirmed_spend", "Общий расход не подтверждён."],
    ["missing_business", "Нет сопоставимых оплаченных заказов или выручки."],
  ] as const)("preserves the summary reason %s with mixed campaign coverage", (gap, message) => {
    renderFinance([{ ...period, total: { gap }, campaigns: [...campaigns, absent] }]);

    expect(screen.getByText(message, { selector: "strong" })).toBeInTheDocument();
    expect(screen.queryByText(partialAds)).not.toBeInTheDocument();
  });

  it("keeps the calculated summary when a campaign row reports missing ads", () => {
    renderFinance([{ ...period, total: { spend: "3600", cac: "1200" }, campaigns: [...campaigns, absent] }]);

    expect(screen.getByText("Расход, заказы и выручка загружены.", { selector: "strong" })).toBeInTheDocument();
    const cac = screen.getAllByText("CAC").find((element) => element.tagName === "SPAN");
    expect(cac?.parentElement).toHaveTextContent(/1\s200/);
    expect(screen.queryByText(partialAds)).not.toBeInTheDocument();
  });

  it("preserves the full product result, including its CAC", () => {
    renderFinance([{ ...period, total: { spend: "3600", cac: "1200" }, campaigns }]);

    const cac = screen.getAllByText("CAC").find((element) => element.tagName === "SPAN");
    expect(cac?.parentElement).toHaveTextContent(/1\s200/);
    expect(screen.queryByText(partialAds)).not.toBeInTheDocument();
  });
});
