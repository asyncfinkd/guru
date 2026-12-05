import { ApiError, type Keyword, type KeywordFoundation, unwrap } from "@guru/api-client";
import { useQuery } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button, useAutoGrow } from "../../components/ui";
import { api, errorMessage, keywordsQuery, projectQuery } from "../../lib/api";
import { isConflict, useInvalidateProject, useSerial } from "../../lib/autosave";
import { fieldError } from "./field-error";
import { keywordsCsv, keywordsFileName, type ParsedKeywords, parseKeywordCsv } from "./keyword-csv";
import { SegmentationSkeleton } from "./skeletons";

function download(name: string, text: string) {
  const url = URL.createObjectURL(new Blob(["\uFEFF", text], { type: "text/csv;charset=utf-8" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  URL.revokeObjectURL(url);
}

/** Gate 0 «Фундамент ключевых слов · Компания» (docs/domain/01-gates-0-2.md). */
export function KeywordFoundationBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const foundation = useQuery(keywordsQuery(projectId));
  const project = useQuery(projectQuery(projectId));
  const invalidate = useInvalidateProject(projectId);
  const [actionError, setActionError] = useState<unknown>(null);
  const [pending, setPending] = useState<{ parsed: ParsedKeywords; fileName: string } | null>(null);
  const [focusId, setFocusId] = useState<string | null>(null);
  const file = useRef<HTMLInputElement>(null);
  if (foundation.isError) return <Alert>{errorMessage(foundation.error, t("errors.generic"))}</Alert>;
  if (!foundation.data) return <SegmentationSkeleton />;
  const data: KeywordFoundation = foundation.data;

  const act = async (request: () => Promise<unknown>) => {
    setActionError(null);
    try {
      await request();
    } catch (err) {
      setActionError(err);
    }
    await invalidate();
  };
  const path = { params: { path: { id: projectId } } };

  const onFile = async (f: File | undefined) => {
    if (!f) return;
    setActionError(null);
    if (!/\.csv$/iu.test(f.name)) {
      window.alert(t("startingPoint.keywords.csvOnly"));
      return;
    }
    const parsed = parseKeywordCsv(await f.text());
    if (!parsed.entries.length) {
      window.alert(t("startingPoint.keywords.emptyFile"));
      return;
    }
    setPending({ parsed, fileName: f.name });
  };
  const applyImport = (mode: "add" | "replace") => {
    if (!pending) return;
    if (
      mode === "replace" &&
      data.confirmed &&
      !window.confirm(t("startingPoint.keywords.replaceConfirm", { count: data.confirmed }))
    )
      return;
    const entries = pending.parsed.entries.map((e) => ({ value: e.value, source: e.source ?? null, status: e.status ?? null }));
    setPending(null);
    void act(() => unwrap(api.POST("/api/projects/{id}/keywords/import", { ...path, body: { mode, entries } })));
  };

  return (
    <div className="flex flex-col gap-4">
      <p className="text-sm text-ink-muted">{t("startingPoint.keywords.lead")}</p>
      <div>
        <strong className="text-sm">{t("startingPoint.keywords.scope")}</strong>
      </div>
      <div>
        <strong className="text-sm">{t("startingPoint.keywords.title")}</strong>
        <p className="mt-1 text-xs text-ink-muted">{t("startingPoint.keywords.hint")}</p>
      </div>
      <p className="flex flex-wrap gap-3 text-xs text-ink-muted">
        <span>{t("startingPoint.keywords.total", { count: data.total })}</span>
        <span>{t("startingPoint.keywords.confirmed", { count: data.confirmed })}</span>
        <span>{t("startingPoint.keywords.scope")}</span>
      </p>
      <div className="flex flex-wrap items-center gap-2">
        <Button
          variant="secondary"
          className="!h-8"
          disabled={!data.can_generate}
          onClick={() => void act(() => unwrap(api.POST("/api/projects/{id}/keywords/generate", path)))}
        >
          {t("startingPoint.keywords.generate")}
        </Button>
        <Button
          variant="secondary"
          className="!h-8"
          onClick={() =>
            void act(async () => {
              const row = await unwrap(api.POST("/api/projects/{id}/keywords", path));
              setFocusId(row.id);
            })
          }
        >
          {t("startingPoint.keywords.add")}
        </Button>
        <Button
          variant="secondary"
          className="!h-8"
          onClick={() => download(keywordsFileName(project.data?.name ?? "", projectId), keywordsCsv(data.keywords))}
        >
          {t("startingPoint.keywords.export")}
        </Button>
        <Button variant="secondary" className="!h-8" onClick={() => file.current?.click()}>
          {t("startingPoint.keywords.import")}
        </Button>
        <input
          ref={file}
          type="file"
          accept=".csv,text/csv"
          hidden
          onChange={(e) => {
            void onFile(e.target.files?.[0]);
            e.target.value = "";
          }}
        />
        {data.last_generation_added != null && (
          <small className="text-xs text-ink-muted">
            {t("startingPoint.keywords.lastRun", { count: data.last_generation_added })}
          </small>
        )}
      </div>
      {!data.can_generate && <p className="text-sm text-ink-muted">{t("startingPoint.keywords.noStrategy")}</p>}
      {!!actionError && <Alert>{errorMessage(actionError, t("errors.generic"))}</Alert>}
      {data.keywords.length ? (
        <ul className="flex flex-col gap-2">
          {data.keywords.map((k) => (
            <KeywordRow
              key={k.id}
              projectId={projectId}
              keyword={k}
              autoFocus={k.id === focusId}
              onAction={(request) => void act(request)}
            />
          ))}
        </ul>
      ) : (
        <p className="text-sm text-ink-faint">{t("startingPoint.keywords.none")}</p>
      )}
      {pending && <ImportDialog pending={pending} onCancel={() => setPending(null)} onApply={applyImport} />}
    </div>
  );
}

function ImportDialog({
  pending,
  onCancel,
  onApply,
}: {
  pending: { parsed: ParsedKeywords; fileName: string };
  onCancel: () => void;
  onApply: (mode: "add" | "replace") => void;
}) {
  const { t } = useTranslation();
  return (
    <dialog
      ref={(el) => {
        if (el && !el.open) el.showModal();
      }}
      onCancel={onCancel}
      aria-labelledby="keyword-import-title"
      className="m-auto max-w-lg rounded-xl border border-line bg-surface p-6 text-ink backdrop:bg-black/30"
    >
      <p className="text-xs font-medium text-ink-muted">{t("startingPoint.keywords.import")}</p>
      <h2 id="keyword-import-title" className="mt-1 text-base font-semibold">
        {t("startingPoint.keywords.importTitle", { count: pending.parsed.entries.length })}
      </h2>
      <p className="mt-3 text-sm">
        {pending.parsed.format === "guru" ? t("startingPoint.keywords.formatGuru") : t("startingPoint.keywords.formatExternal")}
      </p>
      <p className="mt-1 text-xs text-ink-muted">{t("startingPoint.keywords.importNote", { file: pending.fileName })}</p>
      <div className="mt-4 flex flex-col gap-2">
        {(["add", "replace"] as const).map((mode) => (
          <button
            key={mode}
            type="button"
            onClick={() => onApply(mode)}
            className="flex flex-col items-start gap-1 rounded-lg border border-line px-4 py-3 text-left hover:bg-canvas"
          >
            <strong className="text-sm">{t(`startingPoint.keywords.${mode}Mode`)}</strong>
            <small className="text-xs text-ink-muted">{t(`startingPoint.keywords.${mode}ModeHint`)}</small>
          </button>
        ))}
      </div>
      <div className="mt-4 flex justify-end">
        <Button variant="ghost" onClick={onCancel}>
          {t("startingPoint.keywords.cancel")}
        </Button>
      </div>
    </dialog>
  );
}

function KeywordRow({
  projectId,
  keyword,
  autoFocus,
  onAction,
}: {
  projectId: string;
  keyword: Keyword;
  autoFocus: boolean;
  onAction: (request: () => Promise<unknown>) => void;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [value, setValue] = useState(keyword.value);
  const phraseRef = useRef<HTMLTextAreaElement>(null);
  useAutoGrow(phraseRef, value);
  const [error, setError] = useState<unknown>(null);
  const latest = useRef(keyword);
  if (keyword.version > latest.current.version) latest.current = keyword;
  const saved = useRef(keyword.value);
  const path = { params: { path: { id: projectId, keyword_id: keyword.id } } };
  const draft = keyword.status !== "confirmed";

  const save = () => {
    const next = value;
    if (next === saved.current) return;
    void serial(async () => {
      setError(null);
      try {
        const current = latest.current;
        latest.current = await unwrap(
          api.PATCH("/api/projects/{id}/keywords/{keyword_id}", {
            params: { ...path.params, header: { "If-Match": String(current.version) } },
            body: { value: next },
          }),
        );
        saved.current = next;
      } catch (err) {
        if (isConflict(err) && err instanceof ApiError) {
          const current = (err.body?.error.details as { current?: Keyword } | undefined)?.current;
          if (current) {
            latest.current = current;
            saved.current = current.value;
            setValue(current.value);
          }
        }
        setError(err);
      }
      await invalidate();
    });
  };

  return (
    <li className={`flex flex-col gap-1 rounded-lg border px-3 py-2 ${draft ? "border-dashed border-line" : "border-line"}`}>
      <div className="flex flex-wrap items-center gap-2">
        <textarea
          ref={phraseRef}
          rows={1}
          // Focus the row just added by «+ Добавить вручную».
          autoFocus={autoFocus}
          aria-label={t("startingPoint.keywords.phrase")}
          placeholder={t("startingPoint.keywords.placeholder")}
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onBlur={save}
          className="min-w-48 flex-1 resize-none overflow-hidden rounded-md border border-line bg-surface px-2 py-1 text-sm"
        />
        <span className="text-xs text-ink-muted">{t(`startingPoint.keywords.sources.${keyword.source}`)}</span>
        <span className={`text-xs ${draft ? "text-status-work" : "text-status-ready"}`}>
          {draft ? t("startingPoint.keywords.draft") : t("startingPoint.keywords.confirmedStatus")}
        </span>
        {draft && (
          <Button
            variant="secondary"
            className="!h-7 !px-2 text-xs"
            onClick={() => onAction(() => unwrap(api.POST("/api/projects/{id}/keywords/{keyword_id}/confirm", path)))}
          >
            {t("startingPoint.keywords.confirm")}
          </Button>
        )}
        <Button
          variant="ghost"
          className="!h-7 !px-2"
          aria-label={t("startingPoint.keywords.remove")}
          onClick={() => onAction(() => api.DELETE("/api/projects/{id}/keywords/{keyword_id}", path))}
        >
          ×
        </Button>
      </div>
      {keyword.stale && <small className="text-xs text-status-problem">{t("startingPoint.keywords.stale")}</small>}
      {!!fieldError(error, "value") && <small className="text-xs text-status-problem">{fieldError(error, "value")}</small>}
      {isConflict(error) && <small className="text-xs text-status-problem">{t("startingPoint.keywords.conflict")}</small>}
    </li>
  );
}
