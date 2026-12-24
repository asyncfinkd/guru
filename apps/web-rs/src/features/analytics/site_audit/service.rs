//! «Страница услуги · Продукт/Услуга» of the selected service. Port of
//! `site-audit-service.tsx`.

use guru_contracts::{
    BlockStatus, Decision, PageNeeded, ProductCardKind, ServicePageAudit, SiteAudit,
    SiteAuditDecisionInput, SiteAuditFieldInput, SiteAuditNeededInput, Uuid,
};
use guru_ui::{Alert, Card, Disclosure, Skeleton};
use leptos::context::Provider;
use leptos::prelude::*;

use super::parts::{DecisionBoxes, PageHead, SectionFrame, SectionLook};
use super::semantics::PageSemantics;
use super::service_site::ServiceSection;
use super::site::SiteWindow;
use super::state::{Audit, Saver, ts, ts_args, use_audit};
use super::text::PageTexts;
use crate::features::starting_point::company::{StatusPill, error_message};
use crate::queries::use_api_queries;

#[component]
pub fn ServicePageBlock(project: Uuid, product: Uuid, name: Signal<String>) -> impl IntoView {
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
        query
            .data()
            .is_some_and(|data| data.service_page_products.contains(&product))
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
                <Block product name error />
            </Provider>
        }
        .into_any()
    })
    .into_any()
}

#[component]
fn Block(
    product: Uuid,
    name: Signal<String>,
    error: RwSignal<Option<guru_api_client::ApiError>>,
) -> impl IntoView {
    let audit = use_audit();
    let page = audit.pick(move |data| {
        let mut pages = data.services.iter();
        pages.find(|page| page.product_id == product).cloned()
    });
    let decision = audit.pick(|data| data.service_page_decision);
    let status = Memo::new(move |_| {
        let own = page.with(|page| page.as_ref().map(|page| page.status));
        own.unwrap_or_else(|| match decision.get() {
            Some(Decision::Implemented) => BlockStatus::Ready,
            _ => BlockStatus::NotStarted,
        })
    });
    let has_page = Memo::new(move |_| page.with(Option::is_some));
    let content = move || {
        if has_page.get() {
            let page = Memo::new(move |previous: Option<&ServicePageAudit>| {
                page.get()
                    .or_else(|| previous.cloned())
                    .expect("mounted with a page")
            });
            return view! { <ServicePage product page /> }.into_any();
        }
        let add = move |_| {
            audit
                .saver()
                .save(async move |api, project| api.add_service_page(project, product).await);
        };
        view! {
            <p class="text-ink-muted">{move || ts_args("service.empty", &[("name", &name.get())])}</p>
            <button type="button" class="self-start rounded border border-line px-2 py-1 text-xs" on:click=add>
                {ts("service.add")}
            </button>
        }
        .into_any()
    };
    let decide = move |decision| {
        audit.saver().save(async move |api, project| {
            let body = SiteAuditDecisionInput { decision };
            api.set_product_card_decision(project, ProductCardKind::ServicePage, &body)
                .await
        });
    };
    let title = ts("service.title");
    view! {
        <Card class_name="p-0" id="service-page-block">
            <Disclosure preference="site-audit-service:ServicePageBlock" open=true class_name="group">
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

#[component]
fn ServicePage(product: Uuid, page: Memo<ServicePageAudit>) -> impl IntoView {
    let audit = use_audit();
    let texts = PageTexts {
        base: "analytics.siteAudit.service.fields",
        fields: Memo::new(move |_| page.with(|page| page.fields.clone())),
        set_field: Callback::new(move |(key, value): (String, String)| {
            audit.saver().save(async move |api, project| {
                let body = SiteAuditFieldInput { key, value };
                api.set_service_page_field(project, product, &body).await
            });
        }),
    };
    let name = Memo::new(move |_| page.with(|page| page.name.clone()));
    let url = Memo::new(move |_| page.with(|page| page.url.clone()));
    let needed = Memo::new(move |_| page.with(|page| page.page_needed));
    let shown = Memo::new(move |_| needed.get() == PageNeeded::Needed);
    let status_of = move |key: String| {
        Memo::new(move |_| {
            page.with(|page| {
                let of = page.sections.iter().find(|section| section.key == key);
                of.map_or(BlockStatus::NotStarted, |section| section.status)
            })
        })
    };
    let need = move |page_needed| {
        audit.saver().save(async move |api, project| {
            let body = SiteAuditNeededInput { page_needed };
            api.set_service_page_needed(project, product, &body).await
        });
    };
    let sections = Memo::new(move |_| {
        page.with(|page| {
            let keys = page.sections.iter().map(|section| section.key.clone());
            let keys = keys.filter(|key| key != "page_heading" && key != "seo");
            keys.collect::<Vec<_>>()
        })
    });
    let section = move |key: String| {
        view! {
            <SectionFrame title=ts(&format!("service.sections.{key}")) tilda=String::new() status=status_of(key.clone())
                block=format!("service:{key}") look=SectionLook::Block>
                <ServiceSection section=key product name texts />
            </SectionFrame>
        }
    };
    let setting = move |key: &'static str, names: &'static [&'static str]| {
        view! {
            <SectionFrame title=ts(&format!("home.sections.{key}")) tilda=ts(&format!("home.tilda.{key}"))
                status=status_of(key.to_owned()) look=SectionLook::Setting>
                {names.iter().map(|name| texts.site_setting(name)).collect_view()}
            </SectionFrame>
        }
    };
    let body = move || {
        shown.get().then(|| {
            // The name is a part of the remembered fold, as in React.
            let semantics = move || {
                view! { <PageSemantics page=format!("service:{product}") name=name.get() product=product /> }
            };
            view! {
                <SiteWindow url label=ts("service.site.window")>
                    <For each=move || sections.get() key=|key| key.clone() children=section />
                </SiteWindow>
                {semantics}
                {setting("page_heading", &["page_title", "page_description"])}
                {setting("seo", &["seo_title", "seo_description", "seo_keywords"])}
            }
        })
    };
    view! {
        <section class="flex flex-col gap-4">
            <div class="flex flex-wrap items-center gap-2">
                <input aria-label=ts("generic.landing.name") readonly prop:value=name
                    class="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-2 py-1 font-medium" />
                <small class="text-xs text-ink-faint">{ts("fromPlatform")}</small>
                <StatusPill status=Memo::new(move |_| page.with(|page| page.page_status)) />
            </div>
            <PageHead value=needed url on_change=need />
            {body}
        </section>
    }
}
