//! «Состав группы в Директе»: what GURU last read of the linked Direct group.
//! Port of `direct-search-group.tsx`.

use guru_contracts::{
    CompanyLaunchPlacement, DirectAdLinkView, DirectGalleryTarget, DirectSearchAd,
    DirectSearchGroupSnapshot, DirectSearchGroupView, Uuid,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::direct_gallery::AdGallery;
use super::plan::SMALL;
use super::tool_fields::MUTED;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::i18n::t;
use crate::queries::{AdGroup, AdGroupKey, CompanyProductKey, ProjectKey, use_api_queries};

const K: &str = "implementation.directSearchGroup";

fn td(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// The time in the reference's `toLocaleString('ru-RU')`.
pub fn moment(time: &str) -> String {
    use leptos::wasm_bindgen::JsValue;
    let date = js_sys::Date::new(&time.into());
    date.to_locale_string("ru-RU", &JsValue::UNDEFINED).into()
}

/// The known parts, joined as `[…].filter(Boolean).join(' · ')`.
fn joined<const N: usize>(parts: [Option<&String>; N]) -> String {
    let parts = parts.into_iter().flatten().filter(|part| !part.is_empty());
    parts.cloned().collect::<Vec<_>>().join(" · ")
}

#[component]
pub fn GroupFacts(
    project: Uuid,
    product: Option<Uuid>,
    placement: CompanyLaunchPlacement,
    group: Uuid,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <p role="alert">{error_message(&error)}</p> }.into_any(),
    };
    let cache = queries.cache;
    let key = move |project: ProjectKey| AdGroupKey {
        scope: CompanyProductKey {
            project,
            product_id: product,
        },
        group: AdGroup {
            placement,
            id: group,
        },
        params: (),
    };
    let query = queries
        .direct_group_facts
        .observe(move || cache.project_key(Some(project)).map(key));
    let refresh = Save::new(project);
    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.error());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let groups = Memo::new(move |_| {
        data.with(|data| {
            let groups = data.as_ref().map(|data| data.search_groups.clone());
            groups.unwrap_or_default()
        })
    });
    let none = Memo::new(move |_| groups.with(Vec::is_empty));
    let read = move |_| {
        refresh.send(
            async move |api| {
                api.get_links(project, placement, group, product, Some(true))
                    .await
            },
            move |queries, project, saved: DirectAdLinkView| {
                queries.group_facts_read(key(project), saved);
            },
            || {},
        );
    };
    let button = move || {
        (!none.get()).then(|| {
            view! {
                <button type="button" class=SMALL disabled=move || refresh.pending.get() on:click=read>
                    {td("refresh")}
                </button>
            }
        })
    };
    let failed = Memo::new(move |_| refresh.error.with(Option::is_some));
    let error = move || {
        let error = failure.get().or_else(|| refresh.error.get());
        error.map(|error| {
            view! { <p role="alert" class="text-xs text-status-problem">{error_message(&error)}</p> }
        })
    };
    let empty = move || loaded.get() && none.get() && failure.with(Option::is_none);
    let note = |key: &'static str| view! { <p class=MUTED>{td(key)}</p> };
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line p-3 text-sm">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h6 class="font-semibold">{td("title")}</h6>
                {button}
            </div>
            {move || (!loaded.get() && failure.with(Option::is_none)).then(|| note("loading"))}
            {error}
            {move || empty().then(|| note("linkRequired"))}
            <For each=move || groups.get() key=|of| (of.campaign_id.clone(), of.group_id.clone()) let:of>
                <Linked groups failed campaign=of.campaign_id group=of.group_id />
            </For>
        </section>
    }
    .into_any()
}

#[component]
fn Linked(
    groups: Memo<Vec<DirectSearchGroupView>>,
    failed: Memo<bool>,
    campaign: String,
    group: String,
) -> impl IntoView {
    let source = {
        let args = [("campaign", campaign.as_str()), ("group", group.as_str())];
        ta(&format!("{K}.source"), &args)
    };
    let view = super::message::kept(move || {
        groups.with(|groups| {
            let mut groups = groups.iter();
            let found = groups.find(|of| of.campaign_id == campaign && of.group_id == group);
            found.cloned()
        })
    });
    let facts = Memo::new(move |_| view.with(|view| view.facts.clone()));
    let name = move || {
        let name = facts.with(|facts| facts.as_ref()?.group_name.clone());
        name.filter(|name| !name.is_empty())
            .map(|name| format!(" · {name}"))
    };
    let checked = move || {
        view.with(|view| view.checked_at).map(|at| {
            let date = moment(&at.to_rfc3339());
            view! { <p class=MUTED>{ta(&format!("{K}.checkedAt"), &[("date", &date)])}</p> }
        })
    };
    let stale = move || {
        (failed.get() || view.with(|view| view.refresh_failed)).then(|| {
            let known = facts.with(Option::is_some);
            let text = td(if known { "stale" } else { "unavailable" });
            view! { <p class="text-status-work">{text}</p> }
        })
    };
    let target = Memo::new(move |_| view.with(|view| view.gallery_target));
    let details = move || match facts.get() {
        Some(facts) => view! { <Details facts target=target.get() /> }.into_any(),
        None => view! { <p class=MUTED>{td("unknown")}</p> }.into_any(),
    };
    view! {
        <div class="flex flex-col gap-2 rounded border border-line p-2 text-xs">
            <span class="font-medium">{source}{name}</span>
            {checked}
            {stale}
            {details}
        </div>
    }
}

/// Nothing here can be edited: another answer draws the facts anew, and the
/// open ads are remembered.
#[component]
fn Details(facts: DirectSearchGroupSnapshot, target: Option<DirectGalleryTarget>) -> impl IntoView {
    let keywords = facts.keywords.map(|keywords| {
        let own = keywords.iter().filter(|of| of.text != "---autotargeting");
        let own = own.map(|of| joined([Some(&of.text), of.state.as_ref(), of.status.as_ref()]));
        own.collect::<Vec<_>>()
    });
    let count = facts.ads.as_ref().map(|ads| ads.len().to_string());
    let label = format!("{} · {}", td("ads"), count.unwrap_or_else(|| td("unknown")));
    let ads = facts.ads.filter(|ads| !ads.is_empty());
    let ads = match ads {
        None => view! { <p class="font-medium">{label}</p> }.into_any(),
        Some(ads) => {
            let name = format!("direct-search-ads:{}:{}", facts.campaign_id, facts.group_id);
            let ads = ads.into_iter().map(|ad| view! { <Ad ad target /> });
            let ads = ads.collect_view();
            view! {
                <Disclosure preference=name>
                    <summary class="cursor-pointer font-medium">{label}</summary>
                    <div class="mt-2 flex flex-col gap-2">{ads}</div>
                </Disclosure>
            }
            .into_any()
        }
    };
    view! {
        <Facts key="keywords" values=keywords />
        <Facts key="groupNegatives" values=facts.group_negatives />
        <Facts key="campaignNegatives" values=facts.campaign_negatives />
        {ads}
    }
}

#[component]
fn Ad(ad: DirectSearchAd, target: Option<DirectGalleryTarget>) -> impl IntoView {
    let title = ta(&format!("{K}.ad"), &[("id", &ad.id)]);
    let state = joined([ad.kind.as_ref(), ad.state.as_ref(), ad.status.as_ref()]);
    let gallery = target.map(|target| view! { <AdGallery ad=ad.clone() target /> });
    let sitelinks = ad.sitelinks.map(|links| {
        let links = links.iter();
        let links = links.map(|link| {
            joined([
                Some(&link.title),
                link.href.as_ref(),
                link.description.as_ref(),
            ])
        });
        links.collect::<Vec<_>>()
    });
    view! {
        <section class="flex flex-col gap-2 border-t border-line pt-2">
            <p class="font-medium">{title}" ·"" "{state}</p>
            {gallery}
            <Facts key="titles" values=ad.titles />
            <Facts key="texts" values=ad.texts />
            <Facts key="callouts" values=ad.callouts />
            <Facts key="sitelinks" values=sitelinks />
        </section>
    }
}

#[component]
fn Facts(key: &'static str, values: Option<Vec<String>>) -> impl IntoView {
    let total = values.as_ref().map(|values| values.len().to_string());
    let list = values.filter(|values| !values.is_empty()).map(|values| {
        let rows = values.into_iter().map(|value| view! { <li>{value}</li> });
        view! { <ul class="list-disc break-words pl-5">{rows.collect_view()}</ul> }
    });
    view! {
        <div>
            <p class="font-medium">{td(key)}" · "{total.unwrap_or_else(|| td("unknown"))}</p>
            {list}
        </div>
    }
}
