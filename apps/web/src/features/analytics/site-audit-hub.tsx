import {
  type BlockStatus,
  type HubAudit,
  type HubSection,
  type LinkGroup,
  type LinkSource,
  type SiteDecision,
  unwrap,
} from "@guru/api-client";
import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { api } from "../../lib/api";
import { jump } from "../starting-point/company-foundation";
import { LazyDetails } from "../starting-point/lazy-details";
import {
  AuditPill,
  CategoryCard,
  Decisions,
  Group,
  k,
  LocField,
  PageTop,
  type Save,
  SectionFrame,
  type SetField,
} from "./site-audit-parts";
import { pagination } from "./site-audit-view";

const hb = `${k}.hub`;

/** «Каталог (хаб) · Компания» (docs/domain/01-gates-0-2.md «Каталог (хаб) · Компания»). */
export function HubCard({
  projectId,
  status,
  decision,
  hub,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  hub: HubAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const params = { params: { path: { id: projectId, card: "catalog-hub" as const } } };
  const setField: SetField = (key, value) =>
    void save(() => unwrap(api.PATCH("/api/projects/{id}/site-audit/cards/{card}/fields", { ...params, body: { key, value } })));
  const statusOf = (s: HubSection) => hub.sections.find((x) => x.section === s)?.status ?? "not_started";
  const field = (name: string, extra: { multiline?: boolean; cta?: boolean } = {}) => (
    <LocField base={`${hb}.fields`} name={name} fields={hub.fields} setField={setField} {...extra} />
  );
  const page = (name: string) => (
    <LocField base={`${k}.home.fields`} name={name} fields={hub.fields} setField={setField} multiline={name !== "page_title"} />
  );
  const section = (s: Exclude<HubSection, "page_heading" | "seo">, body: ReactNode, label?: string) => (
    <SectionFrame title={t(`${hb}.sections.${s}`)} tilda={t(`${hb}.tilda.${s}`)} status={statusOf(s)} label={label}>
      {body}
    </SectionFrame>
  );
  const title = t(`${k}.cards.catalog-hub`);
  const reviews = hub.fields.trust_has_reviews ?? "";

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:catalog-hub`}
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
        value={hub.page_needed}
        url={hub.url}
        onChange={(page_needed) =>
          void save(() =>
            unwrap(api.PUT("/api/projects/{id}/site-audit/cards/{card}/page-needed", { ...params, body: { page_needed } })),
          )
        }
      />
      {hub.page_needed === "needed" && (
        <div className="flex flex-col gap-4">
          <div>
            <h3 className="font-semibold">{t(`${hb}.head`)}</h3>
            <p className="text-xs text-ink-muted">{t(`${hb}.lead`)}</p>
          </div>
          <Group title={t(`${k}.home.first`)}>
            {section(
              "hero",
              <>
                {field("breadcrumbs_path")}
                {field("h1", { multiline: true })}
                {field("intro", { multiline: true })}
              </>,
            )}
          </Group>
          <Group title={t(`${k}.home.below`)}>
            {section(
              "showcase",
              hub.categories.length === 0 ? (
                <p className="text-ink-faint">{t(`${hb}.noCategories`)}</p>
              ) : (
                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                  {hub.categories.map((c) => (
                    <CategoryCard
                      key={c.id}
                      projectId={projectId}
                      category={c}
                      imageSummary={t(`${k}.image.url`)}
                      imageLabel={t(`${hb}.imageLabel`)}
                      ctaTitle={t(`${hb}.ctaTitle`)}
                      onImage={(v) => setField(`image:${c.id}`, v)}
                      save={save}
                    />
                  ))}
                </div>
              ),
            )}
            {section(
              "lead_magnet",
              <>
                {field("lead_title")}
                {field("lead_body", { multiline: true })}
                {field("lead_button", { cta: true })}
              </>,
            )}
            {section(
              "trust",
              <>
                {reviews === "yes" ? (
                  field("trust_reference", { multiline: true })
                ) : (
                  <p className="text-ink-faint">{t(reviews === "no" ? `${hb}.trustHidden` : `${hb}.trustAsk`)}</p>
                )}
                <label className="flex items-center gap-2 text-xs text-ink-muted">
                  {t(`${hb}.hasReviews`)}
                  <select
                    className="rounded-lg border border-line bg-surface px-2 py-1"
                    value={reviews}
                    onChange={(e) => setField("trust_has_reviews", e.target.value)}
                  >
                    {(["", "yes", "no"] as const).map((v) => (
                      <option key={v} value={v}>
                        {t(`${hb}.reviews.${v}`)}
                      </option>
                    ))}
                  </select>
                </label>
              </>,
            )}
            {section(
              "links",
              <Links projectId={projectId} hub={hub} save={save} />,
              statusOf("links") === "not_required" ? t(`${k}.notNeededSection`) : undefined,
            )}
            {section(
              "final_cta",
              <>
                {field("final_cta", { cta: true })}
                {field("final_target")}
              </>,
            )}
            <SectionFrame
              title={t(`${k}.home.sections.page_heading`)}
              tilda={t(`${k}.home.tilda.page_heading`)}
              status={statusOf("page_heading")}
            >
              {page("page_title")}
              {page("page_description")}
            </SectionFrame>
            <SectionFrame title={t(`${k}.home.sections.seo`)} tilda={t(`${k}.home.tilda.seo`)} status={statusOf("seo")}>
              {page("seo_title")}
              {page("seo_description")}
              {page("seo_keywords")}
            </SectionFrame>
          </Group>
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

const GROUPS: LinkGroup[] = ["categories", "hub", "products", "company", "other"];

/** «Пагинация + перелинковка»: chosen project pages, the picker, «Подтвердить готовность», the pagination preview. */
function Links({ projectId, hub, save }: { projectId: string; hub: HubAudit; save: Save }) {
  const { t } = useTranslation();
  const l = `${hb}.links`;
  const [picker, setPicker] = useState(false);
  const [pending, setPending] = useState<string | null>(null);
  const [view, setView] = useState({ page: 1, shown: 0, more: false });
  const params = { params: { path: { id: projectId, card: "catalog-hub" as const } } };
  const keys = hub.links.map((x) => x.key);
  const put = (links: string[]) =>
    void save(() => unwrap(api.PUT("/api/projects/{id}/site-audit/cards/{card}/links", { ...params, body: { links } })));
  const selected = new Set(hub.links.filter((x) => x.available).map((x) => x.key)).size;
  const valid = hub.links.every((x) => x.available && x.path);
  const used = new Set([...keys, "fixed:catalog"]);
  const choices = hub.sources.filter((s) => !used.has(s.key));
  const open = (key: string | null) => {
    setPending(key);
    setPicker(true);
  };
  const confirm = () => {
    if (pending) put([...keys, pending]);
    setPicker(false);
    setPending(null);
  };
  const name = (key: string) => hub.sources.find((s) => s.key === key)?.name ?? "";
  const p = pagination(hub.products_total, view);

  const add = choices.length > 0 && (
    <button
      type="button"
      className="self-start rounded border border-line px-2 py-1 text-xs"
      aria-label={t(`${l}.addLabel`)}
      title={t(`${l}.add`)}
      onClick={() => (picker ? setPicker(false) : open(null))}
    >
      <span aria-hidden="true">+</span> {t(`${l}.add`)}
    </button>
  );

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="text-xs text-ink-muted">{t(`${l}.progress`, { selected, left: Math.max(0, 6 - selected) })}</span>
        {keys.length > 0 &&
          selected < 6 &&
          (hub.links_approved && valid ? (
            <span className="text-xs text-status-ready">{t(`${l}.approved`)}</span>
          ) : (
            <button
              type="button"
              className="rounded border border-line px-2 py-1 text-xs disabled:opacity-40"
              disabled={!valid}
              title={valid ? undefined : t(`${l}.approveDisabled`)}
              onClick={() =>
                void save(() => unwrap(api.POST("/api/projects/{id}/site-audit/cards/{card}/links/approve", params)))
              }
            >
              {t(`${l}.approve`)}
            </button>
          ))}
      </div>
      {keys.length > 0 ? (
        <>
          <span className="text-xs font-semibold uppercase tracking-wide text-ink-muted">{t(`${l}.seeAlso`)}</span>
          <div className="grid gap-2 sm:grid-cols-2">
            {hub.links.map((link, i) => {
              const label = link.available ? link.name : t(`${l}.unavailable`);
              return (
                <div key={link.key} className="flex flex-col gap-0.5 rounded-lg border border-line p-2">
                  <div className="flex items-start justify-between gap-2">
                    <span className={link.path ? "font-medium" : "font-medium text-ink-faint"}>
                      {link.available ? label : `${label} ?`}
                      {link.path && <span aria-hidden="true"> ↗</span>}
                    </span>
                    <button
                      type="button"
                      className="text-ink-muted hover:text-ink"
                      aria-label={t(`${l}.remove`, { name: label })}
                      title={t(`${l}.removeTitle`)}
                      onClick={() => put(keys.filter((_, j) => j !== i))}
                    >
                      ×
                    </button>
                  </div>
                  <small className="text-xs text-ink-muted">
                    {link.path || (
                      <>
                        {t(`${l}.noUrl`)}{" "}
                        {link.available && (
                          <button type="button" className="underline" onClick={() => jump("marketing-system")}>
                            {t(`${l}.set`)}
                          </button>
                        )}
                      </>
                    )}
                  </small>
                  <small className="text-xs text-ink-faint">
                    {t(`${l}.incoming`, { names: link.incoming.join(", ") || t(`${l}.nobody`) })}
                  </small>
                </div>
              );
            })}
          </div>
          {add}
          <div className="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
            <span>
              {t(`${l}.products`, { start: p.start, end: p.end, total: hub.products_total })}
              {p.pages === 1 && t(`${l}.noPagination`)}
            </span>
            {p.pages > 1 && (
              <nav aria-label={t(`${l}.pagesNav`)} className="flex gap-1">
                {Array.from({ length: p.pages }, (_, i) => (
                  <button
                    key={i}
                    type="button"
                    className="rounded border border-line px-1.5"
                    aria-current={!view.more && i + 1 === p.page ? "page" : undefined}
                    onClick={() => setView({ page: i + 1, shown: 0, more: false })}
                  >
                    {i + 1}
                  </button>
                ))}
              </nav>
            )}
            {p.pages > 1 && p.shown < hub.products_total && (
              <button
                type="button"
                className="rounded border border-line px-1.5"
                onClick={() => setView({ page: 1, shown: (view.more ? p.shown : 0) + p.size, more: true })}
              >
                {t(`${l}.more`)}
              </button>
            )}
          </div>
          <p className="text-xs text-ink-muted">
            {t(`${l}.toHub`, { name: hub.name, names: hub.incoming.join(", ") || t(`${l}.nobodyYet`) })}
          </p>
          <p className="text-xs text-ink-faint">{t(`${l}.note`)}</p>
        </>
      ) : (
        <>
          {add}
          {hub.suggestions.length > 0 && (
            <div className="flex flex-wrap items-center gap-2">
              <small className="text-xs text-ink-muted">{t(`${l}.suggested`)}</small>
              {hub.suggestions.map((key) => (
                <button
                  key={key}
                  type="button"
                  className="rounded border border-line px-2 py-0.5 text-xs"
                  onClick={() => open(key)}
                >
                  {name(key)}
                </button>
              ))}
            </div>
          )}
        </>
      )}
      {picker && (
        <div
          role="menu"
          aria-label={t(`${l}.pages`)}
          className="flex flex-col gap-2 rounded-lg border border-line bg-surface p-2"
        >
          {GROUPS.map((g) => {
            const items: LinkSource[] = choices.filter((s) => s.group === g);
            if (items.length === 0) return null;
            return (
              <div key={g} role="group" aria-label={t(`${l}.groups.${g}`)} className="flex flex-col gap-1">
                <span className="text-xs font-semibold text-ink-muted">{t(`${l}.groups.${g}`)}</span>
                {items.map((s) => (
                  <button
                    key={s.key}
                    type="button"
                    role="menuitemradio"
                    aria-checked={pending === s.key}
                    className={`flex justify-between gap-2 rounded px-2 py-1 text-left ${pending === s.key ? "bg-brand-soft" : "hover:bg-canvas"}`}
                    onClick={() => setPending(s.key)}
                  >
                    <span>{s.name}</span>
                    <small className="text-xs text-ink-muted">{s.path || t(`${l}.noUrl`)}</small>
                  </button>
                ))}
              </div>
            );
          })}
          <button
            type="button"
            className="self-end rounded border border-line px-2 py-1 text-xs disabled:opacity-40"
            disabled={!pending}
            onClick={confirm}
          >
            {t(`${l}.confirm`)}
          </button>
        </div>
      )}
    </div>
  );
}
