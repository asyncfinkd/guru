import type { BlockStatus, Product, ProductSelection } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { DisclosureScope } from '../../components/disclosure';
import { Alert, Card, SelectField } from '../../components/ui';
import { catalogQuery, errorMessage } from '../../lib/api';
import {
  useSaveProductSelection,
  useSelectedProduct,
} from '../../lib/product-selection';
import { productsInCategory } from '../passport/catalog-groups';
import { ProductPickerSkeleton } from './skeletons';

type Filter = 'all' | 'filled' | 'not_filled';

function resolveCategory(
  selection: ProductSelection | undefined,
  options: { id: string }[],
) {
  const categoryId = selection?.uncategorized ? '' : selection?.category_id;
  // A deleted category or an empty «Без категории» has no matching option.
  return options.find((option) => option.id === categoryId)?.id ?? null;
}

function productChoice(categoryId: string | null, productId: string | null) {
  return {
    category_id: categoryId || null,
    uncategorized: categoryId === '',
    product_id: productId,
  };
}

function filterProducts(
  products: Product[],
  filter: Filter,
  readiness: (p: Product) => BlockStatus,
) {
  if (filter === 'all') return products;
  const filled = filter === 'filled';
  return products.filter((p) => (readiness(p) === 'ready') === filled);
}

function productHint(hasCategory: boolean, total: number, visible: number) {
  if (!hasCategory) return 'pickCategoryFirst';
  if (!total) return 'noProducts';
  return visible ? 'chooseProduct' : 'noFiltered';
}

/** «Для какой категории / какого продукта фиксируем данные?», filters Все / Заполнены / Не заполнены and the path
 * «Проект → Категория → Продукт» (legacy `guruV194ProductSelectHtml`, one selection for every gate). `readiness`
 * is the gate's own product status; `suffix` the option label after the name (empty = the name alone). */
export function ProductPicker({
  projectId,
  readiness,
  suffix,
  children,
}: {
  projectId: string;
  readiness: (p: Product) => BlockStatus;
  suffix: (p: Product) => string;
  children: (selected: Product | null, products: Product[]) => ReactNode;
}) {
  const { t } = useTranslation();
  const g = 'startingPoint.gate';
  const catalog = useQuery(catalogQuery(projectId));
  const selection = useSelectedProduct(projectId);
  const saveSelection = useSaveProductSelection(projectId);
  const productId = selection.data?.product_id;
  const [filter, setFilter] = useState<Filter>('all');
  const readyCount = (ps: Product[]) =>
    ps.filter((p) => readiness(p) === 'ready').length;

  if (catalog.isError)
    return <Alert>{errorMessage(catalog.error, t('errors.generic'))}</Alert>;
  if (!catalog.data || selection.isPending) return <ProductPickerSkeleton />;
  const { categories, products } = catalog.data;
  const uncategorised = productsInCategory(products, '');
  const options = [
    ...categories.map((c) => ({ id: c.id, name: c.name })),
    ...(uncategorised.length
      ? [{ id: '', name: t('startingPoint.catalog.noCategory') }]
      : []),
  ];
  const category = resolveCategory(selection.data, options);
  const inCategory =
    category === null ? [] : productsInCategory(products, category);
  const filtered = filterProducts(inCategory, filter, readiness);
  const selected = inCategory.find((p) => p.id === productId) ?? null;

  const chooseCategory = (id: string | null) => {
    setFilter('all');
    const firstProduct =
      id === null ? null : (productsInCategory(products, id)[0]?.id ?? null);
    saveSelection.mutate(productChoice(id, firstProduct));
  };
  const ready = readyCount(inCategory);
  const productPlaceholder = t(
    `${g}.${productHint(category !== null, inCategory.length, filtered.length)}`,
  );

  return (
    <>
      <Card className='flex flex-col gap-4 p-5'>
        <div>
          <SelectField
            label={t(`${g}.pickCategory`)}
            value={category ?? '__none'}
            onChange={(e) =>
              chooseCategory(
                e.target.value === '__none' ? null : e.target.value,
              )
            }
          >
            <option value='__none'>
              {options.length
                ? t(`${g}.chooseCategory`)
                : t(`${g}.createCategoryFirst`)}
            </option>
            {options.map((o) => {
              const ps = productsInCategory(products, o.id);
              return (
                <option key={o.id} value={o.id}>
                  {t(`${g}.categoryOption`, {
                    name: o.name,
                    ready: readyCount(ps),
                    total: ps.length,
                  })}
                </option>
              );
            })}
          </SelectField>
          {category !== null && (
            <p className='mt-2 text-xs text-ink-muted'>
              {t(`${g}.categorySummary`, {
                total: inCategory.length,
                ready,
                left: inCategory.length - ready,
              })}
            </p>
          )}
        </div>
        <SelectField
          label={t(`${g}.pickProduct`)}
          value={productId ?? ''}
          disabled={category === null}
          onChange={(e) =>
            saveSelection.mutate(
              productChoice(category, e.target.value || null),
            )
          }
        >
          <option value=''>{productPlaceholder}</option>
          {filtered.map((p) => (
            <option key={p.id} value={p.id}>
              {suffix(p) ? `${p.name} · ${suffix(p)}` : p.name}
            </option>
          ))}
        </SelectField>
        <div
          className='flex gap-2'
          role='group'
          aria-label={t(`${g}.filterLabel`)}
        >
          {(
            [
              ['all', t(`${g}.all`, { count: inCategory.length })],
              ['filled', t(`${g}.filled`, { count: ready })],
              [
                'not_filled',
                t(`${g}.notFilled`, { count: inCategory.length - ready }),
              ],
            ] as const
          ).map(([key, label]) => (
            <button
              key={key}
              type='button'
              aria-pressed={filter === key}
              onClick={() => setFilter(key)}
              className='rounded-full border border-line px-3 py-1 text-xs text-ink-muted aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand'
            >
              {label}
            </button>
          ))}
        </div>
        {selected && (
          <p className='flex flex-wrap items-center gap-2 text-xs text-ink-muted'>
            <span>{t(`${g}.pathProject`)}</span>
            <span aria-hidden='true'>→</span>
            <span>{options.find((o) => o.id === category)?.name}</span>
            <span aria-hidden='true'>→</span>
            <strong className='text-ink'>{selected.name}</strong>
          </p>
        )}
      </Card>
      <DisclosureScope name={selected ? `product:${selected.id}` : null}>
        {children(selected, products)}
      </DisclosureScope>
    </>
  );
}
