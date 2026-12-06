import {
  type TrafficStepResult,
  type WebmasterPage,
  type WebmasterService,
  type WebmasterStep,
  unwrap,
} from "@guru/api-client";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";

import { Alert } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { trafficReadinessQuery } from "./traffic-query";
import { Pill } from "./traffic-ui";
import { webmasterHistory, webmasterMarker, webmasterStateKey, webmasterStepView } from "./webmaster-view";

const k = "traffic.webmaster";
const WEBMASTER_URL = "https://webmaster.yandex.ru/";
const btn = "rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
const link = "text-xs font-medium underline underline-offset-2";

/**
 * «Яндекс Вебмастер · Компания» (docs/domain/01-gates-0-2.md; legacy `gate2-webmaster-unified.js`): three sections,
 * 1.1 / 1.2 confirmed by the user's observation in the service; the API connection and the automatic checks of
 * 2.1, 2.2, 3.4 are not ported, so their buttons stay disabled as on live without a connection.
 */
export function WebmasterBlock({ projectId, service }: { projectId: string; service: WebmasterService }) {
  const { t } = useTranslation();
  const qc = useQueryClient();
  const notNeeded = service.status === "not_needed";
  const mark = useMutation({
    mutationFn: ({ step, result }: { step: string; result: TrafficStepResult | null }) =>
      unwrap(
        api.PUT("/api/projects/{id}/traffic-readiness/webmaster/steps/{step_id}", {
          params: { path: { id: projectId, step_id: step } },
          body: { result },
        }),
      ),
    onSuccess: (next) => qc.setQueryData(trafficReadinessQuery(projectId).queryKey, next),
  });

  return (
    <details
      id="g2-company-webmaster"
      className={`rounded-xl border border-line bg-surface ${notNeeded ? "opacity-70" : ""}`}
    >
      <summary className="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4">
        <span className="flex min-w-0 flex-1 flex-col gap-1">
          <span className="flex flex-wrap items-center gap-2">
            <span className="text-sm font-medium">{t(`${k}.title`)}</span>
            <Pill status={service.status} />
          </span>
          <small className="text-xs text-ink-muted">
            {t(`${k}.steps`, { done: service.done, total: service.total })}
          </small>
          <progress
            className="h-1 w-48 overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink"
            value={service.done}
            max={service.total}
            aria-label={t("traffic.progress")}
          />
        </span>
        <span className="flex flex-wrap items-center gap-3">
          <small className="text-xs text-ink-muted" aria-live="polite">
            {t(`${k}.connection.unchecked`)}
          </small>
          <button type="button" disabled title={t(`${k}.connection.unavailable`)} className={btn}>
            {t(`${k}.connection.connect`)}
          </button>
          <a href={WEBMASTER_URL} target="_blank" rel="noopener noreferrer" className={link}>
            {t("traffic.openService")}
          </a>
        </span>
      </summary>
      <div className="flex flex-col gap-4 border-t border-line px-5 py-4">
        <Connection />
        {mark.isError && <Alert>{errorMessage(mark.error, t("errors.generic"))}</Alert>}
        {service.sections.map((section) => (
          <details key={section.number} open={section.number === "1"} className="rounded-lg border border-line">
            <summary className="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-4 py-3">
              <h4 className="text-sm font-semibold">
                {section.number}. {t(`${k}.sections.${section.number}`)}
              </h4>
              <span className="flex items-center gap-2">
                <small className="text-xs text-ink-muted">
                  {t("traffic.sectionSteps", { count: section.total, done: section.done })}
                </small>
                <Pill status={section.status} />
              </span>
            </summary>
            <ol className="flex flex-col gap-2 border-t border-line px-4 py-3">
              {section.steps.map((step) => (
                <StepItem
                  key={step.id}
                  projectId={projectId}
                  service={service}
                  step={step}
                  busy={mark.isPending}
                  onMark={(result) => mark.mutate({ step: step.id, result })}
                />
              ))}
            </ol>
          </details>
        ))}
        {!notNeeded && (
          <div>
            <Link
              to="/projects/$projectId/gates/$gateSlug"
              params={{ projectId, gateSlug: "evaluation" }}
              className="inline-block rounded-lg border border-line px-3 py-1.5 text-sm"
            >
              {t(`${k}.monitoring`)}
            </Link>
          </div>
        )}
      </div>
    </details>
  );
}

/** «Подключение Яндекс Вебмастера» without a connection (the OAuth connection is not ported). */
function Connection() {
  const { t } = useTranslation();
  const c = `${k}.connection`;
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-line px-4 py-3" aria-labelledby="g2wm-oauth-title">
      <header className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <h4 id="g2wm-oauth-title" className="text-sm font-semibold">
            {t(`${c}.title`)}
          </h4>
          <p className="text-xs text-ink-muted" role="status">
            {t(`${c}.unchecked`)}
          </p>
        </div>
        <button type="button" disabled title={t(`${c}.unavailable`)} className={btn}>
          {t(`${c}.audit`)}
        </button>
      </header>
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-xs">
        <dt className="text-ink-muted">{t(`${c}.yandexId`)}</dt>
        <dd>{t(`${c}.authUnconfirmed`)}</dd>
        <dt className="text-ink-muted">{t(`${c}.siteData`)}</dt>
        <dd>{t(`${c}.accessUnchecked`)}</dd>
      </dl>
      <div className="flex flex-wrap gap-2">
        <button type="button" disabled title={t(`${c}.unavailable`)} className={btn}>
          {t(`${c}.connect`)}
        </button>
        <button type="button" disabled title={t(`${c}.unavailable`)} className={btn}>
          {t(`${c}.check`)}
        </button>
      </div>
    </section>
  );
}

function StepItem({
  projectId,
  service,
  step,
  busy,
  onMark,
}: {
  projectId: string;
  service: WebmasterService;
  step: WebmasterStep;
  busy: boolean;
  onMark: (result: TrafficStepResult | null) => void;
}) {
  const { t } = useTranslation();
  const view = webmasterStepView(step, service);
  const notNeeded = step.state === "not_needed";
  const s = `${k}.step.${step.id}`;
  const pages = step.id === "s21";

  return (
    <li id={`g2-company-webmaster-${step.id}`} className="rounded-lg border border-line px-4 py-3">
      <div className="flex items-start gap-3">
        <span className="w-8 shrink-0 text-xs font-semibold text-ink-muted">{step.number}</span>
        <span className="w-3 shrink-0 text-xs font-semibold" aria-hidden="true">
          {webmasterMarker(step.state)}
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-2">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="text-sm font-medium">{t(`${s}.title`)}</span>
            <span className="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium">
              {t(webmasterStateKey(step.state))}
            </span>
          </div>
          <p className="text-sm text-ink-muted">{t(`${s}.what`)}</p>
          <details className="text-sm">
            <summary className="cursor-pointer text-xs font-medium text-ink-muted">{t("traffic.how")}</summary>
            <div className="mt-2 flex flex-col gap-2">
              {pages ? (
                <ol className="list-decimal pl-5">
                  {(t(`${k}.how.pages`, { returnObjects: true }) as string[]).map((line) => (
                    <li key={line}>{line}</li>
                  ))}
                </ol>
              ) : view.action || !step.manual ? (
                <>
                  <p>{t(`${k}.how.lead`)}</p>
                  <h5 className="text-xs font-medium text-ink-muted">{t(`${k}.how.where`)}</h5>
                  <p>{step.manual ? t(`${s}.instruction`) : t(`${k}.how.autoInstruction`)}</p>
                  <a
                    href={step.manual ? WEBMASTER_URL : "https://www.nic.ru/help/"}
                    target="_blank"
                    rel="noopener noreferrer"
                    className={link}
                  >
                    {t(`${k}.how.openSetting`)}
                  </a>
                  <h5 className="text-xs font-medium text-ink-muted">{t(`${k}.how.reconciliation`)}</h5>
                  <p>{t(`${k}.how.${step.manual ? "manualReconciliation" : "autoReconciliation"}`)}</p>
                </>
              ) : (
                <p>{t(`${s}.instruction`)}</p>
              )}
            </div>
          </details>
          <p className="text-sm">
            <strong>{t(`${k}.current`, { label: t(view.labelKey) })}</strong>
          </p>
          {pages ? (
            <>
              <p className="text-sm">{t(`${k}.pagesLead`)}</p>
              <div>
                <button type="button" disabled title={t(`${k}.checkUnavailable`)} className={btn}>
                  {t(`${k}.check`)}
                </button>
              </div>
            </>
          ) : (
            <p className="text-sm">{t(`${k}.result`, { text: view.factKeys.map((f) => t(f)).join("") })}</p>
          )}
          {!notNeeded && !pages && (
            <>
              {view.action && <p className="text-sm">{t(`${k}.next.${step.manual ? "manual" : "auto"}`)}</p>}
              <div className="flex flex-wrap items-center gap-2">
                {!step.manual && (
                  <button type="button" disabled title={t(`${k}.checkUnavailable`)} className={btn}>
                    {t(`${k}.check`)}
                  </button>
                )}
                {step.manual && (
                  <a href={WEBMASTER_URL} target="_blank" rel="noopener noreferrer" className={link}>
                    {t(`${k}.openWebmaster`)}
                  </a>
                )}
              </div>
              {view.confirm && (
                <div className="flex flex-col items-start gap-2">
                  <p className="text-xs text-ink-muted">{t(`${k}.criterion`, { text: t(`${s}.criterion`) })}</p>
                  <button type="button" disabled={busy} className={btn} onClick={() => onMark("done")}>
                    {t(`${k}.confirm`)}
                  </button>
                </div>
              )}
              {view.reset && (
                <div>
                  <button
                    type="button"
                    disabled={busy || step.state !== "ready"}
                    className={btn}
                    onClick={() => onMark(null)}
                  >
                    {t(`${k}.reset`)}
                  </button>
                </div>
              )}
              {step.manual && (
                <details className="text-sm">
                  <summary className="cursor-pointer text-xs font-medium text-ink-muted">
                    {t(`${k}.observation.title`)}
                  </summary>
                  <p className="mt-2 text-xs text-ink-muted">{t(`${k}.observation.lead`)}</p>
                  <div className="mt-2 flex flex-wrap gap-2">
                    {(["failed", "review"] as const).map((r) => (
                      <button
                        key={r}
                        type="button"
                        aria-pressed={step.result === r}
                        disabled={busy}
                        className={btn}
                        onClick={() => onMark(r)}
                      >
                        {t(`${k}.observation.${r === "failed" ? "failed" : "pending"}`)}
                      </button>
                    ))}
                  </div>
                </details>
              )}
            </>
          )}
          {pages && (
            <details className="text-sm">
              <summary className="cursor-pointer text-xs font-medium text-ink-muted">
                {t(`${k}.success`, { count: 0 })}
              </summary>
            </details>
          )}
          <Details projectId={projectId} step={step} pages={service.unpublished} />
        </div>
      </div>
    </li>
  );
}

/** «Детали проверки, источники и история». */
function Details({ projectId, step, pages }: { projectId: string; step: WebmasterStep; pages: WebmasterPage[] }) {
  const { t } = useTranslation();
  const d = `${k}.details`;
  const pre = <pre className="text-xs break-all whitespace-pre-wrap">{webmasterHistory(step)}</pre>;
  return (
    <details className="text-sm">
      <summary className="cursor-pointer text-xs font-medium text-ink-muted">{t(`${d}.title`)}</summary>
      {step.id === "s21" ? (
        <div className="mt-2 flex flex-col gap-2">
          <p>{t(`${d}.pagesEmpty`)}</p>
          {pre}
          <a
            href="https://yandex.ru/support/webmaster/ru/indexing-options/sitemap"
            target="_blank"
            rel="noopener noreferrer"
            className={link}
          >
            {t(`${d}.sitemap`)}
          </a>
        </div>
      ) : (
        <div className="mt-2 flex flex-col gap-2">
          <p>{t(`${d}.sources`)}</p>
          <p>{t(`${d}.http`)}</p>
          {pages.length > 0 && (
            <details>
              <summary className="cursor-pointer text-xs font-medium text-ink-muted">
                {t(`${d}.unpublished`, { count: pages.length })}
              </summary>
              <div className="mt-2 flex flex-col gap-1">
                {pages.map((p) => (
                  <p key={p.key}>
                    {p.name}{" "}
                    <Link
                      to="/projects/$projectId/gates/$gateSlug"
                      params={{ projectId, gateSlug: "starting-point" }}
                      className={link}
                    >
                      {t(`${d}.openPlatform`)}
                    </Link>
                  </p>
                ))}
                <p>{t(`${d}.unpublishedNote`)}</p>
              </div>
            </details>
          )}
          <p>
            <a
              href="https://yandex.ru/dev/webmaster/doc/ru/"
              target="_blank"
              rel="noopener noreferrer"
              className={link}
            >
              {t(`${d}.api`)}
            </a>
            {" · "}
            <a href="https://help-ru.tilda.cc/search-engine" target="_blank" rel="noopener noreferrer" className={link}>
              {t(`${d}.tilda`)}
            </a>
          </p>
          <p>{t(`${d}.history`)}</p>
          {pre}
        </div>
      )}
    </details>
  );
}
