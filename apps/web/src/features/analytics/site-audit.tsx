import {
  type AuditCard,
  type BlockStatus,
  type CaseField,
  type HomeAudit,
  type HomeSection,
  type SiteAudit,
  type SiteCase,
  type SiteDecision,
  unwrap,
} from "@guru/api-client";
import { queryOptions, useQuery, useQueryClient } from "@tanstack/react-query";
import { Fragment, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Skeleton } from "../../components/ui";
import { api, errorMessage, uploadSiteImage } from "../../lib/api";
import { useSerial } from "../../lib/autosave";
import { LazyDetails } from "../starting-point/lazy-details";
import { BlogCard } from "./site-audit-blog";
import { CookieCard } from "./site-audit-cookie";
import { DeliveryCard } from "./site-audit-delivery";
import { FooterCard } from "./site-audit-footer";
import { HeaderCard } from "./site-audit-header";
import { GenericPageCard } from "./site-audit-generic";
import { LandingCard } from "./site-audit-landing";
import { CategoriesCard } from "./site-audit-categories";
import { HubCard } from "./site-audit-hub";
import { PageSemanticsCtx, PageSemanticsSection } from "./site-audit-semantics";
import {
  AuditPill,
  CategoryCard,
  CtaChoices,
  ImageUpload,
  Decisions,
  Group,
  Image,
  k,
  LocField,
  PageTop,
  type Save,
  SectionFrame,
  type SetField,
  Text,
  TildaBlocks,
} from "./site-audit-parts";
import { facts, firstOpen, joinFacts } from "./site-audit-view";

export const siteAuditQuery = (projectId: string) =>
  queryOptions({
    queryKey: ["project", projectId, "site-audit"],
    queryFn: () => unwrap(api.GET("/api/projects/{id}/site-audit", { params: { path: { id: projectId } } })),
  });

const h = `${k}.home`;

export { AuditPill };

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
  const hub = data.cards.find((c) => c.card === "catalog-hub");
  const categories = data.cards.find((c) => c.card === "categories");
  const blog = data.cards.find((c) => c.card === "blog");
  const landingCard = data.cards.find((c) => c.card === "landing");
  const path = { params: { path: { id: projectId } } };

  return (
    <ImageUpload value={(file) => uploadSiteImage(projectId, file, t(`${k}.image.invalid`))}>
      <CtaChoices value={data.cta_choices}>
        <TildaBlocks
          value={{
            blocks: data.tilda,
            save: (block, rows) =>
              save(() =>
                unwrap(
                  api.PUT("/api/projects/{id}/site-audit/tilda", { params: { path: { id: projectId } }, body: { block, rows } }),
                ),
              ),
          }}
        >
          <PageSemanticsCtx
            value={{
              pages: data.semantics,
              save: (page, keywords) =>
                save(() => unwrap(api.PUT("/api/projects/{id}/site-audit/semantics", { ...path, body: { page, keywords } }))),
              analyze: (page) =>
                save(() => unwrap(api.POST("/api/projects/{id}/site-audit/semantics/analyze", { ...path, body: { page } }))),
              preview: async (rows) => {
                setError(null);
                try {
                  return await unwrap(
                    api.POST("/api/projects/{id}/site-audit/semantics/import/preview", { ...path, body: { rows } }),
                  );
                } catch (e) {
                  setError(e);
                  return null;
                }
              },
              apply: (page, mode, rows) =>
                save(() =>
                  unwrap(api.POST("/api/projects/{id}/site-audit/semantics/import", { ...path, body: { page, mode, rows } })),
                ),
            }}
          >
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
                <HomeCard
                  projectId={projectId}
                  status={home.status}
                  decision={home.decision ?? null}
                  home={data.home}
                  save={save}
                />
              )}
              {hub && (
                <div id="site-audit-catalog-hub">
                  <HubCard projectId={projectId} status={hub.status} decision={hub.decision ?? null} hub={data.hub} save={save} />
                </div>
              )}
              {categories && (
                <div id="site-audit-categories">
                  <CategoriesCard
                    projectId={projectId}
                    status={categories.status}
                    decision={categories.decision ?? null}
                    categories={data.categories}
                    sources={data.hub.sources}
                    save={save}
                  />
                </div>
              )}
              {blog && (
                <BlogCard
                  projectId={projectId}
                  status={blog.status}
                  decision={blog.decision ?? null}
                  blog={data.blog}
                  save={save}
                />
              )}
              {data.pages.map((page) => {
                const card = data.cards.find((c) => c.card === page.card);
                const delivery = data.cards.find((c) => c.card === "delivery");
                const cookie = data.cards.find((c) => c.card === "cookie");
                const header = data.cards.find((c) => c.card === "header");
                const footer = data.cards.find((c) => c.card === "footer");
                return (
                  <Fragment key={page.card}>
                    {page.card === "contacts" && delivery && (
                      <div id="site-audit-delivery">
                        <DeliveryCard
                          projectId={projectId}
                          status={delivery.status}
                          decision={delivery.decision ?? null}
                          delivery={data.delivery}
                          save={save}
                        />
                      </div>
                    )}
                    <GenericPageCard
                      projectId={projectId}
                      status={card?.status ?? page.page_status}
                      decision={card?.decision ?? null}
                      page={page}
                      save={save}
                    />
                    {page.card === "data-consent" && cookie && (
                      <div id="site-audit-cookie">
                        <CookieCard
                          projectId={projectId}
                          status={cookie.status}
                          decision={cookie.decision ?? null}
                          cookie={data.cookie}
                          save={save}
                        />
                      </div>
                    )}
                    {page.card === "data-consent" && header && (
                      <div id="site-audit-header">
                        <HeaderCard
                          projectId={projectId}
                          status={header.status}
                          decision={header.decision ?? null}
                          header={data.header}
                          save={save}
                        />
                      </div>
                    )}
                    {page.card === "data-consent" && footer && (
                      <div id="site-audit-footer">
                        <FooterCard
                          projectId={projectId}
                          status={footer.status}
                          decision={footer.decision ?? null}
                          footer={data.footer}
                          save={save}
                        />
                      </div>
                    )}
                  </Fragment>
                );
              })}
              {landingCard && (
                <LandingCard
                  projectId={projectId}
                  status={landingCard.status}
                  decision={landingCard.decision ?? null}
                  landing={data.landing}
                  save={save}
                />
              )}
            </div>
          </PageSemanticsCtx>
        </TildaBlocks>
      </CtaChoices>
    </ImageUpload>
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
      <PageTop
        value={home.page_needed}
        url={home.url}
        onChange={(page_needed) =>
          void save(() =>
            unwrap(api.PUT("/api/projects/{id}/site-audit/cards/{card}/page-needed", { ...params, body: { page_needed } })),
          )
        }
      />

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
            <PageSemanticsSection page="home" name={title} />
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
    <SectionFrame
      title={t(`${h}.sections.${section}`)}
      tilda={TILDA[section] ? t(`${h}.tilda.${section}`) : t(`${k}.tildaUnknown`)}
      status={status}
      open={open}
      block={`home:${section}`}
    >
      {children}
    </SectionFrame>
  );
}

function Field(props: { name: string; home: HomeAudit; setField: SetField; multiline?: boolean; cta?: boolean; rows?: number }) {
  const { home, ...rest } = props;
  return <LocField base={`${h}.fields`} fields={home.fields} {...rest} />;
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
              move={{ first: i === 0, last: i === home.categories.length - 1 }}
              imageSummary={t(`${k}.image.photo`)}
              ctaTitle={t(`${h}.ctaTitle`)}
              onImage={(v) => setField(`segment_image:${c.id}`, v)}
              save={save}
            />
          ))}
        </div>
      )}
    </>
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
