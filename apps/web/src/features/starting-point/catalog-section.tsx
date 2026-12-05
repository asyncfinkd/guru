import { ApiError, type Category, type Product, unwrap } from "@guru/api-client";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button, Card, SelectField, TextField } from "../../components/ui";
import { api, catalogQuery, errorMessage } from "../../lib/api";
import { fieldError, validationField } from "./field-error";

function useInvalidateCatalog(projectId: string) {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: catalogQuery(projectId).queryKey });
}

/** One message for a failed catalog mutation: conflicts get a fixed text, the rest the server's. */
function MutationError({ error, skipField }: { error: unknown; skipField?: boolean }) {
  const { t } = useTranslation();
  if (!error || (skipField && validationField(error))) return null;
  const conflict = error instanceof ApiError && error.status === 409;
  return <Alert>{conflict ? t("startingPoint.catalog.conflict") : errorMessage(error, t("errors.generic"))}</Alert>;
}

export function CatalogSection({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const catalog = useQuery(catalogQuery(projectId));
  if (catalog.isError) return <Alert>{errorMessage(catalog.error, t("errors.generic"))}</Alert>;
  if (!catalog.data) return null;
  const { categories, products } = catalog.data;
  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-lg font-semibold">{t("startingPoint.catalog.title")}</h2>
      <CategoriesCard projectId={projectId} categories={categories} />
      <ProductsCard projectId={projectId} categories={categories} products={products} />
    </section>
  );
}

// ---------- categories ----------

function CategoriesCard({ projectId, categories }: { projectId: string; categories: Category[] }) {
  const { t } = useTranslation();
  const invalidate = useInvalidateCatalog(projectId);
  const [name, setName] = useState("");
  const create = useMutation({
    mutationFn: () => unwrap(api.POST("/api/projects/{id}/categories", { params: { path: { id: projectId } }, body: { name } })),
    onSuccess: async () => {
      setName("");
      await invalidate();
    },
  });
  const submit = (e: FormEvent) => {
    e.preventDefault();
    create.mutate();
  };
  return (
    <Card>
      <h3 className="border-b border-line px-5 py-3 text-sm font-medium">{t("startingPoint.catalog.categories")}</h3>
      {categories.length === 0 && <p className="px-5 py-4 text-sm text-ink-muted">{t("startingPoint.catalog.noCategories")}</p>}
      <ul className="divide-y divide-line">
        {categories.map((c) => (
          <CategoryRow key={c.id} projectId={projectId} category={c} />
        ))}
      </ul>
      <form onSubmit={submit} className="flex items-start gap-2 border-t border-line px-5 py-4" noValidate>
        <TextField
          className="flex-1"
          label={t("startingPoint.catalog.newCategory")}
          value={name}
          error={fieldError(create.error, "name")}
          onChange={(e) => setName(e.target.value)}
        />
        <Button type="submit" className="mt-7" disabled={create.isPending}>
          {t("startingPoint.catalog.addCategory")}
        </Button>
      </form>
      {create.error && !validationField(create.error) && (
        <div className="px-5 pb-4">
          <MutationError error={create.error} />
        </div>
      )}
    </Card>
  );
}

function CategoryRow({ projectId, category }: { projectId: string; category: Category }) {
  const { t } = useTranslation();
  const invalidate = useInvalidateCatalog(projectId);
  const [editing, setEditing] = useState(false);
  const [name, setName] = useState(category.name);
  const path = { id: projectId, category_id: category.id };

  const rename = useMutation({
    mutationFn: () =>
      unwrap(
        api.PATCH("/api/projects/{id}/categories/{category_id}", {
          params: { path, header: { "If-Match": String(category.version) } },
          body: { name },
        }),
      ),
    onSuccess: () => setEditing(false),
    onSettled: invalidate,
  });
  const remove = useMutation({
    mutationFn: () => unwrap(api.DELETE("/api/projects/{id}/categories/{category_id}", { params: { path } })),
    onSettled: invalidate,
  });

  return (
    <li className="flex flex-col gap-2 px-5 py-3">
      {editing ? (
        <form
          className="flex items-start gap-2"
          noValidate
          onSubmit={(e) => {
            e.preventDefault();
            rename.mutate();
          }}
        >
          <TextField
            className="flex-1"
            label={t("startingPoint.catalog.rename")}
            autoFocus
            value={name}
            error={fieldError(rename.error, "name")}
            onChange={(e) => setName(e.target.value)}
          />
          <Button type="submit" className="mt-7 h-10" disabled={rename.isPending}>
            {t("startingPoint.catalog.save")}
          </Button>
          <Button
            variant="ghost"
            className="mt-7 h-10"
            onClick={() => {
              setEditing(false);
              setName(category.name);
              rename.reset();
            }}
          >
            {t("startingPoint.catalog.cancel")}
          </Button>
        </form>
      ) : (
        <div className="flex items-center gap-2">
          <span className="flex-1 text-sm">{category.name}</span>
          <Button variant="ghost" className="h-8 px-3" onClick={() => setEditing(true)}>
            {t("startingPoint.catalog.rename")}
          </Button>
          <Button
            variant="ghost"
            className="h-8 px-3"
            disabled={remove.isPending}
            onClick={() => {
              if (window.confirm(t("startingPoint.catalog.deleteCategoryConfirm", { name: category.name }))) remove.mutate();
            }}
          >
            {t("startingPoint.catalog.delete")}
          </Button>
        </div>
      )}
      <MutationError error={rename.error ?? remove.error} skipField />
    </li>
  );
}

// ---------- products ----------

type ProductDraft = { name: string; url: string; primary: string; additional: string[] };

const emptyDraft: ProductDraft = { name: "", url: "", primary: "", additional: [] };

function toBody(d: ProductDraft) {
  return {
    name: d.name,
    url: d.url.trim() === "" ? null : d.url,
    primary_category_id: d.primary || null,
    additional_category_ids: d.additional.filter((id) => id !== d.primary),
  };
}

function ProductsCard({ projectId, categories, products }: { projectId: string; categories: Category[]; products: Product[] }) {
  const { t } = useTranslation();
  const [adding, setAdding] = useState(false);
  return (
    <Card>
      <h3 className="border-b border-line px-5 py-3 text-sm font-medium">{t("startingPoint.catalog.products")}</h3>
      {products.length === 0 && !adding && <p className="px-5 py-4 text-sm text-ink-muted">{t("startingPoint.catalog.noProducts")}</p>}
      <ul className="divide-y divide-line">
        {products.map((p) => (
          <ProductRow key={p.id} projectId={projectId} product={p} categories={categories} />
        ))}
      </ul>
      <div className="border-t border-line px-5 py-4">
        {adding ? (
          <ProductForm projectId={projectId} categories={categories} onDone={() => setAdding(false)} />
        ) : (
          <Button variant="secondary" onClick={() => setAdding(true)}>
            {t("startingPoint.catalog.addProduct")}
          </Button>
        )}
      </div>
    </Card>
  );
}

function ProductRow({ projectId, product, categories }: { projectId: string; product: Product; categories: Category[] }) {
  const { t } = useTranslation();
  const invalidate = useInvalidateCatalog(projectId);
  const [editing, setEditing] = useState(false);
  const remove = useMutation({
    mutationFn: () =>
      unwrap(api.DELETE("/api/projects/{id}/products/{product_id}", { params: { path: { id: projectId, product_id: product.id } } })),
    onSettled: invalidate,
  });
  const nameOf = (id: string) => categories.find((c) => c.id === id)?.name;
  const primary = product.primary_category_id ? nameOf(product.primary_category_id) : undefined;
  const additional = product.additional_category_ids.map(nameOf).filter(Boolean).join(", ");

  if (editing) {
    return (
      <li className="px-5 py-4">
        <ProductForm projectId={projectId} categories={categories} product={product} onDone={() => setEditing(false)} />
      </li>
    );
  }
  return (
    <li className="flex flex-col gap-2 px-5 py-3">
      <div className="flex items-start gap-2">
        <div className="min-w-0 flex-1">
          <p className="text-sm font-medium">{product.name}</p>
          {product.url && (
            <a href={product.url} target="_blank" rel="noreferrer" className="block truncate text-xs text-brand hover:underline">
              {product.url}
            </a>
          )}
          <p className="text-xs text-ink-muted">
            {primary ?? t("startingPoint.catalog.noCategory")}
            {additional && ` · ${additional}`}
          </p>
        </div>
        <Button variant="ghost" className="h-8 px-3" onClick={() => setEditing(true)}>
          {t("startingPoint.catalog.edit")}
        </Button>
        <Button
          variant="ghost"
          className="h-8 px-3"
          disabled={remove.isPending}
          onClick={() => {
            if (window.confirm(t("startingPoint.catalog.deleteProductConfirm", { name: product.name }))) remove.mutate();
          }}
        >
          {t("startingPoint.catalog.delete")}
        </Button>
      </div>
      <MutationError error={remove.error} />
    </li>
  );
}

function ProductForm({
  projectId,
  categories,
  product,
  onDone,
}: {
  projectId: string;
  categories: Category[];
  product?: Product;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const invalidate = useInvalidateCatalog(projectId);
  const [draft, setDraft] = useState<ProductDraft>(
    product
      ? { name: product.name, url: product.url ?? "", primary: product.primary_category_id ?? "", additional: product.additional_category_ids }
      : emptyDraft,
  );

  const save = useMutation({
    mutationFn: () =>
      product
        ? unwrap(
            api.PATCH("/api/projects/{id}/products/{product_id}", {
              params: { path: { id: projectId, product_id: product.id }, header: { "If-Match": String(product.version) } },
              body: toBody(draft),
            }),
          )
        : unwrap(api.POST("/api/projects/{id}/products", { params: { path: { id: projectId } }, body: toBody(draft) })),
    onSuccess: async () => {
      await invalidate();
      onDone();
    },
    onError: (err) => {
      if (err instanceof ApiError && err.status === 409) void invalidate();
    },
  });

  const toggle = (id: string) =>
    setDraft({ ...draft, additional: draft.additional.includes(id) ? draft.additional.filter((x) => x !== id) : [...draft.additional, id] });

  return (
    <form
      className="flex flex-col gap-4"
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        save.mutate();
      }}
    >
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <TextField
          label={t("startingPoint.catalog.productName")}
          autoFocus
          value={draft.name}
          error={fieldError(save.error, "name")}
          onChange={(e) => setDraft({ ...draft, name: e.target.value })}
        />
        <TextField
          label={t("startingPoint.catalog.productUrl")}
          inputMode="url"
          placeholder="https://"
          value={draft.url}
          error={fieldError(save.error, "url")}
          onChange={(e) => setDraft({ ...draft, url: e.target.value })}
        />
        <SelectField
          label={t("startingPoint.catalog.primaryCategory")}
          value={draft.primary}
          error={fieldError(save.error, "categories")}
          onChange={(e) => setDraft({ ...draft, primary: e.target.value })}
        >
          <option value="">{t("startingPoint.catalog.noCategory")}</option>
          {categories.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </SelectField>
        {categories.length > 1 && (
          <fieldset className="flex flex-col gap-1.5">
            <legend className="mb-1.5 text-sm font-medium">{t("startingPoint.catalog.additionalCategories")}</legend>
            {categories
              .filter((c) => c.id !== draft.primary)
              .map((c) => (
                <label key={c.id} className="flex items-center gap-2 text-sm">
                  <input type="checkbox" className="accent-brand" checked={draft.additional.includes(c.id)} onChange={() => toggle(c.id)} />
                  {c.name}
                </label>
              ))}
          </fieldset>
        )}
      </div>
      <div className="flex gap-2">
        <Button type="submit" disabled={save.isPending}>
          {t("startingPoint.catalog.save")}
        </Button>
        <Button variant="ghost" onClick={onDone}>
          {t("startingPoint.catalog.cancel")}
        </Button>
      </div>
      <MutationError error={save.error} skipField />
    </form>
  );
}
