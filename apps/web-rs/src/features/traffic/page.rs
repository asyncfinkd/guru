//! The Gate 2 page: the company services in live order and the product section.
//! Port of `Gate2Page` and its groups in `gate2-page.tsx`.

use std::time::Duration;

use guru_contracts::{BlockStatus, GateDefinition, Product, ServiceStatus, TrafficReadiness, Uuid};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::prelude::*;
use leptos_router::hooks::use_location;

use super::domain::DomainBlock;
use super::legal::LegalBlock;
use super::page_traffic::{self, CompanyPageTraffic};
use super::product::ProductServices;
use super::rsya_goal::{self, reveal_rsya_goal_step};
use super::service::ServiceBlock;
use super::step_editor::provide_active_form;
use super::ui::{Pill, ReadinessGroupSummary, RetiredCards};
use super::view::vk_group;
use super::webmaster::WebmasterBlock;
use crate::features::gates::GateHeader;
use crate::features::product_picker::ui::ProductPicker;
use crate::features::starting_point::company::{LazyDetails, error_message, ta};
use crate::i18n::t;
use crate::queries::use_api_queries;
use crate::routes::sidebar_anchors::{StepAnchor, reveal};

const YANDEX: [&str; 3] = [
    "company-yandex-metrika",
    "company-yandex-business",
    "company-yandex-direct",
];
const VK: [&str; 2] = ["company-vk", "company-vk-ads"];
const GOOGLE: [&str; 3] = ["company-ga4", "company-gsc", "company-google-ads"];
const GROUP: &str = "rounded-xl border border-line bg-surface";

/// The block that a route fragment opens on this page.
fn hash_anchor(hash: &str) -> Option<StepAnchor> {
    if hash.starts_with("g2-company-page-traffic/") {
        return Some(StepAnchor::nested(
            "g2-company-page-traffic",
            "g2-group-yandex",
        ));
    }
    let rest = hash
        .strip_prefix("g2-")
        .or_else(|| hash.strip_prefix("product-step-"))?;
    let known = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if rest.is_empty() || !rest.bytes().all(known) {
        return None;
    }
    let yandex = ["g2-company-webmaster", "g2-company-yandex"];
    Some(if yandex.iter().any(|prefix| hash.starts_with(prefix)) {
        StepAnchor::nested(hash, "g2-group-yandex")
    } else {
        StepAnchor::new(hash)
    })
}

/// The shown services of `ids`, in this order.
fn shown(data: Memo<TrafficReadiness>, ids: &'static [&'static str]) -> Memo<Vec<&'static str>> {
    Memo::new(move |_| {
        data.with(|data| {
            let needed = |id: &&&str| {
                data.services
                    .iter()
                    .any(|s| s.id == **id && s.status != ServiceStatus::NotNeeded)
            };
            ids.iter().filter(needed).copied().collect()
        })
    })
}

fn statuses(data: &TrafficReadiness, ids: &[&str]) -> Vec<ServiceStatus> {
    ids.iter()
        .filter_map(|id| data.services.iter().find(|s| s.id == *id))
        .map(|s| s.status)
        .filter(|status| *status != ServiceStatus::NotNeeded)
        .collect()
}

#[component]
pub fn TrafficGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let hash = use_location().hash;
    let page = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        if hash.with(|hash| hash.trim_start_matches('#') == rsya_goal::HASH) {
            if let Some(page) = page.get() {
                reveal_rsya_goal_step(page.into());
            }
        } else if let Some(anchor) = hash.with(|hash| hash_anchor(hash.trim_start_matches('#'))) {
            reveal(anchor, Duration::from_secs(5));
        }
    });
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .traffic_readiness
        .observe(move || cache.project_key(Some(project)));
    let failure = Memo::new(move |_| query.error());
    let loaded = Memo::new(move |_| query.data().is_some());
    let company = move || {
        if !loaded.get() {
            return failure
                .with(Option::is_none)
                .then(|| view! { <Skeleton class_name="h-40" /> }.into_any());
        }
        let data = Memo::new(move |previous: Option<&TrafficReadiness>| {
            query
                .data()
                .or_else(|| previous.cloned())
                .expect("mounted with data")
        });
        Some(view! { <CompanyServices project data /> }.into_any())
    };
    view! {
        <div node_ref=page class="flex flex-col gap-10">
            <GateHeader gate project />
            <section>
                <div class="mb-4">
                    <h2 class="text-lg font-semibold">{t("traffic.company")}</h2>
                    <p class="mt-1 text-sm text-ink-muted">{t("traffic.companyLead")}</p>
                    <p class="mt-3 text-sm font-medium">{t("traffic.foundation")}</p>
                </div>
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {company}
            </section>
            <section>
                <div class="mb-4">
                    <h2 class="text-lg font-semibold">{t("traffic.productScope")}</h2>
                    <p class="mt-1 text-sm text-ink-muted">{t("traffic.productScopeLead")}</p>
                </div>
                {cache.project_key(Some(project)).map(|key| view! {
                    <ProductPicker project=key
                        readiness=Callback::new(|_| BlockStatus::NotStarted)
                        suffix=Callback::new(|_| String::new())
                        children=Callback::new(move |(selected, _)| product_services(project, selected)) />
                })}
            </section>
        </div>
    }
    .into_any()
}

fn product_services(project: Uuid, selected: Signal<Option<Product>>) -> AnyView {
    let id =
        Memo::new(move |_| selected.with(|product| product.as_ref().map(|product| product.id)));
    let name = Memo::new(move |previous: Option<&String>| {
        let name = selected.with(|product| product.as_ref().map(|product| product.name.clone()));
        name.or_else(|| previous.cloned()).unwrap_or_default()
    });
    view! {
        <For each=move || id.get() key=|id| *id let:product>
            <div class="mt-2"><ProductServices project product name /></div>
        </For>
    }
    .into_any()
}

#[component]
fn CompanyServices(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    provide_active_form();
    let yandex = shown(data, &YANDEX);
    let vk = shown(data, &VK);
    let google = shown(data, &GOOGLE);
    let ads = shown(data, &["company-telegram-ads", "company-meta-ads"]);
    let any = |ids: Memo<Vec<&'static str>>| Memo::new(move |_| ids.with(|ids| !ids.is_empty()));
    let webmaster = move || data.with(|data| data.webmaster.status != ServiceStatus::NotNeeded);
    let with_yandex = Memo::new(move |_| yandex.with(|ids| !ids.is_empty()) || webmaster());
    let (with_vk, with_google) = (any(vk), any(google));
    view! {
        <div class="flex flex-col gap-2">
            <CompanySite project data />
            {move || with_yandex.get().then(|| view! { <Yandex project data ids=yandex /> })}
            {move || with_vk.get().then(|| view! { <Vk project data ids=vk /> })}
            <For each=move || ads.get() key=|id| *id let:id><ServiceBlock project data id /></For>
            {move || with_google.get().then(|| view! { <Google project data ids=google /> })}
            <RetiredCards project />
        </div>
    }
}

/// «Сайт и приём заявок · Компания».
#[component]
fn CompanySite(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    let leads = shown(data, &["company-leads"]);
    let services = Signal::derive(move || {
        data.with(|data| {
            let mut services = vec![data.domain.status];
            services.extend(statuses(data, &["company-leads"]));
            services.push(data.legal.status);
            services
        })
    });
    view! {
        <Disclosure id="g2-group-company-site" scope_children=false open=true class_name=GROUP>
            <ReadinessGroupSummary title=t("traffic.companySite") services />
            <div class="flex flex-col gap-2 border-t border-line px-3 py-3">
                <DomainBlock project data />
                <For each=move || leads.get() key=|id| *id let:id><ServiceBlock project data id /></For>
                <LegalBlock project data />
            </div>
        </Disclosure>
    }
}

/// «Яндекс · Компания»: Метрика, search and maps, advertising.
#[component]
fn Yandex(
    project: Uuid,
    data: Memo<TrafficReadiness>,
    ids: Memo<Vec<&'static str>>,
) -> impl IntoView {
    let services = Signal::derive(move || {
        data.with(|data| {
            let mut services = statuses(data, &YANDEX);
            services.push(data.webmaster.status);
            services
        })
    });
    let summary = move || {
        view! {
            <ReadinessGroupSummary title=t("traffic.yandex.title") description=t("traffic.yandex.lead") services />
        }
    };
    let group = move |key: &'static str, id: &'static str| {
        // «Яндекс Вебмастер» starts the search group.
        let webmaster = Memo::new(move |_| {
            key == "search" && data.with(|data| data.webmaster.status != ServiceStatus::NotNeeded)
        });
        let service = Memo::new(move |_| ids.with(|ids| ids.contains(&id)));
        let present = Memo::new(move |_| service.get() || webmaster.get());
        move || {
            present.get().then(|| view! {
                <section class="flex flex-col gap-2">
                    <h4 class="px-2 text-sm font-semibold">{t(&format!("traffic.yandex.groups.{key}"))}</h4>
                    {move || webmaster.get().then(|| view! { <WebmasterBlock project data /> })}
                    {move || service.get().then(|| view! {
                        <ServiceBlock project data id readiness_on_right=key != "search" />
                    })}
                    {move || (key == "ads" && service.get()).then(|| view! { <DirectPages project /> })}
                </section>
            })
        }
    };
    view! {
        <LazyDetails id="g2-group-yandex" storage_key=format!("{project}:traffic:yandex") class_name=GROUP
            body_class="flex flex-col gap-4 border-t border-line px-3 py-3" summary=ViewFn::from(summary)>
            {group("metrika", YANDEX[0])}
            {group("search", YANDEX[1])}
            {group("ads", YANDEX[2])}
        </LazyDetails>
    }
}

/// The check of the company pages that Direct advertises.
#[component]
fn DirectPages(project: Uuid) -> impl IntoView {
    let summary = ViewFn::from(|| {
        view! {
            <summary class="cursor-pointer px-3 py-2 text-sm font-medium">
                {t("traffic.companyPageTraffic.title")}
            </summary>
        }
    });
    view! {
        <LazyDetails id=page_traffic::ANCHOR storage_key=page_traffic::ANCHOR
            class_name="rounded-lg border border-line" body_class="border-t border-line px-3 py-3" summary>
            <CompanyPageTraffic project />
        </LazyDetails>
    }
}

/// «VK»: «Сообщество» and «Реклама».
#[component]
fn Vk(project: Uuid, data: Memo<TrafficReadiness>, ids: Memo<Vec<&'static str>>) -> impl IntoView {
    let group = Memo::new(move |_| {
        data.with(|data| {
            let services: Vec<_> = ids.with(|ids| {
                ids.iter()
                    .filter_map(|id| data.services.iter().find(|s| s.id == *id))
                    .map(|s| (s.status, s.done, s.total))
                    .collect()
            });
            vk_group(&services)
        })
    });
    let count = |key: &str, done: String, total: String| {
        ta(
            &format!("traffic.vk.{key}"),
            &[("done", &done), ("total", &total)],
        )
    };
    let steps = move || group.with(|g| count("steps", g.done.to_string(), g.total.to_string()));
    let ready = move || group.with(|g| count("ready", g.ready.to_string(), g.count.to_string()));
    let summary = move || {
        view! {
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-5 py-4">
                <span class="flex flex-wrap items-center gap-2">
                    <span class="text-sm font-semibold">{t("traffic.vk.title")}</span>
                    <Pill status=Signal::derive(move || group.with(|g| g.status)) />
                </span>
                <small class="text-xs text-ink-muted">{steps}" ·"{" "}{ready}</small>
            </summary>
        }
    };
    view! {
        <LazyDetails id="g2-group-vk" storage_key=format!("{project}:traffic:vk") class_name=GROUP
            body_class="flex flex-col gap-4 border-t border-line px-3 py-3" summary=ViewFn::from(summary)>
            <For each=move || ids.get() key=|id| *id let:id>
                <section class="flex flex-col gap-2">
                    <h4 class="px-2 text-sm font-semibold">
                        {t(if id == "company-vk" { "traffic.vk.groups.community" } else { "traffic.vk.groups.ads" })}
                    </h4>
                    <ServiceBlock project data id />
                </section>
            </For>
        </LazyDetails>
    }
}

#[component]
fn Google(
    project: Uuid,
    data: Memo<TrafficReadiness>,
    ids: Memo<Vec<&'static str>>,
) -> impl IntoView {
    let ready = move || {
        data.with(|data| {
            ta(
                "traffic.google.ready",
                &[
                    ("ready", &data.google.ready.to_string()),
                    ("total", &data.google.applicable.to_string()),
                ],
            )
        })
    };
    let summary = move || {
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                <span class="flex items-center gap-2">
                    <span class="text-sm font-semibold">"Google"</span>
                    <Pill status=Signal::derive(move || data.with(|data| data.google.status)) />
                </span>
                <small class="text-xs text-ink-muted">{ready}</small>
            </summary>
        }
    };
    view! {
        <LazyDetails id="g2-group-google" storage_key=format!("{project}:traffic:google") class_name=GROUP
            body_class="flex flex-col gap-2 border-t border-line px-3 py-3" summary=ViewFn::from(summary)>
            <For each=move || ids.get() key=|id| *id let:id><ServiceBlock project data id /></For>
        </LazyDetails>
    }
}
