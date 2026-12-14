import type { Schemas } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';

import { fmtDateTime } from '../evaluation/import-api';
import { useOpenTarget } from '../navigator/use-open-target';
import { COMPANY_PAGE_TRAFFIC_ANCHOR } from '../traffic/company-page-traffic';
import {
  type DirectLaunchScope,
  directLaunchStatusQuery,
} from './direct-launch-status-model';

const k = 'implementation.directGallery';
const hint = 'text-ink-muted';

export function DirectGalleryPlacements({
  scope,
  pageKey,
  pageUrl,
}: {
  scope: DirectLaunchScope;
  pageKey?: string;
  pageUrl?: string;
}) {
  const { t } = useTranslation();
  const open = useOpenTarget(scope.projectId);
  const { data } = useQuery(directLaunchStatusQuery(scope, pageKey, pageUrl));
  const target = data?.gallery_target;
  if (!target || scope.placement !== 'search') return null;

  return (
    <section className='mt-2 flex flex-col gap-2 rounded-lg border border-line p-3 text-xs'>
      <h6 className='font-semibold'>{t(`${k}.title`)}</h6>
      <p className={hint}>{t(`${k}.requirements.${target}`)}</p>
      {data.campaigns.length ? (
        <ul className='flex flex-col gap-2'>
          {data.campaigns.map((campaign) => (
            <GalleryPlacementState key={campaign.id} campaign={campaign} />
          ))}
        </ul>
      ) : (
        <p>{t(`implementation.directLaunchStatus.reason.${data.status}`)}</p>
      )}
      {'productId' in scope ? (
        <button
          type='button'
          className='self-start text-accent underline'
          onClick={() =>
            void open({
              page: { gate: 'traffic-readiness' },
              selector: '#g2-group-product-site',
              productId: scope.productId,
            })
          }
        >
          {t(`${k}.pageCheck`)}
        </button>
      ) : pageKey ? (
        <Link
          className='self-start text-accent underline'
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId: scope.projectId, gateSlug: 'traffic-readiness' }}
          hash={`${COMPANY_PAGE_TRAFFIC_ANCHOR}/${encodeURIComponent(pageKey)}`}
        >
          {t(`${k}.pageCheck`)}
        </Link>
      ) : null}
    </section>
  );
}

function GalleryPlacementState({
  campaign,
}: {
  campaign: Schemas['DirectLaunchCampaign'];
}) {
  const { t } = useTranslation();
  const placement = campaign.search_placements;
  const state = (enabled: boolean | null | undefined) =>
    t(
      `${k}.state.${enabled == null ? 'unknown' : enabled ? 'enabled' : 'disabled'}`,
    );

  return (
    <li className='flex flex-col gap-1 border-t border-line pt-2'>
      <span className='font-medium'>
        {campaign.name || campaign.id} · {campaign.id}
      </span>
      <span>
        {t(`${k}.search`)} · {state(placement?.search_results)}
      </span>
      <span>
        {t(`${k}.title`)} · {state(placement?.product_gallery)}
      </span>
      {campaign.campaign_type && (
        <span className={hint}>
          {t(`${k}.campaignType`, { type: campaign.campaign_type })}
        </span>
      )}
      {campaign.checked_at && (
        <span className={hint}>
          {t('implementation.directStrategy.checkedAt', {
            date: fmtDateTime(campaign.checked_at),
          })}
          {campaign.stale && ` · ${t('implementation.directStrategy.stale')}`}
        </span>
      )}
      <a
        className='self-start text-accent underline'
        href={`https://direct.yandex.ru/registered/main.pl?cmd=showCamp&cid=${encodeURIComponent(campaign.id)}`}
        target='_blank'
        rel='noreferrer'
      >
        {t(`${k}.openCampaign`)}
      </a>
    </li>
  );
}

export function DirectGalleryAdFacts({
  ad,
  target,
}: {
  ad: Schemas['DirectSearchAd'];
  target: Schemas['DirectGalleryTarget'];
}) {
  const { t } = useTranslation();
  const gallery = ad.gallery;
  if (!gallery) return null;
  const responsive = ad.responsive || ad.kind === 'RESPONSIVE_AD';
  const shopping = ad.kind === 'SHOPPING_AD' || ad.kind === 'LISTING_AD';

  return (
    <div className='flex flex-col gap-1 rounded border border-line p-2 text-xs'>
      <h6 className='font-semibold'>{t(`${k}.title`)}</h6>
      {shopping ? (
        <ShoppingGalleryFacts gallery={gallery} target={target} />
      ) : responsive ? (
        <ResponsiveGalleryFacts gallery={gallery} target={target} />
      ) : (
        <p>{t(`${k}.unsupportedAd`)}</p>
      )}
      <p>
        {ad.status
          ? t(`${k}.moderation.${ad.status}`, { defaultValue: ad.status })
          : t(`${k}.moderation.UNKNOWN`)}
        {gallery.moderation_note && ` · ${gallery.moderation_note}`}
      </p>
    </div>
  );
}

type AdFactsProps = {
  gallery: Schemas['DirectGalleryAd'];
  target: Schemas['DirectGalleryTarget'];
};

function ShoppingGalleryFacts({ gallery, target }: AdFactsProps) {
  const { t } = useTranslation();
  const generation =
    target === 'catalog' ? gallery.generate_catalogs : gallery.generate_offers;
  return (
    <>
      {gallery.feed_id && <p>{t(`${k}.feedId`, { id: gallery.feed_id })}</p>}
      {gallery.feed?.status && (
        <p>
          {t(`${k}.feedState.${gallery.feed.status}`, {
            defaultValue: gallery.feed.status,
          })}
        </p>
      )}
      {gallery.feed?.updated_at && (
        <p>
          {t(`${k}.feedDate`, { date: fmtDateTime(gallery.feed.updated_at) })}
        </p>
      )}
      {gallery.feed_processing && (
        <p>
          {t(`${k}.processing.${gallery.feed_processing}`, {
            defaultValue: gallery.feed_processing,
          })}
        </p>
      )}
      <GalleryField label='generation' value={generation} />
      <GalleryField label='filter' value={gallery.filter_configured} />
      <p className={hint}>{t(`${k}.checkOffer`)}</p>
    </>
  );
}

function ResponsiveGalleryFacts({ gallery, target }: AdFactsProps) {
  const { t } = useTranslation();
  return (
    <>
      <GalleryField label='image' value={gallery.image} />
      {target === 'product' && (
        <GalleryField label='price' value={gallery.price} />
      )}
      {gallery.price_note && <p className={hint}>{t(`${k}.priceQualifier`)}</p>}
      <GalleryField label='href' value={gallery.href_matches} />
      {gallery.href && (
        <span className='wrap-anywhere text-ink-muted'>{gallery.href}</span>
      )}
    </>
  );
}

function GalleryField({
  label,
  value,
}: {
  label: string;
  value: boolean | null | undefined;
}) {
  const { t } = useTranslation();
  return (
    <p>
      {t(
        `${k}.fields.${label}.${value == null ? 'unknown' : value ? 'yes' : 'no'}`,
      )}
    </p>
  );
}
