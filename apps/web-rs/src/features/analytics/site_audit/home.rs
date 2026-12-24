//! «Главная · Компания». Port of `HomeCard` and its sections in
//! `site-audit.tsx`.

use guru_contracts::{
    AuditCard, BlockStatus, Case, CaseField, HomeAudit, HomeSection, PageNeeded,
    SiteAuditCaseInput, Uuid,
};
use leptos::prelude::*;

use super::image::SiteImage;
use super::parts::{AuditCardFrame, Group, PageTop, SectionFrame};
use super::semantics::PageSemantics;
use super::site::{CategoryGrid, FactCard, PAGE_BUTTON, SITE_CARD, SiteFrame, SiteGrid};
use super::state::{Audit, ts, ts_args, use_audit};
use super::text::{PageTexts, Place, SiteLook, SiteText};
use super::view::{facts, first_open, join_facts};

const CARD: AuditCard = AuditCard::Home;
/// The sections that visitors see, in page order.
const PAGE: [HomeSection; 8] = [
    HomeSection::Hero,
    HomeSection::Segments,
    HomeSection::About,
    HomeSection::Cases,
    HomeSection::Process,
    HomeSection::Benefits,
    HomeSection::Reviews,
    HomeSection::FinalCta,
];

fn th(key: &str) -> String {
    ts(&format!("home.{key}"))
}

#[derive(Clone, Copy)]
struct Home {
    audit: Audit,
    texts: PageTexts,
}

impl Home {
    fn new() -> Self {
        let audit = use_audit();
        let texts = PageTexts {
            base: "analytics.siteAudit.home.fields",
            fields: audit.pick(|data| data.home.fields.clone()),
            set_field: Callback::new(move |(key, value): (String, String)| {
                audit.saver().set_field(CARD, key, value);
            }),
        };
        Self { audit, texts }
    }

    fn pick<T: PartialEq + Send + Sync + 'static>(
        self,
        read: impl Fn(&HomeAudit) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        self.audit.pick(move |data| read(&data.home))
    }

    fn wide(self, name: &'static str, place: Place, class_name: &'static str) -> impl IntoView {
        self.texts.wide(name, place, class_name)
    }

    fn at(self, name: &'static str, look: SiteLook) -> impl IntoView {
        self.texts.at(name, look)
    }
}

#[component]
pub fn HomeCard() -> impl IntoView {
    let body = move || {
        let home = Home::new();
        let needed = home.pick(|home| home.page_needed == PageNeeded::Needed);
        view! {
            <PageTop card=CARD value=home.pick(|home| home.page_needed) url=home.pick(|home| home.url.clone()) />
            {move || needed.get().then(|| view! { <Page home /> })}
        }
    };
    view! { <AuditCardFrame card=CARD attr:id="site-audit-home">{body()}</AuditCardFrame> }
}

#[component]
fn Page(home: Home) -> impl IntoView {
    let status = move |section: HomeSection| home.pick(move |home| section_status(home, section));
    // The first section that is not ready is open.
    let open = home.pick(|home| first_open(PAGE.map(|section| section_status(home, section))));
    let section = move |section: HomeSection, content: AnyView| {
        let key = section.as_str();
        let tilda = match section {
            HomeSection::Segments
            | HomeSection::Reviews
            | HomeSection::FinalCta
            | HomeSection::PageHeading
            | HomeSection::Seo => th(&format!("tilda.{key}")),
            _ => ts("tildaUnknown"),
        };
        let place = PAGE.iter().position(|of| *of == section);
        let opened = Memo::new(move |_| place.is_some() && open.get() == place);
        view! {
            <SectionFrame title=th(&format!("sections.{key}")) tilda status=status(section)
                open=opened block=format!("home:{key}")>
                {if place.is_some() {
                    view! { <SiteFrame>{content}</SiteFrame> }.into_any()
                } else {
                    content
                }}
            </SectionFrame>
        }
    };
    view! {
        <div class="flex flex-col gap-4">
            <div>
                <h3 class="font-semibold">{th("head")}</h3>
                <p class="text-xs text-ink-muted">{th("lead")}</p>
            </div>
            <Group title=th("first")>{section(HomeSection::Hero, hero(home))}</Group>
            <Group title=th("below")>
                {section(HomeSection::Segments, view! { <Segments home /> }.into_any())}
                {section(HomeSection::About, about(home))}
                {section(HomeSection::Cases, view! { <Cases home /> }.into_any())}
                {PAGE[4..].iter().map(|of| section(*of, generic(home, *of))).collect_view()}
                <PageSemantics page="home" name=ts("cards.home") />
                {section(HomeSection::PageHeading, view! {
                    {home.texts.setting("page_title")}
                    {home.texts.setting("page_description")}
                }.into_any())}
                {section(HomeSection::Seo, view! {
                    {["seo_title", "seo_description", "seo_keywords"].map(|name| home.texts.setting(name))}
                }.into_any())}
            </Group>
        </div>
    }
}

fn section_status(home: &HomeAudit, section: HomeSection) -> BlockStatus {
    home.sections
        .iter()
        .find(|state| state.section == section)
        .map_or(BlockStatus::NotStarted, |state| state.status)
}

fn hero(home: Home) -> AnyView {
    let image = home.pick(|home| home.fields.get("hero_image").cloned().unwrap_or_default());
    view! {
        <div class="grid min-w-0 items-start gap-6 @2xl:grid-cols-[minmax(0,5fr)_minmax(0,3fr)]">
            <div class="flex min-w-0 flex-col gap-3">
                {home.at("h1", SiteLook::H1)}
                {home.at("hero_usp", SiteLook::Area)}
                <div class=SITE_CARD>{home.at("hero_proof", SiteLook::Text)}</div>
                <div class=SITE_CARD>{home.at("hero_mini_blocks", SiteLook::Area)}</div>
                <div class="grid gap-3 @xl:grid-cols-2 [&_span.inline-flex]:w-full">
                    {home.wide("primary_button", Place::Cta, "")}
                    {home.wide("secondary_button", Place::SecondCta, "")}
                </div>
            </div>
            <div class="flex min-w-0 flex-col gap-3">
                <SiteImage class_name="[&>label]:min-h-56" value=image summary=ts("image.url")
                    on_save=|saver, value| saver.set_field(CARD, "hero_image", value) />
                {home.at("hero_visual", SiteLook::Text)}
            </div>
        </div>
    }
    .into_any()
}

#[component]
fn Segments(home: Home) -> impl IntoView {
    view! {
        {home.at("segment_title", SiteLook::H2)}
        {home.wide("segment_description", Place::Look(SiteLook::Text), "@2xl:max-w-[66%]")}
        <CategoryGrid categories=home.pick(|home| home.categories.clone()) movable=true empty=th("noCategories")
            image_summary=ts("image.photo") cta_title=th("ctaTitle")
            on_image=|saver, id, value| saver.set_field(CARD, format!("segment_image:{id}"), value) />
    }
}

fn about(home: Home) -> AnyView {
    let three = home.pick(|home| facts(home.fields.get("about_facts").map_or("", String::as_str)));
    let split = Memo::new(move |_| three.with(Option::is_some));
    let fact = move |i: usize| {
        let n = (i + 1).to_string();
        let value = Memo::new(move |_| {
            three.with(|three| {
                three
                    .as_ref()
                    .map(|three| three[i].clone())
                    .unwrap_or_default()
            })
        });
        let save = move |value: String| {
            let mut values = three.get_untracked().unwrap_or_default();
            values[i] = value;
            home.texts.set("about_facts", join_facts(&values));
        };
        view! {
            <FactCard label=ts_args("home.fact", &[("n", &n)]) hint=th("fields.about_facts.hint") value
                placeholder=ts_args("home.factPlaceholder", &[("n", &n)]) on_save=save />
        }
    };
    let fields = move |mine: bool| {
        if mine {
            view! {
                <div class="rounded-[14px] border border-line p-3">
                    <SiteGrid two=true>{[0, 1, 2].map(fact)}</SiteGrid>
                </div>
            }
            .into_any()
        } else {
            home.at("about_facts", SiteLook::Text).into_any()
        }
    };
    let list = move || fields(split.get());
    view! {
        {home.at("about_title", SiteLook::H2)}
        {list}
        {home.wide("about_text", Place::Look(SiteLook::Text), "@2xl:max-w-[66%]")}
    }
    .into_any()
}

#[component]
fn Cases(home: Home) -> impl IntoView {
    let audit = home.audit;
    let ids = home.pick(|home| home.cases.iter().map(|case| case.id).collect::<Vec<_>>());
    let any = Memo::new(move |_| ids.with(|ids| !ids.is_empty()));
    let row = move |id: Uuid| {
        let number = Memo::new(move |previous: Option<&usize>| {
            ids.with(|ids| ids.iter().position(|of| *of == id))
                .map(|at| at + 1)
                .or(previous.copied())
                .unwrap_or_default()
        });
        let field = move |field: CaseField, look: SiteLook, read: fn(&Case) -> &String| {
            let text = |key: &str| th(&format!("caseFields.{}.{key}", field.as_str()));
            let value = Memo::new(move |previous: Option<&String>| {
                audit
                    .data
                    .with(|data| {
                        data.home
                            .cases
                            .iter()
                            .find(|c| c.id == id)
                            .map(|c| read(c).clone())
                    })
                    .or_else(|| previous.cloned())
                    .unwrap_or_default()
            });
            let save = move |value: String| {
                audit.saver().save(async move |api, project| {
                    let body = SiteAuditCaseInput { field, value };
                    api.update_site_audit_case(project, CARD, id, &body).await
                });
            };
            view! {
                <SiteText label=text("label") hint=Some(text("hint")) value placeholder=text("placeholder") look on_save=save />
            }
        };
        view! {
            <article class="flex min-w-0 flex-col gap-3 rounded-[14px] border border-line p-3.5">
                <div class="flex items-center justify-between gap-2">
                    <strong class="text-[11px] font-extrabold tracking-[0.04em] text-ink-muted uppercase">
                        {move || ts_args("home.case", &[("n", &number.get().to_string())])}
                    </strong>
                    <button type="button" class=PAGE_BUTTON
                        on:click=move |_| audit.saver().save(async move |api, project| {
                            api.remove_site_audit_case(project, CARD, id).await
                        })>
                        {th("removeCase")}
                    </button>
                </div>
                {field(CaseField::Title, SiteLook::Text, |case| &case.title)}
                {field(CaseField::Category, SiteLook::Path, |case| &case.category)}
                {field(CaseField::Result, SiteLook::Area, |case| &case.result)}
            </article>
        }
    };
    view! {
        {home.at("cases_title", SiteLook::H2)}
        {move || any.get().then(|| view! {
            <SiteGrid two=true>
                <For each=move || ids.get() key=|id| *id children=row />
            </SiteGrid>
        })}
        <div class="flex flex-wrap items-center gap-3">
            <button type="button" class=PAGE_BUTTON
                on:click=move |_| audit.saver().save(async move |api, project| {
                    api.add_site_audit_case(project, CARD).await
                })>
                {th("addCase")}
            </button>
            {home.wide("portfolio_button", Place::Cta, "")}
        </div>
    }
}

/// Sections 5–7 and «Финальный CTA»: the H2 typed in place, then each text in
/// its own card.
fn generic(home: Home, section: HomeSection) -> AnyView {
    const AREA: Place = Place::Look(SiteLook::Area);
    const TEXT: Place = Place::Look(SiteLook::Text);
    let (title, items): (_, &[(&'static str, Place)]) = match section {
        HomeSection::Process => (
            "process_title",
            &[("process_steps", AREA), ("process_button", TEXT)],
        ),
        HomeSection::Benefits => ("benefits_title", &[("benefits", AREA)]),
        HomeSection::Reviews => (
            "reviews_title",
            &[("reviews", AREA), ("reviews_button", TEXT)],
        ),
        HomeSection::FinalCta => (
            "final_headline",
            &[
                ("final_button", Place::Cta),
                ("final_alt", Place::SecondCta),
            ],
        ),
        _ => return ().into_any(),
    };
    let item = move |(name, place): &(&'static str, Place)| {
        view! {
            <div class="flex min-w-0 flex-col gap-2 rounded-[14px] border border-line p-3.5">
                {home.wide(name, *place, "")}
            </div>
        }
    };
    view! {
        {home.at(title, SiteLook::H2)}
        <SiteGrid two=true>{items.iter().map(item).collect_view()}</SiteGrid>
    }
    .into_any()
}
