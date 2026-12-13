import { type YandexSource, type YandexSourceView } from '@guru/api-client';
import { type Pending } from './passport-source-panels';
import { k } from './passport-source-panels-model';

/** A line under a card: an i18n key under `passportSources`, or a legacy action code. */
export type Feedback = { key: string } | { code: string };

/** The line under a card (legacy: the explicit feedback, else the last error, else the pending choice). */
export function cardLine(
  v: YandexSourceView,
  f: Feedback | undefined,
  p: Pending | undefined,
) {
  if (f) return { f, error: 'code' in f };
  if (v.state === 'reauthorize')
    return { f: { code: 'authorization_revoked' }, error: true };
  if (v.source !== 'wordstat' && v.state === 'not_configured')
    return { f: { code: 'not_configured' }, error: false };
  if (v.state !== 'connected' && v.error)
    return { f: { code: v.error }, error: true };
  if (p?.options.length) return { f: { key: 'feedback.choose' }, error: false };
  return null;
}

export function actionText(
  t: (key: string, o?: Record<string, unknown>) => string,
  code: string,
  s: YandexSource,
) {
  const text = t(`${k}.actions.${code}`, {
    defaultValue: t(`${k}.feedback.fallback`),
  });
  return s === 'metrika' &&
    (code === 'invalid_scope' || code === 'permission_missing')
    ? text + t(`${k}.feedback.metrikaScope`)
    : text;
}
