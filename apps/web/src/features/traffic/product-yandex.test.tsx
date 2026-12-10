import type { ProductTrafficReadiness } from "@guru/api-client";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Sources } from "./product-yandex";

const data = (url: string, indexed: "yes" | "no" | null) =>
  ({ url, yandex: { indexed, checked_note: "", counter_id: "105213127" } }) as unknown as ProductTrafficReadiness;

const webmaster = (d: ProductTrafficReadiness) =>
  render(
    <Sources
      projectId="p"
      productId="koza"
      service="product-yandex-webmaster"
      step="indexing"
      data={d}
      webmasterPending={false}
      onWebmasterCheck={() => {}}
      disabled={false}
      onValues={() => {}}
    />,
  );

/** docs/domain/01-gates-0-2.md «Яндекс · Продукт/Услуга», issue #15. */
describe("Яндекс Вебмастер · Продукт/Услуга: the selected product only", () => {
  it("shows the product URL and its own result, no company status line", () => {
    webmaster(data("https://k-apple.ru/simvol-2027-koza", "yes"));
    expect(screen.getByRole("link", { name: /^https:\/\/k-apple\.ru\/simvol-2027-koza/ })).toBeInTheDocument();
    expect(screen.getByRole("combobox")).toHaveValue("yes");
    expect(screen.queryByText(/Проверки сайта/)).not.toBeInTheDocument();
    expect(screen.queryByText(/компания/i)).not.toBeInTheDocument();
    expect(document.querySelector('a[href="#g2-company-yandex-metrika"]')).toBeNull();
  });

  it("shows another product's own URL and result", () => {
    webmaster(data("https://k-apple.ru/shapka-koza", null));
    expect(screen.getByRole("link", { name: /^https:\/\/k-apple\.ru\/shapka-koza/ })).toBeInTheDocument();
    expect(screen.getByRole("combobox")).toHaveValue("");
  });
  it("keeps the manual index field separate from valid technical evidence", () => {
    const d = data("https://k-apple.ru/simvol-2027-koza", "no");
    d.yandex.webmaster_technical = {
      input: d.url, url: d.url, code: 200, available: true, name: "", issues: [],
      rule: "", canonical: "", result: "passed",
    };
    webmaster(d);
    expect(screen.getByRole("combobox")).toHaveValue("no");
    expect(screen.getByText(/Страница доступна для индексирования/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Проверить URL продукта" })).not.toBeInTheDocument();
  });

});
