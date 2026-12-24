//! Queries of a product's page picked from «Семантика и спрос». Port of
//! `LinkNote` and `SourcePicker` in `site-audit-semantics.tsx`.

use guru_contracts::{
    PageSemanticSources, Relevance, SemanticLinkState, SemanticLinkStatus, SemanticOffer,
    SemanticOnPage,
};
use leptos::prelude::*;

use super::state::{ts, ts_args};
use crate::i18n::{Options, translate};

const NOTE: &str = "text-xs text-ink-muted";

pub fn tk(key: &str) -> String {
    ts(&format!("semantics.pick.{key}"))
}

fn tk_args(key: &str, args: &[(&str, &str)]) -> String {
    ts_args(&format!("semantics.pick.{key}"), args)
}

fn relevance(of: Option<Relevance>) -> String {
    tk(&format!(
        "relevance.{}",
        of.map_or("none", Relevance::as_str)
    ))
}

fn source_names<'a>(sources: impl Iterator<Item = &'a str>, stored: bool) -> String {
    let names = sources.chain(stored.then_some("stored"));
    let names = names.map(|name| tk(&format!("sources.{name}")));
    names.collect::<Vec<_>>().join(", ")
}

/// Where a picked query comes from, and why it is no longer recommended.
pub fn link_note(link: Relevance, state: Option<SemanticLinkState>) -> AnyView {
    let gone = |picked| tk_args("sourceGone", &[("picked", &relevance(Some(picked)))]);
    let Some(state) = state else {
        return view! { <small class=NOTE>{gone(link)}</small> }.into_any();
    };
    let source = if state.status == SemanticLinkStatus::SourceMissing {
        gone(state.picked)
    } else {
        let names = state.sources.iter().map(|source| source.as_str());
        let names = source_names(names, state.stored);
        let args = [
            ("sources", names.as_str()),
            ("relevance", &relevance(state.relevance)),
        ];
        tk_args("source", &args)
    };
    let warning = (state.status != SemanticLinkStatus::Current).then(|| {
        let status = if state.not_relevant {
            "not_relevant"
        } else {
            state.status.as_str()
        };
        let args = [
            ("picked", relevance(Some(state.picked))),
            ("relevance", relevance(state.relevance)),
        ];
        let args = args.each_ref().map(|(name, value)| (*name, value.as_str()));
        let text = tk_args(&format!("status.{status}"), &args);
        view! { <small role="note" class="text-xs text-amber-700 dark:text-amber-300">{text}</small> }
    });
    view! {
        <small class=NOTE>{source}</small>
        {warning}
    }
    .into_any()
}

fn open_demand() {
    let Some(block) = document().get_element_by_id("product-demand-block") else {
        return;
    };
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    block.scroll_into_view_with_scroll_into_view_options(&options);
}

/// «Фразы из «Семантики и спроса»»: «Высокая» is offered, «Средняя» on request;
/// nothing is added without a click.
#[component]
pub fn SourcePicker(
    name: String,
    sources: Memo<Option<PageSemanticSources>>,
    /// Not yet read; a refused read shows nothing.
    #[prop(into)]
    loading: Signal<bool>,
    on_pick: Callback<String>,
) -> impl IntoView {
    let medium = RwSignal::new(false);
    let loaded = Memo::new(move |_| sources.with(Option::is_some));
    let pick = move |read: fn(&PageSemanticSources) -> u32| {
        Memo::new(move |_| sources.with(|of| of.as_ref().map_or(0, read)))
    };
    let mediums = pick(|of| of.offers.iter().filter(|o| !o.recommended).count() as u32);
    let hidden = [
        pick(|of| of.low),
        pick(|of| of.unrated),
        pick(|of| of.not_relevant),
    ];
    let shown = Memo::new(move |_| {
        let medium = medium.get();
        sources.with(|of| {
            let offers = of.iter().flat_map(|of| &of.offers);
            let offers = offers.filter(|offer| offer.recommended || medium);
            offers.cloned().collect::<Vec<_>>()
        })
    });
    let title = tk_args("title", &[("name", &name)]);
    let offer = move |key: String| {
        let own = StoredValue::new(key.clone());
        let offer = Memo::new(move |previous: Option<&SemanticOffer>| {
            shown
                .with(|all| all.iter().find(|offer| offer.key == key).cloned())
                .or_else(|| previous.cloned())
                .expect("a listed phrase exists when it is mounted")
        });
        let note = move || {
            offer.with(|offer| {
                let names = offer.sources.iter().map(|source| source.as_str());
                let hint = offer.on_page == SemanticOnPage::Manual;
                (
                    source_names(names, offer.stored),
                    hint.then(|| format!(" · {}", tk("linkHint"))),
                )
            })
        };
        let state = Memo::new(move |_| offer.with(|o| (o.on_page, o.phrase.clone())));
        let action = move || {
            let (on_page, phrase) = state.get();
            let (label, text) = match on_page {
                SemanticOnPage::Linked => {
                    return view! { <span class="px-2 py-1 text-xs text-ink-muted">{tk("picked")}</span> }
                        .into_any();
                }
                SemanticOnPage::Manual => ("linkLabel", "link"),
                SemanticOnPage::Absent => ("addLabel", "add"),
            };
            view! {
                <button type="button" class="rounded border border-line px-2 py-1 text-xs hover:bg-surface-muted"
                    aria-label=tk_args(label, &[("phrase", &phrase)]) on:click=move |_| on_pick.run(own.get_value())>
                    {tk(text)}
                </button>
            }
            .into_any()
        };
        view! {
            <li class="flex flex-wrap items-center gap-2 rounded border border-line bg-surface px-2 py-1.5">
                <span class="min-w-0 flex-1">
                    <span class="block text-sm">{move || offer.with(|offer| offer.phrase.clone())}</span>
                    <small class="block text-xs text-ink-muted">{note}</small>
                </span>
                <span class="rounded-full border border-line px-2 py-0.5 text-xs">
                    {move || relevance(Some(offer.with(|offer| offer.relevance)))}
                </span>
                {action}
            </li>
        }
    };
    move || {
        if !loaded.get() {
            let text = move || loading.get().then(|| tk("loading"));
            return view! { <p class=NOTE>{text}</p> }.into_any();
        }
        let (title, label) = (title.clone(), title.clone());
        let show_medium = move || {
            let count = mediums.get();
            (count > 0).then(|| {
                let options = Options {
                    count: Some(f64::from(count)),
                    ..Options::default()
                };
                view! {
                    <label class="flex items-center gap-2 text-xs">
                        <input type="checkbox" prop:checked=medium on:change=move |event| medium.set(event_target_checked(&event)) />
                        {translate("analytics.siteAudit.semantics.pick.showMedium", options)}
                    </label>
                }
            })
        };
        let rest = move || {
            let counts = hidden.map(|count| count.get());
            counts.iter().any(|count| *count > 0).then(|| {
                let [low, unrated, marked] = counts.map(|count| count.to_string());
                let args = [
                    ("low", &*low),
                    ("unrated", &*unrated),
                    ("notRelevant", &*marked),
                ];
                view! { <p class=NOTE>{tk_args("hidden", &args)}</p> }
            })
        };
        view! {
            <section class="flex flex-col gap-2 rounded-lg border border-line bg-surface-muted/40 p-3" aria-label=label>
                <header class="flex flex-wrap items-baseline justify-between gap-2">
                    <strong class="text-sm">{title}</strong>
                    <button type="button" class="text-xs text-ink-muted underline hover:text-ink" on:click=move |_| open_demand()>
                        {tk("openDemand")}
                    </button>
                </header>
                <p class=NOTE>{tk("lead")}</p>
                {show_medium}
                {move || (shown.with(Vec::is_empty) && !medium.get()).then(|| view! { <p class=NOTE>{tk("empty")}</p> })}
                <ul class="flex flex-col gap-1.5">
                    <For each=move || shown.with(|all| all.iter().map(|o| o.key.clone()).collect::<Vec<_>>())
                        key=|key| key.clone() children=offer />
                </ul>
                {rest}
            </section>
        }
        .into_any()
    }
}
