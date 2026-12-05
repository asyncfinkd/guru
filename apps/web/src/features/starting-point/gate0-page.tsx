import type { BlockStatus, GateDefinition, Product, ProductSelection, StartingPointStatus } from "@guru/api-client";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Card, SelectField, Skeleton } from "../../components/ui";
import {
  api,
  catalogQuery,
  errorMessage,
  productSelectionQuery,
  profileQuery,
  projectQuery,
  startingPointStatusQuery,
} from "../../lib/api";
import { productsInCategory } from "../passport/catalog-groups";
import { LazyDetails } from "./lazy-details";
import { BrandPurposeBlock } from "./brand-purpose";
import { blockAnchor, CompanyFoundationPanel } from "./company-foundation";
import { KeywordFoundationBlock } from "./keywords";
import { MarketingSystemBlock } from "./marketing";
import { OffersBlock } from "./offers";
import { PositioningBlock } from "./positioning";
import { ProductBlock } from "./product";
import { ProductFoundationPanel } from "./product-foundation";
import { ProductGoalSection } from "./product-goal";
import { ProjectGoalBlock } from "./project-goal";
import { SegmentationBlock } from "./segmentation";
import { UspBlock } from "./usp";
import { BasicInfoSkeleton, CompanyBlocksSkeleton, ProductPickerSkeleton } from "./skeletons";
import { StatusPill } from "./status-pill";

function Block({
  id,
  title,
  status,
  storageKey,
  children,
}: {
  id?: string;
  title: string;
  status: BlockStatus;
  storageKey: string;
  children: ReactNode;
}) {
  return (
    <LazyDetails
      id={id}
      storageKey={storageKey}
      className="rounded-xl border border-line bg-surface"
      bodyClassName="border-t border-line px-5 py-4"
      summary={
        <summary className="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
          <span className="text-sm font-medium">{title}</span>
          <StatusPill status={status} />
        </summary>
      }
    >
      {children}
    </LazyDetails>
  );
}

export function Gate0Page({ gate, projectId }: { gate: GateDefinition; projectId: string }) {
  const { t } = useTranslation();
  const status = useQuery(startingPointStatusQuery(projectId));
  if (status.isError) return <Alert>{errorMessage(status.error, t("errors.generic"))}</Alert>;
  return (
    <div className="flex flex-col gap-10">
      <header>
        <p className="text-sm font-medium text-ink-muted">{t("gates.number", { n: gate.display_number })}</p>
        <h1 className="mt-1 text-2xl font-semibold">{gate.title}</h1>
        {status.data ? (
          <p className="mt-2 text-sm text-ink-muted">
            {t("startingPoint.gate.progress", {
              blocks: status.data.blocks.filter((b) => b.counted).length,
              progress: status.data.progress,
            })}
          </p>
        ) : (
          <Skeleton className="mt-2 h-5 w-72" />
        )}
      </header>
      {status.data ? (
        <>
          <CompanySection projectId={projectId} status={status.data} />
          <ProductSection key={projectId} projectId={projectId} status={status.data} />
        </>
      ) : (
        <>
          <section>
            <SectionHeader title={t("startingPoint.gate.company")} lead={t("startingPoint.gate.companyLead")} />
            <CompanyBlocksSkeleton />
          </section>
          <section>
            <SectionHeader title={t("startingPoint.gate.product")} lead={t("startingPoint.gate.productLead")} />
            <ProductPickerSkeleton />
          </section>
        </>
      )}
    </div>
  );
}

function SectionHeader({ title, lead }: { title: string; lead: string }) {
  return (
    <div className="mb-4">
      <h2 className="text-lg font-semibold">{title}</h2>
      <p className="mt-1 text-sm text-ink-muted">{lead}</p>
    </div>
  );
}

function CompanySection({ projectId, status }: { projectId: string; status: StartingPointStatus }) {
  const { t } = useTranslation();
  return (
    <section>
      <SectionHeader title={t("startingPoint.gate.company")} lead={t("startingPoint.gate.companyLead")} />
      <div className="flex flex-col gap-2">
        <CompanyFoundationPanel projectId={projectId} />
        {status.blocks
          .filter((b) => b.scope === "company")
          .map((b) => (
            <Block
              key={b.key}
              id={blockAnchor(b.key)}
              storageKey={`${projectId}:starting-point:${b.key}`}
              title={t(`startingPoint.blocks.${b.key}`)}
              status={b.status}
            >
              {b.key === "basic-info" ? (
                <BasicInfo projectId={projectId} />
              ) : b.key === "project-goal" ? (
                <ProjectGoalBlock projectId={projectId} />
              ) : b.key === "brand-purpose" ? (
                <BrandPurposeBlock projectId={projectId} />
              ) : b.key === "segmentation" ? (
                <SegmentationBlock projectId={projectId} />
              ) : b.key === "positioning" ? (
                <PositioningBlock projectId={projectId} />
              ) : b.key === "usp" ? (
                <UspBlock projectId={projectId} />
              ) : b.key === "offer" ? (
                <OffersBlock projectId={projectId} />
              ) : b.key === "keyword-foundation" ? (
                <KeywordFoundationBlock projectId={projectId} />
              ) : b.key === "marketing-system" ? (
                <MarketingSystemBlock projectId={projectId} />
              ) : (
                <p className="text-sm text-ink-muted">{t("startingPoint.gate.notBuilt")}</p>
              )}
            </Block>
          ))}
      </div>
    </section>
  );
}

function BasicInfo({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const project = useQuery(projectQuery(projectId));
  const profile = useQuery(profileQuery(projectId));
  const rows: [string, string | null | undefined][] = [
    [t("startingPoint.passport.name"), project.data?.name],
    [t("startingPoint.passport.niche"), profile.data?.niche],
    [t("startingPoint.passport.website"), profile.data?.website],
    [t("startingPoint.passport.geography"), profile.data?.geography],
    [t("startingPoint.passport.description"), profile.data?.description],
  ];
  const error = project.error ?? profile.error;
  if (error) return <Alert>{errorMessage(error, t("errors.generic"))}</Alert>;
  return (
    <div className="flex flex-col gap-4">
      {!project.data || !profile.data ? (
        <BasicInfoSkeleton labels={rows.map(([label]) => label)} />
      ) : (
        <dl className="grid grid-cols-1 gap-x-6 gap-y-3 text-sm sm:grid-cols-[12rem_1fr]">
          {rows.map(([label, value]) => (
            <div key={label} className="contents">
              <dt className="text-ink-muted">{label}</dt>
              <dd className={value ? "text-ink" : "text-ink-faint"}>{value || t("startingPoint.gate.notSpecified")}</dd>
            </div>
          ))}
        </dl>
      )}
      <div>
        <Link
          to="/projects/$projectId/passport"
          params={{ projectId }}
          className="inline-flex h-9 items-center rounded-lg border border-line px-3 text-sm font-medium hover:bg-canvas"
        >
          {t("startingPoint.gate.openPassport")}
        </Link>
      </div>
    </div>
  );
}

type Filter = "all" | "filled" | "not_filled";

/** The chosen category (`""` = «Без категории») and product. */
type Selection = { categoryId: string | null; productId: string | null };

/** The user's last choice in this project, kept on the server. */
const fromServer = (s: ProductSelection): Selection => ({
  categoryId: s.uncategorized ? "" : (s.category_id ?? null),
  productId: s.product_id ?? null,
});

function ProductSection({ projectId, status }: { projectId: string; status: StartingPointStatus }) {
  const { t } = useTranslation();
  const catalog = useQuery(catalogQuery(projectId));
  const queryClient = useQueryClient();
  const saved = useQuery(productSelectionQuery(projectId));
  const [categoryId, setCategoryId] = useState<string | null>(null);
  const [productId, setProductId] = useState<string | null>(null);
  // Take the saved choice once, when it arrives; after that the selects are the source.
  const [restored, setRestored] = useState(false);
  if (!restored && (saved.data || saved.isError)) {
    setRestored(true);
    if (saved.data) {
      const s = fromServer(saved.data);
      setCategoryId(s.categoryId);
      setProductId(s.productId);
    }
  }
  const [filter, setFilter] = useState<Filter>("all");
  const productBlock = status.blocks.find((b) => b.key === "product");
  const statusOf = (p: Product): BlockStatus => status.products.find((s) => s.product_id === p.id)?.status ?? "not_started";
  const readyCount = (ps: Product[]) => ps.filter((p) => statusOf(p) === "ready").length;

  if (catalog.isError) return <Alert>{errorMessage(catalog.error, t("errors.generic"))}</Alert>;
  if (!productBlock) return null;
  if (!catalog.data || !restored)
    return (
      <section>
        <SectionHeader title={t("startingPoint.gate.product")} lead={t("startingPoint.gate.productLead")} />
        <ProductPickerSkeleton />
      </section>
    );
  const { categories, products } = catalog.data;
  const uncategorised = productsInCategory(products, "");
  const options = [
    ...categories.map((c) => ({ id: c.id, name: c.name })),
    ...(uncategorised.length ? [{ id: "", name: t("startingPoint.catalog.noCategory") }] : []),
  ];
  // A remembered category that no longer exists (or has no uncategorised products left) counts as none.
  const category = categoryId !== null && options.some((o) => o.id === categoryId) ? categoryId : null;
  const inCategory = category === null ? [] : productsInCategory(products, category);
  const filtered = inCategory.filter((p) =>
    filter === "all" ? true : filter === "filled" ? statusOf(p) === "ready" : statusOf(p) !== "ready",
  );
  const selected = inCategory.find((p) => p.id === productId) ?? null;

  const choose = (next: Selection) => {
    setCategoryId(next.categoryId);
    setProductId(next.productId);
    void api
      .PUT("/api/projects/{id}/product-selection", {
        params: { path: { id: projectId } },
        body: {
          category_id: next.categoryId || null,
          uncategorized: next.categoryId === "",
          product_id: next.productId,
        },
      })
      .then(({ data }) => data && queryClient.setQueryData(productSelectionQuery(projectId).queryKey, data));
  };
  const chooseCategory = (id: string | null) => {
    setFilter("all");
    choose({ categoryId: id, productId: id === null ? null : (productsInCategory(products, id)[0]?.id ?? null) });
  };
  const productSuffix = (p: Product) => {
    const s = statusOf(p);
    return s === "ready"
      ? t("startingPoint.gate.productReady")
      : t(`startingPoint.status.${s === "in_progress" ? "in_progress" : "not_started"}`);
  };
  const ready = readyCount(inCategory);

  return (
    <section>
      <SectionHeader title={t("startingPoint.gate.product")} lead={t("startingPoint.gate.productLead")} />
      {
        <Card className="flex flex-col gap-4 p-5">
          <div>
            <SelectField
              label={t("startingPoint.gate.pickCategory")}
              value={category ?? "__none"}
              onChange={(e) => chooseCategory(e.target.value === "__none" ? null : e.target.value)}
            >
              <option value="__none">
                {options.length ? t("startingPoint.gate.choose") : t("startingPoint.gate.createCategoryFirst")}
              </option>
              {options.map((o) => {
                const ps = productsInCategory(products, o.id);
                return (
                  <option key={o.id} value={o.id}>
                    {t("startingPoint.gate.categoryOption", {
                      name: o.name,
                      ready: readyCount(ps),
                      total: ps.length,
                    })}
                  </option>
                );
              })}
            </SelectField>
            {category !== null && (
              <p className="mt-2 text-xs text-ink-muted">
                {t("startingPoint.gate.categorySummary", {
                  total: inCategory.length,
                  ready,
                  left: inCategory.length - ready,
                })}
              </p>
            )}
          </div>
          <SelectField
            label={t("startingPoint.gate.pickProduct")}
            value={productId ?? ""}
            disabled={category === null}
            onChange={(e) => choose({ categoryId: category, productId: e.target.value || null })}
          >
            <option value="">
              {category === null ? t("startingPoint.gate.pickCategoryFirst") : t("startingPoint.gate.choose")}
            </option>
            {filtered.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name} · {productSuffix(p)}
              </option>
            ))}
          </SelectField>
          {
            <div className="flex gap-2" role="group">
              {(
                [
                  ["all", t("startingPoint.gate.all", { count: inCategory.length })],
                  ["filled", t("startingPoint.gate.filled", { count: ready })],
                  [
                    "not_filled",
                    t("startingPoint.gate.notFilled", {
                      count: inCategory.length - ready,
                    }),
                  ],
                ] as const
              ).map(([key, label]) => (
                <button
                  key={key}
                  type="button"
                  aria-pressed={filter === key}
                  onClick={() => setFilter(key)}
                  className="rounded-full border border-line px-3 py-1 text-xs text-ink-muted aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand"
                >
                  {label}
                </button>
              ))}
            </div>
          }
        </Card>
      }
      {selected && (
        <div className="mt-2 flex flex-col gap-2">
          <ProductGoalSection key={`goal-${selected.id}`} projectId={projectId} productId={selected.id} />
          <ProductFoundationPanel key={`foundation-${selected.id}`} projectId={projectId} productId={selected.id} />
        </div>
      )}
      <div className="mt-2">
        <Block
          id={blockAnchor("product")}
          storageKey={`${projectId}:starting-point:product`}
          title={t("startingPoint.blocks.product")}
          status={selected ? statusOf(selected) : "not_started"}
        >
          {selected ? (
            <ProductBlock projectId={projectId} product={selected} />
          ) : (
            <p className="text-sm text-ink-muted">
              {products.length ? t("startingPoint.gate.pickProductFirst") : t("startingPoint.gate.addProductFirst")}
            </p>
          )}
        </Block>
      </div>
    </section>
  );
}
