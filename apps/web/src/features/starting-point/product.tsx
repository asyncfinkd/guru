import { ApiError, type Product, type ProductJtbd, unwrap } from "@guru/api-client";
import { useQuery } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button, TextAreaField } from "../../components/ui";
import { api, errorMessage, jtbdQuery } from "../../lib/api";
import { isConflict, orNull, useInvalidateProject, useSerial } from "../../lib/autosave";
import { fieldError } from "./field-error";
import { SegmentationSkeleton } from "./skeletons";

const PARTS = ["situation", "desired_action", "result"] as const;
type PartKey = (typeof PARTS)[number];
type Draft = Record<PartKey, string>;
const MAX_JTBD = 4;

const toDraft = (j: ProductJtbd): Draft => ({
  situation: j.situation ?? "",
  desired_action: j.desired_action ?? "",
  result: j.result ?? "",
});

/** Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга» for the selected product (docs/domain/01-gates-0-2.md). */
export function ProductBlock({ projectId, product }: { projectId: string; product: Product }) {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-6">
      <JtbdSection key={product.id} projectId={projectId} productId={product.id} />
      <p className="text-xs text-ink-faint">{t("startingPoint.product.more")}</p>
    </div>
  );
}

function JtbdSection({ projectId, productId }: { projectId: string; productId: string }) {
  const { t } = useTranslation();
  const list = useQuery(jtbdQuery(projectId, productId));
  const invalidate = useInvalidateProject(projectId);
  const [actionError, setActionError] = useState<unknown>(null);
  if (list.isError) return <Alert>{errorMessage(list.error, t("errors.generic"))}</Alert>;
  if (!list.data) return <SegmentationSkeleton />;
  const items = list.data;
  const act = async (request: () => Promise<unknown>) => {
    setActionError(null);
    try {
      await request();
    } catch (err) {
      setActionError(err);
    }
    await invalidate();
  };

  return (
    <section className="flex flex-col gap-3">
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <div>
          <strong className="text-sm">{t("startingPoint.product.jtbd.title")}</strong>
          <p className="text-xs text-ink-muted">{t("startingPoint.product.jtbd.hint")}</p>
        </div>
        <small className="text-xs text-ink-muted">
          {t("startingPoint.product.jtbd.count", { count: items.length, max: MAX_JTBD })}
        </small>
      </div>
      {items.map((j) => (
        <JtbdEntry
          key={j.id}
          projectId={projectId}
          jtbd={j}
          onRemove={() =>
            void act(() =>
              api.DELETE("/api/projects/{id}/jtbd/{jtbd_id}", { params: { path: { id: projectId, jtbd_id: j.id } } }),
            )
          }
        />
      ))}
      {!!actionError && <Alert>{errorMessage(actionError, t("errors.generic"))}</Alert>}
      <div>
        {items.length < MAX_JTBD ? (
          <Button
            variant="secondary"
            onClick={() =>
              void act(() =>
                unwrap(
                  api.POST("/api/projects/{id}/products/{product_id}/jtbd", {
                    params: { path: { id: projectId, product_id: productId } },
                  }),
                ),
              )
            }
          >
            {t("startingPoint.product.jtbd.add")}
          </Button>
        ) : (
          <small className="text-xs text-ink-muted">{t("startingPoint.product.jtbd.limit")}</small>
        )}
      </div>
    </section>
  );
}

function JtbdEntry({ projectId, jtbd, onRemove }: { projectId: string; jtbd: ProductJtbd; onRemove: () => void }) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [draft, setDraft] = useState<Draft>(() => toDraft(jtbd));
  const [error, setError] = useState<unknown>(null);
  const [sentence, setSentence] = useState(jtbd.sentence);
  const latest = useRef(jtbd);
  if (jtbd.version > latest.current.version) latest.current = jtbd;
  const saved = useRef<Draft>(toDraft(jtbd));

  const save = (next: Draft) => {
    if (PARTS.every((p) => next[p] === saved.current[p])) return;
    void serial(async () => {
      setError(null);
      try {
        const current = latest.current;
        const result = await unwrap(
          api.PATCH("/api/projects/{id}/jtbd/{jtbd_id}", {
            params: { path: { id: projectId, jtbd_id: current.id }, header: { "If-Match": String(current.version) } },
            body: Object.fromEntries(PARTS.map((p) => [p, orNull(next[p])])),
          }),
        );
        latest.current = result;
        saved.current = next;
        setSentence(result.sentence);
      } catch (err) {
        if (isConflict(err) && err instanceof ApiError) {
          const current = (err.body?.error.details as { current?: ProductJtbd } | undefined)?.current;
          if (current) {
            latest.current = current;
            saved.current = toDraft(current);
            setDraft(toDraft(current));
            setSentence(current.sentence);
          }
        }
        setError(err);
      }
      await invalidate();
    });
  };

  return (
    <article className="relative flex flex-col gap-4 rounded-lg border border-line p-4">
      <Button
        variant="ghost"
        className="!absolute top-2 right-2 !h-7 !px-2"
        aria-label={t("startingPoint.product.jtbd.remove")}
        onClick={onRemove}
      >
        ×
      </Button>
      {isConflict(error) && <Alert>{t("startingPoint.product.jtbd.conflict")}</Alert>}
      {PARTS.map((p) => (
        <TextAreaField
          key={p}
          rows={2}
          label={t(`startingPoint.product.jtbd.fields.${p}`)}
          hint={t(`startingPoint.product.jtbd.hints.${p}`)}
          placeholder={t(`startingPoint.product.jtbd.placeholders.${p}`)}
          value={draft[p]}
          error={fieldError(error, p)}
          onChange={(e) => setDraft({ ...draft, [p]: e.target.value })}
          onBlur={() => save(draft)}
        />
      ))}
      <div className="flex flex-col gap-1 rounded-md bg-canvas p-3">
        <small className="text-xs text-ink-muted">{t("startingPoint.product.jtbd.sentence")}</small>
        <small className="text-xs text-ink-faint">{t("startingPoint.product.jtbd.template")}</small>
        <span className="text-xs text-ink-faint">{t("startingPoint.product.jtbd.example")}</span>
        <strong className="text-sm">{sentence}</strong>
      </div>
    </article>
  );
}
