import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { revealTarget } from '../navigator/navigator-anchors';

const parent = '#gate0-block-project-goal';

export function CompanyGoalMetricLink({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  return (
    <Link
      to='/projects/$projectId/gates/$gateSlug'
      params={{ projectId, gateSlug: 'starting-point' }}
      hash={parent.slice(1)}
      onClick={() =>
        revealTarget({
          selector: `${parent} [data-goal-primary] [data-field="metric"]`,
          parent,
        })
      }
      className='text-sm font-medium text-brand underline-offset-2 hover:underline'
    >
      {t('startingPoint.goal.chooseMetric')}
    </Link>
  );
}
