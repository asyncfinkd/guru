//! «Лендинг · Компания»: one or more landing pages. Port of
//! `site-audit-landing.tsx`.

use guru_contracts::{
    AuditCard, CategoryPageNameInput, LandingPageAudit, PageNeeded, SiteAuditFieldInput,
    SiteAuditNeededInput, Uuid,
};
use leptos::prelude::*;

use super::elements::{ElementField, ElementGrid};
use super::generic::{section_keys, section_status, tg};
use super::parts::{AuditCardFrame, PageHead, SectionFrame, SettingSections};
use super::semantics::PageSemantics;
use super::state::{Audit, ts, ts_args, use_audit};
use super::text::PageTexts;
use crate::features::starting_point::company::StatusPill;
use crate::forms::blur::on_leave;
use crate::forms::serial_save::js_trim;

fn tl(key: &str) -> String {
    tg(&format!("landing.{key}"))
}

#[component]
pub fn LandingCard() -> impl IntoView {
    let audit = use_audit();
    let ids = audit.pick(|data| {
        let pages = data.landing.pages.iter();
        pages.map(|page| page.id).collect::<Vec<_>>()
    });
    let single = Memo::new(move |_| ids.with(|ids| ids.len() <= 1));
    let add = move |_| {
        audit
            .saver()
            .save(async move |api, project| api.add_landing_page(project).await);
    };
    view! {
        <div id="site-audit-landing">
            <AuditCardFrame card=AuditCard::Landing>
                <For each=move || ids.get() key=|id| *id children=move |id| view! { <LandingPage audit id single /> } />
                <button type="button" class="self-start rounded border border-line px-2 py-1 text-xs" on:click=add>
                    {tl("add")}
                </button>
            </AuditCardFrame>
        </div>
    }
}

#[component]
fn LandingPage(audit: Audit, id: Uuid, single: Memo<bool>) -> impl IntoView {
    let page = Memo::new(move |previous: Option<&LandingPageAudit>| {
        audit
            .data
            .with(|data| {
                data.landing
                    .pages
                    .iter()
                    .find(|page| page.id == id)
                    .cloned()
            })
            .or_else(|| previous.cloned())
            .expect("a listed page exists when it is mounted")
    });
    let name = Memo::new(move |_| {
        let name = page.with(|page| page.name.clone());
        if name.is_empty() {
            tl("defaultName")
        } else {
            name
        }
    });
    let needed = Memo::new(move |_| page.with(|page| page.page_needed));
    let shows = Memo::new(move |_| needed.get() == PageNeeded::Needed);
    let set_needed = move |page_needed: PageNeeded| {
        audit.saver().save(async move |api, project| {
            let body = SiteAuditNeededInput { page_needed };
            api.set_landing_page_needed(project, id, &body).await
        });
    };
    view! {
        <section class="flex flex-col gap-4 rounded-lg border border-line p-3">
            <Header audit page name single />
            <PageHead value=needed on_change=set_needed url=Memo::new(move |_| page.with(|page| page.url.clone())) />
            {move || shows.get().then(|| view! { <Content audit page name /> })}
        </section>
    }
}

#[component]
fn Header(
    audit: Audit,
    page: Memo<LandingPageAudit>,
    name: Memo<String>,
    single: Memo<bool>,
) -> impl IntoView {
    let id = page.with_untracked(|page| page.id);
    let linked = Memo::new(move |_| page.with(|page| page.linked));
    // Another saved name starts a new field.
    let input = move |saved: String| {
        let initial = saved.clone();
        let left = Callback::new(move |text: String| {
            let name = js_trim(&text).to_owned();
            if !linked.get_untracked() && name != saved {
                audit.saver().save(async move |api, project| {
                    let body = CategoryPageNameInput { name };
                    api.rename_landing_page(project, id, &body).await
                });
            }
        });
        let class = move || {
            let surface = if linked.get() {
                "bg-canvas"
            } else {
                "bg-surface"
            };
            format!("min-w-0 flex-1 rounded-lg border border-line px-2 py-1 font-medium {surface}")
        };
        view! {
            <input aria-label=tl("name") placeholder=tl("name") readonly=linked class=class prop:value=initial
                on:blur=move |event| on_leave(&event, move |text| left.run(text)) />
        }
    };
    let remove = move |_| {
        audit
            .saver()
            .save(async move |api, project| api.remove_landing_page(project, id).await);
    };
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <For each=move || [name.get()] key=|name| name.clone() children=input />
            {move || linked.get().then(|| view! { <small class="text-xs text-ink-faint">{ts("fromPlatform")}</small> })}
            <StatusPill status=Memo::new(move |_| page.with(|page| page.page_status)) />
            {move || (!linked.get()).then(|| view! {
                <button type="button" disabled=single on:click=remove
                    class="rounded border border-line px-1.5 text-ink-muted hover:text-ink disabled:opacity-40"
                    aria-label=move || ts_args("generic.landing.remove", &[("name", &name.get())])>
                    "×"
                </button>
            })}
        </div>
    }
}

#[component]
fn Content(audit: Audit, page: Memo<LandingPageAudit>, name: Memo<String>) -> impl IntoView {
    const SETTINGS: &[&str] = &["page_heading", "seo"];
    let id = page.with_untracked(|page| page.id);
    let texts = PageTexts {
        base: "",
        fields: Memo::new(move |_| page.with(|page| page.fields.clone())),
        set_field: Callback::new(move |(key, value): (String, String)| {
            audit.saver().save(async move |api, project| {
                let body = SiteAuditFieldInput { key, value };
                api.set_landing_page_field(project, id, &body).await
            });
        }),
    };
    let sections = Memo::new(move |_| page.with(|page| page.sections.clone()));
    let keys = section_keys(sections, SETTINGS);
    let field = move |name: String| {
        let base = format!("fields.{name}");
        view! {
            <ElementField texts name label=tl(&format!("{base}.label")) hint=tl(&format!("{base}.hint")) />
        }
    };
    let section = move |(key, fields): (String, Vec<String>)| {
        let status = section_status(sections, &key);
        view! {
            <SectionFrame title=tl(&format!("sections.{key}")) tilda=String::new() status block=format!("landing:{key}")>
                <ElementGrid>{fields.into_iter().map(field).collect_view()}</ElementGrid>
            </SectionFrame>
        }
    };
    view! {
        {move || keys.get().into_iter().map(section).collect_view()}
        {move || view! { <PageSemantics page=format!("landing:{id}") name=name.get() /> }}
        <SettingSections texts heading=section_status(sections, "page_heading") seo=section_status(sections, "seo") />
    }
}
