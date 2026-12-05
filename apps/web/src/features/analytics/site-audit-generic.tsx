import { type BlockStatus, type GenericPageAudit, type SiteDecision, unwrap } from "@guru/api-client";
import { useTranslation } from "react-i18next";

import { api } from "../../lib/api";
import { LazyDetails } from "../starting-point/lazy-details";
import { AuditPill, Decisions, k, LocField, PageTop, type Save, SectionFrame, type SetField, Text } from "./site-audit-parts";

const g = `${k}.generic`;
const FLAGS = ["", "works", "needs_improvement", "broken", "missing", "not_needed"] as const;
const SETTINGS = ["page_heading", "seo"];

/** A page card on the shared page model, e.g. «О нас · Компания» (docs/domain/01-gates-0-2.md «Common page model»). */
export function GenericPageCard({
  projectId,
  status,
  decision,
  page,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  page: GenericPageAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = { params: { path: { id: projectId, card: page.card } } };
  const setField: SetField = (key, value) =>
    void save(() => unwrap(api.PATCH("/api/projects/{id}/site-audit/cards/{card}/fields", { ...params, body: { key, value } })));
  const title = t(`${k}.cards.${page.card}`);
  const sections = page.sections.filter((s) => !SETTINGS.includes(s.key));
  const settings = (key: string) => page.sections.find((s) => s.key === key);

  const field = (key: string) => {
    const flag = page.fields[`${key}__flag`] ?? "";
    const label = t(`${g}.fields.${key}.label`);
    const hint = t(`${g}.fields.${key}.hint`);
    const inline = flag === "broken" || flag === "missing";
    const name = inline ? `${key}__flagNote` : key;
    return (
      <div
        key={key}
        className={`flex flex-col gap-2 rounded-lg border border-line p-2 ${flag === "not_needed" ? "opacity-60" : ""}`}
      >
        <Text
          label={label}
          hint={hint}
          value={page.fields[name] ?? ""}
          multiline={key !== "h1"}
          onSave={(v) => setField(name, v)}
        />
        {flag === "needs_improvement" && (
          <Text
            label={t(`${g}.improvement`)}
            value={page.fields[`${key}__flagNote`] ?? ""}
            placeholder={t(`${g}.improvementPlaceholder`)}
            multiline
            onSave={(v) => setField(`${key}__flagNote`, v)}
          />
        )}
        <select
          aria-label={`${t(`${g}.flag`)} · ${label}`}
          className="self-start rounded-lg border border-line bg-surface px-2 py-1 text-xs"
          value={flag}
          onChange={(e) => setField(`${key}__flag`, e.target.value)}
        >
          {FLAGS.map((f) => (
            <option key={f} value={f}>
              {t(`${g}.flags.${f || "none"}`)}
            </option>
          ))}
        </select>
      </div>
    );
  };
  const setting = (name: string) => (
    <LocField base={`${k}.home.fields`} name={name} fields={page.fields} setField={setField} multiline={name !== "page_title"} />
  );

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:${page.card}`}
      className="rounded-lg border border-line"
      bodyClassName="flex flex-col gap-4 border-t border-line p-4"
      summary={
        <summary className="flex cursor-pointer items-center justify-between gap-4 px-4 py-3">
          <span className="font-medium">{title}</span>
          <AuditPill status={status} />
        </summary>
      }
    >
      <PageTop
        value={page.page_needed}
        url={page.url}
        onChange={(page_needed) =>
          void save(() =>
            unwrap(api.PUT("/api/projects/{id}/site-audit/cards/{card}/page-needed", { ...params, body: { page_needed } })),
          )
        }
      />
      {page.page_needed === "needed" && (
        <div className="flex flex-col gap-4">
          <>
            {sections.map((s) => (
              <SectionFrame key={s.key} title={t(`${g}.sections.${s.key}`)} tilda="" status={s.status}>
                {s.fields.map(field)}
              </SectionFrame>
            ))}
          </>
          <>
            <SectionFrame
              title={t(`${k}.home.sections.page_heading`)}
              tilda={t(`${k}.home.tilda.page_heading`)}
              status={settings("page_heading")?.status ?? "not_started"}
            >
              {setting("page_title")}
              {setting("page_description")}
            </SectionFrame>
            <SectionFrame
              title={t(`${k}.home.sections.seo`)}
              tilda={t(`${k}.home.tilda.seo`)}
              status={settings("seo")?.status ?? "not_started"}
            >
              {setting("seo_title")}
              {setting("seo_description")}
              {setting("seo_keywords")}
            </SectionFrame>
          </>
        </div>
      )}
      <Decisions
        title={title}
        decision={decision}
        onChange={(next) =>
          void save(() =>
            unwrap(api.PUT("/api/projects/{id}/site-audit/cards/{card}/decision", { ...params, body: { decision: next } })),
          )
        }
      />
    </LazyDetails>
  );
}
