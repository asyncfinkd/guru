import type { BlockStatus, PageSemantics, SemanticMetrics, SemanticsPreview } from "@guru/api-client";
import { createContext, type ReactNode, useContext, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";

import { isSpreadsheet, spreadsheetRows } from "../../lib/api";
import { csvRows } from "../starting-point/keyword-csv";
import { demandCsv } from "./demand-view";
import { AuditPill, k } from "./site-audit-parts";
import { semanticsFileName } from "./site-audit-view";

type Mode = "add" | "replace";

/** «Семантика страницы» of every page and its writes (each answers with the whole block). */
export const PageSemanticsCtx = createContext<{
  pages: PageSemantics[];
  save: (page: string, keywords: string[]) => Promise<unknown>;
  analyze: (page: string) => Promise<unknown>;
  preview: (rows: string[][]) => Promise<SemanticsPreview | null>;
  apply: (page: string, mode: Mode, rows: string[][]) => Promise<unknown>;
}>({
  pages: [],
  save: async () => null,
  analyze: async () => null,
  preview: async () => null,
  apply: async () => null,
});

const METRICS = [
  "vol",
  "query_count",
  "forecast_clicks",
  "click_price",
  "bid",
  "forecast_budget",
  "traffic_volume",
] as const satisfies readonly (keyof SemanticMetrics)[];

function download(name: string, text: string) {
  const url = URL.createObjectURL(new Blob(["﻿", text], { type: "text/csv;charset=utf-8" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  URL.revokeObjectURL(url);
}

type Row = { id: number; value: string };

/** «Семантика страницы» (legacy `guruPageSemanticsHtmlV1`), before «Заголовок и описание страницы»: the page's
 * search queries (the SEO-сниппет «Ключевые слова»), «Анализировать текст», «+», «Импорт CSV/XLS/XLSX»,
 * «Экспорт CSV», «Копировать все». */
export function PageSemanticsSection({
  page,
  name,
  status,
  children,
}: {
  page: string;
  name: string;
  /** «Карточка товара»: the section's status after the count, and its «Реализовано / Не учитывать» below. */
  status?: BlockStatus;
  children?: ReactNode;
}) {
  const { t } = useTranslation();
  const s = `${k}.semantics`;
  const ctx = useContext(PageSemanticsCtx);
  const keywords = ctx.pages.find((p) => p.page === page)?.keywords ?? [];
  const savedKey = JSON.stringify(keywords.map((kw) => kw.value));
  const [rows, setRows] = useState<Row[]>(() => keywords.map((kw, i) => ({ id: i, value: kw.value })));
  const nextId = useRef(rows.length);
  const editing = useRef(false);
  const last = useRef(savedKey);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const fileRef = useRef<HTMLInputElement>(null);
  const [pending, setPending] = useState<{ rows: string[][]; preview: SemanticsPreview } | null>(null);
  const [notice, setNotice] = useState("");

  useEffect(() => {
    last.current = savedKey;
    if (editing.current) return;
    setRows(
      (JSON.parse(savedKey) as string[]).map((value) => {
        nextId.current += 1;
        return { id: nextId.current, value };
      }),
    );
  }, [savedKey]);

  const commit = (next: Row[]) => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    const values = next.map((r) => r.value);
    if (JSON.stringify(values) === last.current) return;
    last.current = JSON.stringify(values);
    void ctx.save(page, values);
  };
  const change = (next: Row[], now = false) => {
    setRows(next);
    if (now) commit(next);
    else {
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(() => commit(next), 800);
    }
  };
  const values = keywords.map((kw) => kw.value);

  const add = () => {
    const blank = rows.findIndex((r) => !r.value.trim());
    if (blank < 0) {
      nextId.current += 1;
      setRows([...rows, { id: nextId.current, value: "" }]);
    }
    const index = blank < 0 ? rows.length : blank;
    requestAnimationFrame(() => listRef.current?.querySelectorAll("input")[index]?.focus());
  };

  const readFile = async (file: File) => {
    setNotice("");
    try {
      const table = isSpreadsheet(file) ? await spreadsheetRows(file) : csvRows(await file.text());
      const preview = await ctx.preview(table);
      if (!preview) return;
      if (!preview.count) setNotice(t(`${s}.emptyFile`));
      else setPending({ rows: table, preview });
    } catch {
      setNotice(t(`${s}.readFailed`));
    }
  };

  const metricsLine = (m: SemanticMetrics | null | undefined) =>
    METRICS.filter((f) => m?.[f]?.trim())
      .map((f) => `${t(`${s}.metrics.${f}`)}: ${m?.[f] ?? ""}`)
      .join(" · ");

  return (
    <details className="rounded-lg border border-line">
      <summary className="flex cursor-pointer items-center gap-3 px-3 py-2">
        <span className="font-medium">{t(`${s}.title`)}</span>
        <span className="ml-auto rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">
          {values.length}
        </span>
        {status && <AuditPill status={status} />}
      </summary>
      <div className="flex flex-col gap-3 border-t border-line p-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <ToolButton onClick={() => void ctx.analyze(page)}>{t(`${s}.analyze`)}</ToolButton>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              className="rounded border border-line px-2 py-0.5 text-sm text-ink-muted hover:text-ink"
              aria-label={t(`${s}.add`)}
              title={t(`${s}.add`)}
              onClick={add}
            >
              +
            </button>
            <ToolButton onClick={() => fileRef.current?.click()}>{t(`${s}.import`)}</ToolButton>
            <ToolButton
              onClick={() =>
                download(
                  semanticsFileName(name),
                  demandCsv(
                    [t(`${s}.csv.phrase`), ...METRICS.map((f) => t(`${s}.csv.${f}`))],
                    keywords.map((kw) => ({ phrase: kw.value, values: METRICS.map((f) => kw.metrics?.[f] ?? "") })),
                  ),
                )
              }
            >
              {t(`${s}.export`)}
            </ToolButton>
            <ToolButton
              onClick={() =>
                void navigator.clipboard.writeText(values.join("\n")).then(
                  () => setNotice(t(`${s}.copied`, { count: values.length })),
                  () => setNotice(t(`${s}.copyFailed`)),
                )
              }
            >
              {t(`${s}.copy`)}
            </ToolButton>
            <input
              ref={fileRef}
              type="file"
              hidden
              accept=".csv,.xls,.xlsx,text/csv,application/vnd.ms-excel,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
              aria-label={t(`${s}.file`)}
              onChange={(e) => {
                const file = e.target.files?.[0];
                e.target.value = "";
                if (file) void readFile(file);
              }}
            />
          </div>
        </div>
        <div ref={listRef} className="flex flex-col gap-2">
          {rows.map((row, i) => {
            const detail = metricsLine(keywords.find((kw) => kw.value === row.value)?.metrics);
            return (
              <div key={row.id} className="flex items-start gap-2">
                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                  <input
                    type="text"
                    className="rounded-lg border border-line bg-surface px-2 py-1.5"
                    aria-label={t(`${s}.query`, { n: i + 1 })}
                    placeholder={t(`${s}.placeholder`)}
                    maxLength={200}
                    value={row.value}
                    onFocus={() => (editing.current = true)}
                    onChange={(e) => change(rows.map((r) => (r.id === row.id ? { ...r, value: e.target.value } : r)))}
                    onBlur={() => {
                      editing.current = false;
                      commit(rows);
                    }}
                  />
                  {detail && <small className="text-xs text-ink-faint">{detail}</small>}
                </div>
                <button
                  type="button"
                  className="rounded border border-line px-1.5 py-1 text-ink-muted hover:text-ink"
                  aria-label={t(`${s}.remove`, { query: row.value })}
                  title={t(`${s}.removeShort`)}
                  onClick={() =>
                    change(
                      rows.filter((r) => r.id !== row.id),
                      true,
                    )
                  }
                >
                  ×
                </button>
              </div>
            );
          })}
        </div>
        {!rows.length && <p className="text-xs text-ink-muted">{t(`${s}.empty`)}</p>}
        <span role="status" aria-live="polite" className="text-xs text-ink-muted">
          {notice}
        </span>
        {children}
      </div>
      {pending &&
        createPortal(
          <ImportDialog
            name={name}
            preview={pending.preview}
            onCancel={() => setPending(null)}
            onPick={(mode) => {
              const table = pending.rows;
              setPending(null);
              editing.current = false;
              void ctx.apply(page, mode, table);
            }}
          />,
          document.body,
        )}
    </details>
  );
}

function ToolButton({ onClick, children }: { onClick: () => void; children: ReactNode }) {
  return (
    <button type="button" className="rounded border border-line px-2 py-1 text-xs hover:bg-surface-muted" onClick={onClick}>
      {children}
    </button>
  );
}

/** «Импорт CSV/XLS/XLSX · Семантика страницы · как применить N фраз?» (legacy `guruV248OpenKeywordImportDialog`). */
function ImportDialog({
  name,
  preview,
  onCancel,
  onPick,
}: {
  name: string;
  preview: SemanticsPreview;
  onCancel: () => void;
  onPick: (mode: Mode) => void;
}) {
  const { t } = useTranslation();
  const s = `${k}.semantics`;
  return (
    <dialog
      ref={(el) => {
        if (el && !el.open) el.showModal();
      }}
      onCancel={(e) => {
        e.preventDefault();
        onCancel();
      }}
      aria-labelledby="page-semantics-import"
      className="m-auto w-full max-w-lg rounded-xl border border-line bg-surface p-5 text-ink backdrop:bg-black/30"
    >
      <header className="flex items-start justify-between gap-3">
        <div>
          <small className="text-xs font-medium tracking-wide text-ink-muted uppercase">{t(`${s}.import`)}</small>
          <h2 id="page-semantics-import" className="text-base font-semibold">
            {t(`${s}.importTitle`, { count: preview.count })}
          </h2>
        </div>
        <button type="button" className="px-1 text-ink-muted hover:text-ink" aria-label={t(`${s}.close`)} onClick={onCancel}>
          ×
        </button>
      </header>
      <p className="mt-2 text-sm">{t(preview.guru_format ? `${s}.formatGuru` : `${s}.formatExternal`)}</p>
      <p className="mt-1 text-xs text-ink-muted">{t(`${s}.importNote`, { name })}</p>
      <div className="mt-3 grid gap-2 sm:grid-cols-2">
        {(["add", "replace"] as const).map((mode) => (
          <button
            key={mode}
            type="button"
            autoFocus={mode === "add"}
            className="flex flex-col items-start gap-1 rounded-lg border border-line p-3 text-left hover:bg-surface-muted"
            onClick={() => onPick(mode)}
          >
            <strong className="text-sm">{t(`${s}.${mode}Mode`)}</strong>
            <small className="text-xs text-ink-muted">{t(`${s}.${mode}ModeHint`)}</small>
          </button>
        ))}
      </div>
      <footer className="mt-4 flex justify-end">
        <button type="button" className="rounded border border-line px-3 py-1 text-sm" onClick={onCancel}>
          {t(`${s}.cancel`)}
        </button>
      </footer>
    </dialog>
  );
}
