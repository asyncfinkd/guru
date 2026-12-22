import { DisclosureScope } from '../../components/disclosure';
import type { Product } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, SelectField, Skeleton } from '../../components/ui';
import { catalogQuery, errorMessage } from '../../lib/api';
import {
  useSaveProductSelection,
  useSelectedProduct,
} from '../../lib/product-selection';

const k = 'evaluation.picker';

/**
 * «Для какого продукта / услуги оцениваем трафик?» (legacy `gate5ProductPickerHtmlV230`): one select with the products
 * grouped by their primary category («Без категории» last). The choice is the project's shared product selection.
 */
export function EvaluationPicker({
  projectId,
  children,
  targetProductId,
  onChoose,
}: {
  projectId: string;
  targetProductId?: string;
  onChoose?: () => void;
  children: (selected: Product | null) => ReactNode;
}) {
  const { t } = useTranslation();
  const catalog = useQuery(catalogQuery(projectId));
  const selection = useSelectedProduct(projectId);
  const saveSelection = useSaveProductSelection(projectId);
  if (catalog.isError)
    return <Alert>{errorMessage(catalog.error, t('errors.generic'))}</Alert>;
  if (!catalog.data || selection.isPending)
    return <Skeleton className='h-16' />;
  const { categories, products } = catalog.data;
  const groups = [
    ...categories.map((c) => ({
      id: c.id,
      name: c.name,
      items: products.filter((p) => p.primary_category_id === c.id),
    })),
    {
      id: '',
      name: t(`${k}.noCategory`),
      items: products.filter(
        (p) =>
          !p.primary_category_id ||
          !categories.some((c) => c.id === p.primary_category_id),
      ),
    },
  ].filter((g) => g.items.length);
  const selected =
    products.find(
      (p) => p.id === (targetProductId ?? selection.data?.product_id),
    ) ?? null;

  const choose = (id: string) => {
    onChoose?.();
    const product = products.find((p) => p.id === id) ?? null;
    const category = product?.primary_category_id ?? null;
    saveSelection.mutate({
      category_id: product ? category : (selection.data?.category_id ?? null),
      uncategorized: product
        ? category === null
        : (selection.data?.uncategorized ?? false),
      product_id: product?.id ?? null,
    });
  };

  return (
    <>
      <SelectField
        label={t(`${k}.label`)}
        hint={t(`${k}.hint`)}
        value={selected?.id ?? ''}
        onChange={(e) => choose(e.target.value)}
      >
        <option value=''>{t(`${k}.placeholder`)}</option>
        {groups.map((g) => (
          <optgroup key={g.id} label={g.name}>
            {g.items.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </optgroup>
        ))}
      </SelectField>
      <DisclosureScope name={selected ? `product:${selected.id}` : null}>
        {children(selected)}
      </DisclosureScope>
    </>
  );
}
