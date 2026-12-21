import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { ApprovedCampaignLink } from '../evaluation/approved-comparison';
import type {
  ProductPaidTools,
  RsyaCampaignIssue,
  RsyaLaunchGroup,
} from '@guru/api-client';
import type { ReactNode } from 'react';
import type { TFunction } from 'i18next';
import { useTranslation } from 'react-i18next';

import { StatusPill } from '../starting-point/status-pill';
import { rub } from './paid-tools-query';
import { RsyaPlanForm } from './rsya-plan';
import { type RsyaMutations, rk } from './rsya-query';
import { DirectAdLinks } from './direct-ad-links';
import type { DirectAdScope } from './direct-ad-links-model';
import { DirectStrategySummary } from './direct-strategy-summary';
import { RsyaAudienceConditions, RsyaAutotargeting } from './rsya-audience';
import { FieldInput, RsyaExclusions, RsyaStrategy } from './rsya-strategy';

const input = 'w-full rounded-lg border border-line bg-surface px-2 py-1';
const PROMOTION_TYPES = ['скидка', 'выгода', 'кешбэк', 'подарок'];

/** A numbered row of the launch: «N. Title» and its value. */
function Row({
  n,
  title,
  children,
}: {
  n: string;
  title: string;
  children: ReactNode;
}) {
  return (
    <div className='grid gap-1 border-t border-line py-2 sm:grid-cols-[14rem_1fr]'>
      <span className='text-xs font-medium'>
        {n}. {title}
      </span>
      <div className='flex min-w-0 flex-col gap-1 text-xs'>{children}</div>
    </div>
  );
}

const campaignIssue = (t: TFunction, i: RsyaCampaignIssue) =>
  i.kind === 'placement'
    ? t(`${rk}.launch.issues.placement`, { number: i.index })
    : t(`${rk}.launch.issues.${i.kind}`);

/** «2 Запуск»: what to set in Direct, campaign then each group and ad. */
export function RsyaLaunchStep({
  data,
  mutations,
  projectId,
  productId,
}: {
  data: ProductPaidTools;
  mutations: RsyaMutations;
  projectId?: string;
  productId?: string;
}) {
  const { t } = useTranslation();
  const k = `${rk}.launch`;
  const l = data.rsya.launch;
  const skip = (
    <span className='font-medium text-ink-muted'>{t(`${k}.skip`)}</span>
  );
  const promotion = l.promotion;
  const plan = data.rsya.plan;
  const recommendation = (
    <RsyaStrategy data={data} mutations={mutations} projectId={projectId} />
  );
  return (
    <div className='flex flex-col gap-4'>
      <div className='flex flex-wrap gap-4 text-xs'>
        <span>{t(`${k}.budgetContext`, { budget: rub(l.panel.budget) })}</span>
        <span>
          {t(`${k}.groupsReady`, {
            ready: l.count.groups_ready,
            total: l.groups.length,
          })}
        </span>
      </div>
      {l.campaign_issues.length > 0 && (
        <div className='flex flex-col gap-1 rounded-lg border border-dashed border-line px-3 py-2 text-xs'>
          <span className='font-medium'>{t(`${k}.issuesTitle`)}</span>
          <ul className='list-disc pl-5 text-ink-muted'>
            {l.campaign_issues.map((i) => (
              <li key={`${i.kind}-${i.kind === 'placement' ? i.index : ''}`}>
                {campaignIssue(t, i)}
              </li>
            ))}
          </ul>
        </div>
      )}
      <section className='flex flex-col'>
        <h5 className='pb-2 font-semibold'>{t(`${k}.campaignStep`)}</h5>
        <Row n='1' title={t(`${k}.page`)}>
          <span className='break-all'>
            {l.landing_url || t(`${k}.pageNone`)}
          </span>
        </Row>
        <Row n='2' title={t(`${k}.name`)}>
          <FieldInput
            field='campaign_name'
            value={l.campaign_name}
            placeholder={l.suggested_name}
            mutations={mutations}
          />
        </Row>
        <Row n='3' title={t(`${k}.company`)}>
          {skip}
        </Row>
        <Row n='4' title={t(`${k}.placements`)}>
          <span>{t(`${k}.placementsValue`)}</span>
        </Row>
        <Row n='5' title={t(`${k}.strategy`)}>
          {projectId && productId ? (
            <DirectStrategySummary
              scope={{ projectId, productId, placement: 'rsya' }}
              pageUrl={l.landing_url}
              recommended={recommendation}
            />
          ) : (
            recommendation
          )}
        </Row>
        <Row n='6' title={t(`${k}.calls`)}>
          {skip}
        </Row>
        <Row n='7' title={t(`${k}.dates`)}>
          <label className='flex flex-col gap-1'>
            <span className='text-ink-muted'>{t(`${k}.start`)}</span>
            <FieldInput
              field='launch_date'
              type='date'
              value={l.launch_date || l.suggested_start}
              mutations={mutations}
            />
            <span className='text-ink-muted'>{t(`${k}.startHint`)}</span>
          </label>
          <RsyaPlanForm
            key={`${plan.source.product_id}:${plan.approved?.id ?? ''}:${l.launch_date}`}
            plan={plan}
            projectId={projectId}
            startDate={l.launch_date}
            pending={Object.values(mutations).some(
              (mutation) => mutation.isPending,
            )}
            approve={mutations.approvePlan.mutate}
          />
          {plan.approved && projectId && (
            <ApprovedCampaignLink
              projectId={projectId}
              productId={plan.source.product_id}
              placement='yandex_rsya'
              versionId={plan.approved.id}
            />
          )}
        </Row>
        <Row n='8' title={t(`${k}.schedule`)}>
          {skip}
        </Row>
        <Row n='9' title={t(`${k}.url`)}>
          <FieldInput
            field='utm_template'
            value={l.utm_template}
            placeholder={l.recommended_utm}
            mutations={mutations}
          />
          <span className='break-all text-ink-muted'>
            {t(`${k}.urlRecommended`)}: {l.recommended_utm}
          </span>
          {l.utm_template !== l.recommended_utm && (
            <button
              type='button'
              className='self-start text-accent underline'
              onClick={() =>
                mutations.field.mutate({
                  field: 'utm_template',
                  value: l.recommended_utm,
                })
              }
            >
              {t(`${k}.urlUse`)}
            </button>
          )}
          <span className='break-all'>
            {t(`${rk}.ads.finalUrl`)}: {l.final_url || '—'}
          </span>
        </Row>
        <Row n='10' title={t(`${k}.promotion`)}>
          <label className='flex flex-col gap-1'>
            <span className='text-ink-muted'>{t(`${k}.promotionType`)}</span>
            <select
              className={input}
              value={promotion.kind}
              onChange={(e) =>
                mutations.field.mutate({
                  field: 'promotion_type',
                  value: e.target.value,
                })
              }
            >
              <option value=''>{t(`${k}.promotionNone`)}</option>
              {PROMOTION_TYPES.map((p) => (
                <option key={p} value={p}>
                  {p}
                </option>
              ))}
            </select>
          </label>
          {(
            [
              [
                'promotion_description',
                promotion.description,
                'promotionDescription',
                'text',
              ],
              [
                'promotion_discount',
                promotion.discount,
                'promotionDiscount',
                'text',
              ],
              ['promotion_code', promotion.code, 'promotionCode', 'text'],
              ['promotion_from', promotion.from, 'promotionFrom', 'date'],
              ['promotion_to', promotion.to, 'promotionTo', 'date'],
              ['promotion_url', promotion.url, 'promotionUrl', 'text'],
            ] as const
          ).map(([field, value, label, type]) => (
            <label key={field} className='flex flex-col gap-1'>
              <span className='text-ink-muted'>{t(`${k}.${label}`)}</span>
              <FieldInput
                field={field}
                value={value}
                type={type}
                mutations={mutations}
              />
            </label>
          ))}
        </Row>
        <Row n='11' title={t(`${k}.recommendations`)}>
          {skip}
        </Row>
        <Row n='12' title={t(`${k}.advanced`)}>
          <span>
            {t(`${k}.adjustments`)}: {t(`${k}.groupRows.dontFill`)}
          </span>
          <span>
            {t(`${k}.minus`)}: {t(`${k}.groupRows.dontFill`)}
          </span>
          <span>
            {t(`${k}.monitoring`)}: {t(`${k}.monitoringValue`)}
          </span>
          <span className='font-medium'>{t(`${k}.exclusions`)}</span>
          <RsyaExclusions data={data} mutations={mutations} />
        </Row>
      </section>
      <section className='flex flex-col gap-2'>
        <h5 className='font-semibold'>{t(`${k}.groupStep`)}</h5>
        <span className='text-xs text-ink-muted'>
          {t(`${k}.groupTotals`, {
            total: l.groups.length,
            fixed: l.count.fixed,
          })}
        </span>
        <label className='flex flex-col gap-1 text-xs'>
          <span className='text-ink-muted'>{t(`${k}.geography`)}</span>
          <FieldInput
            field='geography'
            value={l.geography}
            placeholder={t(`${k}.geographyPlaceholder`)}
            mutations={mutations}
          />
        </label>
        {l.groups.map((g) => (
          <LaunchGroup
            key={g.id}
            data={data}
            group={g}
            adScope={
              projectId && productId
                ? { projectId, productId, placement: 'rsya', group: g.id }
                : undefined
            }
          />
        ))}
      </section>
    </div>
  );
}

/** «Шаг 2 · Группа N» and its «Шаг 3 · Объявление N». */
export function LaunchGroup({
  data,
  group: g,
  adScope,
}: {
  data: ProductPaidTools;
  group: RsyaLaunchGroup;
  adScope?: DirectAdScope;
}) {
  const { t } = useTranslation();
  const k = `${rk}.launch`;
  const r = `${k}.groupRows`;
  const l = data.rsya.launch;
  const interests =
    data.rsya.groups.find((group) => group.id === g.id)?.interests.trim() ?? '';
  const interestCount = interests
    .split(/[,;\r\n]+/)
    .filter((value) => value.trim()).length;
  const none = t(`${k}.none`);
  const dontFill = <span className='text-ink-muted'>{t(`${r}.dontFill`)}</span>;
  const list = (values: string[]) => (values.length ? values.join(', ') : none);
  return (
    <RememberedDetails
      preference={`rsya-launch-group:${g.id}`}
      className='rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer flex-wrap items-center gap-2 px-3 py-2 text-xs'>
        <span className='font-medium'>
          {t(`${k}.groupTitle`, { number: g.number })}
        </span>
        <span className='text-ink-muted'>{g.name}</span>
        <span className='ml-auto'>
          <StatusPill status={g.status} label={t(`${rk}.status.${g.status}`)} />
        </span>
      </summary>
      <div className='flex flex-col border-t border-line px-3 pb-2'>
        <Row n='1' title={t(`${r}.geography`)}>
          <span>{l.geography || none}</span>
        </Row>
        <Row n='2' title={t(`${r}.scenario`)}>
          <span>{t('implementation.rsyaAudience.prepared')}</span>
        </Row>
        <Row n='3' title={t(`${r}.autotargeting`)}>
          <RsyaAutotargeting value={g.audience?.autotargeting} />
        </Row>
        <Row n='4' title={t(`${r}.keywords`)}>
          <span className='whitespace-pre-line'>
            {g.keywords ||
              t(
                `implementation.rsyaAudience.${g.audience?.keywords === '' ? 'phrasesOff' : 'phrasesUnknown'}`,
              )}
          </span>
        </Row>
        <Row n='5' title={t(`${r}.minus`)}>
          {dontFill}
        </Row>
        <Row n='6' title={t(`${r}.interests`)}>
          {interestCount > 0 ? (
            <>
              <span>{t(`${r}.interestsCount`, { count: interestCount })}</span>
              <span className='whitespace-pre-line break-all'>{interests}</span>
            </>
          ) : (
            dontFill
          )}
        </Row>
        <Row n='7' title={t(`${r}.segments`)}>
          <RsyaAudienceConditions
            value={g.audience}
            fallbackSegment={data.rsya.segment}
          />
        </Row>
        <Row n='8' title={t(`${r}.sitelinks`)}>
          <span>{list(g.sitelinks)}</span>
        </Row>
        <Row n='9' title={t(`${r}.callouts`)}>
          <span>{list(g.callouts)}</span>
        </Row>
        <Row n='10' title={t(`${r}.url`)}>
          <span className='break-all'>
            {l.utm_template || l.recommended_utm}
          </span>
        </Row>
        <Row n='11' title={t(`${r}.adjustments`)}>
          {dontFill}
        </Row>
        {g.ads.map((a) => (
          <div
            key={a.number}
            className='mt-2 flex flex-col rounded-lg border border-dashed border-line px-3 py-1'
          >
            <span className='py-1 text-xs font-medium'>
              {t(`${k}.adTitle`, { number: a.number })}
            </span>
            <Row n='1' title={t(`${k}.adRows.link`)}>
              <span className='break-all'>{l.final_url || none}</span>
            </Row>
            <Row
              n='2'
              title={t(`${k}.adRows.headings`, { count: a.headings.length })}
            >
              <span>{list(a.headings)}</span>
            </Row>
            <Row
              n='3'
              title={t(`${k}.adRows.texts`, { count: a.texts.length })}
            >
              <span>{list(a.texts)}</span>
            </Row>
            <Row
              n='4'
              title={t(`${k}.adRows.images`, { count: a.images.length })}
            >
              <span>{list(a.images)}</span>
            </Row>
            <Row n='5' title={t(`${k}.adRows.cta`)}>
              <span>{t(`${rk}.ads.ctaOptions.${a.cta}`)}</span>
            </Row>
          </div>
        ))}
        {adScope && (
          <DirectAdLinks
            scope={adScope}
            context={JSON.stringify([l.final_url || l.landing_url, g.ads])}
          />
        )}
      </div>
    </RememberedDetails>
  );
}
