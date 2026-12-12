import type { MetrikaGoalList } from "@guru/api-client";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { ProductMetrikaGoalDetails } from "./product-metrika-goal-details";

const lead = { id: "101", name: "Форма", counter: "10" };
const purchase = { id: "102", name: "Ecommerce: покупка", counter: "10" };
const list: MetrikaGoalList = {
  counter: "10",
  goals: [
    { id: lead.id, name: lead.name, kind: "action", criteria: { conditions: [{ type: "exact", url: "form_sent" }] } },
    { id: purchase.id, name: purchase.name, kind: "ecommerce", criteria: {} },
  ],
};

describe("product Metrika goal details", () => {
  it("shows conditions returned for the selected goal and drops them when the goal changes", () => {
    const { rerender } = render(<ProductMetrikaGoalDetails goal={lead} list={list} configuredCounter="10" />);

    expect(screen.getByText("JavaScript-событие")).toBeInTheDocument();
    expect(screen.getByText("Совпадает")).toBeInTheDocument();
    expect(screen.getByText("form_sent")).toBeInTheDocument();

    rerender(<ProductMetrikaGoalDetails goal={purchase} list={list} configuredCounter="10" />);
    expect(screen.queryByText("form_sent")).not.toBeInTheDocument();
    expect(screen.getByText("ecommerce")).toBeInTheDocument();
    expect(screen.getByText("Нет данных от Метрики")).toBeInTheDocument();
    expect(screen.getByRole("link")).toHaveAttribute("href", "https://metrika.yandex.ru/goals?id=10");
  });

  it("does not show data for the same goal ID from another counter or a stale list", () => {
    const { rerender } = render(
      <ProductMetrikaGoalDetails goal={{ ...lead, counter: "20" }} list={list} configuredCounter="20" />,
    );
    expect(screen.queryByText("form_sent")).not.toBeInTheDocument();
    expect(screen.getAllByText("Нет данных от Метрики")).toHaveLength(2);

    rerender(<ProductMetrikaGoalDetails goal={lead} list={list} configuredCounter="20" />);
    expect(screen.queryByText("form_sent")).not.toBeInTheDocument();
  });
});
