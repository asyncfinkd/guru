//! «Интент» of a platform page. Port of `intent.tsx`: the badge, its
//! explanation and the manual choice.

use std::sync::atomic::{AtomicU32, Ordering};

use guru_contracts::{Intent, ManualIntent, PageIntent};
use guru_ui::{Popover, disclosure_preference, use_controlled_select};
use leptos::{html, prelude::*};

use super::company::ta;
use crate::i18n::t;

const INTENTS: [Intent; 4] = [
    Intent::Informational,
    Intent::Commercial,
    Intent::Transactional,
    Intent::Navigational,
];

fn ti(key: &str) -> String {
    t(&format!("startingPoint.intent.{key}"))
}

fn tia(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("startingPoint.intent.{key}"), args)
}

fn name_of(intent: Intent) -> String {
    ti(&format!("names.{}", intent.as_str()))
}

fn description_of(intent: Intent) -> String {
    ti(&format!("descriptions.{}", intent.as_str()))
}

const fn tone(kind: Option<Intent>) -> &'static str {
    match kind {
        Some(Intent::Informational) => "border-sky-500/40 text-sky-700 dark:text-sky-300",
        Some(Intent::Commercial) => "border-violet-500/40 text-violet-700 dark:text-violet-300",
        Some(Intent::Transactional) => "border-status-ready/40 text-status-ready",
        Some(Intent::Navigational) => "border-status-work/40 text-status-work",
        None => "border-line text-ink-muted",
    }
}

fn next_id() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    format!("page-intent-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn section(intent: &PageIntent, key: Intent, kicker: String) -> impl IntoView + use<> {
    let queries = intent.examples.get(&key).cloned().unwrap_or_default();
    view! {
        <section class="flex flex-col gap-1 border-t border-line pt-2">
            <span class="text-xs text-ink-muted">{"● "}{kicker}</span>
            <strong class="text-sm">{name_of(key)}</strong>
            <p class="text-xs text-ink-muted">{description_of(key)}</p>
            <span class="text-xs font-medium">{ti("examples")}</span>
            {if queries.is_empty() {
                view! { <span class="text-xs text-ink-faint">{ti("noQueries")}</span> }.into_any()
            } else {
                view! {
                    <ul class="list-disc pl-4 text-xs">
                        {queries.into_iter().map(|query| view! { <li>{query}</li> }).collect_view()}
                    </ul>
                }.into_any()
            }}
        </section>
    }
}

/// `on_choose(None)` returns to the detected intent. As in React the badge and
/// the choice change only with the server's answer.
#[component]
pub(super) fn IntentCell(
    #[prop(into)] name: Signal<String>,
    intent: Memo<Option<PageIntent>>,
    on_choose: Callback<Option<ManualIntent>>,
) -> impl IntoView {
    // Every cell reads the same remembered preference, as in React.
    let remembered = StoredValue::new(disclosure_preference::<bool>(Some("search-intent")));
    let open = Memo::new(move |_| remembered.with_value(|r| r.get()).unwrap_or(false));
    let edit = RwSignal::new(false);
    let anchor = NodeRef::<html::Button>::new();
    let id = StoredValue::new(next_id());
    let set_open = move |next: bool| {
        remembered.with_value(|r| r.set(next));
        edit.set(false);
    };
    let label = Memo::new(move |_| intent.with(|i| i.as_ref().map(|i| i.label.clone())));
    let phase = Memo::new(move |_| {
        label.with(|label| match label.as_deref() {
            None => 0,
            Some("—") => 1,
            Some(_) => 2,
        })
    });
    let kind = Memo::new(move |_| {
        intent.with(|i| {
            i.as_ref()
                .filter(|i| i.confidence >= 60)
                .and_then(|i| i.primary)
        })
    });
    let name = Memo::new(move |_| name.get());
    let content = move || {
        view! {
            <div class="flex items-start justify-between gap-2">
                <strong class="text-sm">{move || name.get()}</strong>
                <button type="button" aria-label=ti("close") class="text-ink-muted hover:text-ink"
                    on:click=move |_| set_open(false)>"×"</button>
            </div>
            {move || if edit.get() {
                view! { <Edit intent on_choose /> }.into_any()
            } else {
                view! { <Explanation intent edit on_choose /> }.into_any()
            }}
        }
    };
    move || {
        match phase.get() {
        0 => view! { <span class="text-xs text-ink-muted">{ti("review")}</span> }.into_any(),
        1 => view! { <span class="text-xs text-ink-muted">"—"</span> }.into_any(),
        _ => view! {
            <div class="inline-block">
                <button node_ref=anchor type="button" aria-haspopup="dialog"
                    aria-expanded=move || open.get().to_string() aria-controls=id.get_value()
                    aria-label=move || tia("badgeLabel", &[("name", &name.get()), ("label", &label.get().unwrap_or_default())])
                    on:click=move |_| set_open(!open.get_untracked())
                    class=move || format!("rounded-full border px-2 py-0.5 text-xs font-medium whitespace-nowrap {}", tone(kind.get()))>
                    {move || label.get()}
                </button>
                {move || view! {
                    <Popover anchor open on_close=Callback::new(move |()| set_open(false))
                        id=Some(id.get_value()) role=Some("dialog".to_owned()) aria_label=Some(name.get())
                        class_name="flex w-[min(390px,calc(100vw-16px))] flex-col gap-2">
                        {content()}
                    </Popover>
                }}
            </div>
        }.into_any(),
    }
    }
}

#[component]
fn Explanation(
    intent: Memo<Option<PageIntent>>,
    edit: RwSignal<bool>,
    on_choose: Callback<Option<ManualIntent>>,
) -> impl IntoView {
    let manual = Memo::new(move |_| intent.with(|i| i.as_ref().is_some_and(|i| i.manual)));
    view! {
        {move || intent.get().map(|intent| view! {
            {match intent.primary {
                Some(primary) => section(&intent, primary, ti("primary")).into_any(),
                None => view! { <p class="text-xs text-ink-muted">{ti("noPrimary")}</p> }.into_any(),
            }}
            {intent.secondary.iter().map(|s| section(&intent, *s, ti("secondaryOne"))).collect_view()}
            <div class="flex flex-col gap-1 border-t border-line pt-2">
                <strong class="text-xs">{ti("why")}</strong>
                <p class="text-xs text-ink-muted">{intent.rationale.clone()}</p>
            </div>
            <span class="text-xs">{tia("confidence", &[("value", &intent.confidence_label)])}</span>
        })}
        <div class="flex gap-2">
            <button type="button" class="rounded-md border border-line px-2 py-1 text-xs hover:bg-canvas"
                on:click=move |_| edit.set(true)>{ti("edit")}</button>
            {move || manual.get().then(|| view! {
                <button type="button" class="rounded-md border border-line px-2 py-1 text-xs hover:bg-canvas"
                    on:click=move |_| on_choose.run(None)>{ti("reset")}</button>
            })}
        </div>
    }
}

#[component]
fn Edit(
    intent: Memo<Option<PageIntent>>,
    on_choose: Callback<Option<ManualIntent>>,
) -> impl IntoView {
    let primary = Memo::new(move |_| intent.with(|i| i.as_ref().and_then(|i| i.primary)));
    let secondary = Memo::new(move |_| {
        intent.with(|i| i.as_ref().map(|i| i.secondary.clone()).unwrap_or_default())
    });
    let choose = move |primary: Option<Intent>, mut secondary: Vec<Intent>| {
        if let Some(primary) = primary {
            secondary.retain(|s| *s != primary);
            secondary.truncate(2);
            on_choose.run(Some(ManualIntent { primary, secondary }));
        }
    };
    let select = NodeRef::<html::Select>::new();
    let value = move || primary.get().map_or("", Intent::as_str);
    use_controlled_select(select, TextProp::from(value));
    let has_primary = Memo::new(move |_| primary.get().is_some());
    let others = move || {
        let primary = primary.get();
        INTENTS
            .into_iter()
            .filter(|i| Some(*i) != primary)
            .collect::<Vec<_>>()
    };
    view! {
        <div class="flex flex-col gap-2">
            <label class="flex flex-col gap-1 text-xs">
                <span class="font-medium">{ti("primary")}</span>
                <select node_ref=select class="rounded-md border border-line bg-surface px-2 py-1 text-sm"
                    on:change=move |event| {
                        let chosen = event_target_value(&event);
                        // The answer moves the choice; until then the old one stays.
                        if let Some(select) = select.get_untracked() {
                            select.set_value(primary.get_untracked().map_or("", Intent::as_str));
                        }
                        choose(INTENTS.into_iter().find(|i| i.as_str() == chosen), secondary.get_untracked());
                    }>
                    {move || (!has_primary.get()).then(|| view! { <option value="" disabled>{ti("choosePrimary")}</option> })}
                    {INTENTS.map(|i| view! { <option value=i.as_str()>{name_of(i)}</option> }).collect_view()}
                </select>
                <span class="text-ink-muted">
                    {move || primary.get().map_or_else(|| ti("primaryHint"), description_of)}
                </span>
            </label>
            <fieldset class="flex flex-col gap-1">
                <legend class="text-xs font-medium">{ti("secondary")}</legend>
                <p class="text-xs text-ink-muted">{ti("secondaryHint")}</p>
                <For each=others key=|i| *i let:i>
                    {
                        let checked = Memo::new(move |_| secondary.with(|s| s.contains(&i)));
                        let disabled = move || {
                            !has_primary.get() || (!checked.get() && secondary.with(|s| s.len() >= 2))
                        };
                        view! {
                            <label class="flex items-start gap-2 text-xs">
                                <input type="checkbox" prop:checked=move || checked.get() disabled=disabled
                                    on:change:target=move |event| {
                                        event.target().set_checked(checked.get_untracked());
                                        let mut next = secondary.get_untracked();
                                        if checked.get_untracked() {
                                            next.retain(|s| *s != i);
                                        } else {
                                            next.push(i);
                                        }
                                        choose(primary.get_untracked(), next);
                                    } />
                                <span class="flex flex-col">
                                    <strong>{name_of(i)}</strong>
                                    <span class="text-ink-muted">{description_of(i)}</span>
                                </span>
                            </label>
                        }
                    }
                </For>
                <span class="text-xs text-ink-muted">
                    {move || tia("selected", &[("count", &secondary.with(|s| s.len().min(2)).to_string())])}
                </span>
            </fieldset>
            <p class="text-xs text-ink-muted">{ti("savedOnChoice")}</p>
        </div>
    }
}
