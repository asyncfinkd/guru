import { type ProductCardCandidates, type ProductDemand, type SemanticsPreview, unwrap } from "@guru/api-client";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button } from "../../components/ui";
import { api, errorMessage, isSpreadsheet, spreadsheetRows } from "../../lib/api";
import { useInvalidateProject } from "../../lib/autosave";
import { csvRows, keywordsCsv, productCardKeywordsFileName } from "../starting-point/keyword-csv";
import { ImportDialog, KeywordRow } from "../starting-point/keywords";
import { METRICS_FILES } from "./product-demand-import";

const ck = "analytics.productDemand.card";
const kw = "startingPoint.keywords";

function download(name: string, text: string) {
  const url = URL.createObjectURL(new Blob(["﻿", text], { type: "text/csv;charset=utf-8" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  URL.revokeObjectURL(url);
}

type Pending = { rows: string[][]; preview: SemanticsPreview };

/**
 * «Кандидаты из карточки · Gate 1» (legacy «Фундамент ключевых слов (середина)»; docs/domain/01-gates-0-2.md
 * «Кандидаты из карточки»): phrases from the «Карточка товара» texts, edited like the Gate 0 list.
 */
export function CardCandidates({
  projectId,
  product,
  card,
  run,
}: {
  projectId: string;
  product: { id: string; name: string };
  card: ProductCardCandidates;
  run: (task: () => Promise<ProductDemand>) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const invalidate = useInvalidateProject(projectId);
  const file = useRef<HTMLInputElement>(null);
  const [focusId, setFocusId] = useState<string | null>(null);
  const [pending, setPending] = useState<Pending | null>(null);
  const [error, setError] = useState<unknown>(null);
  const path = { params: { path: { id: projectId, product_id: product.id } } };
  const base = "/api/projects/{id}/products/{product_id}/demand/card";

  const act = async (request: () => Promise<unknown>) => {
    setError(null);
    try {
      await request();
    } catch (e) {
      setError(e);
    }
    await invalidate();
  };
  const onFile = async (f: File | undefined) => {
    if (!f) return;
    setError(null);
    try {
      const rows = isSpreadsheet(f) ? await spreadsheetRows(f) : csvRows(await f.text());
      const preview = await unwrap(
        api.POST("/api/projects/{id}/site-audit/semantics/import/preview", {
          params: { path: { id: projectId } },
          body: { rows },
        }),
      );
      if (!preview.count) window.alert(t(`${ck}.emptyFile`));
      else setPending({ rows, preview });
    } catch (e) {
      setError(e);
    }
  };

  return (
    <div id="product-card-candidates">
      <details className="rounded-lg border border-line">
        <summary className="cursor-pointer px-3 py-2 font-medium">{t(`${ck}.summary`)}</summary>
        <section className="flex flex-col gap-3 border-t border-line p-3">
          <div>
            <strong className="text-sm">{t(`${ck}.title`)}</strong>
            <p className="mt-1 text-xs text-ink-muted">{t(`${ck}.hint`)}</p>
          </div>
          <p className="flex flex-wrap gap-3 text-xs text-ink-muted">
            <span>{t(`${kw}.total`, { count: card.total })}</span>
            <span>{t(`${kw}.confirmed`, { count: card.confirmed })}</span>
            <small>{t(`${ck}.scope`)}</small>
          </p>
          <div className="flex flex-wrap items-center gap-2">
            <Button
              variant="secondary"
              className="!h-8"
              disabled={!card.can_generate}
              onClick={() => void run(() => unwrap(api.POST(`${base}/generate`, path)))}
            >
              {t(`${kw}.generate`)}
            </Button>
            <Button
              variant="secondary"
              className="!h-8"
              onClick={() =>
                void act(async () => {
                  const row = await unwrap(api.POST(base, path));
                  setFocusId(row.id);
                })
              }
            >
              {t(`${kw}.add`)}
            </Button>
            <Button
              variant="secondary"
              className="!h-8"
              onClick={() =>
                download(productCardKeywordsFileName(product.name, product.id), keywordsCsv(card.keywords))
              }
            >
              {t(`${kw}.export`)}
            </Button>
            <Button variant="secondary" className="!h-8" onClick={() => file.current?.click()}>
              {t(`${ck}.import`)}
            </Button>
            <input
              ref={file}
              type="file"
              accept={METRICS_FILES}
              hidden
              onChange={(e) => {
                void onFile(e.target.files?.[0]);
                e.target.value = "";
              }}
            />
            {card.last_generation_added != null && (
              <small className="text-xs text-ink-muted">
                {t(`${kw}.lastRun`, { count: card.last_generation_added })}
              </small>
            )}
          </div>
          {!card.can_generate && <p className="text-sm text-ink-muted">{t(`${ck}.noSources`)}</p>}
          {error != null && <Alert>{errorMessage(error, t("errors.generic"))}</Alert>}
          {card.keywords.length ? (
            <ul className="flex flex-col gap-2">
              {card.keywords.map((k) => (
                <KeywordRow
                  key={k.id}
                  projectId={projectId}
                  product={product}
                  keyword={k}
                  autoFocus={k.id === focusId}
                  onAction={(request) => void act(request)}
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-ink-faint">{t(`${kw}.none`)}</p>
          )}
        </section>
      </details>
      {pending && (
        <ImportDialog
          eyebrow={t(`${ck}.import`)}
          title={t(`${ck}.importTitle`, { count: pending.preview.count })}
          guruFormat={pending.preview.guru_format}
          note={t(`${ck}.importNote`, { name: product.name })}
          replaceHint={t(`${ck}.replaceModeHint`)}
          onCancel={() => setPending(null)}
          onApply={(mode) => {
            const rows = pending.rows;
            setPending(null);
            void run(() => unwrap(api.POST(`${base}/import`, { ...path, body: { mode, rows } })));
          }}
        />
      )}
    </div>
  );
}
