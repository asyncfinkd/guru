import {
  type AuditCard,
  type BlockStatus,
  type CaseField,
  type HomeAudit,
  type HomeCategory,
  type HomeSection,
  type PageNeeded,
  type SiteAudit,
  type SiteCase,
  type SiteDecision,
  unwrap,
} from "@guru/api-client";
import { queryOptions, useQuery, useQueryClient } from "@tanstack/react-query";
import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { useSerial } from "../../lib/autosave";
import { jump } from "../starting-point/company-foundation";
import { LazyDetails } from "../starting-point/lazy-details";
import { StatusPill } from "../starting-point/status-pill";
import { charCount, facts, firstOpen, joinFacts } from "./site-audit-view";

export const siteAuditQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "site-audit"],
    queryFn: () => unwrap(api.GET("/api/projects/{id}/site-audit", { params: { path: { id: projectId } } })),
  });

const k = "analytics.siteAudit";
const h = `${k}.home`;

/** Card pill: an excluded card reads «Не учитывается». */
export function AuditPill({ status }: { status: BlockStatus }) {
  const { t } = useTranslation();
  if (status !== "not_required") return <StatusPill status={status} />;
  return (
    <span className="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">
      {t(`${k}.notCounted`)}
    </span>
  );
}

type Save = (task: () => Promise<SiteAudit>) => Promise<SiteAudit | null>;

/** Gate 1 «Структура сайта — аудит · Компания» (docs/domain/01-gates-0-2.md). */
export function SiteAuditBlock({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const audit = useQuery(siteAuditQuery(projectId));
  const serial = useSerial();
  const [error, setError] = useState<unknown>(null);

  if (audit.isError) return <Alert>{errorMessage(audit.error, t("errors.generic"))}</Alert>;
  if (!audit.data) return <Skeleton className="h-40 w-full" />;
  const data = audit.data;

  /** Every write answers with the whole block; the Gate 0 catalog refetches (category order and descriptions). */
  const save: Save = (task) =>
    serial(async () => {
      setError(null);
      try {
        const next = await task();
        queryClient.setQueryData(siteAuditQuery(projectId).queryKey, next);
        void queryClient.invalidateQueries({
          queryKey: ["project", projectId],
          predicate: (q) => q.queryKey[2] !== "site-audit",
        });
        return next;
      } catch (e) {
        setError(e);
        return null;
      }
    }) as Promise<SiteAudit | null>;
  const home = data.cards.find((c) => c.card === "home");

  return (
    <div className="flex flex-col gap-4 text-sm">
      <p className="text-ink-muted">{t(`${k}.intro`)}</p>
      <button
        type="button"
        className="self-start text-xs text-ink-muted hover:underline"
        onClick={() => window.scrollTo({ top: 0, behavior: "smooth" })}
      >
        {t(`${k}.back`)}
      </button>
      {error != null && <Alert>{errorMessage(error, t("errors.generic"))}</Alert>}
      {home && (
        <HomeCard projectId={projectId} status={home.status} decision={home.decision ?? null} home={data.home} save={save} />
      )}
    </div>
  );
}

function HomeCard({
  projectId,
  status,
  decision,
  home,
  save,
}: {
  projectId: string;
  status: BlockStatus;
  decision: SiteDecision | null;
  home: HomeAudit;
  save: Save;
}) {
  const { t } = useTranslation();
  const card: AuditCard = "home";
  const params = { params: { path: { id: projectId, card } } };
  const setField = (key: string, value: string) =>
    void save(() => unwrap(api.PATCH("/api/projects/{id}/site-audit/cards/{card}/fields", { ...params, body: { key, value } })));
  const sectionStatus = (s: HomeSection) => home.sections.find((x) => x.section === s)?.status ?? "not_started";
  const page: HomeSection[] = ["hero", "segments", "about", "cases", "process", "benefits", "reviews", "final_cta"];
  const open = firstOpen(page.map(sectionStatus));
  const title = t(`${k}.cards.home`);

  return (
    <LazyDetails
      storageKey={`${projectId}:analytics:site-audit:home`}
      className="rounded-lg border border-line"
      bodyClassName="flex flex-col gap-4 border-t border-line p-4"
      summary={
        <summary className="flex cursor-pointer items-center justify-between gap-4 px-4 py-3">
          <span className="font-medium">{title}</span>
          <AuditPill status={status} />
        </summary>
      }
    >
      <div className="grid gap-3 sm:grid-cols-2">
        <label className="flex flex-col gap-1">
          <span className="text-xs text-ink-muted">{t(`${k}.usage`)}</span>
          <select
            className="rounded-lg border border-line bg-surface px-2 py-1.5"
            value={home.page_needed}
            onChange={(e) =>
              void save(() =>
                unwrap(
                  api.PUT("/api/projects/{id}/site-audit/cards/{card}/page-needed", {
                    ...params,
                    body: { page_needed: e.target.value as PageNeeded },
                  }),
                ),
              )
            }
          >
            {(["needed", "not_needed", "undecided"] as const).map((v) => (
              <option key={v} value={v}>
                {t(`${k}.needed.${v}`)}
              </option>
            ))}
          </select>
        </label>
        <div className="flex flex-col gap-1">
          <span className="text-xs text-ink-muted">{t(`${k}.url`)}</span>
          <span className="flex flex-wrap items-baseline gap-2 py-1.5">
            {home.url ? (
              <a className="break-all underline" href={home.url} target="_blank" rel="noopener noreferrer">
                {home.url}
              </a>
            ) : (
              <span className="text-ink-faint">{t(`${k}.noUrl`)}</span>
            )}
            <button type="button" className="text-xs text-ink-muted hover:underline" onClick={() => jump("marketing-system")}>
              {t(`${k}.fromPlatform`)}
            </button>
          </span>
        </div>
      </div>

      {home.page_needed === "needed" && (
        <div className="flex flex-col gap-4">
          <div>
            <h3 className="font-semibold">{t(`${h}.head`)}</h3>
            <p className="text-xs text-ink-muted">{t(`${h}.lead`)}</p>
          </div>
          <Group title={t(`${h}.first`)}>
            <Section section="hero" status={sectionStatus("hero")} open={open === 0}>
              <Hero home={home} setField={setField} />
            </Section>
          </Group>
          <Group title={t(`${h}.below`)}>
            <Section section="segments" status={sectionStatus("segments")} open={open === 1}>
              <Segments projectId={projectId} home={home} setField={setField} save={save} />
            </Section>
            <Section section="about" status={sectionStatus("about")} open={open === 2}>
              <About home={home} setField={setField} />
            </Section>
            <Section section="cases" status={sectionStatus("cases")} open={open === 3}>
              <Cases projectId={projectId} home={home} setField={setField} save={save} />
            </Section>
            {(["process", "benefits", "reviews", "final_cta"] as const).map((s, i) => (
              <Section key={s} section={s} status={sectionStatus(s)} open={open === 4 + i}>
                <Generic section={s} home={home} setField={setField} />
              </Section>
            ))}
            <Section section="page_heading" status={sectionStatus("page_heading")}>
              <Generic section="page_heading" home={home} setField={setField} />
            </Section>
            <Section section="seo" status={sectionStatus("seo")}>
              <Generic section="seo" home={home} setField={setField} />
            </Section>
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

function Decisions({
  title,
  decision,
  onChange,
}: {
  title: string;
  decision: SiteDecision | null;
  onChange: (next: SiteDecision | null) => void;
}) {
  const { t } = useTranslation();
  return (
    <div role="group" aria-label={t(`${k}.decisionGroup`, { title })} className="flex flex-wrap gap-4 border-t border-line pt-3">
      {(
        [
          ["implemented", t(`${k}.implemented`)],
          ["excluded", t(`${k}.exclude`)],
        ] as const
      ).map(([value, label]) => (
        <label key={value} className="flex items-center gap-2">
          <input type="checkbox" checked={decision === value} onChange={(e) => onChange(e.target.checked ? value : null)} />
          <span>{label}</span>
        </label>
      ))}
    </div>
  );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-2">
      <h3 className="text-xs font-semibold uppercase tracking-wide text-ink-muted">{title}</h3>
      {children}
    </section>
  );
}

const TILDA: Partial<Record<HomeSection, true>> = {
  segments: true,
  reviews: true,
  final_cta: true,
  page_heading: true,
  seo: true,
};

function Section({
  section,
  status,
  open = false,
  children,
}: {
  section: HomeSection;
  status: BlockStatus;
  open?: boolean;
  children: ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <details open={open} className="rounded-lg border border-line">
      <summary className="flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1 px-3 py-2">
        <span className="font-medium">{t(`${h}.sections.${section}`)}</span>
        <small className="text-xs text-ink-faint">{TILDA[section] ? t(`${h}.tilda.${section}`) : t(`${k}.tildaUnknown`)}</small>
        <span className="ml-auto">
          <StatusPill status={status} />
        </span>
      </summary>
      <div className="flex flex-col gap-3 border-t border-line p-3">{children}</div>
    </details>
  );
}

type SetField = (key: string, value: string) => void;

/** An inline text of the page model; saves on blur when changed. */
function Text({
  label,
  hint,
  title,
  value,
  placeholder,
  multiline = false,
  rows = 2,
  onSave,
}: {
  label: string;
  hint?: string;
  title?: string;
  value: string;
  placeholder?: string;
  multiline?: boolean;
  rows?: number;
  onSave: (value: string) => void;
}) {
  const cls = "w-full rounded-lg border border-line bg-surface px-2 py-1.5";
  const blur = (next: string) => {
    if (next !== value) onSave(next);
  };
  return (
    <label className="flex flex-col gap-1" title={title}>
      <span className="text-xs text-ink-muted">
        <span className="font-medium text-ink">{label}</span>
        {hint && ` · ${hint}`}
      </span>
      {multiline ? (
        <textarea
          key={value}
          className={cls}
          rows={rows}
          aria-label={label}
          placeholder={placeholder || label}
          defaultValue={value}
          onBlur={(e) => blur(e.target.value)}
        />
      ) : (
        <input
          key={value}
          className={cls}
          aria-label={label}
          placeholder={placeholder || label}
          defaultValue={value}
          onBlur={(e) => blur(e.target.value)}
        />
      )}
    </label>
  );
}

/** A page text by key, labelled from the locale. `cta` renders the button label «CTA» with the full name as a tooltip. */
function Field({
  name,
  home,
  setField,
  multiline,
  cta = false,
  rows,
}: {
  name: string;
  home: HomeAudit;
  setField: SetField;
  multiline?: boolean;
  cta?: boolean;
  rows?: number;
}) {
  const { t } = useTranslation();
  const f = `${h}.fields.${name}`;
  const label = t(`${f}.label`);
  const hint = t(`${f}.hint`);
  return (
    <Text
      label={cta ? t(`${k}.cta`) : label}
      hint={cta ? undefined : hint}
      title={cta ? `${label} · ${hint}` : undefined}
      value={home.fields[name] ?? ""}
      placeholder={t(`${f}.placeholder`)}
      multiline={multiline}
      rows={rows}
      onSave={(v) => setField(name, v)}
    />
  );
}

/** «Добавить изображение · по желанию» with a direct link («Вставить URL» / «Ссылка на фото»). Upload is not ported. */
function Image({ value, summary, onSave }: { value: string; summary: string; onSave: (value: string) => void }) {
  const { t } = useTranslation();
  const [broken, setBroken] = useState(false);
  return (
    <div className="flex flex-col gap-1">
      <div className="flex min-h-24 items-center justify-center rounded-lg border border-dashed border-line bg-canvas text-xs text-ink-faint">
        {value && !broken ? (
          <img src={value} alt="" className="max-h-40 rounded-lg object-contain" onError={() => setBroken(true)} />
        ) : (
          t(`${k}.image.add`)
        )}
      </div>
      <details>
        <summary className="cursor-pointer text-xs text-ink-muted">{summary}</summary>
        <div className="pt-1">
          <Text
            label={t(`${k}.image.label`)}
            hint={t(`${k}.image.hint`)}
            value={value}
            placeholder="https://..."
            onSave={(v) => {
              setBroken(false);
              onSave(v);
            }}
          />
        </div>
      </details>
    </div>
  );
}

function Hero({ home, setField }: { home: HomeAudit; setField: SetField }) {
  const { t } = useTranslation();
  const field = (name: string, extra: { multiline?: boolean; cta?: boolean; rows?: number } = {}) => (
    <Field name={name} home={home} setField={setField} {...extra} />
  );
  return (
    <div className="grid gap-4 md:grid-cols-[3fr_2fr]">
      <div className="flex flex-col gap-3">
        {field("h1", { multiline: true })}
        {field("hero_usp")}
        {field("hero_proof")}
        {field("hero_mini_blocks")}
        <div className="grid gap-3 sm:grid-cols-2">
          {field("primary_button", { cta: true })}
          {field("secondary_button", { cta: true })}
        </div>
      </div>
      <div className="flex flex-col gap-3">
        <Image value={home.fields.hero_image ?? ""} summary={t(`${k}.image.url`)} onSave={(v) => setField("hero_image", v)} />
        {field("hero_visual")}
      </div>
    </div>
  );
}

function Segments({ projectId, home, setField, save }: { projectId: string; home: HomeAudit; setField: SetField; save: Save }) {
  const { t } = useTranslation();
  return (
    <>
      <Field name="segment_title" home={home} setField={setField} />
      <Field name="segment_description" home={home} setField={setField} multiline />
      {home.categories.length === 0 ? (
        <p className="text-ink-faint">{t(`${h}.noCategories`)}</p>
      ) : (
        <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
          {home.categories.map((c, i) => (
            <CategoryCard
              key={c.id}
              projectId={projectId}
              category={c}
              first={i === 0}
              last={i === home.categories.length - 1}
              setField={setField}
              save={save}
            />
          ))}
        </div>
      )}
    </>
  );
}

function CategoryCard({
  projectId,
  category: c,
  first,
  last,
  setField,
  save,
}: {
  projectId: string;
  category: HomeCategory;
  first: boolean;
  last: boolean;
  setField: SetField;
  save: Save;
}) {
  const { t } = useTranslation();
  const [count, setCount] = useState(charCount(c.description));
  const path = { params: { path: { id: projectId, category_id: c.id } } };
  const move = (direction: "up" | "down") =>
    void save(() =>
      unwrap(api.POST("/api/projects/{id}/site-audit/categories/{category_id}/move", { ...path, body: { direction } })),
    );
  const hub = { params: { path: { id: projectId, card: "catalog-hub" as const } } };
  return (
    <article className="flex flex-col gap-2 rounded-lg border border-line p-3">
      <Image value={c.image} summary={t(`${k}.image.photo`)} onSave={(v) => setField(`segment_image:${c.id}`, v)} />
      <div className="flex items-start justify-between gap-2">
        <div>
          <h4 className="font-semibold">{c.name}</h4>
          <span className="text-xs text-ink-faint">{t(`${h}.categoryName`)}</span>
        </div>
        <div className="flex gap-1">
          <button
            type="button"
            className="rounded border border-line px-1.5 text-xs disabled:opacity-40"
            title={t(`${h}.up`)}
            aria-label={t(`${h}.moveUp`, { name: c.name })}
            disabled={first}
            onClick={() => move("up")}
          >
            ↑
          </button>
          <button
            type="button"
            className="rounded border border-line px-1.5 text-xs disabled:opacity-40"
            title={t(`${h}.down`)}
            aria-label={t(`${h}.moveDown`, { name: c.name })}
            disabled={last}
            onClick={() => move("down")}
          >
            ↓
          </button>
        </div>
      </div>
      <label className="flex flex-col gap-1">
        <span className="flex justify-between gap-2 text-xs text-ink-muted">
          <span className="font-medium text-ink">{t(`${h}.categoryDescription`)}</span>
          <small aria-hidden="true">{t(`${h}.meter`, { count })}</small>
        </span>
        <textarea
          key={c.description}
          className="w-full rounded-lg border border-line bg-surface px-2 py-1.5"
          rows={2}
          placeholder={t(`${h}.categoryPlaceholder`)}
          defaultValue={c.description}
          onChange={(e) => setCount(charCount(e.target.value))}
          onBlur={(e) => {
            const value = e.target.value;
            if (value !== c.description)
              void save(() =>
                unwrap(
                  api.PUT("/api/projects/{id}/site-audit/categories/{category_id}/description", { ...path, body: { value } }),
                ),
              );
          }}
        />
      </label>
      <Text
        label={t(`${k}.cta`)}
        title={t(`${h}.ctaTitle`)}
        value={c.cta}
        placeholder={t(`${h}.ctaPlaceholder`)}
        onSave={(value) =>
          void save(() =>
            unwrap(
              api.PATCH("/api/projects/{id}/site-audit/cards/{card}/fields", { ...hub, body: { key: `cta:${c.id}`, value } }),
            ),
          )
        }
      />
    </article>
  );
}

function About({ home, setField }: { home: HomeAudit; setField: SetField }) {
  const { t } = useTranslation();
  const raw = home.fields.about_facts ?? "";
  const three = facts(raw);
  return (
    <>
      <Field name="about_title" home={home} setField={setField} />
      {three ? (
        <div className="grid gap-3 sm:grid-cols-3">
          {three.map((value, i) => (
            <Text
              key={i}
              label={t(`${h}.fact`, { n: i + 1 })}
              hint={t(`${h}.fields.about_facts.hint`)}
              value={value}
              placeholder={t(`${h}.factPlaceholder`, { n: i + 1 })}
              onSave={(v) => setField("about_facts", joinFacts(three.map((x, j) => (j === i ? v : x))))}
            />
          ))}
        </div>
      ) : (
        <Field name="about_facts" home={home} setField={setField} multiline rows={3} />
      )}
      <Field name="about_text" home={home} setField={setField} multiline />
    </>
  );
}

function Cases({ projectId, home, setField, save }: { projectId: string; home: HomeAudit; setField: SetField; save: Save }) {
  const { t } = useTranslation();
  const params = { params: { path: { id: projectId, card: "home" as const } } };
  const one = (id: string) => ({ params: { path: { id: projectId, card: "home" as const, case_id: id } } });
  const update = (item: SiteCase, field: CaseField, value: string) =>
    void save(() =>
      unwrap(
        api.PATCH("/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}", { ...one(item.id), body: { field, value } }),
      ),
    );
  return (
    <>
      <Field name="cases_title" home={home} setField={setField} />
      {home.cases.length > 0 && (
        <div className="grid gap-3 sm:grid-cols-2">
          {home.cases.map((item, i) => (
            <article key={item.id} className="flex flex-col gap-2 rounded-lg border border-line p-3">
              <div className="flex items-center justify-between gap-2">
                <strong>{t(`${h}.case`, { n: i + 1 })}</strong>
                <button
                  type="button"
                  className="rounded border border-line px-2 py-0.5 text-xs"
                  onClick={() =>
                    void save(() =>
                      unwrap(api.POST("/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}/remove", one(item.id))),
                    )
                  }
                >
                  {t(`${h}.removeCase`)}
                </button>
              </div>
              {(["title", "category", "result"] as const).map((field) => (
                <Text
                  key={field}
                  label={t(`${h}.caseFields.${field}.label`)}
                  hint={t(`${h}.caseFields.${field}.hint`)}
                  value={item[field] ?? ""}
                  placeholder={t(`${h}.caseFields.${field}.placeholder`)}
                  multiline={field === "result"}
                  onSave={(v) => update(item, field, v)}
                />
              ))}
            </article>
          ))}
        </div>
      )}
      <button
        type="button"
        className="self-start rounded border border-line px-2 py-1 text-xs"
        onClick={() => void save(() => unwrap(api.POST("/api/projects/{id}/site-audit/cards/{card}/cases", params)))}
      >
        {t(`${h}.addCase`)}
      </button>
      <Field name="portfolio_button" home={home} setField={setField} cta />
    </>
  );
}

/** Sections drawn as their field list: the first is the section heading. */
const GENERIC: Record<
  "process" | "benefits" | "reviews" | "final_cta" | "page_heading" | "seo",
  [string, "text" | "area" | "cta"][]
> = {
  process: [
    ["process_title", "text"],
    ["process_steps", "area"],
    ["process_button", "text"],
  ],
  benefits: [
    ["benefits_title", "text"],
    ["benefits", "area"],
  ],
  reviews: [
    ["reviews_title", "text"],
    ["reviews", "area"],
    ["reviews_button", "text"],
  ],
  final_cta: [
    ["final_headline", "text"],
    ["final_button", "cta"],
    ["final_alt", "cta"],
  ],
  page_heading: [
    ["page_title", "text"],
    ["page_description", "area"],
  ],
  seo: [
    ["seo_title", "area"],
    ["seo_description", "area"],
    ["seo_keywords", "area"],
  ],
};

function Generic({ section, home, setField }: { section: keyof typeof GENERIC; home: HomeAudit; setField: SetField }) {
  return (
    <>
      {GENERIC[section].map(([name, kind]) => (
        <Field key={name} name={name} home={home} setField={setField} multiline={kind === "area"} cta={kind === "cta"} />
      ))}
    </>
  );
}
