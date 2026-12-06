import type { EvaluationTool } from "@guru/api-client";
import { Link } from "@tanstack/react-router";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";

import { StatusPill } from "../starting-point/status-pill";
import { type AnalysisData, AnalysisBlocks, EmptyTable } from "./analysis-blocks";
import type { GuidePlace, GuideScope } from "./export-guide";
import { GuidePanel } from "./guide-panel";

const a = "evaluation.active";
const btn = "self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
const note = "text-xs text-ink-muted";
const disclosure = "rounded-lg border border-line";
const disclosureSummary = "cursor-pointer px-3 py-2 text-sm font-medium";

function Step({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-3">
      {title && <h4 className="text-sm font-semibold">{title}</h4>}
      {children}
    </section>
  );
}

/**
 * The active tool's card (docs/domain/02-gates-3-5.md «Active tool»): the export guide, «Импортировать отчёт»,
 * «Дополнительный импорт и история», «История импортов · N», the Gate 3 sources, «Аналитические разделы»,
 * «Фактические результаты», «План и прогноз», «План, факт и отклонение». Nothing is imported yet (the pipeline is
 * not ported): the file controls stay disabled and every section shows its empty state. «ИИ · Анализ и
 * оптимизация» is not ported (no AI features, docs/TECH.md).
 */
export function ActiveCard({
  projectId,
  tool,
  place,
  scope,
  data,
}: {
  projectId: string;
  tool: EvaluationTool;
  place: GuidePlace;
  scope: GuideScope;
  data: AnalysisData;
}) {
  const { t } = useTranslation();
  const sources = data.gate3_sources.filter((s) => s.tool === tool);
  return (
    <>
      <Step>
        <GuidePanel tool={tool} place={place} scope={scope} />
        <button type="button" disabled title={t("evaluation.importUnavailable")} className={btn}>
          {t("evaluation.import")}
        </button>
        <ExtraImport />
        <details className={disclosure} open>
          <summary className={disclosureSummary}>{t(`${a}.history.title`, { count: 0 })}</summary>
          <p className={`border-t border-line px-3 py-2 ${note}`}>{t(`${a}.history.empty`)}</p>
        </details>
        {sources.map((s) => (
          <p key={s.source} className="text-xs">
            {t(`${a}.gate3Source`, {
              title: t(`implementation.tools.items.${s.source}.title`),
              service: t(`implementation.tools.items.${s.source}.service`),
            })}
          </p>
        ))}
        <AnalysisBlocks data={data} scope={scope.kind} />
      </Step>
      <Step title={t(`${a}.facts.title`)}>
        <p className={note}>{t(`${a}.facts.empty`)}</p>
      </Step>
      <Step title={t(`${a}.plan.title`)}>
        <Link
          to="/projects/$projectId/gates/$gateSlug"
          params={{ projectId, gateSlug: "implementation" }}
          className="self-start text-xs font-medium underline underline-offset-2"
        >
          {t(`${a}.plan.open`)}
        </Link>
      </Step>
      <Step title={t(`${a}.compare.title`)}>
        <p className={note}>{t(`${a}.compare.empty`)}</p>
      </Step>
    </>
  );
}

/** «Дополнительный импорт и история»: the shared import card; the file pick waits for the import pipeline. */
function ExtraImport() {
  const { t } = useTranslation();
  const k = `${a}.extraImport`;
  return (
    <section className="flex flex-col gap-2 rounded-lg border border-line px-4 py-3">
      <h5 className="text-sm font-semibold">{t(`${k}.title`)}</h5>
      <p className={note}>{t(`${k}.lead`)}</p>
      <div className="flex flex-wrap items-end gap-3">
        <label className="flex flex-col gap-1 text-xs font-medium uppercase">
          {t(`${k}.file`)}
          <input
            type="file"
            disabled
            title={t(`${a}.fileUnavailable`)}
            accept=".xlsx,.xls,.csv,.tsv,.txt"
            className="text-xs normal-case"
          />
        </label>
        <StatusPill status="not_started" label={t(`${k}.noFile`)} />
      </div>
      <p className={note}>{t(`${k}.note`)}</p>
      <EmptyTable columns={`${k}.columns`} empty={`${k}.empty`} />
    </section>
  );
}

const s = "evaluation.search";
const PANELS = ["queries", "search"] as const;
const SECTIONS = ["history", "metrics", "trend", "analysis"] as const;
const WIZARD = "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard";
const SAVE = "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/save-report";
const link = "text-xs font-medium underline underline-offset-2";

/**
 * «Яндекс Директ → Поиск» as the active tool (docs/domain/02-gates-3-5.md «Yandex Direct «Search» workspace»): the
 * «Поисковые запросы» and «Эффективность» panels. The XLSX upload is not ported («Загрузить XLSX» disabled), so each
 * panel is «Отчёт не загружен»; «ИИ · Анализ и оптимизация» is not ported (no AI features).
 */
export function SearchWorkspace() {
  const { t } = useTranslation();
  return (
    <div className="flex flex-col gap-3" data-evaluation-search-workspace>
      {PANELS.map((panel) => (
        <section
          key={panel}
          className="flex flex-col gap-2 rounded-lg border border-line px-4 py-3"
          data-search-panel={panel}
        >
          <header className="flex flex-wrap items-start justify-between gap-2">
            <div>
              <h4 className="text-sm font-semibold">{t(`${s}.panels.${panel}.title`)}</h4>
              <p className={note}>{t(`${s}.panels.${panel}.lead`)}</p>
            </div>
            <span role="status" className={note}>
              {t(`${s}.notLoaded`)}
            </span>
          </header>
          <button type="button" disabled title={t(`${a}.fileUnavailable`)} className={btn}>
            {t(`${s}.upload`)}
          </button>
          {SECTIONS.map((section) => (
            <details key={section} className={disclosure}>
              <summary className={disclosureSummary}>{t(`${s}.sections.${section}`)}</summary>
              <p className={`border-t border-line px-3 py-2 ${note}`}>{t(`${s}.empty`)}</p>
            </details>
          ))}
          <SearchGuide panel={panel} />
        </section>
      ))}
    </div>
  );
}

/** «Как получить отчёт» of a Search panel: the saved Direct template, where to export it, what to reconcile. */
function SearchGuide({ panel }: { panel: (typeof PANELS)[number] }) {
  const { t } = useTranslation();
  const g = `${s}.guide`;
  const part = (title: string, children: ReactNode) => (
    <details className="rounded-md border border-line">
      <summary className="cursor-pointer px-3 py-2 text-xs font-medium">{t(title)}</summary>
      <div className="flex flex-col gap-2 border-t border-line px-3 py-2 text-xs">{children}</div>
    </details>
  );
  return (
    <details className={disclosure}>
      <summary className={disclosureSummary}>{t(`${g}.title`)}</summary>
      <div className="flex flex-col gap-2 border-t border-line px-3 py-2">
        {part(
          `${g}.what`,
          <>
            <p>{t(`${g}.open`, { template: t(`${s}.panels.${panel}.template`) })}</p>
            <p>{t(`${g}.period`)}</p>
          </>,
        )}
        {part(
          `${g}.where`,
          <>
            <p>{t(`${g}.filter`)}</p>
            <p>{t(`${s}.panels.${panel}.slice`)}</p>
            <p className="flex flex-wrap gap-x-1">
              <a href={WIZARD} target="_blank" rel="noopener noreferrer" className={link}>
                {t(`${g}.wizard`)}
              </a>
              <span aria-hidden="true">·</span>
              <a href={SAVE} target="_blank" rel="noopener noreferrer" className={link}>
                {t(`${g}.save`)}
              </a>
            </p>
          </>,
        )}
        {part(`${g}.check`, <p>{t(`${g}.reconcile`)}</p>)}
      </div>
    </details>
  );
}
