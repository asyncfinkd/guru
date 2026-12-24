//! The editor of the Tilda widget T972: six steps from its texts to the
//! publication, and the preview. Port of `T972Editor` and `Preview` in
//! `site-audit-cookie.tsx`.

use std::collections::BTreeMap;

use guru_contracts::{CookieAudit, CookieCategory, CookieDocumentKind, CookieT972};
use leptos::prelude::*;

use super::cookie::{
    BUTTON, CHROME_HELP, COOKIE_HELP, Cookie, CookieSelect, CopyOutcome, INPUT, category_choices,
    copy, document_lines, document_name, steps, tc, tilda_projects,
};
use super::generic::link;
use super::state::ts_args;
use crate::features::gates::jump;

const REOPEN: &str = "#opencookiebanner";
const ESSENTIAL: &str = "essential";
/// Texts of the widget with the lines of the long ones.
const WIDGET: [(&str, Option<u32>); 8] = [
    ("heading", None),
    ("intro", Some(4)),
    ("accept", None),
    ("reject", None),
    ("settings", None),
    ("settingsTitle", None),
    ("settingsIntro", Some(3)),
    ("confirm", None),
];

fn tw(key: &str) -> String {
    tc(&format!("t972.{key}"))
}

fn text_of(cookie: &CookieAudit, key: &str) -> String {
    let config = cookie.config.as_ref();
    let text = config.and_then(|config| config.text.get(key));
    text.cloned().unwrap_or_default()
}

/// Everything for the settings of the widget, one per paragraph.
fn widget_copy(cookie: &CookieAudit) -> String {
    let Some(config) = &cookie.config else {
        return String::new();
    };
    let keys = WIDGET.iter().map(|(key, _)| *key).chain(["reopenLabel"]);
    let texts = keys.map(|key| {
        let label = tw(&format!("fields.{key}"));
        format!("{label}: {}", text_of(cookie, key))
    });
    let categories = config.categories.iter().filter(|category| category.enabled);
    let categories =
        categories.map(|category| format!("{}\n{}", category.title, category.description));
    let shown = tw(if config.widget_always {
        "widgetOn"
    } else {
        "widgetOff"
    });
    texts
        .chain(categories)
        .chain(document_lines(cookie))
        .chain([
            format!("{}: {}", tw("policy"), config.policy),
            format!("{}: {shown}", tw("widgetCopy")),
            format!("{}: {REOPEN}", tw("reopenCopy")),
        ])
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A document of the banner: address, name and the text of its link.
type Link = (String, String, String);

fn links(cookie: &CookieAudit) -> Vec<Link> {
    let policy = cookie.config.as_ref().map(|config| config.policy.clone());
    let policy = policy.filter(|policy| !policy.is_empty());
    let documents = cookie.documents.iter().enumerate();
    let links = documents.map(|(i, document)| {
        let name = document_name(document.kind);
        let own = policy.clone().filter(|_| i == 0);
        let label = own.unwrap_or_else(|| name.clone());
        (document.url.clone(), name, label)
    });
    links.collect()
}

fn step(n: u8, body: AnyView) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line p-3">
            <h3 class="font-medium">{tw(&format!("steps.{n}"))}</h3>
            {body}
        </section>
    }
}

fn hint(key: &str) -> impl IntoView {
    view! { <p class="text-xs text-ink-muted">{tw(key)}</p> }
}

#[component]
pub fn WidgetEditor(
    cookie: Cookie,
    /// «Правовая зона» and «Согласуемые действия посетителя».
    #[prop(into)]
    plan: ViewFn,
    #[prop(into)] approve: ViewFn,
    #[prop(into)] verify: ViewFn,
    #[prop(into)] notes: ViewFn,
) -> impl IntoView {
    let copied = RwSignal::new(String::new());
    let texts = cookie.texts;
    let own = move |key: &'static str, rows| {
        cookie.field(key, tw(&format!("fields.{key}")), rows, move |cookie| {
            text_of(cookie, key)
        })
    };
    let ids = cookie.pick(|cookie| {
        let categories = cookie.config.iter().flat_map(|config| &config.categories);
        categories.map(|c| c.id.clone()).collect::<Vec<_>>()
    });
    let links = cookie.pick(links);
    let linked = Memo::new(move |_| links.with(|links| !links.is_empty()));
    let has_cookie_policy = cookie.pick(|cookie| {
        let mut documents = cookie.documents.iter();
        documents.any(|document| document.kind == CookieDocumentKind::Cookie)
    });
    let documents = move || {
        if linked.get() {
            view! {
                <dl class="grid gap-1 text-xs sm:grid-cols-[auto_1fr]">
                    {move || links.get().into_iter().map(|(url, name, _)| view! {
                        <div class="contents">
                            <dt>{name}</dt>
                            <dd><a class="underline" href=url.clone() target="_blank" rel="noopener noreferrer">{url.clone()}</a></dd>
                        </div>
                    }).collect_view()}
                </dl>
                {cookie.field("policy", tw("policy"), None, |cookie| {
                    cookie.config.as_ref().map(|config| config.policy.clone()).unwrap_or_default()
                })}
                {move || (!has_cookie_policy.get()).then(|| hint("cookiePolicyHint"))}
            }
            .into_any()
        } else {
            view! {
                <button type="button" class=BUTTON on:click=move |_| jump("marketing-system")>{tw("setPrivacyUrl")}</button>
            }
            .into_any()
        }
    };
    let always = cookie.pick(|cookie| cookie.config.as_ref().is_some_and(|c| c.widget_always));
    let always = Signal::derive(move || if always.get() { "" } else { "no" }.to_owned());
    let ways = vec![("", tw("widgetOn")), ("no", tw("widgetOffFooter"))];
    view! {
        <div class="flex flex-col gap-3">
            {step(1, view! {
                {tilda_projects()}
                {hint("widgetIntro")}
                {WIDGET.map(|(key, rows)| own(key, rows))}
            }.into_any())}
            {step(2, view! {
                {hint("categoriesIntro")}
                <For each=move || ids.get() key=|id| id.clone() children=move |id| view! { <Category cookie id /> } />
            }.into_any())}
            {step(3, view! { {hint("documentsIntro")}{documents} }.into_any())}
            {step(4, view! {
                {hint("reopenIntro")}
                <CookieSelect label=tw("widgetAlways") value=always options=ways
                    on_change=move |value: String| texts.set("cookie_widget_always", value) />
                {own("reopenLabel", None)}
                <label class="flex flex-col gap-1 text-xs">
                    <span class="text-ink-muted">{tw("reopenUrl")}</span>
                    <input class=INPUT readonly prop:value=REOPEN />
                </label>
                {plan.run()}
            }.into_any())}
            {step(5, view! {
                {hint("previewIntro")}
                <Preview cookie links />
                {move || approve.run()}
                <button type="button" class=BUTTON on:click=move |_| copy(cookie.data.with_untracked(widget_copy), copied)>
                    {tw("copy")}
                </button>
                <CopyOutcome copied />
            }.into_any())}
            {step(6, view! {
                <ol class="list-decimal pl-5 text-xs">{steps("t972.publish")}</ol>
                {move || verify.run()}
                {link(COOKIE_HELP.to_owned(), tw("help"))}
                {link(CHROME_HELP.to_owned(), tc("helpChrome"))}
            }.into_any())}
            {notes.run()}
        </div>
    }
}

/// A category of the widget: whether the site uses it, its name and description.
#[component]
fn Category(cookie: Cookie, id: String) -> impl IntoView {
    let find = {
        let id = id.clone();
        move |cookie: &CookieAudit| {
            let mut all = cookie.config.iter().flat_map(|config| &config.categories);
            all.find(|category| category.id == id).cloned()
        }
    };
    let own = {
        let find = find.clone();
        cookie.pick(move |cookie| {
            let category = find(cookie);
            category.map_or_else(Default::default, |c| (c.choice, c.known, c.enabled))
        })
    };
    let known = Memo::new(move |_| own.get().1);
    let enabled = Memo::new(move |_| own.get().2);
    let texts = cookie.texts;
    let usage = if id == ESSENTIAL {
        view! { <p class="text-xs text-ink-muted">{tw("always")}</p> }.into_any()
    } else {
        let key = format!("cookie_category_{id}");
        view! {
            <CookieSelect id=format!("cookie-category-{id}") label=tw("usage") value=Signal::derive(move || own.get().0)
                options=Signal::derive(move || category_choices(known.get()))
                on_change=move |value: String| texts.set(key.clone(), value) />
        }
        .into_any()
    };
    let title = find.clone();
    view! {
        <fieldset class="flex flex-col gap-2 rounded-lg border border-line p-3">
            <legend class="px-1 text-xs font-medium">{tw(&format!("categories.{id}"))}</legend>
            {usage}
            {cookie.field(format!("{id}Title"), tw("categoryTitle"), None, move |cookie| {
                title(cookie).map(|category| category.title).unwrap_or_default()
            })}
            {cookie.field(format!("{id}Description"), tw("categoryDescription"), Some(2), move |cookie| {
                find(cookie).map(|category| category.description).unwrap_or_default()
            })}
            {move || (!enabled.get()).then(|| hint("disabled"))}
        </fieldset>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Banner,
    Settings,
    Closed,
}

/// «Предпросмотр»: try the buttons and the settings window.
#[component]
fn Preview(cookie: Cookie, links: Memo<Vec<Link>>) -> impl IntoView {
    let enabled = cookie.pick(|cookie| {
        let all = cookie.config.iter().flat_map(|config| &config.categories);
        all.filter(|c| c.enabled).cloned().collect::<Vec<_>>()
    });
    let always = cookie.pick(|cookie| {
        cookie
            .config
            .as_ref()
            .is_some_and(|config: &CookieT972| config.widget_always)
    });
    let shown = RwSignal::new(Shown::Banner);
    let chosen = RwSignal::new(BTreeMap::<String, bool>::new());
    let status = RwSignal::new(String::new());
    let close = move |next: BTreeMap<String, bool>| {
        let names = enabled.with_untracked(|all| {
            let names = all
                .iter()
                .filter(|c| c.id != ESSENTIAL && next.get(&c.id) == Some(&true));
            names.map(|c| c.title.clone()).collect::<Vec<_>>()
        });
        status.set(if names.is_empty() {
            tw("essentialOnly")
        } else {
            ts_args("cookie.t972.chosen", &[("names", &names.join(", "))])
        });
        chosen.set(next);
        shown.set(Shown::Closed);
    };
    let all = move |on: bool| {
        enabled.with_untracked(|all| {
            let optional = all.iter().filter(|c| c.id != ESSENTIAL);
            optional.map(|c| (c.id.clone(), on)).collect()
        })
    };
    let text = move |key: &'static str| cookie.pick(move |cookie| text_of(cookie, key));
    let button = move |key: &'static str, press: Callback<()>| {
        view! { <button type="button" class=BUTTON on:click=move |_| press.run(())>{text(key)}</button> }
    };
    let category = move |category: CookieCategory| {
        let id = StoredValue::new(category.id.clone());
        let essential = category.id == ESSENTIAL;
        let checked =
            move || essential || chosen.with(|all| id.with_value(|id| all.get(id) == Some(&true)));
        let change = move |event| {
            let on = event_target_checked(&event);
            chosen.update(|all| {
                all.insert(id.get_value(), on);
            });
        };
        view! {
            <label class="flex items-start gap-2">
                <input type="checkbox" prop:checked=checked disabled=essential on:change=change />
                <span class="flex flex-col">
                    <strong>{category.title}</strong>
                    <small>{category.description}</small>
                </span>
            </label>
        }
    };
    let window = move || {
        match shown.get() {
        Shown::Banner => view! {
            <section class="flex flex-col gap-2">
                <h4 class="font-medium">{text("heading")}</h4>
                <p>{text("intro")}</p>
                {move || links.get().into_iter().map(|(url, _, label)| link(url, label)).collect_view()}
                <div class="flex flex-wrap gap-2">
                    {button("accept", Callback::new(move |()| close(all(true))))}
                    {button("reject", Callback::new(move |()| close(all(false))))}
                    {button("settings", Callback::new(move |()| shown.set(Shown::Settings)))}
                </div>
            </section>
        }
        .into_any(),
        Shown::Settings => view! {
            <section class="flex flex-col gap-2">
                <h4 class="font-medium">{text("settingsTitle")}</h4>
                <p>{text("settingsIntro")}</p>
                {move || enabled.get().into_iter().map(category).collect_view()}
                {button("confirm", Callback::new(move |()| close(chosen.get_untracked())))}
            </section>
        }
        .into_any(),
        Shown::Closed => (move || {
            always.get().then(|| {
                view! {
                    <button type="button" class=BUTTON on:click=move |_| shown.set(Shown::Banner)>{tw("openWidget")}</button>
                }
            })
        })
        .into_any(),
    }
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-dashed border-line p-3 text-xs">
            {window}
            <button type="button" class="underline" on:click=move |_| shown.set(Shown::Banner)>{text("reopenLabel")}</button>
            {move || (shown.get() == Shown::Closed && status.with(|status| !status.is_empty()))
                .then(|| view! { <p class="text-ink-muted" role="status">{status}</p> })}
        </div>
    }
}
