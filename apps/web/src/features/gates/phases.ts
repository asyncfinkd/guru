import type { GateSlug } from '@guru/api-client';

/** Which PLAN.md phase delivers each gate. Placeholder copy until the gate is built. */
export const GATE_PHASE: Record<GateSlug, number> = {
  'starting-point': 2,
  analytics: 3,
  'traffic-readiness': 3,
  implementation: 4,
  evaluation: 4,
  calendar: 4,
  forecasting: 5,
  reports: 5,
};
