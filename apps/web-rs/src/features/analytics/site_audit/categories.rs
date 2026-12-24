//! «Категории · Компания»: a page per category of the registry and pages added
//! by hand. Port of `site-audit-categories.tsx`.

use guru_contracts::{
    AuditCard, BlockStatus, CategoryDescriptionInput, CategoryLinkInput, CategoryPageAudit,
    CategoryPageNameInput, CategorySection, LinkGroup, PageNeeded, SiteAuditFieldInput,
    SiteAuditNeededInput, Uuid,
};
use guru_ui::{DisclosureScope, disclosure_preference};
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;

use super::category_products::Products;
use super::image::SiteImage;
use super::links::{AddLink, LinkList, LinksNote, PagePicker, PaginationPreview, see_also};
use super::parts::{AuditCardFrame, Group, NeededSelect, SectionFrame, SettingSections};
use super::semantics::PageSemantics;
use super::site::{ReviewsSetting, SITE_EMPTY, SITE_KICKER, SiteFrame, SiteGrid};
use super::state::{Audit, ts, ts_args, use_audit};
use super::text::{LocField, PageTexts, Place, SiteCtaField, SiteLook, SiteText};
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::gates::jump;
use crate::features::starting_point::company::StatusPill;
use crate::forms::{blur::on_leave, serial_save::js_trim};
use crate::i18n::t;

const AREA: Place = Place::Look(SiteLook::Area);
const NARROW: &str = "@2xl:max-w-[66%]";

pub fn tc(key: &str) -> String {
    ts(&format!("categories.{key}"))
}

pub fn tc_args(key: &str, args: &[(&str, &str)]) -> String {
    ts_args(&format!("categories.{key}"), args)
}

#[component]
pub fn CategoriesCard() -> impl IntoView {
    let audit = use_audit();
    let ids = audit.pick(|data| {
        let pages = data.categories.pages.iter();
        pages.map(|page| page.id).collect::<Vec<_>>()
    });
    let add = move |_| {
        audit
            .saver()
            .save(async move |api, project| api.add_category_page(project).await);
    };
    view! {
        <div id="site-audit-categories">
            <AuditCardFrame card=AuditCard::Categories body_class="flex flex-col gap-3 border-t border-line p-4">
                <For each=move || ids.get() key=|id| *id children=|id| view! { <CategoryPage id /> } />
                <button type="button" class="self-start rounded border border-line px-2 py-1 text-xs" on:click=add>
                    {tc("add")}
                </button>
            </AuditCardFrame>
        </div>
    }
}

/// One category page of the block.
#[derive(Clone, Copy)]
pub struct Page {
    pub audit: Audit,
    pub id: Uuid,
    data: Memo<CategoryPageAudit>,
}

impl Page {
    fn new(id: Uuid) -> Self {
        let audit = use_audit();
        let data = Memo::new(move |previous: Option<&CategoryPageAudit>| {
            audit
                .data
                .with(|data| {
                    data.categories
                        .pages
                        .iter()
                        .find(|page| page.id == id)
                        .cloned()
                })
                .or_else(|| previous.cloned())
                .expect("a listed page exists when it is mounted")
        });
        Self { audit, id, data }
    }

    pub fn pick<T: PartialEq + Send + Sync + 'static>(
        self,
        read: impl Fn(&CategoryPageAudit) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        Memo::new(move |_| self.data.with(&read))
    }

    pub fn set_field(self, key: String, value: String) {
        let page = self.id;
        self.audit.saver().save(async move |api, project| {
            let body = SiteAuditFieldInput { key, value };
            api.set_category_page_field(project, page, &body).await
        });
    }
}

#[component]
fn CategoryPage(id: Uuid) -> impl IntoView {
    let page = Page::new(id);
    let scope = format!("category-page:{id}");
    let saved = disclosure_preference::<bool>(Some(&scope));
    let open = Memo::new({
        let saved = saved.clone();
        move |_| saved.get().unwrap_or(false)
    });
    let toggle = move |()| saved.set(!open.get_untracked());
    let name = page.pick(|page| {
        if page.name.is_empty() {
            tc("namePlaceholder")
        } else {
            page.name.clone()
        }
    });
    view! {
        <DisclosureScope name=scope>
            <section class="rounded-lg border border-line">
                <Header page name open on_toggle=toggle />
                {move || open.get().then(|| view! { <Body page name /> })}
            </section>
        </DisclosureScope>
    }
}

/// «Копировать» and for a while its outcome.
#[component]
fn Copy(#[prop(into)] text: Signal<String>) -> impl IntoView {
    let label = RwSignal::new("categories.copy");
    let request = StoredValue::new(0_u32);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(timer) = timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    };
    on_cleanup(stop);
    let copy = move |_| {
        stop();
        let text = text.get_untracked();
        request.update_value(|request| *request += 1);
        let own = request.get_value();
        leptos::task::spawn_local(async move {
            let copied = write_clipboard(&text).await;
            if request.try_get_value() != Some(own) {
                return;
            }
            label.set(if copied { "categories.copied" } else { "" });
            let reset = set_timeout_with_handle(
                move || {
                    label.try_set("categories.copy");
                },
                std::time::Duration::from_millis(1500),
            );
            timer.set_value(reset.ok());
        });
    };
    let shown = move || match label.get() {
        "" => t("errors.clipboard"),
        label => ts(label),
    };
    view! {
        <button type="button" class="rounded border border-line px-1.5 text-xs" on:click=copy>{shown}</button>
    }
}

#[component]
fn Header(
    page: Page,
    name: Memo<String>,
    open: Memo<bool>,
    #[prop(into)] on_toggle: Callback<()>,
) -> impl IntoView {
    let Page { audit, id, .. } = page;
    let is_category = page.pick(|page| page.category_id.is_some());
    let own = page.pick(|page| page.name.clone());
    // Another saved name starts a new field.
    let input = move |saved: String| {
        let initial = saved.clone();
        let left = Callback::new(move |name: String| {
            if js_trim(&name) != saved {
                audit.saver().save(async move |api, project| {
                    let body = CategoryPageNameInput { name };
                    api.rename_category_page(project, id, &body).await
                });
            }
        });
        view! {
            <input aria-label=tc("namePlaceholder") placeholder=tc("namePlaceholder") prop:value=initial
                class="min-w-0 flex-1 rounded-lg border border-line bg-surface px-2 py-1 font-medium"
                on:blur=move |event| on_leave(&event, move |text| left.run(text)) />
        }
    };
    let title = move || {
        if is_category.get() {
            view! {
                <input readonly aria-label=tc("nameLabel") prop:value=own
                    class="min-w-0 flex-1 rounded-lg border border-line bg-canvas px-2 py-1 font-medium" />
                <small class="text-xs text-ink-faint">{ts("fromPlatform")}</small>
                <Copy text=own />
            }
            .into_any()
        } else {
            view! { <For each=move || [own.get()] key=|name| name.clone() children=input /> }
                .into_any()
        }
    };
    let needed = page.pick(|page| page.page_needed);
    // As in React, which reads the choice only after the controlled select has
    // got its saved value back: the request always repeats that value.
    let set_needed = move |_: PageNeeded| {
        let page_needed = needed.get_untracked();
        audit.saver().save(async move |api, project| {
            let body = SiteAuditNeededInput { page_needed };
            api.set_category_page_needed(project, id, &body).await
        });
    };
    let remove = move |_| {
        audit
            .saver()
            .save(async move |api, project| api.remove_category_page(project, id).await);
    };
    view! {
        <div class="flex flex-wrap items-center gap-2 px-3 py-2">
            <div class="flex min-w-0 flex-1 items-center gap-2">
                {title}
                <button type="button" class="px-1 text-ink-muted" aria-expanded=move || if open.get() { "true" } else { "false" }
                    aria-label=move || tc_args("toggle", &[("name", &name.get())]) on:click=move |_| on_toggle.run(())>
                    <span aria-hidden="true"
                        class=move || format!("inline-block transition-transform {}", if open.get() { "rotate-90" } else { "" })>
                        "›"
                    </span>
                </button>
            </div>
            <StatusPill status=page.pick(|page| page.page_status) />
            <NeededSelect value=needed label=Some(tc("usageLabel"))
                class_name="rounded-lg border border-line bg-surface px-2 py-1" on_change=set_needed />
            {move || (!is_category.get()).then(|| view! {
                <button type="button" class="rounded border border-line px-1.5 text-ink-muted hover:text-ink"
                    aria-label=move || tc_args("remove", &[("name", &name.get())]) on:click=remove>
                    "×"
                </button>
            })}
        </div>
    }
}

#[component]
fn Body(page: Page, name: Memo<String>) -> impl IntoView {
    let needed = page.pick(|page| page.page_needed == PageNeeded::Needed);
    let url = page.pick(|page| page.url.clone());
    let address = move || {
        let url = url.get();
        if url.is_empty() {
            view! { <span class="text-ink-faint">{ts("noUrl")}</span> }.into_any()
        } else {
            view! { <span class="break-all">{url}</span> }.into_any()
        }
    };
    view! {
        <div class="flex flex-col gap-4 border-t border-line p-3">
            <div class="flex flex-col gap-1">
                <span class="text-xs text-ink-muted">{ts("url")}</span>
                <span class="flex flex-wrap items-baseline gap-2">
                    {address}
                    <button type="button" class="text-xs text-ink-muted hover:underline" on:click=move |_| jump("marketing-system")>
                        {ts("fromPlatform")}
                    </button>
                </span>
            </div>
            {move || needed.get().then(|| view! { <Sections page name /> })}
        </div>
    }
}

#[component]
fn Sections(page: Page, name: Memo<String>) -> impl IntoView {
    let texts = PageTexts {
        base: "analytics.siteAudit.categories.fields",
        fields: page.pick(|page| page.fields.clone()),
        set_field: Callback::new(move |(key, value)| page.set_field(key, value)),
    };
    let status = move |section: CategorySection| {
        page.pick(move |page| {
            let of = page.sections.iter().find(|state| state.section == section);
            of.map_or(BlockStatus::NotStarted, |state| state.status)
        })
    };
    let section = move |section: CategorySection, content: AnyView| {
        let key = section.as_str();
        let status = status(section);
        let label = Signal::derive(move || {
            let off = section == CategorySection::Links && status.get() == BlockStatus::NotRequired;
            off.then(|| ts("notNeededSection"))
        });
        view! {
            <SectionFrame title=tc(&format!("sections.{key}")) tilda=tc(&format!("tilda.{key}")) status label
                block=format!("categories:{key}")>
                {content}
            </SectionFrame>
        }
    };
    let semantics = move || {
        view! { <PageSemantics page=format!("categories:{}", page.id) name=name.get() /> }
    };
    view! {
        <h3 class="font-semibold">{tc("head")}</h3>
        <Group title=ts("home.first")>
            {section(CategorySection::Hero, view! {
                <SiteFrame>
                    {texts.at("breadcrumbs_path", SiteLook::Path)}
                    {texts.at("h1", SiteLook::H1)}
                    <Intro page texts />
                </SiteFrame>
            }.into_any())}
        </Group>
        <Group title=ts("home.below")>
            {section(CategorySection::Products, view! { <SiteFrame><Products page /></SiteFrame> }.into_any())}
            {section(CategorySection::LeadMagnet, lead_magnet(page, texts))}
            {section(CategorySection::Trust, view! { <Trust page texts /> }.into_any())}
            {section(CategorySection::Links, view! { <Links page texts /> }.into_any())}
            {section(CategorySection::FinalCta, view! {
                <SiteFrame>
                    {texts.at("final_title", SiteLook::H2)}
                    {texts.wide("final_cta", Place::Cta, "")}
                    {texts.wide("final_target", AREA, "@2xl:max-w-[40%]")}
                </SiteFrame>
            }.into_any())}
            {semantics}
            <SettingSections texts heading=status(CategorySection::PageHeading) seo=status(CategorySection::Seo) />
        </Group>
    }
}

/// The intro of a category is its description in the registry.
#[component]
fn Intro(page: Page, texts: PageTexts) -> impl IntoView {
    let category = page.pick(|page| page.category_id);
    let text = |key: &str| tc(&format!("fields.intro.{key}"));
    let describe = move |id: Uuid, value: String| {
        page.audit.saver().save(async move |api, project| {
            let body = CategoryDescriptionInput { value };
            api.set_site_audit_category_description(project, id, &body)
                .await
        });
    };
    move || {
        match category.get() {
        Some(id) => view! {
            <SiteText label=text("label") hint=Some(text("hint")) placeholder=text("placeholder")
                value=page.pick(|page| page.description.clone()) look=SiteLook::Area class_name=NARROW
                on_save=move |value| describe(id, value) />
        }
        .into_any(),
        None => texts.wide("intro", AREA, NARROW).into_any(),
    }
    }
}

fn lead_magnet(page: Page, texts: PageTexts) -> AnyView {
    let call = |key: &str| tc(&format!("fields.lead_call.{key}"));
    view! {
        <SiteFrame>
            <small class=SITE_KICKER>{tc("leadKicker")}</small>
            {texts.at("lead_title", SiteLook::H2)}
            {texts.wide("lead_body", AREA, NARROW)}
            <div class="flex flex-wrap gap-3">
                {texts.wide("lead_button", Place::Cta, "")}
                <span class="flex">
                    <SiteCtaField label=call("label") caption=ts("cta") secondary=true
                        title=format!("{} · {}", call("label"), call("hint"))
                        value=page.pick(|page| page.lead_call.clone()) placeholder=call("placeholder")
                        on_save=move |value: String| texts.set("lead_call", value) />
                </span>
            </div>
        </SiteFrame>
    }
    .into_any()
}

#[component]
fn Trust(page: Page, texts: PageTexts) -> impl IntoView {
    let reviews = texts.value("trust_has_reviews");
    let off = Memo::new(move |_| reviews.with(|reviews| reviews == "no"));
    let review = move |n: u32| {
        let part = move |part: &'static str| {
            let text = |key: &str| tc(&format!("review.{part}.{key}"));
            let key = format!("review{n}_{part}");
            let look = if part == "text" {
                SiteLook::Area
            } else {
                SiteLook::Text
            };
            view! {
                <SiteText label=text("label") hint=Some(text("hint")) placeholder=text("placeholder")
                    value=texts.value(key.clone()) look on_save=move |value: String| texts.set(key.clone(), value) />
            }
        };
        view! {
            <article class="flex min-w-0 flex-col gap-3 rounded-[14px] border border-line p-3.5">
                <SiteImage value=texts.value(format!("review{n}_photo")) summary=tc("review.photo")
                    label=Some(tc("review.photoLabel"))
                    class_name="[&>label]:aspect-square [&>label]:min-h-0 [&>label]:max-w-28 [&>label]:rounded-full"
                    on_save=move |saver, value| {
                        let id = page.id;
                        saver.save(async move |api, project| {
                            let body = SiteAuditFieldInput { key: format!("review{n}_photo"), value };
                            api.set_category_page_field(project, id, &body).await
                        });
                    } />
                {["name", "caption", "text"].map(part)}
            </article>
        }
    };
    view! {
        <SiteFrame>
            <small class=SITE_KICKER>{tc("trustKicker")}</small>
            {texts.at("trust_title", SiteLook::H2)}
            <SiteGrid>{[1, 2, 3].map(review)}</SiteGrid>
            {move || off.get().then(|| view! { <p class=SITE_EMPTY>{tc("trustOff")}</p> })}
        </SiteFrame>
        <ReviewsSetting texts />
    }
}

/// «Пагинация + перелинковка» of a category page: related pages (added first,
/// then other categories), ×, the picker.
#[component]
fn Links(page: Page, texts: PageTexts) -> impl IntoView {
    let category = page.pick(|page| page.category_id.is_some());
    move || {
        if category.get() {
            view! { <CategoryLinks page texts /> }.into_any()
        } else {
            view! { <p class="text-ink-faint">{tc("links.noKey")}</p> }.into_any()
        }
    }
}

#[component]
fn CategoryLinks(page: Page, texts: PageTexts) -> impl IntoView {
    let picker = RwSignal::new(false);
    let pending = RwSignal::new(None::<String>);
    let links = page.pick(|page| page.links.clone());
    let count = Memo::new(move |_| links.with(Vec::len));
    let any = Memo::new(move |_| count.get() > 0);
    let edit = move |key: String, remove: bool| {
        let id = page.id;
        page.audit.saver().save(async move |api, project| {
            let body = CategoryLinkInput { key, remove };
            api.edit_category_page_links(project, id, &body).await
        });
    };
    let sources = page.audit.pick(|data| data.hub.sources.clone());
    let keys = page.pick(|page| page.choices.clone());
    let choices = Memo::new(move |_| {
        sources.with(|sources| {
            keys.with(|keys| {
                let of = |key: &String| sources.iter().find(|source| source.key == *key);
                keys.iter().filter_map(of).cloned().collect::<Vec<_>>()
            })
        })
    });
    let progress = move || {
        if any.get() {
            return tc_args("links.related", &[("count", &count.get().to_string())]);
        }
        let others = choices.with(|all| all.iter().any(|s| s.group == LinkGroup::Categories));
        tc(if others {
            "links.excluded"
        } else {
            "links.noOthers"
        })
    };
    let can_add = Memo::new(move |_| choices.with(|choices| !choices.is_empty()));
    let add = move |()| {
        pending.set(None);
        picker.update(|picker| *picker = !*picker);
    };
    let confirm = move |()| {
        if let Some(key) = pending.get_untracked() {
            edit(key, false);
        }
        picker.set(false);
        pending.set(None);
    };
    view! {
        <div class="flex flex-col gap-3">
            <span class="text-xs text-ink-muted">{progress}</span>
            {move || any.get().then(see_also)}
            <LocField base=texts.base name="related_heading" fields=texts.fields set_field=texts.set_field />
            {move || any.get().then(|| view! { <LinkList links on_remove=move |key| edit(key, true) /> })}
            {move || can_add.get().then(|| view! { <AddLink on_click=add /> })}
            <PaginationPreview total=page.pick(|page| page.products.len() as u32) />
            {move || any.get().then(|| view! {
                <LinksNote name=page.pick(|page| page.name.clone()) incoming=page.pick(|page| page.incoming.clone()) />
            })}
            {move || picker.get().then(|| view! { <PagePicker choices pending on_confirm=confirm /> })}
        </div>
    }
}
