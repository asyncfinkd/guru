import type { Schemas } from '@guru/api-client';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { Disclosure } from '../../components/disclosure';
import { reveal } from '../gates/sidebar-anchors';
import { actionText } from '../passport/passport-sources-model';
import { kv } from './content-plan-query';
import { ddmmyyyy, kt, rub } from './paid-tools-query';
import { rk } from './rsya-query';

const k = `${kv}.paid`;

function dates(period: Schemas['PlanPaidDates']) {
  const start = ddmmyyyy(period.start);
  const end = ddmmyyyy(period.end);
  return start === end ? start : `${start} – ${end}`;
}

export function PaidPlacements({
  projectId,
  data,
}: {
  projectId: string;
  data: Schemas['PlanPaidVisualization'];
}) {
  const { t } = useTranslation();
  const campaign = t(`${kt}.launch.campaignItems`, {
    returnObjects: true,
  }) as string[][];
  const connection = data.connection_error
    ? actionText(t, data.connection_error, 'direct')
    : data.connection === 'connected'
      ? null
      : t(`${k}.connection.${data.connection}`);

  return (
    <div className='grid gap-3 md:grid-cols-2'>
      {data.placements.map((placement) => {
        const tool = placement.tool === 'yandex_search' ? 'search' : 'rsya';
        const approved = placement.approved;
        const amount = approved?.amount;
        const checks = placement.launch_checks.map((check) => {
          switch (check.kind) {
            case 'search_campaign':
              return campaign[check.step - 1]?.[0] ?? t(`${k}.check.campaign`);
            case 'search_group':
            case 'rsya_group':
              return t(`${k}.check.${check.kind}`, { number: check.number });
            default:
              return t(`${k}.check.${check.kind}`);
          }
        });
        const blockers = [
          ...checks,
          ...placement.rsya_campaign_issues.map((issue) =>
            issue.kind === 'placement'
              ? t(`${rk}.launch.issues.placement`, { number: issue.index })
              : t(`${rk}.launch.issues.${issue.kind}`),
          ),
        ];
        return (
          <section
            key={placement.tool}
            className='flex min-w-0 flex-col gap-2 rounded-lg border border-line p-3'
          >
            <h4 className='font-semibold'>{t(`${k}.placement.${tool}`)}</h4>
            <dl className='flex flex-col gap-2'>
              <div>
                <dt className='text-xs text-ink-muted'>{t(`${k}.plan`)}</dt>
                <dd>
                  {approved ? (
                    <>
                      <span>
                        {t(`${k}.approved`, { period: dates(approved.period) })}
                        {amount != null && (
                          <strong className='ml-2'>
                            {approved.currency === 'RUB'
                              ? rub(Number(amount), 2)
                              : `${amount} ${approved.currency}`}
                          </strong>
                        )}
                        {approved.vat_mode && (
                          <span className='ml-1 text-xs text-ink-muted'>
                            {approved.vat_mode}
                          </span>
                        )}
                      </span>
                      <p className='text-xs text-ink-muted'>
                        {approved.overlap
                          ? t(`${k}.overlap`, {
                              period: dates(approved.overlap),
                            })
                          : t(`${k}.outsideWeek`)}
                      </p>
                    </>
                  ) : (
                    t(`${k}.unapproved`)
                  )}
                </dd>
              </div>
              <div>
                <dt className='text-xs text-ink-muted'>{t(`${k}.launch`)}</dt>
                <dd>
                  {t(
                    `${k}.${placement.disabled ? 'disabled' : placement.launch_ready ? 'ready' : 'pending'}`,
                  )}
                  {blockers.length > 0 && (
                    <Disclosure
                      preference={`content-plan-paid:${tool}`}
                      className='text-xs'
                    >
                      <summary className='cursor-pointer text-ink-muted'>
                        {t(`${k}.blockers`, { count: blockers.length })}
                      </summary>
                      <ul className='list-disc pl-4 text-ink-muted'>
                        {[...new Set(blockers)].map((blocker) => (
                          <li key={blocker}>{blocker}</li>
                        ))}
                      </ul>
                    </Disclosure>
                  )}
                </dd>
              </div>
              <div>
                <dt className='text-xs text-ink-muted'>{t(`${k}.fact`)}</dt>
                <dd>
                  {t(
                    `${k}.${placement.has_fact ? 'factAvailable' : 'factMissing'}`,
                  )}
                  {connection && (
                    <p className='text-xs text-ink-muted'>{connection}</p>
                  )}
                </dd>
              </div>
            </dl>
            <div className='flex flex-wrap gap-3 text-xs'>
              {!placement.disabled && (
                <button
                  type='button'
                  className='underline underline-offset-2'
                  onClick={() =>
                    reveal({
                      id: `g4-product-direct-${tool}`,
                      parent: 'g4-product-paid-tools',
                    })
                  }
                >
                  {t(`${k}.launchSettings`)}
                </button>
              )}
              {(!placement.has_fact || connection) && (
                <Link
                  to='/projects/$projectId/passport'
                  params={{ projectId }}
                  hash='passport-source-direct'
                  className='underline underline-offset-2'
                >
                  {t(`${k}.passport`)}
                </Link>
              )}
            </div>
          </section>
        );
      })}
    </div>
  );
}
