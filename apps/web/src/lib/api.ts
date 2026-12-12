import {
  ApiError,
  createApiClient,
  type SpreadsheetSheet,
  unwrap,
} from '@guru/api-client';
import { queryOptions } from '@tanstack/react-query';

// Dev: same origin via the Vite proxy. Production: VITE_API_URL, e.g. https://guru-api.shamiladze.com.
export const apiUrl =
  (import.meta.env.VITE_API_URL as string | undefined) ||
  window.location.origin;
export const api = createApiClient(apiUrl);

export const meQuery = queryOptions({
  queryKey: ['me'],
  queryFn: () => unwrap(api.GET('/api/auth/me')),
  retry: false,
  staleTime: 5 * 60_000,
});

export const gatesQuery = queryOptions({
  queryKey: ['gates'],
  queryFn: () => unwrap(api.GET('/api/gates')),
  staleTime: Infinity,
});

export const projectsQuery = (includeArchived: boolean) =>
  queryOptions({
    queryKey: ['projects', { includeArchived }],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects', {
          params: { query: { include_archived: includeArchived } },
        }),
      ),
  });

export const projectQuery = (id: string) =>
  queryOptions({
    queryKey: ['project', id],
    queryFn: () =>
      unwrap(api.GET('/api/projects/{id}', { params: { path: { id } } })),
  });

export const profileQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'profile'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/profile', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const catalogQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'catalog'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/catalog', {
          params: { path: { id: projectId } },
        }),
      ),
  });

/** The sidebar gate list (docs/domain/00 «Gate progress in the sidebar»); refreshed after every saved change. */
export const sidebarQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'sidebar'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/sidebar', {
          params: { path: { id: projectId } },
        }),
      ),
  });

/** «Навигатор»: catalog routes with readiness from the source statuses, quick routes, «Вне расчёта»
 * (docs/domain/05-navigator.md). Refreshed with every project change. */
export const navigatorQuery = (projectId: string, productId: string | null) =>
  queryOptions({
    queryKey: ['project', projectId, 'navigator', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/navigator', {
          params: {
            path: { id: projectId },
            query: productId ? { product_id: productId } : {},
          },
        }),
      ),
  });

export const startingPointStatusQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'starting-point-status'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/starting-point/status', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const goalsQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'goals'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/goals', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const economicsQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'economics'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/economics', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const brandPurposeQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'brand-purpose'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/brand-purpose', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const positioningQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'positioning'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/positioning', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const uspQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'usp'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/usp', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const offersQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'offers'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/offers', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const keywordsQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'keywords'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/keywords', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const companyFoundationQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'company-foundation'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/company-foundation', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const marketingQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'marketing-system'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/marketing-system', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const jtbdQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'jtbd', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/jtbd', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const productSegmentsQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-segments', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/segments', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const productPositioningQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-positioning', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/positioning', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const productDescriptionQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-description', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/description', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const productSelectionQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-selection'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/product-selection', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const productGoalQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-goal', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/goal', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const productFoundationQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-foundation', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/foundation', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const productUspQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-usp', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/usp', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const productOffersQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-offers', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/offers', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

/** Every product offer of the project: the «Из существующих» CTA choices. */
export const allProductOffersQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-offers'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/product-offers', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export const productKeywordsQuery = (projectId: string, productId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'product-keywords', productId],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/products/{product_id}/keywords', {
          params: { path: { id: projectId, product_id: productId } },
        }),
      ),
  });

export const segmentsQuery = (projectId: string) =>
  queryOptions({
    queryKey: ['project', projectId, 'segments'],
    queryFn: () =>
      unwrap(
        api.GET('/api/projects/{id}/segments', {
          params: { path: { id: projectId } },
        }),
      ),
  });

export function isUnauthenticated(err: unknown): boolean {
  return err instanceof ApiError && err.status === 401;
}

export function errorMessage(err: unknown, fallback: string): string {
  return err instanceof ApiError && err.body
    ? err.body.error.message
    : fallback;
}

/** True for files read as spreadsheets on the server (`/api/spreadsheet/rows`); anything else is CSV text. */
export const isSpreadsheet = (file: File) => /\.xlsx?$/i.test(file.name);

const readSpreadsheet = (file: File) =>
  unwrap(
    api.POST('/api/spreadsheet/rows', {
      // The raw file goes as the body; the schema types it as bytes.
      body: file as unknown as number[],
      bodySerializer: (body) => body as unknown as BodyInit,
      headers: { 'Content-Type': 'application/octet-stream' },
    }),
  );

/** The first sheet of an XLS / XLSX file as rows of cell text. */
export const spreadsheetRows = async (file: File): Promise<string[][]> =>
  (await readSpreadsheet(file)).rows;

/** Every sheet of an XLS / XLSX file, in order, each as the rows of its used range. */
export const spreadsheetSheets = async (
  file: File,
): Promise<SpreadsheetSheet[]> => (await readSpreadsheet(file)).sheets;

/** The file as legacy `guruHubImageFromFileV502` sends it: PNG / JPEG / WebP / GIF only, scaled to at most 1200 px,
 * WebP at 0.82. */
async function webpImage(
  file: File,
  invalid: string,
  maxSide: number,
): Promise<Blob> {
  if (!/^image\/(?:png|jpeg|webp|gif)$/i.test(file.type))
    throw new Error(invalid);
  const bitmap = await createImageBitmap(file);
  try {
    const scale = Math.min(1, maxSide / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(bitmap.width * scale));
    canvas.height = Math.max(1, Math.round(bitmap.height * scale));
    canvas
      .getContext('2d')
      ?.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    return await new Promise<Blob>((resolve, reject) =>
      canvas.toBlob(
        (blob) => (blob ? resolve(blob) : reject(new Error(invalid))),
        'image/webp',
        0.82,
      ),
    );
  } finally {
    bitmap.close();
  }
}

/** Uploads an image file as it is (no rescale: ad networks check the real format and size); resolves to the
 * site-image value. The API takes up to 900 KB. */
export const uploadOriginalImage = async (
  projectId: string,
  file: File,
): Promise<string> =>
  (
    await unwrap(
      api.POST('/api/projects/{id}/site-images', {
        params: { path: { id: projectId }, query: { name: file.name } },
        body: file as unknown as number[],
        bodySerializer: (body) => body as unknown as BodyInit,
        headers: { 'Content-Type': 'application/octet-stream' },
      }),
    )
  ).value;

/** Uploads an image (scaled to `maxSide` px, WebP); resolves to the value its image field keeps. */
export const uploadSiteImage = async (
  projectId: string,
  file: File,
  invalid: string,
  maxSide = 1200,
): Promise<string> => {
  const blob = await webpImage(file, invalid, maxSide);
  return (
    await unwrap(
      api.POST('/api/projects/{id}/site-images', {
        params: { path: { id: projectId }, query: { name: file.name } },
        // The raw image goes as the body; the schema types it as bytes.
        body: blob as unknown as number[],
        bodySerializer: (body) => body as unknown as BodyInit,
        headers: { 'Content-Type': 'application/octet-stream' },
      }),
    )
  ).value;
};
