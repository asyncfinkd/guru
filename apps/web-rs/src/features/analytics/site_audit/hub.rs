//! «Каталог (хаб) · Компания». Port of `site-audit-hub.tsx`.

use std::collections::HashSet;

use guru_contracts::{
    AuditCard, BlockStatus, HubAudit, HubSection, PageNeeded, SiteAuditLinksInput,
};
use leptos::prelude::*;

use super::links::{
    AddLink, LinkList, LinksNote, PagePicker, PaginationPreview, see_also, tl, tl_args,
};
use super::parts::{AuditCardFrame, Group, PageTop, SectionFrame, SettingSections};
use super::semantics::PageSemantics;
use super::site::{CategoryGrid, ReviewsSetting, SITE_EMPTY, SiteFrame};
use super::state::{Audit, ts, use_audit};
use super::text::{PageTexts, Place, SiteLook};

const CARD: AuditCard = AuditCard::CatalogHub;
const AREA: Place = Place::Look(SiteLook::Area);

fn th(key: &str) -> String {
    ts(&format!("hub.{key}"))
}

fn pick<T: PartialEq + Send + Sync + 'static>(
    audit: Audit,
    read: impl Fn(&HubAudit) -> T + Send + Sync + 'static,
) -> Memo<T> {
    audit.pick(move |data| read(&data.hub))
}

#[component]
pub fn HubCard() -> impl IntoView {
    let audit = use_audit();
    let needed = pick(audit, |hub| hub.page_needed == PageNeeded::Needed);
    view! {
        <div id="site-audit-catalog-hub">
            <AuditCardFrame card=CARD>
                <PageTop card=CARD value=pick(audit, |hub| hub.page_needed) url=pick(audit, |hub| hub.url.clone()) />
                {move || needed.get().then(|| view! { <Page audit /> })}
            </AuditCardFrame>
        </div>
    }
}

#[component]
fn Page(audit: Audit) -> impl IntoView {
    let texts = PageTexts {
        base: "analytics.siteAudit.hub.fields",
        fields: pick(audit, |hub| hub.fields.clone()),
        set_field: Callback::new(move |(key, value): (String, String)| {
            audit.saver().set_field(CARD, key, value);
        }),
    };
    let status = move |section: HubSection| {
        pick(audit, move |hub| {
            let of = hub.sections.iter().find(|state| state.section == section);
            of.map_or(BlockStatus::NotStarted, |state| state.status)
        })
    };
    // The navigator opens a text by this id.
    let field = move |name: &'static str, place: Place, class_name: &'static str| {
        view! { <div id=format!("catalog-hub-field-{name}")>{texts.wide(name, place, class_name)}</div> }
    };
    let section = move |section: HubSection, content: AnyView| {
        let key = section.as_str();
        let status = status(section);
        let label = Signal::derive(move || {
            let off = section == HubSection::Links && status.get() == BlockStatus::NotRequired;
            off.then(|| ts("notNeededSection"))
        });
        view! {
            <SectionFrame title=th(&format!("sections.{key}")) tilda=th(&format!("tilda.{key}")) status label
                block=format!("catalog-hub:{key}")>
                {content}
            </SectionFrame>
        }
    };
    let reviews = texts.value("trust_has_reviews");
    let trust = move || match reviews.get().as_str() {
        "yes" => field("trust_reference", AREA, "").into_any(),
        "no" => view! { <p class=SITE_EMPTY>{th("trustHidden")}</p> }.into_any(),
        _ => view! { <p class=SITE_EMPTY>{th("trustAsk")}</p> }.into_any(),
    };
    let name = pick(audit, |hub| hub.name.clone());
    view! {
        <div class="flex flex-col gap-4">
            <div>
                <h3 class="font-semibold">{th("head")}</h3>
                <p class="text-xs text-ink-muted">{th("lead")}</p>
            </div>
            <Group title=ts("home.first")>
                {section(HubSection::Hero, view! {
                    <SiteFrame>
                        {field("breadcrumbs_path", Place::Look(SiteLook::Path), "")}
                        {field("h1", Place::Look(SiteLook::H1), "")}
                        {field("intro", AREA, "@2xl:max-w-[66%]")}
                    </SiteFrame>
                }.into_any())}
            </Group>
            <Group title=ts("home.below")>
                {section(HubSection::Showcase, view! {
                    <SiteFrame>
                        <CategoryGrid categories=pick(audit, |hub| hub.categories.clone()) empty=th("noCategories")
                            image_summary=ts("image.url") image_label=th("imageLabel") cta_title=th("ctaTitle")
                            on_image=|saver, id, value| saver.set_field(CARD, format!("image:{id}"), value) />
                    </SiteFrame>
                }.into_any())}
                {section(HubSection::LeadMagnet, view! {
                    <SiteFrame>
                        {field("lead_title", Place::Look(SiteLook::H2), "")}
                        {field("lead_body", AREA, "@2xl:max-w-[66%]")}
                        {field("lead_button", Place::Cta, "")}
                    </SiteFrame>
                }.into_any())}
                {section(HubSection::Trust, view! {
                    <SiteFrame>{trust}</SiteFrame>
                    <ReviewsSetting texts />
                }.into_any())}
                {section(HubSection::Links, view! { <Links audit /> }.into_any())}
                {section(HubSection::FinalCta, view! {
                    <SiteFrame>
                        {field("final_cta", Place::Cta, "")}
                        {field("final_target", Place::Look(SiteLook::Text), "@2xl:max-w-[40%]")}
                    </SiteFrame>
                }.into_any())}
                {move || view! { <PageSemantics page="catalog-hub" name=name.get() /> }}
                <SettingSections texts id_prefix="catalog-hub-field-" heading=status(HubSection::PageHeading)
                    seo=status(HubSection::Seo) />
            </Group>
        </div>
    }
}

/// «Пагинация + перелинковка»: chosen project pages, the picker, «Подтвердить
/// готовность», the pagination preview.
#[component]
fn Links(audit: Audit) -> impl IntoView {
    let picker = RwSignal::new(false);
    let pending = RwSignal::new(None::<String>);
    let links = pick(audit, |hub| hub.links.clone());
    let keys = Memo::new(move |_| {
        links.with(|links| links.iter().map(|l| l.key.clone()).collect::<Vec<_>>())
    });
    let any = Memo::new(move |_| keys.with(|keys| !keys.is_empty()));
    let put = move |links: Vec<String>| {
        audit.saver().save(async move |api, project| {
            api.set_site_audit_links(project, CARD, &SiteAuditLinksInput { links })
                .await
        });
    };
    let selected = Memo::new(move |_| {
        links.with(|links| {
            let available = links.iter().filter(|link| link.available);
            available
                .map(|link| &link.key)
                .collect::<HashSet<_>>()
                .len()
        })
    });
    let valid = Memo::new(move |_| {
        links.with(|links| {
            links
                .iter()
                .all(|link| link.available && !link.path.is_empty())
        })
    });
    let approved = pick(audit, |hub| hub.links_approved);
    let choices = pick(audit, |hub| {
        let used = |key: &str| key == "fixed:catalog" || hub.links.iter().any(|l| l.key == key);
        let free = hub.sources.iter().filter(|source| !used(&source.key));
        free.cloned().collect::<Vec<_>>()
    });
    let suggestions = pick(audit, |hub| {
        let name = |key: &String| {
            let source = hub.sources.iter().find(|source| source.key == *key);
            source.map(|source| source.name.clone()).unwrap_or_default()
        };
        let all = hub.suggestions.iter().map(|key| (key.clone(), name(key)));
        all.collect::<Vec<_>>()
    });
    let open = move |key: Option<String>| {
        pending.set(key);
        picker.set(true);
    };
    let confirm = move |()| {
        if let Some(key) = pending.get_untracked() {
            let mut next = keys.get_untracked();
            next.push(key);
            put(next);
        }
        picker.set(false);
        pending.set(None);
    };
    let can_add = Memo::new(move |_| choices.with(|choices| !choices.is_empty()));
    let add = move || {
        can_add.get().then(|| {
            view! {
                <AddLink on_click=move |()| if picker.get_untracked() { picker.set(false) } else { open(None) } />
            }
        })
    };
    let progress = move || {
        let selected = selected.get();
        let left = 6_usize.saturating_sub(selected).to_string();
        tl_args(
            "progress",
            &[("selected", &selected.to_string()), ("left", &left)],
        )
    };
    let undecided = Memo::new(move |_| any.get() && selected.get() < 6);
    let done = Memo::new(move |_| approved.get() && valid.get());
    let approve = move |_| {
        audit
            .saver()
            .save(async move |api, project| api.approve_site_audit_links(project, CARD).await);
    };
    let approval = move || {
        undecided.get().then(|| {
            if done.get() {
                view! { <span class="text-xs text-status-ready">{tl("approved")}</span> }.into_any()
            } else {
                view! {
                    <button type="button" class="rounded border border-line px-2 py-1 text-xs disabled:opacity-40"
                        disabled=move || !valid.get() title=move || (!valid.get()).then(|| tl("approveDisabled"))
                        on:click=approve>
                        {tl("approve")}
                    </button>
                }
                .into_any()
            }
        })
    };
    let suggestion = move |(key, name): (String, String)| {
        view! {
            <button type="button" class="rounded border border-line px-2 py-0.5 text-xs"
                on:click=move |_| open(Some(key.clone()))>
                {name}
            </button>
        }
    };
    let has_suggestions = Memo::new(move |_| suggestions.with(|all| !all.is_empty()));
    let remove = move |key: String| {
        let mut next = keys.get_untracked();
        next.retain(|of| *of != key);
        put(next);
    };
    let content = move || {
        if any.get() {
            return view! {
                {see_also()}
                <LinkList links on_remove=remove />
                {add}
                <PaginationPreview total=pick(audit, |hub| hub.products_total) />
                <LinksNote name=pick(audit, |hub| hub.name.clone()) incoming=pick(audit, |hub| hub.incoming.clone()) />
            }
            .into_any();
        }
        view! {
            {add}
            {move || has_suggestions.get().then(|| view! {
                <div class="flex flex-wrap items-center gap-2">
                    <small class="text-xs text-ink-muted">{tl("suggested")}</small>
                    <For each=move || suggestions.get() key=|of| of.clone() children=suggestion />
                </div>
            })}
        }
        .into_any()
    };
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="text-xs text-ink-muted">{progress}</span>
                {approval}
            </div>
            {content}
            {move || picker.get().then(|| view! { <PagePicker choices pending on_confirm=confirm /> })}
        </div>
    }
}
