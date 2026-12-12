import { ApiError } from '@guru/api-client';

/** The API's validation message for `field`, if the error is a 422 about that field. */
export function fieldError(err: unknown, field: string): string | undefined {
  const f = validationField(err);
  return f === field && err instanceof ApiError
    ? err.body?.error.message
    : undefined;
}

/** Field name of a 422 validation error, if any. */
export function validationField(err: unknown): string | undefined {
  if (err instanceof ApiError && err.body?.error.code === 'validation_failed') {
    return (err.body.error.details as { field?: string } | undefined)?.field;
  }
  return undefined;
}
