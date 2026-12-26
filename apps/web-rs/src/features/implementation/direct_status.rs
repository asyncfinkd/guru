//! What Direct says of the launched campaigns: their state and the places they
//! are shown in. Port of `direct-launch-status.tsx` and
//! `DirectGalleryPlacements` in `direct-product-gallery.tsx`.

use guru_contracts::{
    CompanyLaunchPlacement, DirectLaunchCampaign, DirectLaunchStatus as Status, DirectLaunchView,
    GateSlug, Uuid,
};
use leptos::prelude::*;
use leptos_router::components::A;

use super::search_direct::moment;
use crate::features::navigator::open_target::{NavTarget, TargetPage, use_open_target};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::page_traffic::page_href;
use crate::i18n::t;
use crate::queries::{DirectStatusKey, DirectStatusOwner, QueryView, use_api_queries};

const K: &str = "implementation.directLaunchStatus";
const KG: &str = "implementation.directGallery";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tg(key: &str) -> String {
    t(&format!("{KG}.{key}"))
}

pub fn reason(status: Status) -> String {
    tk(&format!("reason.{}", status.as_str()))
}

/// Whose campaigns are looked up, with the key and the address of their page:
/// another page is another question to Direct.
#[derive(Clone, Copy)]
pub struct DirectScope {
    pub project: Uuid,
    pub placement: CompanyLaunchPlacement,
    pub owner: DirectStatusOwner,
    pub page: Signal<(Option<String>, Option<String>)>,
}

impl DirectScope {
    /// The answer is shared by the state, the strategy and the gallery.
    pub fn observe(self) -> Option<QueryView<DirectLaunchView>> {
        let queries = use_api_queries().ok()?;
        let cache = queries.cache;
        let page = Memo::new(move |_| self.page.get());
        let query = queries.direct_launch_status.observe(move || {
            Some(DirectStatusKey {
                project: cache.project_key(Some(self.project))?,
                placement: self.placement,
                owner: self.owner,
                page: page.get(),
            })
        });
        Some(query)
    }
}

/// A text after a dot, nothing for an empty one.
pub fn dotted(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| format!(" · {text}"))
}

#[component]
pub fn LaunchStatus(scope: DirectScope) -> impl IntoView {
    let query = scope.observe()?;
    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.failure());
    let loading = move || data.with(Option::is_none) && failure.with(Option::is_none);
    let error = move || {
        failure.get().map(|error| {
            view! { <p class="text-status-problem">{error_message(&error)}</p> }
        })
    };
    // Nothing here can be edited: another answer draws the list anew.
    let campaigns = move || {
        data.get().map(|data| {
            if data.status != Status::Available {
                return view! { <p>{reason(data.status)}</p> }.into_any();
            }
            let rows = data.campaigns.into_iter().map(campaign);
            view! { <ul class="flex flex-col gap-2">{rows.collect_view()}</ul> }.into_any()
        })
    };
    Some(view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
            <h5 class="font-medium">{tk("title")}</h5>
            {move || loading().then(|| view! { <p>{tk("loading")}</p> })}
            {error}
            {campaigns}
            <A href=format!("/projects/{}/passport", scope.project) attr:class="self-start text-accent underline">
                {tk("passport")}
            </A>
        </div>
    })
}

fn campaign(of: DirectLaunchCampaign) -> impl IntoView {
    let checked = match of.checked_at {
        Some(at) => ta(
            &format!("{K}.checked"),
            &[("date", &moment(&at.to_rfc3339()))],
        ),
        None => tk("unchecked"),
    };
    let impressions = match of.impressions {
        Some(period) => {
            let (from, to) = (period.from.to_string(), period.to.to_string());
            ta(&format!("{K}.impressions"), &[("from", &from), ("to", &to)])
        }
        None => tk("impressionsUnknown"),
    };
    view! {
        <li class="flex flex-col gap-1">
            <span>
                {ta(&format!("{K}.campaign"), &[("id", &of.id)])}
                {dotted(&of.name)}
                " · "
                {tk(&format!("state.{}", of.state.as_str()))}
            </span>
            <span class="text-ink-muted">
                {checked}
                {of.stale.then(|| format!(" {}", tk("stale")))}
            </span>
            <span class="text-ink-muted">{impressions}</span>
        </li>
    }
}

/// «Товарная галерея на поиске»: only Search has it, and only for a page that
/// can be shown there.
#[component]
pub fn GalleryPlacements(scope: DirectScope) -> impl IntoView {
    if scope.placement != CompanyLaunchPlacement::Search {
        return None;
    }
    let query = scope.observe()?;
    let data = Memo::new(move |_| query.data());
    let open = use_open_target(scope.project);
    let check = move || match scope.owner {
        DirectStatusOwner::Product(product) => {
            let target = NavTarget {
                page: TargetPage::Gate(GateSlug::TrafficReadiness),
                selector: "#g2-group-product-site".into(),
                hash: None,
                parent: None,
                product: Some(product),
            };
            Some(view! {
                <button type="button" class="self-start text-accent underline"
                    on:click=move |_| open.run(target.clone())>
                    {tg("pageCheck")}
                </button>
            })
        }
        DirectStatusOwner::CompanyGroup(_) => None,
    };
    let company_check = move || {
        let company = matches!(scope.owner, DirectStatusOwner::CompanyGroup(_));
        let key = scope
            .page
            .get()
            .0
            .filter(|key| company && !key.is_empty())?;
        Some(view! {
            <a class="self-start text-accent underline" href=page_href(scope.project, &key)>{tg("pageCheck")}</a>
        })
    };
    let section = move || {
        let data = data.get()?;
        let target = data.gallery_target?;
        let rows = if data.campaigns.is_empty() {
            view! { <p>{reason(data.status)}</p> }.into_any()
        } else {
            let rows = data.campaigns.into_iter().map(placement);
            view! { <ul class="flex flex-col gap-2">{rows.collect_view()}</ul> }.into_any()
        };
        Some(view! {
            <section class="mt-2 flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
                <h6 class="font-semibold">{tg("title")}</h6>
                <p class="text-ink-muted">{tg(&format!("requirements.{}", target.as_str()))}</p>
                {rows}
                {check()}
                {company_check()}
            </section>
        })
    };
    Some(section)
}

fn placement(of: DirectLaunchCampaign) -> impl IntoView {
    const KS: &str = "implementation.directStrategy";
    let state = |enabled: Option<bool>| {
        let key = match enabled {
            None => "unknown",
            Some(true) => "enabled",
            Some(false) => "disabled",
        };
        tg(&format!("state.{key}"))
    };
    let places = of.search_placements.as_ref();
    let results = state(places.and_then(|places| places.search_results));
    let gallery = state(places.and_then(|places| places.product_gallery));
    let name = if of.name.is_empty() { &of.id } else { &of.name };
    let kind = of
        .campaign_type
        .filter(|kind| !kind.is_empty())
        .map(|kind| {
            let text = ta(&format!("{KG}.campaignType"), &[("type", &kind)]);
            view! { <span class="text-ink-muted">{text}</span> }
        });
    let checked = of.checked_at.map(|at| {
        let date = moment(&at.to_rfc3339());
        view! {
            <span class="text-ink-muted">
                {ta(&format!("{KS}.checkedAt"), &[("date", &date)])}
                {of.stale.then(|| format!(" · {}", t(&format!("{KS}.stale"))))}
            </span>
        }
    });
    let id = String::from(js_sys::encode_uri_component(&of.id));
    let href = format!("https://direct.yandex.ru/registered/main.pl?cmd=showCamp&cid={id}");
    view! {
        <li class="flex flex-col gap-1 border-t border-line pt-2">
            <span class="font-medium">{name.clone()}" · "{of.id.clone()}</span>
            <span>{tg("search")}" · "{results}</span>
            <span>{tg("title")}" · "{gallery}</span>
            {kind}
            {checked}
            <a class="self-start text-accent underline" href=href target="_blank" rel="noreferrer">
                {tg("openCampaign")}
            </a>
        </li>
    }
}
