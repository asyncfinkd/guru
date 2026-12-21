import { type SearchAssessment } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { num } from './paid-tools-query';

const k = 'analytics.demand.wordstat';

export function SearchGroupBudget({
  assessment,
  campaign = false,
}: {
  assessment: SearchAssessment;
  campaign?: boolean;
}) {
  const { t } = useTranslation();
  const forecast = assessment.forecast;
  const coverage = forecast.coverage;
  return (
    <section className='space-y-1 rounded-md bg-canvas p-2 text-xs'>
      <p className='font-medium'>
        {t(`${k}.${campaign ? 'campaign_forecast' : 'group_forecast'}`, {
          impressions: num(forecast.impressions),
          clicks: num(forecast.clicks, 1),
          budget: num(forecast.budget, 2),
        })}
      </p>
      <p className='text-ink-muted'>
        {t(`${k}.forecast_coverage`, { ...coverage, count: forecast.count })}
      </p>
      {assessment.scenarios.map((scenario) => (
        <p key={scenario.scenario}>
          {t(`${k}.scenario`, {
            name: t(
              `implementation.paidTools.summary.scenario.${scenario.scenario}`,
            ),
            leads: num(
              coverage.clicks === forecast.count ? scenario.conversions : null,
              1,
            ),
          })}{' '}
          · {scenario.rate}%
        </p>
      ))}
      <p className='text-ink-muted'>{t(`${k}.budget_note`)}</p>
    </section>
  );
}
