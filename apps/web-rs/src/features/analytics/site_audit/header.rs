//! «Хедер · Компания». Port of `site-audit-header.tsx`.

use guru_contracts::{AuditCard, BlockStatus, HeaderEntry};
use leptos::prelude::*;

use super::parts::AuditCardFrame;
use super::state::{Audit, ts, use_audit};
use super::text::{PageTexts, Text};
use crate::features::starting_point::company::StatusPill;
use crate::i18n::{Options, translate, translate_value};

const CARD: AuditCard = AuditCard::Header;
/// A boxed part of the guide.
const PART: &str = "flex flex-col gap-2 rounded-[14px] border border-line bg-surface p-4";
const BASE: &str = "analytics.siteAudit.header";

fn th(key: &str) -> String {
    ts(&format!("header.{key}"))
}

#[component]
pub fn HeaderCard() -> impl IntoView {
    let audit = use_audit();
    let texts = PageTexts {
        base: "",
        fields: audit.pick(|data| data.header.fields.clone()),
        set_field: Callback::new(move |(key, value): (String, String)| {
            audit.saver().set_field(CARD, key, value);
        }),
    };
    view! {
        <div id="site-audit-header">
            <AuditCardFrame card=CARD>
                <Reference />
                <Proposal audit texts />
            </AuditCardFrame>
        </div>
    }
}

/// «1. Эталонный хедер».
#[component]
fn Reference() -> impl IntoView {
    let row = translate_value(&format!("{BASE}.mainRow"), Options::default());
    let row = row.as_array().into_iter().flatten().map(|item| {
        let text = |i: usize| item[i].as_str().unwrap_or_default().to_owned();
        let note = Some(text(1)).filter(|note| !note.is_empty());
        view! {
            <span class="rounded-lg border border-line px-2.5 py-1.5 text-[13px] font-bold">
                {text(0)}" "
                {note.map(|note| view! { <small class="text-[11px] font-normal text-ink-muted">{note}</small> })}
            </span>
        }
    });
    let row = row.collect_view();
    view! {
        <section class=PART>
            <h4 class="font-bold">{th("reference")}</h4>
            <p class="text-xs text-ink-muted">{th("referenceIntro")}</p>
            <div class="flex flex-col gap-2 rounded-[10px] border border-line bg-surface p-3 text-sm">
                <div class="self-end text-xs text-ink-muted">{th("utilityRow")}" "<em>{th("optional")}</em></div>
                <div class="flex flex-wrap gap-2">{row}</div>
            </div>
            <p class="text-xs text-ink-muted">{th("referenceNote")}</p>
        </section>
    }
}

/// Where a checked item leads: the status and address of its card.
type Linked = Signal<(BlockStatus, String)>;

fn is_checked(texts: PageTexts, key: &str) -> Memo<bool> {
    let saved = texts.value(format!("check:{key}"));
    Memo::new(move |_| saved.with(|saved| saved == "yes"))
}

/// An item of the header and whether the site has it.
#[component]
fn Check(
    texts: PageTexts,
    key: String,
    #[prop(into)] name: Signal<String>,
    #[prop(optional)] linked: Option<Linked>,
) -> impl IntoView {
    let checked = is_checked(texts, &key);
    let change = move |event| {
        let next = event_target_checked(&event);
        // Controlled: the box changes with the answer.
        event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
        texts.set(format!("check:{key}"), if next { "yes" } else { "" });
    };
    let address = move |linked: Linked| {
        let url = linked.get().1;
        if url.is_empty() { ts("noUrl") } else { url }
    };
    view! {
        <label class="flex flex-wrap items-center gap-2 text-sm">
            <input type="checkbox" prop:checked=checked on:change=change />
            <span class="font-bold">{name}</span>
            {linked.map(|linked| view! {
                <StatusPill status=Signal::derive(move || linked.get().0) />
                <span class="text-xs text-ink-muted">{move || address(linked)}</span>
            })}
            <small class="ml-auto text-xs text-ink-muted">
                {move || th(if checked.get() { "onSite" } else { "notOnSite" })}
            </small>
        </label>
    }
}

/// «2. Предложение для этого проекта».
#[component]
fn Proposal(audit: Audit, texts: PageTexts) -> impl IntoView {
    const UTILITIES: [&str; 4] = ["phone", "hours", "search", "cart"];
    let entries = audit.pick(|data| data.header.entries.clone());
    let keys = Memo::new(move |_| {
        entries.with(|all| {
            all.iter()
                .map(|entry| entry.key.clone())
                .collect::<Vec<_>>()
        })
    });
    let categories = Memo::new(move |_| {
        entries.with(|all| {
            let catalog = all.iter().find(|entry| entry.key == "catalog");
            catalog.map_or(0, |catalog| catalog.children.len())
        })
    });
    let count = move || {
        let count = u32::try_from(categories.get()).unwrap_or(u32::MAX);
        (count > 0).then(|| {
            let options = Options {
                count: Some(f64::from(count)),
                ..Options::default()
            };
            view! { <p class="text-xs text-ink-muted">{translate(&format!("{BASE}.catalogCount"), options)}</p> }
        })
    };
    let special = is_checked(texts, "special");
    let own_name = texts.value("special_name");
    let special_name = move || {
        if special.get() {
            view! {
                <Text label=th("specialName") placeholder=th("specialPlaceholder") value=own_name
                    on_save=move |value: String| texts.set("special_name", value) />
            }
            .into_any()
        } else {
            view! {
                <label class="flex flex-col gap-1">
                    <span class="text-xs font-medium">{th("specialName")}</span>
                    <input class="w-full rounded-lg border border-line bg-surface px-2 py-1.5" disabled prop:value=own_name
                        placeholder=th("specialPlaceholder") />
                </label>
            }
            .into_any()
        }
    };
    view! {
        <section class=PART>
            <h4 class="font-bold">{th("proposal")}</h4>
            <p class="text-xs text-ink-muted">{th("proposalIntro")}</p>
            <ol class="flex list-decimal flex-col gap-2 pl-6 text-sm marker:font-bold">
                <For each=move || keys.get() key=|key| key.clone() children=move |key| view! { <Entry texts entries key /> } />
            </ol>
            {count}
            <div class="flex flex-col gap-2">
                <strong class="text-sm">{th("utilities")}</strong>
                {UTILITIES.map(|key| view! {
                    <div><Check texts key=key.to_owned() name=Signal::stored(th(&format!("items.{key}"))) /></div>
                })}
                <strong class="text-sm">{th("special")}</strong>
                <Check texts key="special".to_owned() name=Signal::stored(th("showSpecial")) />
                {special_name}
            </div>
        </section>
    }
}

/// A place of the main row, with the categories inside «Каталог».
#[component]
fn Entry(texts: PageTexts, entries: Memo<Vec<HeaderEntry>>, key: String) -> impl IntoView {
    let own = key.clone();
    let entry = Memo::new(move |previous: Option<&HeaderEntry>| {
        entries
            .with(|all| all.iter().find(|entry| entry.key == own).cloned())
            .or_else(|| previous.cloned())
            .expect("a listed entry exists when it is mounted")
    });
    let fixed = key.clone();
    let name = Memo::new(move |_| {
        let name = entry.with(|entry| entry.name.clone());
        name.unwrap_or_else(|| th(&format!("items.{fixed}")))
    });
    let linked = Signal::derive(move || entry.with(|entry| (entry.status, entry.url.clone())));
    let children = Memo::new(move |_| {
        entry.with(|entry| {
            let children = entry.children.iter();
            children.map(|child| child.key.clone()).collect::<Vec<_>>()
        })
    });
    let nested = Memo::new(move |_| children.with(|children| !children.is_empty()));
    let child = move |key: String| {
        let own = key.clone();
        let child = Memo::new(move |previous: Option<&(String, BlockStatus, String)>| {
            entry
                .with(|entry| {
                    let of = entry.children.iter().find(|child| child.key == own)?;
                    Some((of.name.clone(), of.status, of.url.clone()))
                })
                .or_else(|| previous.cloned())
                .expect("a listed category exists when it is mounted")
        });
        view! {
            <li class="rounded-[10px] border border-line bg-canvas px-3 py-2">
                <Check texts key name=Signal::derive(move || child.get().0)
                    linked=Signal::derive(move || { let (_, status, url) = child.get(); (status, url) }) />
            </li>
        }
    };
    let logo = key == "logo";
    view! {
        <li class="pl-1">
            <div class="flex flex-col gap-1 rounded-[10px] border border-line bg-surface px-3 py-2">
                <Check texts key name linked />
                {logo.then(|| view! { <p class="text-xs text-ink-muted">{th("logoNote")}</p> })}
                {move || nested.get().then(|| view! {
                    <ul class="flex flex-col gap-1">
                        <For each=move || children.get() key=|key| key.clone() children=child />
                    </ul>
                })}
            </div>
        </li>
    }
}
