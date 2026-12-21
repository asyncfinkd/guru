import '../gate-translations';
import { useQuery } from '@tanstack/react-query';
import { Navigate, useParams } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { Card } from '../components/ui';
import { Gate1Page } from '../features/analytics/gate1-page';
import { Gate5Page } from '../features/forecasting/gate5-page';
import { GATE_PHASE } from '../features/gates/phases';
import { Gate4Page } from '../features/evaluation/gate4-page';
import { Gate3Page } from '../features/implementation/gate3-page';
import { CALENDAR_ANCHOR } from '../features/implementation/marketing-calendar-query';
import { Gate6Page } from '../features/reports/gate6-page';
import { Gate0Page } from '../features/starting-point/gate0-page';
import { Gate2Page } from '../features/traffic/gate2-page';
import { gatesQuery } from '../lib/api';

export function GatePage() {
  const { t } = useTranslation();
  const { projectId, gateSlug } = useParams({
    from: '/authed/projects/$projectId/gates/$gateSlug',
  });
  const gates = useQuery(gatesQuery);
  const gate = gates.data?.find((g) => g.slug === gateSlug);

  if (gates.isSuccess && !gate) {
    return <p className='text-ink-muted'>{t('errors.notFound')}</p>;
  }
  if (!gate) return null;

  if (gate.slug === 'starting-point')
    return <Gate0Page gate={gate} projectId={projectId} />;
  if (gate.slug === 'analytics')
    return <Gate1Page gate={gate} projectId={projectId} />;
  if (gate.slug === 'traffic-readiness')
    return <Gate2Page gate={gate} projectId={projectId} />;
  if (gate.slug === 'implementation')
    return <Gate3Page gate={gate} projectId={projectId} />;
  if (gate.slug === 'forecasting')
    return <Gate5Page gate={gate} projectId={projectId} />;
  if (gate.slug === 'evaluation')
    return <Gate4Page gate={gate} projectId={projectId} />;
  if (gate.slug === 'reports')
    return <Gate6Page gate={gate} projectId={projectId} />;
  // The calendar has no page of its own: it is embedded at the bottom of «Реализация».
  if (gate.slug === 'calendar')
    return (
      <Navigate
        to='/projects/$projectId/gates/$gateSlug'
        params={{ projectId, gateSlug: 'implementation' }}
        hash={CALENDAR_ANCHOR}
        replace
      />
    );

  return (
    <div className='max-w-3xl'>
      <p className='text-sm font-medium text-ink-muted'>
        {t('gates.number', { n: gate.display_number })}
      </p>
      <h1 className='mt-1 mb-6 text-2xl font-semibold'>{gate.title}</h1>
      <Card className='px-6 py-10 text-center'>
        <p className='text-sm text-ink'>{t('gates.notBuilt')}</p>
        <p className='mt-2 text-xs text-ink-muted'>
          {t('gates.phase', { phase: GATE_PHASE[gate.slug] })}
        </p>
      </Card>
    </div>
  );
}
