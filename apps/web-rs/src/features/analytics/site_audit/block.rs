use guru_contracts::{AuditCard, BlockStatus, ProductCardKind, SiteAudit, Uuid};
use guru_ui::{Alert, Skeleton};
use leptos::context::Provider;
use leptos::prelude::*;

use super::blog::BlogCard;
use super::categories::CategoriesCard;
use super::cookie::CookieCard;
use super::delivery::DeliveryCard;
use super::footer::FooterCard;
use super::generic::GenericPageCard;
use super::header::HeaderCard;
use super::home::HomeCard;
use super::hub::HubCard;
use super::landing::LandingCard;
use super::parts::AuditPill;
use super::product_card::ProductPageCard;
use super::state::{Audit, Saver, ts, ts_args};
use crate::features::gates::WorkflowGroup;
use crate::features::starting_point::company::{LazyDetails, error_message};
use crate::i18n::t;
use crate::queries::use_api_queries;

/// Gate 1 «Компания», the group «Аудит сайта».
#[component]
pub fn CompanyAuditGroup(project: Uuid) -> impl IntoView {
    view! {
        <WorkflowGroup title=t("gates.workflow.audit") scope="company" label_id="gate1-workflow-company-audit" hide_title=true>
            <AuditBlock project />
        </WorkflowGroup>
    }
}

/// Gate 1 «Продукт/Услуга», the same group.
#[component]
pub fn ProductAuditGroup(
    project: Uuid,
    product: Uuid,
    /// The product's name in the catalog.
    name: Signal<String>,
) -> impl IntoView {
    view! {
        <WorkflowGroup title=t("gates.workflow.audit") scope="product" label_id="gate1-workflow-product-audit" hide_title=true>
            <ProductPageCard kind=ProductCardKind::ServicePage project product name />
            <ProductPageCard kind=ProductCardKind::ProductCard project product name />
        </WorkflowGroup>
    }
}

#[component]
fn AuditBlock(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let query = queries
        .site_audit
        .observe(move || cache.project_key(Some(project)));
    let progress = Memo::new(move |_| {
        query.data().map(|data| {
            let args = [data.ready, data.included, data.excluded].map(|count| count.to_string());
            let progress = ts_args("progress", &[("ready", &args[0]), ("included", &args[1])]);
            let excluded = ts_args("excluded", &[("excluded", &args[2])]);
            // Two texts: joined, the letters would stand elsewhere by a part of a pixel.
            (progress, (data.excluded > 0).then_some(excluded))
        })
    });
    let status = Memo::new(move |_| query.data().map(|data| data.status));
    let has_status = Memo::new(move |_| status.get().is_some());
    let summary = ViewFn::from(move || {
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                <span class="flex flex-col gap-0.5">
                    <span class="text-sm font-medium">{t("analytics.blocks.site-audit")}</span>
                    {move || progress.get().map(|(progress, excluded)| view! { <small class="text-xs text-ink-muted">{progress}{excluded}</small> })}
                </span>
                {move || has_status.get().then(|| view! {
                    <AuditPill status=Signal::derive(move || status.get().unwrap_or(BlockStatus::NotStarted)) />
                })}
            </summary>
        }
    });
    view! {
        <LazyDetails id="site-audit" storage_key=format!("{project}:analytics:site-audit") anchor="site-audit"
            class_name="rounded-xl border border-line bg-surface" body_class="border-t border-line px-5 py-4" summary>
            <SiteAuditBlock project />
        </LazyDetails>
    }
    .into_any()
}

#[component]
fn SiteAuditBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let Some(key) = untrack(|| cache.project_key(Some(project))) else {
        return ().into_any();
    };
    let query = queries.site_audit.observe(move || Some(key));
    let error = RwSignal::new(None);
    let saver = StoredValue::new_local(Saver::new(queries, key, error));
    let failure = Memo::new(move |_| query.error().map(|error| error_message(&error)));
    let failed = Memo::new(move |_| failure.with(Option::is_some));
    let loaded = Memo::new(move |_| query.data().is_some());
    (move || {
        if failed.get() {
            return view! { <Alert>{move || failure.get()}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-40 w-full" /> }.into_any();
        }
        let data = Memo::new(move |previous: Option<&SiteAudit>| {
            query
                .data()
                .or_else(|| previous.cloned())
                .expect("mounted with data")
        });
        let audit = Audit::new(data, saver.get_value());
        view! {
            <Provider value=audit>
                <div class="flex flex-col gap-4 text-sm">
                    <p class="text-ink-muted">{ts("intro")}</p>
                    <button type="button" class="self-start text-xs text-ink-muted hover:underline" on:click=move |_| to_top()>
                        {ts("back")}
                    </button>
                    {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                    <Cards audit />
                </div>
            </Provider>
        }
        .into_any()
    })
    .into_any()
}

fn to_top() {
    let options = web_sys::ScrollToOptions::new();
    options.set_top(0.0);
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    window().scroll_to_with_scroll_to_options(&options);
}

/// The page cards in live order.
#[component]
fn Cards(audit: Audit) -> impl IntoView {
    let shown =
        move |of: AuditCard| audit.pick(move |data| data.cards.iter().any(|card| card.card == of));
    let [
        home,
        hub,
        categories,
        blog,
        delivery,
        cookie,
        header,
        footer,
        landing,
    ] = [
        AuditCard::Home,
        AuditCard::CatalogHub,
        AuditCard::Categories,
        AuditCard::Blog,
        AuditCard::Delivery,
        AuditCard::Cookie,
        AuditCard::Header,
        AuditCard::Footer,
        AuditCard::Landing,
    ]
    .map(shown);
    let pages = audit.pick(|data| data.pages.iter().map(|page| page.card).collect::<Vec<_>>());
    let page = move |card: AuditCard| {
        view! {
            {(card == AuditCard::Contacts).then(|| view! { {move || delivery.get().then(|| view! { <DeliveryCard /> })} })}
            {page_anchor(card).map(|anchor| view! { <GenericPageCard card anchor /> })}
            {(card == AuditCard::DataConsent).then(|| view! {
                {move || cookie.get().then(|| view! { <CookieCard /> })}
                {move || header.get().then(|| view! { <HeaderCard /> })}
                {move || footer.get().then(|| view! { <FooterCard /> })}
            })}
        }
    };
    view! {
        {move || home.get().then(|| view! { <HomeCard /> })}
        {move || hub.get().then(|| view! { <HubCard /> })}
        {move || categories.get().then(|| view! { <CategoriesCard /> })}
        {move || blog.get().then(|| view! { <BlogCard /> })}
        <For each=move || pages.get() key=|card| *card children=page />
        {move || landing.get().then(|| view! { <LandingCard /> })}
    }
}

/// The id of a card on the shared page model, which an address hash opens.
const fn page_anchor(card: AuditCard) -> Option<&'static str> {
    Some(match card {
        AuditCard::About => "site-audit-about",
        AuditCard::Contacts => "site-audit-contacts",
        AuditCard::LegalOffer => "site-audit-legal-offer",
        AuditCard::LegalUserAgreement => "site-audit-legal-user-agreement",
        AuditCard::LegalReturns => "site-audit-legal-returns",
        AuditCard::Privacy => "site-audit-privacy",
        AuditCard::DataConsent => "site-audit-data-consent",
        AuditCard::ThankYou => "site-audit-thank-you",
        AuditCard::NotFound => "site-audit-not-found",
        _ => return None,
    })
}
