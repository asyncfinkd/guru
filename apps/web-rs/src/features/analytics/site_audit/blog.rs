//! «Страница блога · Компания». Port of `site-audit-blog.tsx`.

use guru_contracts::{
    AuditCard, BlockStatus, BlogAudit, BlogOptions, BlogSection, FeedMethod, PageNeeded,
};
use leptos::prelude::*;

use super::image::SiteImage;
use super::parts::{AuditCardFrame, Group, PageTop, SectionFrame, SettingSections};
use super::semantics::PageSemantics;
use super::site::{SITE_EMPTY, SiteFrame, SiteSetting, SiteSettings};
use super::state::{Audit, ts, ts_args, use_audit};
use super::text::{LocField, PageTexts, SiteLook};

const CARD: AuditCard = AuditCard::Blog;
const COVER_HELP: &str = "https://help-ru.tilda.cc/mobile-version";
const IX_HELP: &str = "https://help-ru.tilda.cc/index";
const FD_HELP: &str = "https://help-ru.tilda.cc/feeds";

fn tb(key: &str) -> String {
    ts(&format!("blog.{key}"))
}

fn pick<T: PartialEq + Send + Sync + 'static>(
    audit: Audit,
    read: impl Fn(&BlogAudit) -> T + Send + Sync + 'static,
) -> Memo<T> {
    audit.pick(move |data| read(&data.blog))
}

fn yes_no() -> Vec<(&'static str, String)> {
    ["no", "yes"]
        .map(|v| (v, tb(&format!("values.{v}"))))
        .to_vec()
}

#[component]
pub fn BlogCard() -> impl IntoView {
    let audit = use_audit();
    let needed = pick(audit, |blog| blog.page_needed == PageNeeded::Needed);
    view! {
        <AuditCardFrame card=CARD anchor="site-audit-blog">
            <PageTop card=CARD value=pick(audit, |blog| blog.page_needed) url=pick(audit, |blog| blog.url.clone()) />
            {move || needed.get().then(|| view! { <Page audit /> })}
        </AuditCardFrame>
    }
}

#[component]
fn Page(audit: Audit) -> impl IntoView {
    let texts = PageTexts {
        base: "analytics.siteAudit.blog.fields",
        fields: pick(audit, |blog| blog.fields.clone()),
        set_field: Callback::new(move |(key, value): (String, String)| {
            audit.saver().set_field(CARD, key, value);
        }),
    };
    let state = move |section: BlogSection| {
        pick(audit, move |blog| {
            let of = blog.sections.iter().find(|state| state.section == section);
            of.map_or((BlockStatus::NotStarted, false), |state| {
                (state.status, state.off)
            })
        })
    };
    let status = move |section: BlogSection| {
        let state = state(section);
        Signal::derive(move || state.get().0)
    };
    fn read<T: PartialEq + Send + Sync + 'static>(
        audit: Audit,
        read: fn(&BlogOptions) -> T,
    ) -> Memo<T> {
        pick(audit, move |blog| read(&blog.options))
    }
    let method = read(audit, |o| o.method);
    let index_code = read(audit, |o| o.index_code.clone());
    let list = Signal::derive(move || match method.get() {
        FeedMethod::Fd => (tb("fd"), FD_HELP),
        FeedMethod::Ix => (ts_args("blog.ix", &[("code", &index_code.get())]), IX_HELP),
    });
    let cover_help = Signal::derive(|| (tb("cover"), COVER_HELP));
    let section = move |section: BlogSection,
                        link: Signal<(String, &'static str)>,
                        body: ViewFn,
                        controls: AnyView| {
        let key = section.as_str();
        let off = Memo::new({
            let state = state(section);
            move |_| state.get().1
        });
        view! {
            <SectionFrame title=tb(&format!("sections.{key}")) tilda=String::new() status=status(section)
                label=Signal::derive(move || off.get().then(|| ts("notNeededSection"))) block=format!("blog:{key}")>
                <p class="text-xs text-ink-muted">{tb(&format!("tasks.{key}"))}</p>
                <a class="self-start text-xs underline" href=move || link.get().1 target="_blank" rel="noopener noreferrer">
                    {move || link.get().0}
                </a>
                {move || if off.get() {
                    view! { <p class="text-sm text-ink-muted">{tb("off")}</p> }.into_any()
                } else {
                    let body = body.clone();
                    view! { <SiteFrame>{body.run()}</SiteFrame> }.into_any()
                }}
                <SiteSettings>{controls}</SiteSettings>
            </SectionFrame>
        }
    };
    let option = move |key: &'static str,
                       value: Signal<String>,
                       options: Signal<Vec<(&'static str, String)>>| {
        view! {
            <SiteSetting label=tb(&format!("options.{key}")) value options on_change=move |value: String| texts.set(key, value) />
        }
    };
    let switch = move |key: &'static str, on: Memo<bool>| {
        let value = Signal::derive(move || if on.get() { "yes" } else { "no" }.to_owned());
        option(key, value, Signal::stored(yes_no()))
    };
    let (cover, breadcrumbs, navigation) = (
        read(audit, |o| o.cover),
        read(audit, |o| o.breadcrumbs),
        read(audit, |o| o.navigation),
    );
    let page_size = read(audit, |o| o.page_size);
    let indexed = Memo::new(move |_| method.get() == FeedMethod::Ix);
    let hero = ViewFn::from(move || {
        view! {
            {move || breadcrumbs.get().then(|| texts.at("breadcrumbs", SiteLook::Path))}
            {texts.at("h1", SiteLook::H1)}
            {texts.at("summary", SiteLook::Area)}
            {move || cover.get().then(|| view! {
                <SiteImage class_name="[&>label]:aspect-[16/7]" value=texts.value("cover_url") summary=ts("image.url")
                    on_save=|saver, value| saver.set_field(CARD, "cover_url", value) />
            })}
        }
    });
    let cover_field = move |name: &'static str| {
        view! { <LocField base=texts.base name fields=texts.fields set_field=texts.set_field /> }
    };
    let hero_controls = view! {
        {switch("opt_cover", cover)}
        {switch("opt_breadcrumbs", breadcrumbs)}
        {move || cover.get().then(|| view! {
            <div class="grid w-full gap-2 sm:grid-cols-3">
                {["cover_url", "cover_alt", "cover_ratio"].map(cover_field)}
            </div>
        })}
    };
    let rubrics = || {
        view! {
            <nav class="flex flex-wrap items-center gap-2">
                <button type="button" aria-pressed="true" class="rounded border border-line px-2 py-0.5 text-xs">{tb("all")}</button>
                <p class="text-ink-faint">{tb("noRubrics")}</p>
            </nav>
        }
    };
    let feed = move || {
        view! {
            {texts.at("feed_title", SiteLook::H2)}
            <p class=SITE_EMPTY>{tb("noArticles")}</p>
        }
    };
    let feed_controls = view! {
        {option(
            "opt_method",
            Signal::derive(move || method.get().as_str().to_owned()),
            Signal::stored(["ix", "fd"].map(|v| (v, tb(&format!("values.{v}")))).to_vec()),
        )}
        {move || indexed.get().then(|| option(
            "opt_index_code",
            index_code.into(),
            Signal::stored(["IX01", "IX02"].map(|v| (v, v.to_owned())).to_vec()),
        ))}
        {switch("opt_dates", read(audit, |o| o.dates))}
    };
    let portion = move || {
        view! {
            <small class="text-xs text-ink-muted">
                {move || ts_args("blog.portion", &[("size", &page_size.get().to_string())])}
            </small>
        }
    };
    let ways = Signal::derive(move || {
        if indexed.get() {
            vec![("none", tb("values.none")), ("more", tb("values.more"))]
        } else {
            vec![("none", tb("values.fdNavigation"))]
        }
    });
    let navigation_controls = view! {
        {option("opt_navigation", Signal::derive(move || if navigation.get() { "more" } else { "none" }.to_owned()), ways)}
        {move || navigation.get().then(|| option(
            "opt_page_size",
            Signal::derive(move || page_size.get().to_string()),
            Signal::stored(["3", "6", "12"].map(|v| (v, v.to_owned())).to_vec()),
        ))}
    };
    view! {
        <div class="flex flex-col gap-4">
            <Group title=ts("home.first")>
                {section(BlogSection::Hero, cover_help, hero, hero_controls.into_any())}
            </Group>
            <Group title=ts("home.below")>
                {section(BlogSection::Rubrics, list, rubrics.into(), switch("opt_rubrics", read(audit, |o| o.rubrics)).into_any())}
                {section(BlogSection::Feed, list, feed.into(), feed_controls.into_any())}
                {section(BlogSection::Navigation, list, portion.into(), navigation_controls.into_any())}
                <PageSemantics page="blog" name=ts("cards.blog") />
                <SettingSections texts heading=status(BlogSection::PageHeading) seo=status(BlogSection::Seo) />
            </Group>
            <p class="text-xs text-ink-muted">{tb("footer")}</p>
        </div>
    }
}
