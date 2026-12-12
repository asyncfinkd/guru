import type { WebmasterPageObservation, WebmasterPageResult, WebmasterService } from "@guru/api-client";
import { render, screen, within } from "@testing-library/react";
import { expect, it } from "vitest";

import { StepItem } from "./webmaster-block";

const page = (path: string, over: Partial<WebmasterPageResult> = {}): WebmasterPageResult => ({
  input: `https://site.ru/${path}`,
  url: `https://site.ru/${path}`,
  name: "",
  available: false,
  issues: [],
  rule: "",
  canonical: "",
  result: "unknown",
  ...over,
});

it("lists all pending URLs separately from confirmed problems and inconclusive checks", () => {
  const queue = Array.from({ length: 52 }, (_, i) => `https://site.ru/pending-${i}`);
  const observation: WebmasterPageObservation = {
    policy: "test",
    target: "https://site.ru/",
    settings: "",
    checked_at: "2026-01-01T12:00:00Z",
    robots_readable: true,
    pages: [
      page("404", { code: 404, result: "failed", issues: ["http_error"] }),
      page("network", { issues: ["network"] }),
      page("unknown"),
      page("budget", { issues: ["timeout"], not_started: "timeout" }),
    ],
    pending: { urls: queue, known_not_started: true },
    sitemap: { result: "passed", files: [], issues: [], partial: false, total_locations: 0 },
    coverage: { total: 56, checked: 1, available: 0, problems: 1, unknown: 55, complete: false },
  };
  const section = (name: string) => within(screen.getByRole("heading", { name }).closest("section")!);
  const service: WebmasterService = {
    address: observation.target,
    connection: { source: "webmaster", state: "connected", note: "confirmed", advertiser: "" },
    done: 0,
    https_confirmed: true,
    pages: observation,
    pages_current: true,
    sections: [],
    site_target: true,
    status: "problem",
    total: 5,
    unpublished: [],
  };
  const step = (over: Partial<WebmasterService> = {}) => (
    <ol>
      <StepItem
        projectId="project"
        service={{ ...service, ...over }}
        step={over.pages_current === false
          ? { id: "s21", number: "2.1", manual: false, state: "recheck" }
          : { id: "s21", number: "2.1", manual: false, state: "problem", crawl: "failed" }}
        busy={false}
        checking={false}
        onCheck={() => {}}
        onMark={() => {}}
      />
    </ol>
  );
  const { rerender } = render(step());
  const details = screen.getByText("Детали проверки, источники и история").closest("details")!;
  expect(details.open).toBe(false);

  const confirmed = section("Подтверждённые проблемы");
  const failedUrl = confirmed.getByText("https://site.ru/404");
  expect(failedUrl).toBeVisible();
  expect(details).not.toContainElement(failedUrl);
  expect(screen.getByText(/Исправьте все перечисленные проблемы/)).toBeVisible();
  expect(confirmed.getByText("Страница вернула HTTP 404. Проверьте публикацию и ограничения на хостинге."))
    .toBeInTheDocument();
  const inconclusive = section("Проверка не дала результата");
  expect(inconclusive.getByText(/Сеть или DNS недоступны/)).toBeInTheDocument();
  expect(inconclusive.getByText("Причина неизвестна.")).toBeInTheDocument();
  const pending = section("Проверка не началась");
  for (const url of queue) expect(pending.getByText(url)).toBeInTheDocument();
  expect(pending.getByText("Время обхода истекло до начала проверки страницы.")).toBeInTheDocument();

  rerender(step({
    pages: { ...observation, pending: { urls: ["https://site.ru/recovered"], known_not_started: false } },
  }));
  const historic = section("Причина отсутствия результата неизвестна");
  expect(historic.getByText("https://site.ru/recovered")).toBeInTheDocument();
  expect(historic.getByText("В сохранённой проверке отсутствуют ещё 51 URL.")).toBeInTheDocument();
  expect(historic.getByText(/Повторить проверку/)).toBeInTheDocument();

  rerender(step({ pages_current: false }));
  details.open = true;
  expect(screen.getByText(/Результат устарел/)).toBeVisible();
  expect(screen.queryByText("https://site.ru/404")).not.toBeInTheDocument();
  expect(screen.queryByText(/Исправьте все перечисленные проблемы/)).not.toBeInTheDocument();
});
