import type {
  SiteCheckCertificate,
  SiteCheckObservation,
} from '@guru/api-client';
import { describe, expect, it } from 'vitest';

import {
  certificateFact,
  daysLeft,
  domainResult,
  fact,
  issueMessages,
} from './domain-view';

const observation = (result: SiteCheckObservation['result']) =>
  ({
    result,
    issues: [
      { code: 'redirect_wrong', message: 'm', url: 'a' },
      { code: 'redirect_wrong', message: 'm', url: 'b' },
    ],
  }) as SiteCheckObservation;

describe('Домен и HTTPS view', () => {
  it('names the overall result like live', () => {
    expect(domainResult({ latest: null, current: false })).toBe('not_checked');
    expect(
      domainResult({ latest: observation('passed'), current: false }),
    ).toBe('stale');
    expect(domainResult({ latest: observation('passed'), current: true })).toBe(
      'ready',
    );
    expect(domainResult({ latest: observation('failed'), current: true })).toBe(
      'attention',
    );
    expect(
      domainResult({ latest: observation('unknown'), current: true }),
    ).toBe('unknown');
  });

  it('reads the facts', () => {
    expect(fact('passed')).toBe('yes');
    expect(fact(false)).toBe('no');
    expect(fact('unknown')).toBe('unknown');
    const cert = {
      valid: true,
      trust: true,
      valid_to: '2026-12-11T00:00:00Z',
    } as SiteCheckCertificate;
    expect(certificateFact(cert)).toBe('yes');
    expect(certificateFact({ ...cert, trust: false })).toBe('no');
    expect(certificateFact({ ...cert, trust: null })).toBe('unknown');
    expect(daysLeft(cert, Date.parse('2026-12-06T12:00:00Z'))).toBe(4);
    expect(daysLeft(null, 0)).toBeNull();
    expect(issueMessages(observation('failed'))).toEqual(['m']);
  });
});
