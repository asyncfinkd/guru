import type {
  DomainService,
  SiteCheckCertificate,
  SiteCheckObservation,
  SiteCheckVerdict,
} from '@guru/api-client';

/** «Общий результат» of «Домен и HTTPS» (legacy `g2AutoSiteHtml`). */
export type DomainResult =
  'not_checked' | 'stale' | 'ready' | 'attention' | 'unknown';

export function domainResult(
  domain: Pick<DomainService, 'latest' | 'current'>,
): DomainResult {
  const o = domain.latest;
  if (!o) return 'not_checked';
  if (!domain.current) return 'stale';
  return o.result === 'passed'
    ? 'ready'
    : o.result === 'failed'
      ? 'attention'
      : 'unknown';
}

/** A fact line: yes, «Проблема» or «Не проверено». */
export type Fact = 'yes' | 'no' | 'unknown';

export function fact(
  value: SiteCheckVerdict | boolean | null | undefined,
): Fact {
  if (value === true || value === 'passed') return 'yes';
  if (value === false || value === 'failed') return 'no';
  return 'unknown';
}

/** «Сертификат: Действителен» needs dates and trust; a failure of either is a problem. */
export function certificateFact(
  c: SiteCheckCertificate | null | undefined,
): Fact {
  if (c?.valid === true && c.trust === true) return 'yes';
  if (c?.valid === false || c?.trust === false) return 'no';
  return 'unknown';
}

/** «Срок действия: N дн.» counted to now; null when not known. */
export function daysLeft(
  c: SiteCheckCertificate | null | undefined,
  now: number,
): number | null {
  if (!c?.valid_to) return null;
  return Math.floor((Date.parse(c.valid_to) - now) / 86400000);
}

/** The issue messages once each. */
export function issueMessages(o: SiteCheckObservation): string[] {
  return [...new Set(o.issues.map((i) => i.message))];
}
