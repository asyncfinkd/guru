//! «Страница услуги» and «Карточка товара» of the selected product: the card, its
//! page once added, and the decision. Port of `ServicePageBlock` in
//! `site-audit-service.tsx` and `ProductCardBlock` in `site-audit-product.tsx`.

use guru_contracts::{
    BlockStatus, Decision, ProductCardKind, SiteAudit, SiteAuditDecisionInput, Uuid,
};
use guru_ui::{Alert, Card, Disclosure, Skeleton};
use leptos::context::Provider;
use leptos::prelude::*;

use super::parts::DecisionBoxes;
use super::product::ProductPage;
use super::service::ServicePage;
use super::state::{Audit, Saver, ts, ts_args, use_audit};
use crate::features::starting_point::company::{StatusPill, error_message};
use crate::queries::use_api_queries;

#[component]
pub fn ProductPageCard(
    kind: ProductCardKind,
    project: Uuid,
    product: Uuid,
    /// The product's name in the catalog.
    name: Signal<String>,
) -> impl IntoView {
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
    let shown = Memo::new(move |_| {
        query.data().is_some_and(|data| match kind {
            ProductCardKind::ServicePage => data.service_page_products.contains(&product),
            ProductCardKind::ProductCard => data.product_card_products.contains(&product),
        })
    });
    (move || {
        if failed.get() {
            return view! { <Alert>{move || failure.get()}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-24 w-full rounded-xl" /> }.into_any();
        }
        if !shown.get() {
            return ().into_any();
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
                <Block kind product name error />
            </Provider>
        }
        .into_any()
    })
    .into_any()
}

#[component]
fn Block(
    kind: ProductCardKind,
    product: Uuid,
    name: Signal<String>,
    error: RwSignal<Option<guru_api_client::ApiError>>,
) -> impl IntoView {
    let (id, preference, text) = match kind {
        ProductCardKind::ServicePage => (
            "service-page-block",
            "site-audit-service:ServicePageBlock",
            "service",
        ),
        ProductCardKind::ProductCard => (
            "product-card-block",
            "site-audit-product:ProductCardBlock",
            "product",
        ),
    };
    let audit = use_audit();
    let own = audit.pick(move |data| match kind {
        ProductCardKind::ServicePage => {
            let mut pages = data.services.iter();
            let page = pages.find(|page| page.product_id == product);
            page.map(|page| page.status)
        }
        ProductCardKind::ProductCard => {
            let mut pages = data.products.iter();
            let page = pages.find(|page| page.product_id == product);
            page.map(|page| page.status)
        }
    });
    let decision = audit.pick(move |data| match kind {
        ProductCardKind::ServicePage => data.service_page_decision,
        ProductCardKind::ProductCard => data.product_card_decision,
    });
    let status = Memo::new(move |_| {
        own.get().unwrap_or_else(|| match decision.get() {
            Some(Decision::Implemented) => BlockStatus::Ready,
            _ => BlockStatus::NotStarted,
        })
    });
    let has_page = Memo::new(move |_| own.get().is_some());
    let content = move || {
        if has_page.get() {
            return match kind {
                ProductCardKind::ServicePage => view! { <ServicePage product /> }.into_any(),
                ProductCardKind::ProductCard => view! { <ProductPage product /> }.into_any(),
            };
        }
        let add = move |_| {
            audit.saver().save(async move |api, project| match kind {
                ProductCardKind::ServicePage => api.add_service_page(project, product).await,
                ProductCardKind::ProductCard => api.add_product_page(project, product).await,
            });
        };
        let empty = move || ts_args(&format!("{text}.empty"), &[("name", &name.get())]);
        let empty = view! { <p class="text-ink-muted">{empty}</p> };
        let empty = match kind {
            ProductCardKind::ServicePage => empty.into_any(),
            // The places of the page that a link opens.
            ProductCardKind::ProductCard => view! {
                <div id="product-card-price">
                    <span id="product-card-description"></span>
                    <span id="product-card-result"></span>
                    <span id="product-card-conditions"></span>
                    {empty}
                </div>
            }
            .into_any(),
        };
        view! {
            {empty}
            <button type="button" class="self-start rounded border border-line px-2 py-1 text-xs" on:click=add>
                {ts(&format!("{text}.add"))}
            </button>
        }
        .into_any()
    };
    let decide = move |decision| {
        audit.saver().save(async move |api, project| {
            let body = SiteAuditDecisionInput { decision };
            api.set_product_card_decision(project, kind, &body).await
        });
    };
    let title = ts(&format!("{text}.title"));
    view! {
        <Card class_name="p-0" id=id>
            <Disclosure preference=preference open=true class_name="group">
                <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                    <span class="font-semibold">{title.clone()}</span>
                    <StatusPill status />
                </summary>
                <div class="flex flex-col gap-3 border-t border-line p-4 text-sm">
                    {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                    {content}
                    <DecisionBoxes title decision on_change=decide />
                </div>
            </Disclosure>
        </Card>
    }
}
