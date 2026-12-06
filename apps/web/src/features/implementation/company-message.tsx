import { type CompanyMessage, type MessageStage, type MessageStageView, unwrap } from "@guru/api-client";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { type FormEvent, type KeyboardEvent, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { StatusPill } from "../starting-point/status-pill";
import { companyMessageQuery } from "./message-query";

const k = "implementation.message";
const linkCls = "text-xs font-medium underline underline-offset-2";

/** «Методологическая основа»: the references the live block lists, in its order. */
const METHODS = [
  ["kotler", "https://www.pearson.com/en-us/subject-catalog/p/marketing-management/P200000010451/9780138277505"],
  ["fiveA", "https://www.wiley.com/en-us/marketing-4.0-moving-from-traditional-to-digital-p-9781119341147"],
  ["christensen", "https://www.christenseninstitute.org/theory/jobs-to-be-done/"],
  ["jung", "https://www.loc.gov/exhibits/red-book-of-carl-jung/jungs-cultural-legacy.html"],
  ["bernays", "https://www.gutenberg.org/files/61364/61364-h/61364-h.htm"],
  ["apple", "https://stevejobsarchive.com/artifact/the-apple-marketing-philosophy"],
] as const;

type Editing = { stage: MessageStage; variant: number } | null;

/**
 * «Что мы доносим до клиента · Компания» (docs/domain/02-gates-3-5.md «Что мы доносим до клиента · Компания»):
 * three stages, each a carousel of three variants with «Выбрать» / «Редактировать»; «Выбрано N из 3».
 */
export function CompanyMessageBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const query = useQuery(companyMessageQuery(projectId));
  const [editing, setEditing] = useState<Editing>(null);
  const data = query.data;

  return (
    <details open id="g4-company-message" className="rounded-xl border border-line bg-surface">
      <summary className="flex cursor-pointer flex-wrap items-center gap-2 px-5 py-4">
        <span className="text-sm font-medium">{t(`${k}.title`)}</span>
        {data && <StatusPill status={data.status} label={t(`${k}.label.${data.label}`)} />}
        {data && <span className="ml-auto text-xs text-ink-muted">{t(`${k}.progress`, { n: data.chosen })}</span>}
      </summary>
      <div className="flex flex-col gap-5 border-t border-line px-5 py-4 text-sm">
        {query.isPending && <Skeleton className="h-40" />}
        {query.isError && <Alert>{errorMessage(query.error, t("errors.generic"))}</Alert>}
        {data && (
          <>
            <Logic />
            <section aria-label={t(`${k}.final`)} className="flex flex-col gap-4">
              <h3 className="text-base font-semibold">{t(`${k}.final`)}</h3>
              {!data.offer_ready && (
                <section aria-label={t(`${k}.sources`)}>
                  <strong>{t(`${k}.sources`)}</strong>
                  <p className="mt-1 text-ink-muted">
                    {t(`${k}.needOffer`)}{" "}
                    <Link
                      to="/projects/$projectId/gates/$gateSlug"
                      params={{ projectId, gateSlug: "starting-point" }}
                      hash="gate0-block-offer"
                      className={linkCls}
                    >
                      {t(`${k}.offerLink`)}
                    </Link>
                  </p>
                </section>
              )}
              {data.stages.map((stage, i) => (
                <Stage
                  key={stage.stage}
                  projectId={projectId}
                  number={i + 1}
                  view={stage}
                  editing={editing?.stage === stage.stage ? editing.variant : null}
                  setEditing={setEditing}
                />
              ))}
            </section>
          </>
        )}
      </div>
    </details>
  );
}

/** «Логика формирования + Проверка и источники»: only «Методологическая основа» is ported so far. */
function Logic() {
  const { t } = useTranslation();
  return (
    <details className="rounded-lg border border-line">
      <summary className="cursor-pointer px-4 py-3 font-medium">{t(`${k}.logic`)}</summary>
      <div className="border-t border-line px-4 py-3">
        <details>
          <summary className="cursor-pointer font-medium">{t(`${k}.methods`)}</summary>
          <ul className="mt-3 flex flex-col gap-3">
            {METHODS.map(([key, href]) => (
              <li key={key}>
                <strong>{t(`${k}.method.${key}.title`)}</strong>
                <p className="text-ink-muted">{t(`${k}.method.${key}.text`)}</p>
                <a href={href} target="_blank" rel="noopener noreferrer" className={linkCls}>
                  {t(`${k}.method.${key}.link`)} ↗
                </a>
              </li>
            ))}
          </ul>
        </details>
      </div>
    </details>
  );
}

function Stage({
  projectId,
  number,
  view,
  editing,
  setEditing,
}: {
  projectId: string;
  number: number;
  view: MessageStageView;
  editing: number | null;
  setEditing: (e: Editing) => void;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const s = `${k}.stages.${view.stage}`;
  const title = t(`${s}.title`);
  const selected = view.selected ?? null;
  const [active, setActive] = useState(selected ?? 1);
  const move = (next: number) => setActive(Math.max(0, Math.min(2, next)));
  const choose = useMutation({
    mutationFn: (variant: number | null) =>
      unwrap(
        api.PUT("/api/projects/{id}/implementation/message/choice", {
          params: { path: { id: projectId } },
          body: { stage: view.stage, variant },
        }),
      ),
    onSuccess: (next: CompanyMessage) => qc.setQueryData(companyMessageQuery(projectId).queryKey, next),
  });
  const published = selected !== null ? view.variants[selected]?.text : "";
  const onKey = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.target !== e.currentTarget) return;
    const next = { ArrowLeft: active - 1, ArrowRight: active + 1, Home: 0, End: 2 }[e.key];
    if (next === undefined) return;
    e.preventDefault();
    move(next);
  };

  return (
    <section id={`g4-company-message-${view.stage}`} className="flex flex-col gap-3 rounded-lg border border-line p-4">
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <small className="text-xs text-ink-muted">{t(`${k}.stageNumber`, { n: number })}</small>
          <h4 className="font-semibold">{title}</h4>
          <p className="text-ink-muted">{t(`${s}.purpose`)}</p>
        </div>
        <div className="flex items-center gap-2">
          <span role="status" className="text-xs text-ink-muted">
            {selected !== null ? t(`${k}.choice.picked`, { n: selected + 1 }) : t(`${k}.choice.none`)}
          </span>
          <Button
            variant="secondary"
            className="h-8 px-3"
            aria-label={t(`${k}.prev`, { stage: title })}
            disabled={active === 0}
            onClick={() => move(active - 1)}
          >
            ‹
          </Button>
          <Button
            variant="secondary"
            className="h-8 px-3"
            aria-label={t(`${k}.next`, { stage: title })}
            disabled={active === 2}
            onClick={() => move(active + 1)}
          >
            ›
          </Button>
        </div>
      </header>
      <div>
        {published ? (
          <>
            <strong>{t(`${k}.published`)}</strong>
            <p className="mt-1 whitespace-pre-wrap">{published}</p>
          </>
        ) : (
          <strong>{t(`${k}.notPublished`)}</strong>
        )}
      </div>
      <div
        tabIndex={0}
        role="region"
        aria-roledescription={t(`${k}.carouselRole`)}
        aria-label={t(`${k}.carousel`, { stage: title })}
        onKeyDown={onKey}
        className="grid grid-cols-1 gap-3 rounded-lg md:grid-cols-3"
      >
        {view.variants.map((line, i) => {
          const hidden = i !== active;
          const picked = selected === i;
          return (
            <article
              key={i}
              aria-hidden={hidden}
              inert={hidden}
              className={`flex flex-col gap-2 rounded-lg border p-3 ${picked ? "border-status-ready/60" : "border-line"} ${hidden ? "hidden opacity-50 md:flex" : ""}`}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs font-medium">
                  {t(`${k}.card`, { n: i + 1, label: t(`${s}.variants.${i}`) })}
                </span>
                <small className="text-xs text-ink-muted">
                  {picked ? t(`${k}.cardStatus.picked`) : t(`${k}.cardStatus.variant`)}
                </small>
              </div>
              <p className={line.text ? "" : "text-ink-muted"}>{line.excerpt || t(`${k}.empty`)}</p>
              <footer className="mt-auto flex flex-wrap gap-2">
                <Button
                  aria-pressed={picked}
                  disabled={!line.text || choose.isPending}
                  onClick={() => choose.mutate(picked ? null : i)}
                >
                  {picked ? t(`${k}.unselect`) : t(`${k}.select`)}
                </Button>
                <Button variant="secondary" onClick={() => setEditing({ stage: view.stage, variant: i })}>
                  {t(`${k}.edit`)}
                </Button>
              </footer>
            </article>
          );
        })}
      </div>
      {choose.isError && <Alert>{errorMessage(choose.error, t("errors.generic"))}</Alert>}
      <div className="flex flex-wrap items-center gap-3 text-xs text-ink-muted">
        <strong aria-live="polite">{t(`${k}.count`, { n: active + 1 })}</strong>
        <div className="flex gap-1">
          {[0, 1, 2].map((i) => (
            <button
              key={i}
              type="button"
              aria-pressed={i === active}
              aria-label={t(`${k}.dot`, { n: i + 1, stage: title })}
              onClick={() => move(i)}
              className={`h-2.5 w-2.5 rounded-full ${i === active ? "bg-ink" : "bg-line"}`}
            />
          ))}
        </div>
        <span>{t(`${k}.swipe`)}</span>
      </div>
      {editing !== null && (
        <VariantEditor
          key={editing}
          projectId={projectId}
          stage={view.stage}
          variant={editing}
          initial={view.variants[editing]?.text ?? ""}
          close={() => setEditing(null)}
        />
      )}
    </section>
  );
}

function VariantEditor({
  projectId,
  stage,
  variant,
  initial,
  close,
}: {
  projectId: string;
  stage: MessageStage;
  variant: number;
  initial: string;
  close: () => void;
}) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const [text, setText] = useState(initial);
  const save = useMutation({
    mutationFn: () =>
      unwrap(
        api.PUT("/api/projects/{id}/implementation/message/variant", {
          params: { path: { id: projectId } },
          body: { stage, variant, text },
        }),
      ),
    onSuccess: (next: CompanyMessage) => {
      qc.setQueryData(companyMessageQuery(projectId).queryKey, next);
      close();
    },
  });
  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (text.trim()) save.mutate();
  };
  return (
    <form onSubmit={submit} className="flex flex-col gap-2 rounded-lg border border-line p-3">
      <label className="flex flex-col gap-1">
        <span className="text-xs font-medium">{t(`${k}.editor.text`)}</span>
        <textarea
          name="message"
          required
          maxLength={240}
          rows={3}
          autoFocus
          value={text}
          onChange={(e) => setText(e.target.value)}
          className="rounded-lg border border-line bg-surface px-3 py-2 text-sm"
        />
      </label>
      {save.isError && <Alert>{errorMessage(save.error, t("errors.generic"))}</Alert>}
      <div className="flex flex-wrap items-center gap-2">
        <Button type="submit" disabled={save.isPending}>
          {t(`${k}.editor.apply`)}
        </Button>
        <Button variant="secondary" onClick={close}>
          {t(`${k}.editor.close`)}
        </Button>
        <small className="text-xs text-ink-muted">{t(`${k}.editor.length`, { n: text.length })}</small>
      </div>
    </form>
  );
}
