import { describe, expect, it } from 'vitest';

import { hashOpens } from './lazy-details-model';

describe('lazy details anchors', () => {
  it('opens on its own hash and on hashes inside it', () => {
    expect(hashOpens('#site-audit', 'site-audit')).toBe('self');
    expect(hashOpens('#site-audit-privacy', 'site-audit')).toBe('inside');
    expect(hashOpens('#site-audit-privacy', 'site-audit-privacy')).toBe('self');
    expect(
      hashOpens('#site-audit-privacy', 'site-audit-data-consent'),
    ).toBeNull();
    expect(hashOpens('#site-auditx', 'site-audit')).toBeNull();
    expect(hashOpens('', undefined)).toBeNull();
  });
});
