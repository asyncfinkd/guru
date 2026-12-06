import { type ServicePageAudit, unwrap } from "@guru/api-client";
import { useTranslation } from "react-i18next";

import { Alert, Card, Skeleton } from "../../components/ui";
import { api, errorMessage } from "../../lib/api";
import { StatusPill } from "../starting-point/status-pill";
import { SiteAuditContext, useSiteAudit } from "./site-audit";
import { Flagged } from "./site-audit-generic";
import { Decisions, k, LocField, PageTop, type Save, SectionFrame, type SetField } from "./site-audit-parts";
import { PageSemanticsSection } from "./site-audit-semantics";
import { ServicePreview } from "./site-audit-service-site";
import { SiteEditors, SiteWindow } from "./site-audit-site";

const sk = `${k}.service`;

/** Single-line texts of the template; the rest are textareas as on the live page. */
const SINGLE_LINE = new Set([
  "h1",
  "service_subhead",
  "service_social_proof",
  "service_hero_button",
  "service_pain_title",
  "service_pain_button",
  "service_cases_format",
  "service_process_title",
  "service_video",
  "service_process_buttons",
  "service_packages_title",
  "service_packages_subtitle",
  "service_price_title",
  "service_bonus",
  "service_calculator",
  "service_price_buttons",
  "service_faq_button",
  "service_contact_phone",
  "service_contact_messengers",
  "service_contact_hours",
  "service_final_offer",
  "service_final_trust",
  "service_final_button",
]);

/** «Страница услуги · Продукт/Услуга» of the selected service (docs/domain/01-gates-0-2.md «Страница услуги»). */
export function ServicePageBlock({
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
  if (!data.service_page_products.includes(productId)) return null;
  const page = data.services.find((p) => p.product_id === productId);
  const title = t(`${sk}.title`);
  return (
    <Card className="p-0" id="service-page-block">
      <details open className="group">
        <summary className="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
          <span className="font-semibold">{title}</span>
          <StatusPill
            status={page?.status ?? (data.service_page_decision === "implemented" ? "ready" : "not_started")}
          />
        </summary>
        <div className="flex flex-col gap-3 border-t border-line p-4 text-sm">
          {error != null && <Alert>{errorMessage(error, t("errors.generic"))}</Alert>}
          {page ? (
            <SiteAuditContext projectId={projectId} data={data} save={save} setError={setError}>
              <ServicePage projectId={projectId} page={page} save={save} />
            </SiteAuditContext>
          ) : (
            <>
              <p className="text-ink-muted">{t(`${sk}.empty`, { name })}</p>
              <button
                type="button"
                className="self-start rounded border border-line px-2 py-1 text-xs"
                onClick={() =>
                  void save(() =>
                    unwrap(
                      api.POST("/api/projects/{id}/site-audit/service-pages/{product}", {
                        params: { path: { id: projectId, product: productId } },
                      }),
                    ),
                  )
                }
              >
                {t(`${sk}.add`)}
              </button>
            </>
          )}
          <Decisions
            title={title}
            decision={data.service_page_decision ?? null}
            onChange={(decision) =>
              void save(() =>
                unwrap(
                  api.PUT("/api/projects/{id}/site-audit/product-cards/{kind}/decision", {
                    params: { path: { id: projectId, kind: "service-page" } },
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

function ServicePage({ projectId, page, save }: { projectId: string; page: ServicePageAudit; save: Save }) {
  const { t } = useTranslation();
  const path = { params: { path: { id: projectId, product: page.product_id } } };
  const setField: SetField = (key, value) =>
    void save(() =>
      unwrap(
        api.PATCH("/api/projects/{id}/site-audit/service-pages/{product}/fields", { ...path, body: { key, value } }),
      ),
    );
  const section = (key: string) => page.sections.find((s) => s.key === key);
  const setting = (field: string) => (
    <LocField
      base={`${k}.home.fields`}
      name={field}
      fields={page.fields}
      setField={setField}
      multiline={field !== "page_title"}
    />
  );
  return (
    <section className="flex flex-col gap-4">
      <div className="flex flex-wrap items-center gap-2">
        <input
          aria-label={t(`${k}.generic.landing.name`)}
          readOnly
          className="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-2 py-1 font-medium"
          value={page.name}
        />
        <small className="text-xs text-ink-faint">{t(`${k}.fromPlatform`)}</small>
        <StatusPill status={page.page_status} />
      </div>
      <PageTop
        value={page.page_needed}
        url={page.url}
        onChange={(page_needed) =>
          void save(() =>
            unwrap(
              api.PUT("/api/projects/{id}/site-audit/service-pages/{product}/page-needed", {
                ...path,
                body: { page_needed },
              }),
            ),
          )
        }
      />
      {page.page_needed === "needed" && (
        <>
          <SiteWindow url={page.url} label={t(`${sk}.site.window`)}>
            {page.sections
              .filter((s) => s.key !== "page_heading" && s.key !== "seo")
              .map((s) => (
                <SectionFrame
                  key={s.key}
                  title={t(`${sk}.sections.${s.key}`)}
                  tilda=""
                  status={s.status}
                  block={`service:${s.key}`}
                >
                  <ServicePreview section={s.key} fields={page.fields} />
                  <SiteEditors>
                    {s.fields.map((f) => (
                      <div key={f} className={SINGLE_LINE.has(f) ? "" : "@xl:col-span-2"}>
                        <Flagged
                          name={f}
                          label={t(`${sk}.fields.${f}.label`)}
                          hint={t(`${sk}.fields.${f}.hint`)}
                          multiline={!SINGLE_LINE.has(f)}
                          fields={page.fields}
                          setField={setField}
                        />
                      </div>
                    ))}
                  </SiteEditors>
                </SectionFrame>
              ))}
          </SiteWindow>
          <PageSemanticsSection page={`service:${page.product_id}`} name={page.name} />
          <SectionFrame
            title={t(`${k}.home.sections.page_heading`)}
            tilda={t(`${k}.home.tilda.page_heading`)}
            status={section("page_heading")?.status ?? "not_started"}
          >
            {setting("page_title")}
            {setting("page_description")}
          </SectionFrame>
          <SectionFrame
            title={t(`${k}.home.sections.seo`)}
            tilda={t(`${k}.home.tilda.seo`)}
            status={section("seo")?.status ?? "not_started"}
          >
            {setting("seo_title")}
            {setting("seo_description")}
            {setting("seo_keywords")}
          </SectionFrame>
        </>
      )}
    </section>
  );
}
