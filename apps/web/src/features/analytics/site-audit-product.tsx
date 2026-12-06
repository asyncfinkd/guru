import {
  type BlockStatus,
  type ProductPageAudit,
  type ProductPageSection,
  type SiteDecision,
  unwrap,
} from "@guru/api-client";
import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Card, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { StatusPill } from "../starting-point/status-pill";
import { SiteAuditContext, useSiteAudit } from "./site-audit";
import {
  Decisions,
  isCtaKey,
  k,
  ProductCtaChoices,
  type Save,
  SectionFrame,
  SiteCaption,
  Text,
} from "./site-audit-parts";
import { Conditions, CopyFromCard, Gallery, Reviews, SinglePhoto } from "./site-audit-product-parts";
import { PageSemanticsSection } from "./site-audit-semantics";
import { SiteButton, SiteCtaField, SiteFrame, SitePlaceholder, SitePreview } from "./site-audit-site";
import { phoneMask } from "./site-audit-view";

const pk = `${k}.product`;

/** «Карточка товара · Продукт/Услуга» of the selected product (docs/domain/01-gates-0-2.md «Карточка товара»). */
export function ProductCardBlock({
  projectId,
  productId,
  name,
}: {
  projectId: string;
  productId: string;
  name: string;
}) {
  const { t } = useTranslation();
  const { audit, save, error, setError } = useSiteAudit(projectId);
  if (audit.isError) return <Alert>{errorMessage(audit.error, t("errors.generic"))}</Alert>;
  if (!audit.data) return <Skeleton className="h-24 w-full rounded-xl" />;
  const data = audit.data;
  if (!data.product_card_products.includes(productId)) return null;
  const page = data.products.find((p) => p.product_id === productId);
  return (
    <Card className="p-0" id="product-card-block">
      <details open className="group">
        <summary className="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
          <span className="font-semibold">{t(`${pk}.title`)}</span>
          <StatusPill
            status={page?.status ?? (data.product_card_decision === "implemented" ? "ready" : "not_started")}
          />
        </summary>
        <div className="flex flex-col gap-3 border-t border-line p-4 text-sm">
          {error != null && <Alert>{errorMessage(error, t("errors.generic"))}</Alert>}
          {page ? (
            <SiteAuditContext projectId={projectId} data={data} save={save} setError={setError}>
              <ProductCtaChoices value={page.cta_choices}>
                <ProductPage projectId={projectId} page={page} save={save} />
              </ProductCtaChoices>
            </SiteAuditContext>
          ) : (
            <>
              <p className="text-ink-muted">{t(`${pk}.empty`, { name })}</p>
              <button
                type="button"
                className="self-start rounded border border-line px-2 py-1 text-xs"
                onClick={() =>
                  void save(() =>
                    unwrap(
                      api.POST("/api/projects/{id}/site-audit/product-pages/{product}", {
                        params: { path: { id: projectId, product: productId } },
                      }),
                    ),
                  )
                }
              >
                {t(`${pk}.add`)}
              </button>
            </>
          )}
          <Decisions
            title={t(`${pk}.title`)}
            decision={data.product_card_decision ?? null}
            onChange={(decision) =>
              void save(() =>
                unwrap(
                  api.PUT("/api/projects/{id}/site-audit/product-cards/{kind}/decision", {
                    params: { path: { id: projectId, kind: "product-card" } },
                    body: { decision },
                  }),
                ),
              )
            }
          />
        </div>
      </details>
    </Card>
  );
}

function ProductPage({ projectId, page, save }: { projectId: string; page: ProductPageAudit; save: Save }) {
  const { t } = useTranslation();
  const path = { params: { path: { id: projectId, product: page.product_id } } };
  const value = (key: string) => page.fields[key] ?? "";
  const shown = (key: string) => value(key).trim() || page.defaults[key] || "";
  const setField = (key: string, next: string) =>
    void save(() =>
      unwrap(
        api.PATCH("/api/projects/{id}/site-audit/product-pages/{product}/fields", {
          ...path,
          body: { key, value: next },
        }),
      ),
    );
  const field = (
    key: string,
    opts: { multiline?: boolean; rows?: number; placeholder?: string; base?: string } = {},
  ) => {
    const base = opts.base ?? `${pk}.fields`;
    return (
      <Text
        key={key}
        label={t(`${base}.${key}.label`)}
        hint={t(`${base}.${key}.hint`)}
        value={value(key)}
        placeholder={opts.placeholder ?? " "}
        multiline={opts.multiline}
        rows={opts.rows}
        pickCta={isCtaKey(key)}
        onSave={(v) => setField(key, v)}
      />
    );
  };
  const pages = "/api/projects/{id}/site-audit/product-pages/{product}";
  const photos = {
    add: (values: string[]) => void save(() => unwrap(api.POST(`${pages}/photos`, { ...path, body: { values } }))),
    remove: (value: string) =>
      void save(() => unwrap(api.POST(`${pages}/photos/remove`, { ...path, body: { value } }))),
    main: (value: string) => void save(() => unwrap(api.PUT(`${pages}/photos/main`, { ...path, body: { value } }))),
  };
  const conditions = {
    add: () => void save(() => unwrap(api.POST(`${pages}/conditions`, path))),
    change: (condition: string, key: "title" | "description", value: string) =>
      void save(() =>
        unwrap(
          api.PATCH(`${pages}/conditions/{condition}`, {
            params: { path: { ...path.params.path, condition } },
            body: { key, value },
          }),
        ),
      ),
    remove: (condition: string) =>
      void save(() =>
        unwrap(
          api.POST(`${pages}/conditions/{condition}/remove`, { params: { path: { ...path.params.path, condition } } }),
        ),
      ),
  };
  const copy = (block: "delivery" | "meaning", from: string) =>
    void save(() => unwrap(api.POST(`${pages}/copy`, { ...path, body: { block, from } })));
  const state = (s: ProductPageSection) => page.sections.find((x) => x.section === s);
  const decide = (s: ProductPageSection, decision: SiteDecision | null) =>
    void save(() =>
      unwrap(
        api.PUT("/api/projects/{id}/site-audit/product-pages/{product}/sections/{section}/decision", {
          params: { path: { ...path.params.path, section: s } },
          body: { decision },
        }),
      ),
    );
  const decisions = (s: ProductPageSection, title: string) => (
    <Decisions title={title} decision={state(s)?.decision ?? null} onChange={(next) => decide(s, next)} />
  );
  const section = (s: ProductPageSection, n: number | null, title: string, body: ReactNode, tilda?: string) => {
    const st = state(s);
    const status: BlockStatus = st?.status ?? "in_progress";
    const heading = n ? `${n}. ${title}` : title;
    return (
      <SectionFrame
        key={s}
        title={heading}
        tilda={tilda ?? (st?.tilda ? `Tilda: ${st.tilda}` : "")}
        status={status}
        label={status === "not_required" ? t(`${k}.notCounted`) : undefined}
        block={`product:${s}`}
        site
      >
        {body}
        {decisions(s, title)}
      </SectionFrame>
    );
  };
  const sec = (s: Exclude<ProductPageSection, "page_semantics" | "page_heading" | "seo">) => t(`${pk}.sections.${s}`);
  const setting = (key: string) => field(key, { base: `${k}.home.fields`, multiline: key !== "page_title" });
  const semantics = state("page_semantics");

  return (
    <div className="flex flex-col gap-3">
      {section(
        "hero",
        1,
        sec("hero"),
        <SiteFrame>
          <div className="flex min-w-0 flex-col">
            <SiteCaption label={t(`${pk}.path.title`)} hint={t(`${pk}.path.hint`)} />
            <nav
              aria-label={t(`${pk}.path.label`)}
              className="mt-[5px] flex min-h-[42px] flex-wrap items-center gap-1.5 rounded-lg border border-line bg-surface px-[11px] py-[9px] font-semibold"
            >
              {page.path.map((crumb, i) => {
                const label = crumb.name ?? (i === 2 ? t(`${pk}.path.noCategory`) : t(`${pk}.path.noProduct`));
                const last = i === page.path.length - 1;
                return (
                  <span key={i} className="flex items-center gap-1.5">
                    {i > 0 && (
                      <span aria-hidden="true" className="text-ink-muted">
                        →
                      </span>
                    )}
                    {crumb.href ? (
                      <a href={crumb.href} target="_blank" rel="noopener noreferrer" className="hover:underline">
                        {label}
                      </a>
                    ) : (
                      <span aria-current={last ? "page" : undefined}>{label}</span>
                    )}
                  </span>
                );
              })}
            </nav>
          </div>
          <div className="grid min-w-0 items-start gap-[clamp(20px,4vw,48px)] @3xl:grid-cols-[minmax(270px,0.92fr)_minmax(0,1.08fr)]">
            <Gallery page={page} hero onAdd={photos.add} onRemove={photos.remove} onMain={photos.main} />
            <div className="flex min-w-0 flex-col gap-[15px]">
              <Text
                label={t(`${pk}.fields.h1.label`)}
                hint={t(`${pk}.fields.h1.hint`)}
                value={value("h1")}
                placeholder=" "
                inputClassName="py-0.5 text-[clamp(24px,2.4vw,32px)] leading-tight font-bold tracking-tight"
                onSave={(v) => setField("h1", v)}
              />
              {field("price")}
              <div className="flex flex-col gap-[7px]">
                <span className="text-[11px] font-bold text-ink-muted">{t(`${pk}.heroCta`)}</span>
                <div className="flex flex-wrap gap-[9px]">
                  {(["button_primary", "button_secondary"] as const).map((key) => (
                    <SiteCtaField
                      key={key}
                      label={t(`${pk}.${key === "button_primary" ? "primaryButton" : "secondaryButton"}`)}
                      value={shown(key)}
                      placeholder={page.defaults[key]}
                      variant={key === "button_primary" ? "primary" : "secondary"}
                      onSave={(v) => setField(key, v)}
                    />
                  ))}
                </div>
              </div>
              {field("short_description", { multiline: true, rows: 4 })}
            </div>
          </div>
        </SiteFrame>,
      )}
      {section(
        "gallery",
        2,
        sec("gallery"),
        <>
          <span className="text-xs text-ink-muted">{t(`${pk}.photos.galleryCaption`)}</span>
          <Gallery page={page} onAdd={photos.add} onRemove={photos.remove} onMain={photos.main} />
        </>,
      )}
      {section(
        "delivery",
        3,
        sec("delivery"),
        <>
          <CopyFromCard
            sources={page.delivery_sources}
            block="delivery"
            filled={page.delivery_filled}
            onCopy={(from) => copy("delivery", from)}
          />
          {field("delivery_title")}
          {field("delivery_description", { multiline: true })}
          <Conditions page={page} onAdd={conditions.add} onChange={conditions.change} onRemove={conditions.remove} />
        </>,
      )}
      {section(
        "meaning",
        4,
        sec("meaning"),
        <>
          <CopyFromCard
            sources={page.meaning_sources}
            block="meaning"
            filled={page.meaning_filled}
            onCopy={(from) => copy("meaning", from)}
          />
          {field("meaning_title")}
          {field("meaning_text", { multiline: true })}
          <SinglePhoto
            value={value("meaning_photo")}
            label={t(`${pk}.photos.meaning`)}
            empty={`▧ ${t(`${pk}.photos.meaningEmpty`)}`}
            removeLabel={t(`${pk}.photos.meaningRemove`)}
            onChange={(v) => setField("meaning_photo", v)}
          />
          {field("meaning_button")}
        </>,
      )}
      {section("creation", 5, sec("creation"), field("creation", { multiline: true }))}
      {section(
        "reviews",
        6,
        sec("reviews"),
        <>
          {field("reviews_title", { placeholder: t(`${pk}.reviewsTitlePlaceholder`) })}
          <Reviews page={page} setField={setField} />
          <HasCases value={value("reviews_has_cases")} onChange={(v) => setField("reviews_has_cases", v)} />
        </>,
      )}
      {section("final_cta", 7, sec("final_cta"), <FinalCta page={page} shown={shown} field={field} />)}
      {section(
        "related",
        8,
        sec("related"),
        <>
          <span className="text-xs text-ink-muted">{t(`${pk}.related.caption`)}</span>
          <div className="grid grid-cols-3 gap-2">
            {[0, 1, 2].map((i) => (
              <SitePlaceholder key={i} title={t(`${pk}.related.image`)} />
            ))}
          </div>
        </>,
      )}
      <PageSemanticsSection
        page={`product:${page.product_id}`}
        name={page.name}
        status={semantics?.status ?? "in_progress"}
      >
        {decisions("page_semantics", t(`${k}.semantics.title`))}
      </PageSemanticsSection>
      {section(
        "page_heading",
        null,
        t(`${k}.home.sections.page_heading`),
        <>
          {setting("page_title")}
          {setting("page_description")}
        </>,
        t(`${k}.home.tilda.page_heading`),
      )}
      {section(
        "seo",
        null,
        t(`${k}.home.sections.seo`),
        <>
          {setting("seo_title")}
          {setting("seo_description")}
          {setting("seo_keywords")}
        </>,
        t(`${pk}.seoTilda`),
      )}
    </div>
  );
}

/** «Есть отзывы/кейсы»: Да / Нет, «Не указано» while unanswered. */
function HasCases({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const { t } = useTranslation();
  return (
    <div role="group" aria-label={t(`${pk}.hasCases`)} className="flex flex-wrap items-center gap-2">
      <strong className="text-xs">{t(`${pk}.hasCases`)}</strong>
      {(["yes", "no"] as const).map((v) => (
        <button
          key={v}
          type="button"
          aria-pressed={value === v}
          onClick={() => onChange(v)}
          className="rounded-full border border-line px-3 py-0.5 text-xs aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand"
        >
          {t(`${pk}.${v}`)}
        </button>
      ))}
      {value === "" && <span className="text-xs text-ink-faint">{t(`${pk}.unset`)}</span>}
    </div>
  );
}

/** «7. Финальный CTA» (`goatProductCardFinalCtaFormV552`): the form as the visitor sees it, then «Редактировать
 * тексты и CTA». */
function FinalCta({
  page,
  shown,
  field,
}: {
  page: ProductPageAudit;
  shown: (key: string) => string;
  field: (key: string, opts?: { multiline?: boolean }) => ReactNode;
}) {
  const { t } = useTranslation();
  const [phone, setPhone] = useState("");
  const f = `${pk}.final`;
  return (
    <div className="flex flex-col gap-3">
      <SitePreview label={t(`${k}.site.preview`)}>
        <h2 className="text-base font-semibold">{shown("final_heading")}</h2>
        <p className="text-ink-muted">{shown("final_cta_description")}</p>
        <label className="flex flex-col">
          <span className="sr-only">{t(`${f}.name`)}</span>
          <input
            type="text"
            autoComplete="off"
            className="rounded-lg border border-line px-2 py-1.5"
            placeholder={shown("final_cta_name")}
          />
        </label>
        <label className="flex flex-col gap-1">
          <span className="text-xs">{shown("final_cta_phone")}</span>
          <input
            type="tel"
            inputMode="tel"
            autoComplete="off"
            maxLength={18}
            className="rounded-lg border border-line px-2 py-1.5"
            placeholder={t(`${f}.phonePlaceholder`)}
            value={phone}
            onChange={(e) => setPhone(phoneMask(e.target.value))}
          />
        </label>
        <label className="flex flex-col">
          <span className="sr-only">{t(`${f}.topic`)}</span>
          <textarea
            rows={3}
            className="rounded-lg border border-line px-2 py-1.5"
            placeholder={shown("final_cta_topic")}
          />
        </label>
        <div className="flex flex-wrap items-center gap-2 text-xs">
          <label className="flex items-center gap-2">
            <input type="checkbox" />
            <span>{shown("final_cta_consent")}</span>
          </label>
          {page.consent_url ? (
            <a href={page.consent_url} target="_blank" rel="noopener noreferrer" className="text-brand hover:underline">
              {shown("final_cta_consent_link")}
            </a>
          ) : (
            <span className="text-ink-faint">{t(`${f}.noConsentUrl`)}</span>
          )}
        </div>
        <SiteButton text={shown("final_cta_button")} />
      </SitePreview>
      <details className="rounded-lg border border-line">
        <summary className="cursor-pointer px-3 py-2 text-xs font-medium">{t(`${f}.edit`)}</summary>
        <div className="flex flex-col gap-3 border-t border-line p-3">
          {field("final_heading")}
          {field("final_cta_description", { multiline: true })}
          {field("final_cta_name")}
          {field("final_cta_phone")}
          {field("final_cta_topic")}
          {field("final_cta_consent")}
          {field("final_cta_consent_link")}
          {field("final_cta_button")}
          {field("final_cta_destination")}
        </div>
      </details>
    </div>
  );
}
