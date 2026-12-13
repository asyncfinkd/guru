import {
  type ProductDemand,
  type ProductDemandImport,
  unwrap,
} from '@guru/api-client';
import { useRef } from 'react';
import { useTranslation } from 'react-i18next';

import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { api, isSpreadsheet, spreadsheetRows } from '../../lib/api';
import { csvRows } from '../starting-point/keyword-csv';

const pk = 'analytics.productDemand';

/** CSV, XLS and XLSX as the legacy file input accepts them. */
export const METRICS_FILES =
  '.csv,.xls,.xlsx,text/csv,text/plain,application/vnd.ms-excel,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';

/**
 * «Импорт CSV/XLS/XLSX с метриками» of «Семантика и спрос» (docs/domain/01-gates-0-2.md «Спрос, ценность,
 * позиционирование · Продукт/Услуга» → «Import with metrics»): the file is read (XLS / XLSX on the server) and every
 * rule runs on the server; `filter` is the open tab.
 */
export function MetricsImport({
  projectId,
  productId,
  filter,
  last,
  run,
}: {
  projectId: string;
  productId: string;
  filter: string;
  last: ProductDemandImport | null | undefined;
  run: (task: () => Promise<ProductDemand>) => Promise<unknown>;
}) {
  const { t } = useTranslation();
  const file = useRef<HTMLInputElement>(null);
  const onFile = (f: File | undefined) => {
    if (!f) return;
    void run(async () => {
      const rows = isSpreadsheet(f)
        ? await spreadsheetRows(f)
        : csvRows(await f.text());
      return unwrap(
        api.POST('/api/projects/{id}/products/{product_id}/demand/import', {
          params: { path: { id: projectId, product_id: productId } },
          body: { file_name: f.name, rows, filter },
        }),
      );
    });
  };
  return (
    <>
      <button
        type='button'
        className='rounded-lg border border-line px-2 py-1 text-xs'
        onClick={() => file.current?.click()}
      >
        {t(`${pk}.importMetrics`)}
      </button>
      <input
        ref={file}
        type='file'
        accept={METRICS_FILES}
        hidden
        onChange={(e) => {
          onFile(e.target.files?.[0]);
          e.target.value = '';
        }}
      />
      {last && (
        <small className='text-xs text-ink-muted'>
          {t(`${pk}.lastImport`, {
            matched: last.matched,
            created: last.created,
            service: last.unmatched.length,
          })}
        </small>
      )}
      {!!last?.unmatched.length && (
        <RememberedDetails
          preference='product-demand-import:MetricsImport'
          className='basis-full text-xs'
        >
          <summary className='cursor-pointer'>
            {t(`${pk}.unmatched`, { count: last.unmatched.length })}
          </summary>
          <div className='mt-1 flex flex-wrap gap-1'>
            {last.unmatched.map((u) => (
              <span
                key={`${u.row}:${u.phrase}`}
                className='rounded border border-line px-1'
              >
                {u.phrase}
              </span>
            ))}
          </div>
          <small className='text-ink-muted'>{t(`${pk}.unmatchedNote`)}</small>
        </RememberedDetails>
      )}
    </>
  );
}
