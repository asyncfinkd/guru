import { withListKeys } from '../../lib/list-keys';
import type { MetrikaGoalList } from '@guru/api-client';
import type { TFunction } from 'i18next';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

const goalKey = 'traffic.productYandex.goal';
const k = `${goalKey}.details`;

function goalType(t: TFunction, kind: string) {
  return t(`${k}.types.${kind}`, { defaultValue: kind });
}

function renderCriterion(
  t: TFunction,
  value: unknown,
  field: string,
): ReactNode {
  if (value == null || value === '') return t(`${k}.notReturned`);
  if (typeof value === 'boolean') return t(`${k}.${value ? 'yes' : 'no'}`);
  if (typeof value === 'number') return value;
  if (typeof value === 'string') {
    if (field === 'operator' || field === 'type') {
      return t(`${k}.operators.${value}`, { defaultValue: goalType(t, value) });
    }
    return value;
  }
  if (Array.isArray(value)) {
    const List = field === 'steps' ? 'ol' : 'ul';
    return (
      <List
        className={
          field === 'steps'
            ? 'list-decimal space-y-1 pl-5'
            : 'list-disc space-y-1 pl-5'
        }
      >
        {withListKeys(value).map(({ item: item, key }) => (
          <li key={key}>{renderCriterion(t, item, '')}</li>
        ))}
      </List>
    );
  }
  if (typeof value === 'object') {
    const entries = Object.entries(value);
    if (!entries.length) return t(`${k}.notReturned`);
    return (
      <dl className='space-y-1'>
        {entries.map(([key, item]) => (
          <div key={key}>
            <dt className='font-medium'>
              {t(`${k}.fields.${key}`, { defaultValue: key })}
            </dt>
            <dd className='break-all'>{renderCriterion(t, item, key)}</dd>
          </div>
        ))}
      </dl>
    );
  }
  return t(`${k}.notReturned`);
}

/** Read-only details for a goal already found on the active counter. */
export function ProductMetrikaGoalDetails({
  goal,
  counter,
}: {
  goal: MetrikaGoalList['goals'][number];
  counter: string;
}) {
  const { t } = useTranslation();
  const criteria = goal.criteria;
  const hasCriteria = criteria && Object.keys(criteria).length > 0;
  return (
    <div className='flex flex-col gap-1 rounded-lg border border-line p-2 text-xs'>
      <dl className='flex flex-col gap-1'>
        <div>
          <dt className='font-medium'>{t(`${k}.type`)}</dt>
          <dd>{goal.kind ? goalType(t, goal.kind) : t(`${k}.notReturned`)}</dd>
        </div>
        <div>
          <dt className='font-medium'>{t(`${k}.condition`)}</dt>
          <dd>
            {hasCriteria
              ? renderCriterion(t, criteria, '')
              : t(`${k}.notReturned`)}
          </dd>
        </div>
      </dl>
      <a
        href={`https://metrika.yandex.ru/goals?id=${encodeURIComponent(counter)}`}
        target='_blank'
        rel='noopener noreferrer'
        className='self-start font-medium underline underline-offset-2'
      >
        {t(`${goalKey}.openMetrika`)}
      </a>
    </div>
  );
}
