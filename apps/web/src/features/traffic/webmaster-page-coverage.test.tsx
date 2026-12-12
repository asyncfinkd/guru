import type { WebmasterPageObservation, WebmasterPageResult } from "@guru/api-client";
import { render, screen, within } from "@testing-library/react";
import { expect, it } from "vitest";

import { WebmasterPageCoverage } from "./webmaster-block";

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
  const { rerender } = render(<WebmasterPageCoverage observation={observation} />);

  const confirmed = section("Подтверждённые проблемы");
  expect(confirmed.getByText("https://site.ru/404")).toBeInTheDocument();
  expect(confirmed.getByText("Страница вернула HTTP 404. Проверьте публикацию и ограничения на хостинге."))
    .toBeInTheDocument();
  const inconclusive = section("Проверка не дала результата");
  expect(inconclusive.getByText(/Сеть или DNS недоступны/)).toBeInTheDocument();
  expect(inconclusive.getByText("Причина неизвестна.")).toBeInTheDocument();
  const pending = section("Проверка не началась");
  for (const url of queue) expect(pending.getByText(url)).toBeInTheDocument();
  expect(pending.getByText("Время обхода истекло до начала проверки страницы.")).toBeInTheDocument();

  rerender(<WebmasterPageCoverage observation={{
    ...observation, pending: { urls: ["https://site.ru/recovered"], known_not_started: false },
  }} />);
  const historic = section("Причина отсутствия результата неизвестна");
  expect(historic.getByText("https://site.ru/recovered")).toBeInTheDocument();
  expect(historic.getByText("В сохранённой проверке отсутствуют ещё 51 URL.")).toBeInTheDocument();
  expect(historic.getByText(/Повторить проверку/)).toBeInTheDocument();
});
