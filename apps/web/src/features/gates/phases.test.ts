import { GATE_PHASE } from './phases';

describe('GATE_PHASE', () => {
  it('covers every gate slug with a phase from PLAN.md (2–5)', () => {
    const slugs = Object.keys(GATE_PHASE);
    expect(slugs).toHaveLength(8);
    for (const phase of Object.values(GATE_PHASE)) {
      expect(phase).toBeGreaterThanOrEqual(2);
      expect(phase).toBeLessThanOrEqual(5);
    }
  });
});
