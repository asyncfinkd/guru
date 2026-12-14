import type { Schemas } from '@guru/api-client';

export const emptyRsyaAudience: Schemas['RsyaAudience'] = {
  keywords: null,
  segment: '',
  include: '',
  exclude: '',
  domains: '',
  autotargeting: null,
};
