//! «Страница услуги · Продукт/Услуга» of the selected service. Port of
//! `site-audit-service.tsx`.

use guru_contracts::{
    BlockStatus, PageNeeded, ServicePageAudit, SiteAudit, SiteAuditFieldInput,
    SiteAuditNeededInput, Uuid,
};
use leptos::prelude::*;

use super::parts::{PageHead, SectionFrame, SectionLook};
use super::semantics::PageSemantics;
use super::service_site::ServiceSection;
use super::site::SiteWindow;
use super::state::{ts, use_audit};
use super::text::PageTexts;
use crate::features::starting_point::company::StatusPill;

/// The page of the selected service.
#[component]
pub fn ServicePage(product: Uuid) -> impl IntoView {
    let audit = use_audit();
    let page = Memo::new(move |previous: Option<&ServicePageAudit>| {
        let find = |data: &SiteAudit| {
            let mut pages = data.services.iter();
            pages.find(|page| page.product_id == product).cloned()
        };
        audit
            .data
            .with(find)
            .or_else(|| previous.cloned())
            .expect("mounted with a page")
    });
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
