import type { TrafficReadiness, TrafficService, TrafficServiceStatus } from "@guru/api-client";
import { useTranslation } from "react-i18next";

import { Alert } from "../../components/ui";
import { errorMessage } from "../../lib/api";
import { useWebmasterRun } from "./webmaster-block";
import { type Fact, metrikaAuditFact } from "./webmaster-view";

const a = "traffic.yandex.audit";
const ACCESS = [
  "authorization_required",
  "authorization_revoked",
  "host_not_found",
  "host_not_verified",
  "permission_missing",
  "rate_limit",
];
const btn = "rounded-lg border border-line px-3 py-1 text-xs disabled:opacity-50";

/** Opens a block (and the section of a step) of the «Яндекс» group and moves the focus there. */
function reveal(blockId: string, stepId = "") {
  const block = document.getElementById(blockId);
  if (block instanceof HTMLDetailsElement) block.open = true;
  const row = stepId ? document.getElementById(`${blockId}-${stepId}`) : null;
  const section = row?.closest("details");
  if (section instanceof HTMLDetailsElement && section !== block) section.open = true;
  const target = row ?? block;
  if (!target) return;
  target.scrollIntoView({ block: "start" });
  target.setAttribute("tabindex", "-1");
  target.focus({ preventScroll: true });
}

/**
 * «Проверить Яндекс» at the top of the «Яндекс» group (legacy `g2yCompanyAuditHtml`): runs the Webmaster API read
 * and the public crawl, then sums up Вебмастер, Метрика, Яндекс Бизнес and Яндекс Директ.
 */
export function YandexAudit({
  projectId,
  data,
  services,
}: {
  projectId: string;
  data: TrafficReadiness;
  services: TrafficService[];
}) {
  const { t, i18n } = useTranslation();
  const run = useWebmasterRun(projectId, "audit");
  const wm = data.webmaster;
  const status = (id: string): TrafficServiceStatus => services.find((s) => s.id === id)?.status ?? "not_started";
  const skipped = (s: TrafficServiceStatus) => s === "not_needed";
  const steps = wm.sections.flatMap((s) => s.steps);
  const missing = steps.filter((s) => s.state !== "ready");
  const next = missing[0];
  const api = wm.api;
  const access = api?.error
    ? t(ACCESS.includes(api.error) ? `${a}.access.${api.error}` : `${a}.access.fallback`)
    : "";
  const fact = (f: Fact) => t(f.key, f.params);
  const date = (s: string) => new Date(s).toLocaleString(i18n.language);
  const reports = api?.reports;
  const diag = reports?.diagnostics;
  const maps = reports?.sitemaps;
  const metrika = metrikaAuditFact(
    data.metrika.counter_id ?? "",
    wm.pages_current ? (wm.pages?.metrika_ids ?? null) : null,
  );
  return (
    <section
      aria-label={t(`${a}.label`)}
      aria-busy={run.isPending}
      className="flex flex-col gap-2 rounded-lg border border-line px-4 py-3"
    >
      <div>
        <button
          type="button"
          className={btn}
          disabled={run.isPending || !wm.site_target || skipped(wm.status)}
          onClick={() => run.mutate()}
        >
          {run.isPending ? t(`${a}.running`) : t(`${a}.run`)}
        </button>
      </div>
      {run.isError && <Alert>{errorMessage(run.error, t("errors.generic"))}</Alert>}
      <ul aria-live="polite" className="flex flex-col gap-2 text-sm">
        <li>
          <strong>{t(`${a}.webmaster`)}</strong>{" "}
          {skipped(wm.status) ? (
            t(`${a}.notNeeded`)
          ) : !wm.site_target ? (
            t(`${a}.noSite`)
          ) : (
            <>
              {t(`${a}.steps`, { ready: steps.length - missing.length, total: steps.length })}
              {access && ` ${access}`}{" "}
              <button
                type="button"
                className={btn}
                onClick={() => reveal("g2-company-webmaster", next?.id ?? "")}
              >
                {next
                  ? t(`${a}.open`, { number: next.number, title: t(`traffic.webmaster.step.${next.id}.title`) })
                  : t(`${a}.openWebmaster`)}
              </button>
            </>
          )}
          {api && reports && (
            <>
              <p>
                {t(`${a}.api`, { at: date(api.checked_at) })}
                {wm.api_sitemap ? t(`${a}.apiSitemap`) : ""}
              </p>
              <details>
                <summary className="cursor-pointer text-xs font-medium text-ink-muted">{t(`${a}.details`)}</summary>
                <div className="mt-1 flex flex-col gap-1">
                  {diag?.status === "data" ? (
                    <>
                      {diag.issues.length > 0 && (
                        <ul className="list-disc pl-5">
                          {diag.issues.map((i) => (
                            <li key={i.code}>
                              {t(`${a}.diagnostic.${i.code}`, { defaultValue: i.code })}
                              {i.severity ? ` · ${i.severity}` : ""}
                            </li>
                          ))}
                        </ul>
                      )}
                      {diag.incomplete ? (
                        <p>{t(`${a}.diagnosticsIncomplete`)}</p>
                      ) : (
                        diag.issues.length === 0 && <p>{t(`${a}.diagnosticsClean`)}</p>
                      )}
                    </>
                  ) : (
                    <p>{t(`${a}.diagnosticsUnavailable`)}</p>
                  )}
                  {maps?.status === "data" ? (
                    <>
                      <p>
                        {t(`${a}.sitemaps`, { count: maps.files.length })}
                        {maps.incomplete ? t(`${a}.sitemapsIncomplete`) : ""}.
                      </p>
                      {maps.files.length > 0 && (
                        <ul className="list-disc pl-5">
                          {maps.files.map((f) => (
                            <li key={f.url}>
                              {f.url} ·{" "}
                              {f.checked_at
                                ? t(`${a}.sitemapRead`, { at: date(f.checked_at) })
                                : t(`${a}.sitemapUnread`)}
                              {f.errors == null ? "" : t(`${a}.sitemapErrors`, { count: f.errors })}
                            </li>
                          ))}
                        </ul>
                      )}
                    </>
                  ) : (
                    <p>{t(`${a}.sitemapsUnavailable`)}</p>
                  )}
                  <a
                    href="https://webmaster.yandex.ru/"
                    target="_blank"
                    rel="noopener noreferrer"
                    className="text-xs font-medium underline underline-offset-2"
                  >
                    {t(`${a}.openService`)}
                  </a>
                </div>
              </details>
            </>
          )}
        </li>
        <li>
          <strong>{t(`${a}.metrika`)}</strong>{" "}
          {skipped(status("company-yandex-metrika")) ? (
            t(`${a}.notNeeded`)
          ) : (
            <>
              {fact(metrika)}{" "}
              <button type="button" className={btn} onClick={() => reveal("g2-company-yandex-metrika")}>
                {t(`${a}.openMetrika`)}
              </button>
            </>
          )}
        </li>
        {(
          [
            ["business", "company-yandex-business", "openBusiness", "businessStatus"],
            ["direct", "company-yandex-direct", "openDirect", "directStatus"],
          ] as const
        ).map(([key, id, open, line]) => (
          <li key={key}>
            <strong>{t(`${a}.${key}`)}</strong>{" "}
            {skipped(status(id)) ? (
              t(`${a}.notNeeded`)
            ) : (
              <>
                {t(`${a}.${line}`, { status: t(`traffic.status.${status(id)}`) })}{" "}
                <button type="button" className={btn} onClick={() => reveal(`g2-${id}`)}>
                  {t(`${a}.${open}`)}
                </button>
              </>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
