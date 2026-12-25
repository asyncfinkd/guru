//! What Direct says of an ad's product gallery. Port of `DirectGalleryAdFacts`
//! in `direct-product-gallery.tsx`.

use guru_contracts::{DirectGalleryAd, DirectGalleryTarget, DirectSearchAd};
use leptos::prelude::*;
use serde_json::Value;

use super::search_direct::moment;
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate};

const K: &str = "implementation.directGallery";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// The name of a value of Direct, or the value itself.
fn named(prefix: &str, value: &str) -> String {
    let default = Value::String(value.to_owned());
    translate(
        &format!("{K}.{prefix}.{value}"),
        Options {
            default_value: Some(&default),
            ..Default::default()
        },
    )
}

/// React shows nothing for an empty text.
fn known(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.is_empty())
}

fn field(label: &str, value: Option<bool>) -> impl IntoView + use<> {
    let value = match value {
        None => "unknown",
        Some(true) => "yes",
        Some(false) => "no",
    };
    view! { <p>{tk(&format!("fields.{label}.{value}"))}</p> }
}

#[component]
pub fn AdGallery(ad: DirectSearchAd, target: DirectGalleryTarget) -> impl IntoView {
    let gallery = ad.gallery?;
    let kind = ad.kind.as_deref();
    let note = known(gallery.moderation_note.clone());
    let facts = if matches!(kind, Some("SHOPPING_AD" | "LISTING_AD")) {
        shopping(gallery, target).into_any()
    } else if ad.responsive || kind == Some("RESPONSIVE_AD") {
        responsive(gallery, target).into_any()
    } else {
        view! { <p>{tk("unsupportedAd")}</p> }.into_any()
    };
    let moderation = match known(ad.status) {
        Some(status) => named("moderation", &status),
        None => tk("moderation.UNKNOWN"),
    };
    Some(view! {
        <div class="flex flex-col gap-1 rounded border border-line p-2 text-xs">
            <h6 class="font-semibold">{tk("title")}</h6>
            {facts}
            <p>{moderation}{note.map(|note| format!(" · {note}"))}</p>
        </div>
    })
}

fn shopping(gallery: DirectGalleryAd, target: DirectGalleryTarget) -> impl IntoView {
    let generation = match target {
        DirectGalleryTarget::Catalog => gallery.generate_catalogs,
        DirectGalleryTarget::Product => gallery.generate_offers,
    };
    let line = |text: Option<String>| text.map(|text| view! { <p>{text}</p> });
    let id = known(gallery.feed_id).map(|id| ta(&format!("{K}.feedId"), &[("id", &id)]));
    let (status, updated) = match gallery.feed {
        Some(feed) => (known(feed.status), known(feed.updated_at)),
        None => (None, None),
    };
    let updated = updated.map(|at| ta(&format!("{K}.feedDate"), &[("date", &moment(&at))]));
    let processing = known(gallery.feed_processing).map(|of| named("processing", &of));
    view! {
        {line(id)}
        {line(status.map(|of| named("feedState", &of)))}
        {line(updated)}
        {line(processing)}
        {field("generation", generation)}
        {field("filter", gallery.filter_configured)}
        <p class="text-ink-muted">{tk("checkOffer")}</p>
    }
}

fn responsive(gallery: DirectGalleryAd, target: DirectGalleryTarget) -> impl IntoView {
    let price = (target == DirectGalleryTarget::Product).then(|| field("price", gallery.price));
    let qualifier = known(gallery.price_note)
        .map(|_| view! { <p class="text-ink-muted">{tk("priceQualifier")}</p> });
    let href = known(gallery.href)
        .map(|href| view! { <span class="wrap-anywhere text-ink-muted">{href}</span> });
    view! {
        {field("image", gallery.image)}
        {price}
        {qualifier}
        {field("href", gallery.href_matches)}
        {href}
    }
}
