export const VISUAL_GATES = [
  'starting-point',
  'analytics',
  'traffic-readiness',
  'implementation',
  'evaluation',
  'forecasting',
  'reports',
];

export const VISUAL_SLICES = [
  'all',
  'auth-projects',
  'shell',
  'passport',
  ...VISUAL_GATES.map((gate) => `gate:${gate}`),
];

export function includesVisualCase(slice, name) {
  if (slice === 'all') return true;
  if (slice === 'auth-projects')
    return name.startsWith('auth-') || name.startsWith('projects');
  if (slice === 'shell') return ['navigation-open', 'not-found'].includes(name);
  if (slice === 'passport') return name.startsWith('passport');
  const gate = slice.replace(/^gate:/, '');
  const index = VISUAL_GATES.indexOf(gate);
  return (
    index >= 0 &&
    (name.startsWith(`gate-${index}-${gate}-`) ||
      (gate === 'starting-point' && name === 'gate-0-empty-project') ||
      (gate === 'implementation' &&
        (name === 'calendar' || name.startsWith('calendar-'))))
  );
}

export function requiredVisualCases(slice, fixture) {
  return [
    'auth-login',
    'auth-login-error',
    'auth-register',
    'projects',
    'projects-repeat',
    'projects-rename-form',
    ...(fixture.emptyProjectId
      ? ['passport-empty', 'gate-0-empty-project']
      : []),
    ...((fixture.emptyEmail && fixture.emptyPassword) || fixture.hasEmptyAccount
      ? ['projects-empty']
      : []),
    ...(fixture.serviceId ? ['gate-1-analytics-service'] : []),
    'passport',
    'navigation-open',
    'calendar',
    'calendar-route-redirect',
    'not-found',
    ...VISUAL_GATES.flatMap((gate, index) => {
      const prefix = `gate-${index}-${gate}`;
      return [
        ...(gate === 'forecasting' ? [] : [`${prefix}-full`]),
        `${prefix}-company`,
        `${prefix}-product`,
        `${prefix}-control`,
      ];
    }),
  ].filter((name) => includesVisualCase(slice, name));
}
