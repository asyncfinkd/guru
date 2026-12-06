import type { PassportSources } from "@guru/api-client";
import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Card } from "../../components/ui";
import { errorMessage } from "../../lib/api";
import { passportMetricsQuery } from "./passport-metrics";

const k = "passportSources";

type Source = "webmaster" | "metrika" | "wordstat" | "direct";
type Panel = "guide" | "details";

/** Where each guide sends the owner (legacy `GURU_PASSPORT_DELEGATION`); labels are in i18n `passportSources.docs`. */
const LINKS: Record<Source, { home: string; docs: string[] }> = {
  webmaster: {
    home: "https://webmaster.yandex.ru/",
    docs: ["https://yandex.ru/support/webmaster/ru/service/rights-management"],
  },
  metrika: { home: "https://metrika.yandex.ru/", docs: ["https://yandex.ru/support/metrica/ru/general/access"] },
  wordstat: {
    home: "https://console.yandex.cloud/",
    docs: ["https://aistudio.yandex.ru/ru/docs/search-api/concepts/wordstat"],
  },
  direct: {
    home: "https://direct.yandex.ru/",
    docs: [
      "https://yandex.ru/support/direct/ru/campaigns/mcc",
      "https://yandex.ru/support/direct/ru/campaigns/representatives",
      "https://yandex.ru/dev/direct/doc/ru/concepts/access",
    ],
  },
};
const SOURCES = Object.keys(LINKS) as Source[];

/** Passport «Подключение источников данных» (docs/domain/01-gates-0-2.md «Project passport · Подключение источников
 * данных»). Connecting is not ported: every source is «Не подключён» and «Подключить» is unavailable, as on live
 * before an account is authorized. */
export function PassportSourcesSection({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const metrics = useQuery(passportMetricsQuery(projectId));
  const [open, setOpen] = useState<Partial<Record<Source, Panel>>>({});
  if (metrics.error) return <Alert>{errorMessage(metrics.error, t("errors.generic"))}</Alert>;
  if (!metrics.data) return null;
  const sources = metrics.data.sources;
  const toggle = (s: Source, p: Panel) => setOpen((o) => ({ ...o, [s]: o[s] === p ? undefined : p }));
  return (
    <Card className="p-6">
      <h2 className="mb-2 text-lg font-semibold">{t(`${k}.title`)}</h2>
      {!sources.site && <p className="mb-2 text-sm text-ink-muted">{t(`${k}.noSite`)}</p>}
      <div className="flex flex-col gap-2">
        {SOURCES.map((s) => (
          <article key={s} className="rounded-lg border border-line px-4 py-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <h3 className="text-sm font-semibold">{t(`${k}.name.${s}`)}</h3>
                <span className="text-xs text-ink-muted">{t(`${k}.notConnected`)}</span>
              </div>
              <button
                type="button"
                disabled
                className="rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-50"
              >
                {t(`${k}.connect`)}
              </button>
            </div>
            <div className="mt-2 flex gap-4 text-sm">
              {(["guide", "details"] as const).map((p) => (
                <button
                  key={p}
                  type="button"
                  aria-expanded={open[s] === p}
                  aria-controls={`passport-${s}-${p}`}
                  className="text-brand hover:underline"
                  onClick={() => toggle(s, p)}
                >
                  <span aria-hidden="true">›</span>
                  {t(`${k}.${p}`)}
                </button>
              ))}
            </div>
            {open[s] === "guide" && <Guide source={s} sources={sources} />}
            {open[s] === "details" && <Details source={s} />}
          </article>
        ))}
      </div>
    </Card>
  );
}

function Guide({ source, sources }: { source: Source; sources: PassportSources }) {
  const { t } = useTranslation();
  const steps = t(`${k}.steps.${source}`, { returnObjects: true }) as string[];
  const labels = t(`${k}.docs.${source}`, { returnObjects: true }) as string[];
  const value = source === "webmaster" ? sources.site : source === "metrika" ? sources.counter : "";
  return (
    <div id={`passport-${source}-guide`} className="mt-3 flex flex-col gap-2 text-sm">
      {source !== "wordstat" && (
        <div className="flex flex-col gap-1">
          <p>
            {t(`${k}.resource.${source}`)} · {value || t(`${k}.unconfirmed`)}
            {value && source !== "webmaster" ? t(`${k}.fromSettings`) : ""}
          </p>
          <p>
            {t(`${k}.login`)} · {t(`${k}.unconfirmed`)}
          </p>
          <p role="status" className="text-ink-muted">
            {t(`${k}.note.${sources.note}`)}
          </p>
        </div>
      )}
      <h4 className="font-semibold">{t(`${k}.whatTitle`)}</h4>
      <p>{t(`${k}.what.${source}`)}</p>
      <h4 className="font-semibold">{t(`${k}.stepsTitle`)}</h4>
      <ol className="list-decimal pl-5">
        <li>
          <a href={LINKS[source].home} target="_blank" rel="noopener noreferrer" className="text-brand underline">
            {t(`${k}.open.${source}`)}
          </a>
          .
        </li>
        {steps.map((step) => (
          <li key={step}>{step}</li>
        ))}
      </ol>
      <h4 className="font-semibold">{t(`${k}.checkTitle`)}</h4>
      <p>{t(`${k}.check.${source}`)}</p>
      <p>
        {LINKS[source].docs.map((href, i) => (
          <span key={href}>
            {i > 0 && " · "}
            <a href={href} target="_blank" rel="noopener noreferrer" className="text-brand underline">
              {labels[i]}
            </a>
          </span>
        ))}
      </p>
    </div>
  );
}

function Details({ source }: { source: Source }) {
  const { t } = useTranslation();
  const facts = ["account", "resource", "api", "checked", "updated"] as const;
  return (
    <dl id={`passport-${source}-details`} className="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
      {facts.map((f) => (
        <div key={f} className="contents">
          <dt className="text-ink-muted">{t(`${k}.facts.${f}`)}</dt>
          <dd>{t(`${k}.facts.${f}Value`)}</dd>
        </div>
      ))}
    </dl>
  );
}
